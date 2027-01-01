//! A struct value's unsizing coercion (core's `cell.rs`
//! `assert_coerce_unsized`: `let _: UnsafeCell<&dyn Send> = a` for `a:
//! UnsafeCell<&i32>`).
//!
//! rustc's `coerce_unsized` selects `Source: CoerceUnsized<Target>` over
//! a source core's `coerce_unsized` language trait: the struct's own
//! impl (`impl<T: CoerceUnsized<U>, U> CoerceUnsized<Uc<U>> for Uc<T>`)
//! reaches a pointer pair's (`impl<'a, 'b: 'a, T: ?Sized + Unsize<U>,
//! U: ?Sized> CoerceUnsized<&'a U> for &'b T`), whose `Unsize` is the
//! builtin rule ([`Body::unsize_outcome`]): an object of a sized type,
//! a slice of an array, a struct's tail. The selection decides; the
//! object's traits are the coercion's pending goals, as rustc defers
//! the nested obligations other than `CoerceUnsized` and `Unsize`.
//!
//! The reference's rules: a coercion between two applications of one
//! struct whose arguments do not unify selects the impl (a let, a result,
//! an argument, a join's branches, nested structs); a failed selection,
//! like other pairs and an object the source is known not to implement,
//! is "incompatible types" ("invalid scalar cast" of a cast). The value
//! is recorded as an [`AdjustKind::Unsize`] adjustment: the region walk
//! relates the changed argument as the pointer's coercion
//! ([`crate::regions`]' `relate_struct_coerced`), body IR casts the value
//! (`CastKind::Unsize`) and lowering rebuilds it field by field (rustc's
//! `coerce_unsized_into`).

use super::body::{Body, Expect};
use super::declregions::{RNode, components};
use super::infer::{Children, T, VarKind, View};
use super::solve::Outcome;
use super::traits::Lang;
use super::traits::TraitRef;
use super::ty::{Region, TyId, TyKind};
use super::{AdjustKind, Cx, INCOMPATIBLE, TResult};
use crate::names::NONE;
use crate::syntax::NodeId;

impl Cx<'_> {
    /// Whether `from: Unsize<to>` holds under `env` by the builtin rule: a
    /// sized type that implements an object's traits and outlives its
    /// lifetime, an object for its supertraits', an array for the slice of
    /// its elements, and a struct whose tail is one of these. The lifetimes
    /// that this relates are recorded.
    pub(super) fn unsize_proves(
        &mut self,
        env: &[TraitRef],
        (mut from, mut to): (TyId, TyId),
        depth: u32,
        (file, node): (u32, NodeId),
    ) -> TResult<bool> {
        loop {
            let types = &self.out.types;
            match (types.kind(from), types.kind(to)) {
                (source, TyKind::Dynamic { shape, region, .. }) => {
                    let shape = types.dyn_shape(shape);
                    let (principal, autos) = (shape.principal, shape.autos.to_vec());
                    let fits = match source {
                        TyKind::Dynamic { shape, .. } => {
                            let own = types.dyn_shape(shape).principal;
                            principal == NONE
                                || own != NONE && self.trait_closure(own).contains(&principal)
                        }
                        _ => types.is_sized(from),
                    };
                    if !fits {
                        return Ok(false);
                    }
                    for auto in autos {
                        if !self.proves(env, auto, &[from], &[], depth + 1, file, node)? {
                            return Ok(false);
                        }
                    }
                    for r in self.out.object_refs_in(to, true).iter() {
                        let mut goal = self.out.types.list(r.targs).to_vec();
                        goal[0] = from;
                        let regions = self.out.types.list(r.args);
                        let regions: Vec<Region> =
                            regions.iter().map(|&raw| Region::from_raw(raw)).collect();
                        if !self.proves(env, r.def, &goal, &regions, depth + 1, file, node)? {
                            return Ok(false);
                        }
                    }
                    let mut pairs = Vec::new();
                    let bound = RNode::Region(region);
                    components(&self.out.types, from, 0, bound, &mut pairs);
                    for (long, short) in pairs {
                        self.need(long, short);
                    }
                    return Ok(true);
                }
                (TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. }, TyKind::Slice(of)) => {
                    return Ok(self.unsize_keeps(elem, of));
                }
                (
                    TyKind::Adt { def, args, targs },
                    TyKind::Adt {
                        def: other,
                        args: bargs,
                        targs: btargs,
                    },
                ) if def == other => {
                    let Some(tail) = self.out.records.tail_param(types, def) else {
                        return Ok(false);
                    };
                    let regions: Vec<(u32, u32)> = (types.list(args).iter().copied())
                        .zip(types.list(bargs).iter().copied())
                        .collect();
                    let pairs: Vec<(TyId, TyId)> = (types.list(targs).iter().copied())
                        .zip(types.list(btargs).iter().copied())
                        .collect();
                    for (a, b) in regions {
                        self.need_equal(Region::from_raw(a), Region::from_raw(b), 0);
                    }
                    for (at, &(a, b)) in pairs.iter().enumerate() {
                        if at != tail as usize && !self.unsize_keeps(a, b) {
                            return Ok(false);
                        }
                    }
                    let Some(&pair) = pairs.get(tail as usize) else {
                        return Ok(false);
                    };
                    (from, to) = pair;
                }
                _ => return Ok(false),
            }
        }
    }

    /// Whether `a` and `b` are one type, as an unsizing keeps them; their
    /// lifetimes must be equal.
    fn unsize_keeps(&mut self, a: TyId, b: TyId) -> bool {
        let same = super::erased::same_erased(&self.out.types, a, b);
        if same {
            self.relate(a, b, &[], &mut [], None);
        }
        same
    }
}

