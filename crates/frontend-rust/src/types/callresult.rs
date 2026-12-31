//! Results of callables that do not outlive their calls.
//!
//! `R` of `impl<F: Fn(&str) -> R, R> V for F` is one type for every lifetime
//! of the input. A `fn(&str) -> &str` has no such type, so the impl does not
//! apply to it and `impl V for fn(&str) -> &str` may stand beside it.
//!
//! Code generation selects impls once lifetimes are erased. The places that a
//! function pointer's binder lists ([`Places`]) still tell which parts of the
//! result name a lifetime of the call, so this is asked of them.

use super::Typed;
use super::body::Body;
use super::infer::{T, View};
use super::traits::{Lang, TraitRef};
use super::ty::{Link, Places, Region, Step, Subst, TyId, TyKind, Types};

/// Whether the inputs of equality `p` name lifetimes that its bound is for
/// every one of, and its value a parameter.
fn names_quantified(types: &Types, p: &TraitRef) -> bool {
    matches!(types.list(p.targs), &[_, formals, value]
        if types.has_params(value) && super::quantified::has_local(types, formals))
}

/// The parts of `t` by their numbers in a [`Step`]: its lifetimes, then its
/// types.
fn parts(types: &Types, t: TyId) -> (Vec<Region>, Vec<TyId>) {
    match types.kind(t) {
        TyKind::Reference {
            region, referent, ..
        } => (vec![region], vec![referent]),
        TyKind::Adt { args, targs, .. } => {
            let regions = types.list(args).iter().map(|&raw| Region::from_raw(raw));
            (regions.collect(), types.list(targs).to_vec())
        }
        TyKind::Tuple(items) => (Vec::new(), types.list(items).to_vec()),
        TyKind::Array { elem, .. }
        | TyKind::ArrayN { elem, .. }
        | TyKind::Slice(elem)
        | TyKind::Pointer { pointee: elem, .. } => (Vec::new(), vec![elem]),
        _ => (Vec::new(), Vec::new()),
    }
}

/// Visits the parts of type `t` that node `at` of `places` leads to: `f` gets
/// each part's lifetime or type, and where the callable names one of its own
/// lifetimes in it.
fn walk(
    types: &Types,
    places: &Places<u32>,
    (t, at): (TyId, u32),
    f: &mut impl FnMut(Result<Region, TyId>, Link),
) {
    let mut stack = vec![(t, at)];
    while let Some((t, at)) = stack.pop() {
        let (regions, items) = parts(types, t);
        for &(step, link) in &places.nodes[at as usize] {
            let Step::Part(part) = step else {
                continue;
            };
            let part = part as usize;
            match (link, part.checked_sub(regions.len())) {
                (Link::Lifetime(_), None) => f(Ok(regions[part]), link),
                (Link::Node(node), Some(item)) if item < items.len() => {
                    match types.kind(items[item]) {
                        TyKind::Param { .. } => f(Err(items[item]), link),
                        _ => stack.push((items[item], node)),
                    }
                }
                _ => {}
            }
        }
    }
}

/// Whether node `at` of `places` leads to one of `lifetimes`.
fn reaches(places: &Places<u32>, at: u32, lifetimes: &[u32]) -> bool {
    let mut seen = vec![false; places.nodes.len()];
    let mut stack = vec![at];
    while let Some(at) = stack.pop() {
        if std::mem::replace(&mut seen[at as usize], true) {
            continue;
        }
        for &(_, link) in &places.nodes[at as usize] {
            match link {
                Link::Lifetime(own) if lifetimes.contains(&own) => return true,
                Link::Lifetime(_) => {}
                Link::Node(node) => stack.push(node),
            }
        }
    }
    false
}

