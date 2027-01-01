//! Calls of callable values through a source core's callable traits
//! (group 5): rustc's `try_overloaded_call_traits` tries `Fn`, then
//! `FnMut`, then `FnOnce` on the callee below its references, the first
//! whose goal `S: K<A>` may hold for fresh inputs `A` (a type
//! parameter's or opaque type's bound, an object's trait); the call is
//! its method's (`call`, `call_mut`, `call_once`) with the rust-call
//! tuple spread over the arguments, so `A` (the assumption decides it)
//! gives the inputs and `<S as FnOnce<A>>::Output` the result.
//!
//! The call is then closure typing's callable call
//! ([`super::body::PFact::Callable`]): the callee borrowed shared for `Fn`,
//! mutably for `FnMut`, moved for `FnOnce`, the arguments meeting the inputs
//! as a function pointer's do. A callee none of them may hold for tries the
//! async callable traits in the same order: that call is of their member
//! itself, whose result names the callee's borrow
//! ([`super::body::PFact::AsyncCall`]). Function items, pointers and
//! closures keep their own calls ([`Body::call`](super::body::Body)); the
//! course library's callable traits keep closure typing's signature model
//! ([`super::callable`]).

use super::body::{Body, PFact};
use super::infer::{T, VarKind, View};
use super::solve::Outcome;
use super::traits::Lang;
use super::ty::{Region, TyId, TyKind};
use super::{TResult, UNSUPPORTED};
use crate::syntax::NodeId;

/// The callable traits a call tries, strongest first, with their
/// methods; then the async ones.
const CALL_TRAITS: [(Lang, &str); 6] = [
    (Lang::Fn, "call"),
    (Lang::FnMut, "call_mut"),
    (Lang::FnOnce, "call_once"),
    (Lang::AsyncFn, "async_call"),
    (Lang::AsyncFnMut, "async_call_mut"),
    (Lang::AsyncFnOnce, "async_call_once"),
];

impl Body<'_, '_> {
    /// Call `node` of a `callee` value through the source callable traits:
    /// its signature (the inputs and output of the first trait whose goal
    /// may hold) and callable (kind, dereferences, subject); `None`
    /// without the traits or when none may hold.
    pub(super) fn source_call_callee(
        &mut self,
        node: NodeId,
        callee: T,
        arity: usize,
    ) -> TResult<Option<(T, super::callee::CallForm)>> {
        let (subject, derefs, own) = match self.open_callee_subject(callee) {
            Some((subject, derefs)) => (subject, derefs, None),
            None => match self.open_object_callee(callee, arity) {
                Some((subject, derefs, own)) => (subject, derefs, Some(own)),
                None => return Ok(None),
            },
        };
        for (at, (lang, name)) in CALL_TRAITS.into_iter().enumerate() {
            let (is_async, kind) = (at >= 3, at % 3);
            if own.is_some_and(|(own, _)| is_async || own != kind as u8) {
                continue;
            }
            let Some((trait_def, method)) = self.cx.lang_member(lang, name) else {
                continue;
            };
            let args = self.inf.new_var(VarKind::General);
            let targs = [subject, args];
            self.inf.probe();
            let outcome = match own {
                Some(_) => Ok(Outcome::Proved),
                None => self.select_goal(trait_def, &targs, 0, None),
            };
            self.inf.rollback();
            if !matches!(outcome?, Outcome::Proved | Outcome::Ambiguous) {
                continue;
            }
            self.push_member_goal(node, trait_def, targs.to_vec(), None);
            let first = self.inf.projections.len();
            let item = self.inf.instantiate(
                &mut self.cx.out.types,
                self.cx.out.def_ty[method as usize],
                &targs,
            );
            let View::FnItem(_, sig, _) = self.view(item) else {
                return Err(self.error(node, UNSUPPORTED));
            };
            let signature = self.instantiate_call(node, sig);
            let View::Function { result, .. } = self.view(signature) else {
                return Err(self.error(node, UNSUPPORTED));
            };
            if let Some((kind, sig)) = own {
                self.meet_object_sig(node, sig, (args, result))?;
                return Ok(Some((sig, (kind, derefs, subject))));
            }
            // The assumption decides the inputs, then the output
            // normalizes ([`Body::trait_method_call_at`]'s order).
            self.progress_goals_for(args)?;
            let own = self.projections_in(first..self.inf.projections.len(), signature);
            if !own.is_empty() {
                self.normalize_projections()?;
                self.reject_unnormalizable(&own, node)?;
            }
            // Several implementations leave the inputs to the arguments, of
            // which only the count is known (rustc's `opt_input_type`).
            if let View::Var(_) = self.view(args) {
                let inputs: Vec<T> = (0..arity)
                    .map(|_| self.inf.new_var(VarKind::General))
                    .collect();
                let inputs = self.inf.tuple(&inputs);
                self.unify(node, args, inputs)?;
            }
            let View::Tuple(items) = self.view(args) else {
                return Ok(None);
            };
            if is_async {
                let callee = item;
                self.fact(node, PFact::AsyncCall { callee, signature });
            }
            // The lifetimes of an aggregate's or object's output are its
            // implementation's or supertrait's to tell, as at any use of
            // the trait's method; those of an `impl Fn(D::Key) -> D::Key`
            // are in what `D::Key` is at the call.
            if !is_async && self.answers_by_trait(subject) {
                let step = super::useneeds::RegionUse::Step(item, super::STEP_INVOKE);
                self.region_uses.push((node, step));
                self.fact(node, PFact::Invoked { callee: item });
            }
            let types = &self.cx.out.types;
            let inputs: Vec<T> = (0..self.inf.child_count(items, types))
                .map(|at| self.inf.child(items, types, at))
                .collect();
            // A quantified bound's own regions bind the signature (`F:
            // Fn(&L) -> &L` called on a local's borrow), as an object's
            // binder lifetimes do, which its selection opened `'static`
            // (`f(&x)` for `f: &dyn Fn(&u8) -> u8`).
            if let Some(sig) = self.object_binder_sig(node, subject, kind as u8, (args, result))? {
                return Ok(Some((T::canon(sig), (kind as u8, derefs, subject))));
            }
            if !is_async && let Some(subject) = subject.as_canon() {
                self.state_callables(node, subject);
            }
            let sig = self
                .quantified_sig(&inputs, result)
                .or_else(|| self.quantified_open_sig(&inputs, result))
                .unwrap_or_else(|| self.outer_sig(&inputs, result));
            return Ok(Some((sig, (kind as u8, derefs, subject))));
        }
        Ok(None)
    }