impl Body<'_, '_> {
    /// Coerces value `node` of struct type `from` to `to`, another
    /// application of the same struct its arguments do not unify with,
    /// when a source core declares `coerce_unsized`: whether it applied.
    pub(super) fn struct_unsizing(
        &mut self,
        node: NodeId,
        mut from: T,
        to: T,
        (source, target): (View, View),
    ) -> TResult<bool> {
        let (View::Adt(a, _), View::Adt(b, _)) = (source, target) else {
            return Ok(false);
        };
        if a != b {
            return Ok(false);
        }
        // A pointee standing for a projection takes its normal form first; one
        // whose inputs are open is as any type not known yet (`s.parse()
        // .map_err(|e| Failed(Box::new(e)))?` for `Failed(Box<dyn Error>)`).
        if self.inf.has_projection_work()
            && self.inf.holds_pending_projection(from, &self.cx.out.types)
        {
            self.normalize_projections()?;
        }
        let open = self.open_pointee(source, target);
        if !open && self.referents_unify(from, to) {
            self.demand_same_shape_coerce_unsized(from, to);
            return Ok(false);
        }
        let Some(trait_def) = self
            .cx
            .demand_lang_trait(Lang::CoerceUnsized, "coerce_unsized")
        else {
            return Ok(false);
        };
        if let Some((x, y)) = self.pointee_pair(from, to) {
            if self.open_upcast(node, x, y)? {
                from = self.resolve(from).map_or(from, T::canon);
            } else if y.as_canon().is_some() {
            } else if let Some(xc) = self.known_object(x) {
                self.upcast_arguments(node, xc, y)?;
            } else if self.callable_output(node, x, y)? && self.resolve(y).is_none() {
                self.quantified_goals(node, x, y);
                self.callable_objects.push((node, from, to));
                return Ok(true);
            }
        }
        self.inf.probe();
        self.unsizing_open = open;
        let outcome = self.select_goal(trait_def, &[from, to], 0, None);
        self.unsizing_open = false;
        self.inf.rollback();
        match outcome? {
            Outcome::Proved => {}
            // An unknown target takes the source (rustc's ambiguous
            // unsizing is no coercion).
            Outcome::Ambiguous => return Ok(false),
            Outcome::Failed => return Err(self.error(node, INCOMPATIBLE)),
        }
        // An object whose traits the source is known not to implement is
        // no target of its coercion.
        let start = self.goals.len();
        self.unsized_leaf(node, from, to)
            .and_then(|()| match self.goals.len() > start {
                true => self.progress_goals_from(start),
                false => Ok(()),
            })
            .map_err(|_| self.error(node, INCOMPATIBLE))?;
        self.adjust(node, AdjustKind::Unsize, to);
        Ok(true)
    }