impl Typed {
    /// Whether equality `p` of an impl gives a parameter a type that names a
    /// lifetime of the bound's own where the callable is `callee`: a function
    /// pointer, or an object of a callable trait, or a reference to one.
    pub(super) fn leaked_output(&self, p: &TraitRef, mut callee: TyId) -> bool {
        let (types, traits) = (&self.types, &self.traits);
        let callable = (traits.assoc_of.get(&p.def))
            .and_then(|&of| traits.lang_of(traits.decls[of as usize].def));
        let &[_, formals, value] = types.list(p.targs) else {
            return false;
        };
        let TyKind::Tuple(wanted) = types.kind(formals) else {
            return false;
        };
        if !callable.is_some_and(Lang::is_callable) {
            return false;
        }
        while let TyKind::Reference { referent, .. } = types.kind(callee) {
            callee = referent;
        }
        if !matches!(
            types.kind(callee),
            TyKind::Function { .. } | TyKind::Dynamic { .. }
        ) {
            return false;
        }
        let places = types.places(callee);
        let node = |at: u32, part: Step<u32>| {
            (places.nodes[at as usize].iter()).find_map(|&(step, link)| match link {
                Link::Node(node) if step == part => Some(node),
                _ => None,
            })
        };
        let Some(root) = (places.nodes.len() as u32).checked_sub(1) else {
            return false;
        };
        let wanted = types.list(wanted);
        // The nodes of the inputs and of the result.
        let (inputs, result) = match types.kind(callee) {
            TyKind::Function { params, .. } => {
                let count = types.list(params).len();
                if count != wanted.len() {
                    return false;
                }
                (Some(root), node(root, Step::Part(count as u32)))
            }
            // An object lists its inputs as one tuple.
            TyKind::Dynamic { args, .. } => {
                let inputs = Step::Part(types.list(args).len() as u32);
                (node(root, inputs), node(root, Step::Value(p.def)))
            }
            _ => return false,
        };
        let (Some(inputs), Some(result)) = (inputs, result) else {
            return false;
        };
        let mut every: Vec<u32> = Vec::new();
        for (part, &input) in wanted.iter().enumerate() {
            let Some(at) = node(inputs, Step::Part(part as u32)) else {
                continue;
            };
            walk(types, &places, (input, at), &mut |part, link| {
                if let (Ok(region), Link::Lifetime(own)) = (part, link)
                    && super::quantified::local_slot(region, 0).is_some()
                {
                    every.push(own);
                }
            });
        }
        if matches!(types.kind(value), TyKind::Param { .. }) {
            return reaches(&places, result, &every);
        }
        let mut leaks = false;
        walk(types, &places, (value, result), &mut |_, link| {
            if let Link::Node(node) = link {
                leaks |= reaches(&places, node, &every);
            }
        });
        leaks
    }

    /// Whether an equality of impl `self_def` gives a parameter the result of
    /// a callable whose bound names lifetimes of its own.
    pub(super) fn quantifies_output(&self, self_def: u32) -> bool {
        (self.traits.preds_of(self_def).iter()).any(|p| self.is_quantified_equality(&p.tref))
    }

    pub(super) fn is_quantified_equality(&self, p: &TraitRef) -> bool {
        self.traits.is_equality(p.def) && names_quantified(&self.types, p)
    }

    /// Whether an equality of impl `self_def` under its arguments `args` has
    /// a result that does not outlive its call.
    pub(super) fn leaks_output(&mut self, self_def: u32, args: &[TyId]) -> bool {
        if !self.quantifies_output(self_def) {
            return false;
        }
        let equalities: Vec<TraitRef> = (self.traits.preds_of(self_def).iter())
            .map(|p| p.tref)
            .filter(|p| self.is_quantified_equality(p))
            .collect();
        equalities.into_iter().any(|p| {
            let s = Subst {
                regions: None,
                types: args,
            };
            let subject = self.types.list(p.targs)[0];
            let subject = self.types.subst(subject, s);
            let callee = match self.types.kind(subject) {
                TyKind::FnItem { sig, .. } => sig,
                _ => subject,
            };
            self.leaked_output(&p, callee)
        })
    }
}

impl Body<'_, '_> {
    /// Whether condition `p` of an impl under its variables `vars` has a
    /// result that does not outlive its call.
    pub(super) fn leaked_output(&mut self, p: &TraitRef, vars: &[T]) -> bool {
        if !self.cx.out.is_quantified_equality(p) {
            return false;
        }
        let subject = self.cx.out.types.list(p.targs)[0];
        let subject = (self.inf).instantiate(&mut self.cx.out.types, subject, vars);
        let callee = match self.view(subject) {
            View::FnItem(_, sig, _) => sig,
            _ => subject,
        };
        (self.known_canon(callee)).is_some_and(|callee| self.cx.out.leaked_output(p, callee))
    }
}