    /// Whether callee `t`, or what it boxes, is an aggregate, an opaque type
    /// or an object of a trait that is not callable itself.
    fn answers_by_trait(&mut self, mut t: T) -> bool {
        loop {
            if self.inf.is_opaque(t, &self.cx.out.types) {
                return true;
            }
            t = match self.view(t) {
                View::Adt(def, args) if def == self.cx.k.owned_box_def() => {
                    self.inf.child(args, &self.cx.out.types, 0)
                }
                View::Reference(_, _, inner) => inner,
                View::Adt(..) => return true,
                _ => {
                    let types = &self.cx.out.types;
                    let Some((shape, _)) = self.inf.object_targs(t, types) else {
                        return false;
                    };
                    let lang = self.cx.out.traits.lang_of(types.dyn_shape(shape).principal);
                    return lang.and_then(Lang::callable_kind).is_none();
                }
            };
        }
    }

    /// States the signatures that the assumptions on type parameter or
    /// associated type `subject` give call `node` of it, where one names
    /// associated types: normalized with its lifetimes, which inference
    /// leaves out of a normal form (`f()` for `F: Fn() -> <Vec<&'a u8> as
    /// IntoIterator>::Item` is `&'a u8`). The call's is the one inference
    /// found ([`Body::selected_callable`]).
    fn state_callables(&mut self, node: NodeId, subject: TyId) {
        let types = &self.cx.out.types;
        if self.cx.semantics
            || !matches!(
                types.kind(subject),
                TyKind::Param { .. } | TyKind::Projection { .. }
            )
        {
            return;
        }
        let env = self.env();
        let (types, traits) = (&self.cx.out.types, &self.cx.out.traits);
        let Some(output) = traits.lang_trait(Lang::FnOnce) else {
            return;
        };
        let of_output = |def: u32| {
            let at = traits.assoc_of.get(&def);
            at.is_some_and(|&at| traits.decls[at as usize].def == output)
        };
        let named: Vec<(TyId, TyId)> = (env.iter())
            .filter(|r| traits.is_equality(r.def) && of_output(r.def))
            .filter_map(|r| match *types.list(r.targs) {
                [on, inputs, value] if super::erased::same_erased(types, on, subject) => {
                    Some((inputs, value))
                }
                _ => None,
            })
            .filter(|&(inputs, value)| {
                types.has_projections(inputs) || types.has_projections(value)
            })
            .collect();
        let mut stated = Vec::new();
        for (inputs, value) in named {
            let TyKind::Tuple(inputs) = self.cx.out.types.kind(inputs) else {
                continue;
            };
            // (Before the signature's binder puts them a level deeper.)
            let inputs: Vec<TyId> = self.cx.out.types.list(inputs).to_vec();
            let inputs: Vec<T> = (inputs.into_iter())
                .map(|t| T::canon(self.cx.normalize_keeping(t, &env)))
                .collect();
            let value = T::canon(self.cx.normalize_keeping(value, &env));
            let sig = match self.quantified_sig(&inputs, value) {
                Some(sig) => sig,
                None => self.outer_sig(&inputs, value),
            };
            if let Some(sig) = self.resolve(sig) {
                stated.push(sig);
            }
        }
        if !stated.is_empty() {
            self.ambiguous_calls.insert(node.index(), stated);
        }
    }