    /// A cast of value `value` of struct type `from` to another
    /// application `to` of the struct: its operand's unsizing coercion
    /// (rustc's coercion cast; `a as Uc<&dyn A>`), when it is one.
    pub(super) fn struct_cast(&mut self, value: NodeId, from: T, to: T) -> TResult<bool> {
        let (source, target) = (self.view(from), self.view(to));
        let (View::Adt(a, _), View::Adt(b, _)) = (source, target) else {
            return Ok(false);
        };
        if a != b {
            return Ok(false);
        }
        if !self.open_pointee(source, target) && self.referents_unify(from, to) {
            self.demand_same_shape_coerce_unsized(from, to);
            return Ok(false);
        }
        if self
            .cx
            .demand_lang_trait(Lang::CoerceUnsized, "coerce_unsized")
            .is_none()
        {
            return Ok(false);
        }
        let operand = super::refcast::cast_operand(self.ast, value);
        // A pair the trait does not relate is no coercion, so no cast.
        self.coerce(operand, from, to)
            .map_err(|e| match e.message == INCOMPATIBLE {
                true => self.error(value, super::body::CAST),
                false => e,
            })?;
        Ok(true)
    }

    /// The type branches `ta` and `tb`, applications of one struct that do
    /// not unify with each other and what is expected, meet at (rustc's `CoerceMany`): the
    /// expected application, which each branch coerces to (`Box<[u8]>` of
    /// `Box::new([1])` and a `let`'s `Box::new([1, 1])`), else the least
    /// upper bound: the earlier branch's when the later one unsizes to
    /// it, or the later's (`Box::new(Number(8))` and a `Box<dyn Read>`).
    pub(super) fn struct_join(&mut self, (ta, tb): (T, T), expect: Expect) -> TResult<Option<T>> {
        let (View::Adt(a, _), View::Adt(b, _)) = (self.view(ta), self.view(tb)) else {
            return Ok(None);
        };
        if a != b {
            return Ok(None);
        }
        let expected = match expect {
            Expect::Has(t) if matches!(self.view(t), View::Adt(def, _) if def == a) => Some(t),
            _ => None,
        };
        if self.referents_unify(ta, tb) {
            // An open pointee is the expected one, not the other branch's:
            // `Arc::from(boxed)` is the `Arc<dyn A>` that `Arc::new(x)`
            // unsizes to.
            return Ok(match expected {
                Some(t) if self.referents_unify(ta, t) != self.referents_unify(tb, t) => Some(t),
                _ => None,
            });
        }
        if expected.is_some() {
            return Ok(expected);
        }
        let Some(trait_def) = self
            .cx
            .demand_lang_trait(Lang::CoerceUnsized, "coerce_unsized")
        else {
            return Ok(None);
        };
        for (from, to) in [(tb, ta), (ta, tb)] {
            self.inf.probe();
            let outcome = self.select_goal(trait_def, &[from, to], 0, None);
            self.inf.rollback();
            if outcome? == Outcome::Proved && self.upcasts(from, to) {
                return Ok(Some(to));
            }
        }
        Ok(None)
    }

    /// Whether a value of type `from` that unsizes to `to`, if both point to
    /// objects, does so by an upcast (`Box<dyn A + Send>` to `Box<dyn A>`):
    /// of two object types either could be the target.
    pub(super) fn upcasts(&mut self, mut from: T, mut to: T) -> bool {
        loop {
            (from, to) = match (self.view(from), self.view(to)) {
                (View::Adt(a, cx), View::Adt(b, cy)) if a == b => {
                    let types = &self.cx.out.types;
                    let n = (self.inf.child_count(cx, types)).min(self.inf.child_count(cy, types));
                    let changed = (0..n).find_map(|at| {
                        let types = &self.cx.out.types;
                        let (p, q) = (self.inf.child(cx, types, at), self.inf.child(cy, types, at));
                        (!self.referents_unify(p, q)).then_some((p, q))
                    });
                    match changed {
                        Some(pair) => pair,
                        None => return true,
                    }
                }
                (
                    View::Reference(_, _, p) | View::Pointer(_, p),
                    View::Reference(_, _, q) | View::Pointer(_, q),
                ) => (p, q),
                _ => break,
            }
        }
        match (self.known_object(from), self.known_object(to)) {
            (Some(x), Some(y)) => self.object_upcast(self.root, x, y).is_ok(),
            _ => true,
        }
    }

    /// Whether a type seen as `view` is one nothing is known of.
    fn is_open(&mut self, view: View) -> bool {
        matches!(view, View::Var(var) if self.inf.var_kind(var) == VarKind::General)
    }

    /// Whether the pointee of a struct value seen as `from` is of a sized
    /// type that is not known yet, and `to`'s an object: no such type is the
    /// object itself, so the coercion unsizes whatever it becomes (`let b =
    /// Box::new(x); let d: Box<dyn Debug> = b; let _: u32 = x;`, rustc's
    /// `type_var_is_sized`).
    fn open_pointee(&mut self, from: View, to: View) -> bool {
        let (View::Adt(a, cx), View::Adt(b, cy)) = (from, to) else {
            return false;
        };
        // What is known has no open argument.
        if a != b || matches!(cx, Children::Canon(_)) {
            return false;
        }
        let types = &self.cx.out.types;
        let n = (self.inf.child_count(cx, types)).min(self.inf.child_count(cy, types));
        (0..n).any(|at| {
            let types = &self.cx.out.types;
            let (x, y) = (self.inf.child(cx, types, at), self.inf.child(cy, types, at));
            self.open_argument(x, y)
        })
    }

    /// [`Body::open_pointee`] of the arguments `x` and `y`, the pointees or
    /// what holds them.
    fn open_argument(&mut self, x: T, y: T) -> bool {
        if x.as_canon().is_some() {
            return false;
        }
        match self.view(x) {
            View::Var(_) => self.open_object_pair(x, y),
            from @ View::Adt(..) => {
                let to = self.view(y);
                self.open_pointee(from, to)
            }
            _ => false,
        }
    }

    /// Whether `x` is of an unknown sized type and `y` an object.
    fn open_object_pair(&mut self, x: T, y: T) -> bool {
        self.inf.is_sized_var(x)
            && (self.inf.object_targs(y, &self.cx.out.types).is_some()
                || self.known_object(y).is_some())
    }

    /// The pointees of struct values `x` and `y`, two applications of one
    /// smart pointer ([`Body::unsized_leaf`]'s walk): a source and another
    /// object.
    fn pointee_pair(&mut self, mut x: T, mut y: T) -> Option<(T, T)> {
        while let (View::Adt(a, cx), View::Adt(b, cy)) = (self.view(x), self.view(y))
            && a == b
        {
            let types = &self.cx.out.types;
            let n = (self.inf.child_count(cx, types)).min(self.inf.child_count(cy, types));
            (x, y) = (0..n).find_map(|at| {
                let types = &self.cx.out.types;
                let (p, q) = (self.inf.child(cx, types, at), self.inf.child(cy, types, at));
                (!self.referents_unify(p, q)).then_some((p, q))
            })?;
        }
        let y = self.inf.shallow(y);
        let object = self.inf.object_targs(y, &self.cx.out.types).is_some();
        object.then_some((x, y))
    }