    /// What `callee` is behind its references, their count, and its kind and
    /// signature where that is an object of a callable trait whose binder has
    /// lifetimes and whose arguments are still open: `|f: &dyn Fn(&dyn
    /// Parser<_>)| f(&mut p)`.
    fn open_object_callee(&mut self, callee: T, arity: usize) -> Option<(T, u8, (u8, T))> {
        let (subject, derefs) = self.behind_callee(callee)?;
        let subject = self.inf.shallow(subject);
        let (kind, sig, count) = self.local_object_sig(subject)?;
        (count == arity).then_some((subject, derefs, (kind, sig)))
    }

    /// Has the goal's inputs `args` and the method's output `result` of call
    /// `node` meet those of an object's signature `sig` (their regions are
    /// the region checker's).
    fn meet_object_sig(&mut self, node: NodeId, sig: T, (args, result): (T, T)) -> TResult<()> {
        let View::Function {
            params,
            result: output,
            ..
        } = self.view(sig)
        else {
            return Err(self.error(node, UNSUPPORTED));
        };
        let binders = self.inf.binders(sig, &self.cx.out.types);
        let opened = vec![Region::STATIC; binders as usize];
        let types = &mut self.cx.out.types;
        let inputs: Vec<T> = (0..self.inf.child_count(params, types))
            .map(|at| self.inf.child(params, types, at))
            .collect();
        let inputs: Vec<T> = (inputs.into_iter())
            .map(|t| self.inf.instantiate_bound(types, t, &opened, 0))
            .collect();
        let output = self.inf.instantiate_bound(types, output, &opened, 0);
        let inputs = self.inf.tuple(&inputs);
        self.unify(node, args, inputs)?;
        self.unify(node, result, output)
    }

    /// The signature of call `node` of kind `kind` on object `subject`
    /// whose own binder has lifetimes: its callable principal's or
    /// principal's supertrait's, under that binder ([`Cx::source_object_sig`](super::Cx)), which the
    /// goal's inputs `args` and the method's output `result` meet (their
    /// regions are the region checker's); `None` for another subject.
    fn object_binder_sig(
        &mut self,
        node: NodeId,
        subject: T,
        kind: u8,
        (args, result): (T, T),
    ) -> TResult<Option<TyId>> {
        let Some(subject) = subject.as_canon() else {
            return Ok(None);
        };
        let TyKind::Dynamic { shape, .. } = self.cx.out.types.kind(subject) else {
            return Ok(None);
        };
        let binders = self.cx.out.types.dyn_shape(shape).binders;
        if binders == 0 {
            return Ok(None);
        }
        let sig = match self.cx.source_object_sig(subject) {
            Some((own, sig)) if own == kind => sig,
            Some(_) => return Ok(None),
            // A callable supertrait's (`dyn for<'a> Rule<'a>` with `trait
            // Rule<'a>: Fn(&'a str) -> &'a str`).
            None => {
                let sig = self.supertrait_object_sig(subject);
                let Some(sig) = sig.and_then(|(sig, _)| self.resolve(sig)) else {
                    return Ok(None);
                };
                sig
            }
        };
        let TyKind::Function {
            params,
            result: output,
            ..
        } = self.cx.out.types.kind(sig)
        else {
            return Ok(None);
        };
        let opened = vec![Region::STATIC; binders as usize];
        let types = &mut self.cx.out.types;
        let inputs: Vec<TyId> = types.list(params).to_vec();
        let inputs: Vec<TyId> = inputs
            .into_iter()
            .map(|t| types.open_binder(t, &opened))
            .collect();
        let (inputs, output) = (types.tuple(&inputs), types.open_binder(output, &opened));
        self.unify(node, args, T::canon(inputs))?;
        self.unify(node, result, T::canon(output))?;
        Ok(Some(sig))
    }
}