    /// Unifies the arguments struct values `x` and `y` keep and proves
    /// the goals of the pointer pair their changed arguments reach: an
    /// object's traits ([`Body::object_goals`]), an upcast's, an array's
    /// element with the slice's.
    fn unsized_leaf(&mut self, node: NodeId, mut x: T, mut y: T) -> TResult<()> {
        loop {
            match (self.view(x), self.view(y)) {
                (View::Adt(d1, cx), View::Adt(d2, cy)) if d1 == d2 => {
                    let types = &self.cx.out.types;
                    let n = self
                        .inf
                        .child_count(cx, types)
                        .min(self.inf.child_count(cy, types));
                    let mut changed = None;
                    for at in 0..n {
                        let types = &self.cx.out.types;
                        let (p, q) = (self.inf.child(cx, types, at), self.inf.child(cy, types, at));
                        let open = self.open_argument(p, q);
                        if changed.is_none() && (open || !self.referents_unify(p, q)) {
                            changed = Some((p, q));
                        } else {
                            self.unify(node, p, q)?;
                        }
                    }
                    match changed {
                        Some((p, q)) => (x, y) = (p, q),
                        None => return Ok(()),
                    }
                }
                (
                    View::Reference(_, _, p) | View::Pointer(_, p),
                    View::Reference(_, _, q) | View::Pointer(_, q),
                ) => {
                    return self.pointee_unsizing(node, p, q);
                }
                // A smart pointer's array pointee unsizing to a slice
                // takes the slice's element (`Box::new([])` for
                // `Box<[Value]>`: the empty array's element is inferred).
                (View::Array(..) | View::ArrayN(..), View::Slice(_)) => {
                    return self.pointee_unsizing(node, x, y);
                }
                // A smart pointer's own pointee pair (`Box<T>`, `Arc<T>`)
                // owes an object's goals once its source is known or
                // numeric, whatever it is (a reference, a function item,
                // a parameter, an opaque type); a pair of parameters
                // holds by its assumption.
                (source, View::Rigid) if !self.is_open(source) || self.open_object_pair(x, y) => {
                    return self.pointee_unsizing(node, x, y);
                }
                _ => return Ok(()),
            }
        }
    }

    /// The goals of pointee `x` unsizing to `y` at `node`.
    fn pointee_unsizing(&mut self, node: NodeId, x: T, y: T) -> TResult<()> {
        if let Some((source, object)) = self.unsizing_goals(node, x, y)? {
            self.object_region_use(node, source, object);
            // A numeric source's default now, as a reference's
            // ([`Body::object_coercion`]).
            if matches!(self.view(source), View::Var(v) if self.inf.var_kind(v) != VarKind::General)
            {
                self.progress_goals()?;
                self.inf.default_numeric(source);
            }
        }
        Ok(())
    }

    /// The goals of [`Body::pointee_unsizing`]; the object and its source if
    /// it makes one.
    fn unsizing_goals(&mut self, node: NodeId, x: T, y: T) -> TResult<Option<(T, TyId)>> {
        let mut source = None;
        if let Some((pairs, xt, yc)) = self.object_tail(x, y) {
            match self.resolve(xt) {
                Some(xc) if matches!(self.cx.out.types.kind(xc), TyKind::Dynamic { .. }) => {
                    // (One quantifying other lifetimes is an upcast.)
                    let types = &self.cx.out.types;
                    if types.dyn_binders(xc) != types.dyn_binders(yc)
                        || !self.same_shape(T::canon(xc), T::canon(yc))
                    {
                        self.object_upcast(node, xc, yc)?;
                        source = Some((T::canon(xc), yc));
                    }
                }
                _ => {
                    self.object_goals(node, xt, yc);
                    source = Some((xt, yc));
                }
            }
            for (a, b) in pairs {
                self.unify(node, a, b)?;
            }
        } else if self.pending_pointee(node, x, y)? {
            // Its goals infer the object's arguments.
        } else if let Some((pairs, e, f)) = self.tail_unsizing(x, y) {
            for (a, b) in pairs {
                self.unify(node, a, b)?;
            }
            self.unify(node, e, f)?;
        }
        Ok(source)
    }

    /// A source core's builtin `Unsize` goal over `targs` (`Self`, then
    /// the target): rustc's unsizing candidates, the object's traits left
    /// to the coercion's goals. `None` for another trait.
    pub(super) fn unsize_outcome(&mut self, trait_def: u32, targs: &[T]) -> Option<Outcome> {
        if self.cx.out.traits.lang_of(trait_def) != Some(Lang::Unsize) || targs.len() < 2 {
            return None;
        }
        let (a, b) = (self.inf.shallow(targs[0]), self.inf.shallow(targs[1]));
        let general = |this: &mut Self, t: T| matches!(this.view(t), View::Var(var) if this.inf.var_kind(var) == VarKind::General);
        if general(self, a) && !(self.unsizing_open && self.open_object_pair(a, b))
            || general(self, b)
        {
            return Some(Outcome::Ambiguous);
        }
        if let (Some(x), Some(y)) = (self.resolve(a), self.resolve(b)) {
            return Some(
                match self.unsizes(T::canon(x), T::canon(y)) || self.same_shape_dyn_unsize(x, y) {
                    true => Outcome::Proved,
                    false => Outcome::Failed,
                },
            );
        }
        // An object takes any source but a general variable (rustc's
        // `assemble_candidates_for_unsizing`), its traits the coercion's
        // goals: a numeric one (`Box::new(1.5)` as `Box<dyn Display>`),
        // an open one (`Box::new([1, 2])`), and one its pending
        // arguments wait for (`T: Unsize<dyn Future<Output = ?U>>`). A
        // struct whose tail reaches an object unsizes through it (syn's
        // `Box::new(NoDrop::new(iter::empty()))` for `Box<NoDrop<dyn
        // IterTrait<'a, T>>>`, where the goals infer the iterator's
        // item).
        if let Some((pairs, x, y)) = self.tail_object(a, b) {
            let ready = y.as_canon().is_some() || self.pending_tail(a, b).is_some();
            if !ready || self.inf.object_targs(x, &self.cx.out.types).is_some() {
                return Some(Outcome::Ambiguous);
            }
            return Some(
                match pairs.iter().all(|&(p, q)| self.referents_unify(p, q)) {
                    true => Outcome::Proved,
                    false => Outcome::Failed,
                },
            );
        }
        // An array unsizes to a slice, and a struct through a tail that
        // is one (`Box::new(D(1, [2]))` for `Box<D<[u8]>>`), once their
        // elements agree, which the coercion's goals unify.
        Some(match self.tail_unsizing(a, b) {
            Some((mut pairs, e, f)) => {
                pairs.push((e, f));
                match pairs.iter().all(|&(p, q)| self.referents_unify(p, q)) {
                    true => Outcome::Proved,
                    false => Outcome::Failed,
                }
            }
            None => Outcome::Ambiguous,
        })
    }

    /// What a written goal of the builtin `Unsize` over `targs` implies at
    /// `node`, once it holds ([`Body::unsize_outcome`]): the elements are one
    /// type, and an object's source implements its traits. A coercion's goal
    /// is no written one, and does this itself ([`Body::unsized_leaf`]).
    pub(super) fn commit_unsize(
        &mut self,
        node: NodeId,
        trait_def: u32,
        targs: &[T],
    ) -> TResult<()> {
        match *targs {
            [x, y] if self.cx.out.traits.lang_of(trait_def) == Some(Lang::Unsize) => {
                self.unsizing_goals(node, x, y).map(|_| ())
            }
            _ => Ok(()),
        }
    }

    /// Loads `coerce_unsized` and `unsize` when a same-shape ADT coercion
    /// holds a trait object (e.g. `Pin<&'b mut (dyn Future + 'a)>` to
    /// `Pin<&'b mut (dyn Future + 'b)>`), so region checking can consult
    /// the struct's `CoerceUnsized` impls without emitting a runtime
    /// `CastKind::Unsize`.
    pub(super) fn demand_same_shape_coerce_unsized(&mut self, from: T, to: T) {
        if self.cx.out.traits.lang_trait(Lang::CoerceUnsized).is_some()
            && self.cx.out.traits.lang_trait(Lang::Unsize).is_some()
        {
            return;
        }
        if self.holds_dynamic(from) || self.holds_dynamic(to) {
            let _ = self
                .cx
                .demand_lang_trait(Lang::CoerceUnsized, "coerce_unsized");
            let _ = self.cx.demand_lang_trait(Lang::Unsize, "unsize");
        }
    }

    /// Whether `root` reaches a trait object through ADT, pointer,
    /// reference or pattern-type wrappers (the constructors `CoerceUnsized`
    /// and `Unsize` traverse). Visits each unique term at most once.
    pub(super) fn holds_dynamic(&mut self, root: T) -> bool {
        let mut stack = vec![root];
        let mut seen = crate::names::FxSet::default();
        while let Some(t) = stack.pop() {
            let t = self.inf.shallow(t);
            if !seen.insert(t.0) {
                continue;
            }
            if t.as_canon()
                .is_some_and(|c| matches!(self.cx.out.types.kind(c), TyKind::Dynamic { .. }))
                || self.inf.object_targs(t, &self.cx.out.types).is_some()
            {
                return true;
            }
            match self.view(t) {
                View::Reference(_, _, inner)
                | View::Pointer(_, inner)
                | View::Pattern(inner, _) => stack.push(inner),
                View::Adt(_, children) => {
                    let types = &self.cx.out.types;
                    let n = self.inf.child_count(children, types);
                    for at in 0..n {
                        stack.push(self.inf.child(children, types, at));
                    }
                }
                _ => {}
            }
        }
        false
    }

    /// Whether `a` unsizes to `b` with the same erased trait-object shape
    /// (object lifetime shortening, directly or through struct tails):
    /// `dyn Tr + 'a: Unsize<dyn Tr + 'b>` and `Tail<dyn Tr + 'a>:
    /// Unsize<Tail<dyn Tr + 'b>>`.
    fn same_shape_dyn_unsize(&mut self, mut a: TyId, mut b: TyId) -> bool {
        for _ in 0..64 {
            let types = &self.cx.out.types;
            match (types.kind(a), types.kind(b)) {
                (
                    TyKind::Dynamic {
                        shape: s1,
                        targs: t1,
                        ..
                    },
                    TyKind::Dynamic {
                        shape: s2,
                        targs: t2,
                        ..
                    },
                ) => {
                    if s1 != s2 {
                        return false;
                    }
                    let (t1, t2) = (types.list(t1).to_vec(), types.list(t2).to_vec());
                    return t1.len() == t2.len()
                        && t1
                            .into_iter()
                            .zip(t2)
                            .all(|(p, q)| self.same_shape(T::canon(p), T::canon(q)));
                }
                (
                    TyKind::Adt {
                        def,
                        args: ra,
                        targs: x,
                    },
                    TyKind::Adt {
                        def: d,
                        args: rb,
                        targs: y,
                    },
                ) if def == d => {
                    let Some(at) = self.cx.out.records.tail_param(types, def) else {
                        match self.struct_tails(def, (ra, x), (rb, y)) {
                            Some((p, q)) => (a, b) = (p, q),
                            None => return false,
                        }
                        continue;
                    };
                    let (x, y) = (types.list(x).to_vec(), types.list(y).to_vec());
                    let at = at as usize;
                    if x.len() != y.len() || at >= x.len() {
                        return false;
                    }
                    let others_match = x
                        .iter()
                        .zip(&y)
                        .enumerate()
                        .filter(|&(i, _)| i != at)
                        .all(|(_, (&p, &q))| self.same_shape(T::canon(p), T::canon(q)));
                    if !others_match {
                        return false;
                    }
                    (a, b) = (x[at], y[at]);
                }
                _ => return false,
            }
        }
        false
    }
}
