//! The item bounds of rigid projections that no scope assumes. A generic
//! associated type's hold for each of its applications (rustc's
//! alias-bound candidates), and so do those of one that only has `where`
//! clauses of its own; [`Cx::close_results`] elaborates the plain
//! associated types' of an assumption two levels deep, no family's and
//! none of an opaque type's. So do those of the types an application
//! projects (`<U::Array<T> as IntoIter>::IntoIter: Iter`). Like premises
//! they decide a trait's outputs before any impl header does
//! (`receiver-bounds`).

use super::extent::census;
use std::sync::Arc;

use super::body::Body;
use super::erased::same_erased;
use super::infer::T;
use super::solve::Outcome;
use super::traits::TraitRef;
use super::ty::{List, Region, Subst, TyId, TyKind};
use super::{Cx, TResult, Typed};
use crate::names::FxMap;

/// The most bounds the supertraits of an application's give.
const MAX_BOUNDS: usize = 256;

/// How deep a parameter's nested projections surely have their item
/// bounds among the assumptions: [`Cx::close_results`] goes one deeper,
/// but not through a result's supertraits (`<T::Out as Base>::Out` of
/// `type Out: Derived`, `trait Derived: Base`).
const ASSUMED_LEVELS: u32 = 1;

/// The bounds found for each projection no scope assumes, while the type
/// table rolls nothing back and no predicate is recorded.
#[derive(Clone, Default)]
pub struct ItemBounds {
    /// The table's rollbacks, the recorded predicates and their owners
    /// they hold for.
    taken: (u32, usize, usize),
    of: FxMap<TyId, Arc<[TraitRef]>>,
}

// Where a body typed on its own thread leaves its results ([`super::extent`]).
census!(ItemBounds {
    dropped: taken of;
});

impl Typed {
    /// Whether projection `s` is a family application, projects one or an
    /// opaque type, lies deeper than the scope's assumptions hold, or is of
    /// the built-in `DiscriminantKind`, which every type meets without an
    /// assumption, or names a placeholder: no scope assumes its item bounds.
    fn unassumed_bounds(&self, mut s: TyId) -> bool {
        if super::quantified::has_local(&self.types, s) {
            return true;
        }
        let mut levels = 0;
        while let TyKind::Projection {
            def, owner, targs, ..
        } = self.types.kind(s)
        {
            levels += 1;
            // (One found before was unassumed.)
            if levels > ASSUMED_LEVELS
                || super::pointee::is_discriminant_kind(&self.traits, owner)
                || self.types.family_counts(def) != (0, 0)
                || self.traits.families.contains_key(&def)
                || self.item_bounds.of.contains_key(&s)
            {
                return true;
            }
            match self.types.list(targs).first() {
                Some(&t) => s = t,
                None => return false,
            }
        }
        matches!(self.types.kind(s), TyKind::Opaque { .. })
    }

    /// The item bounds of projection `s` under its arguments, closed
    /// under supertraits; none where the scope's assumptions state them.
    pub(super) fn application_bounds(&mut self, s: TyId) -> Arc<[TraitRef]> {
        let traits = &self.traits;
        let now = (
            self.types.rollbacks(),
            traits.preds.len(),
            traits.pred_range.len(),
        );
        if self.item_bounds.taken != now {
            self.item_bounds.taken = now;
            self.item_bounds.of.clear();
        }
        if let Some(known) = self.item_bounds.of.get(&s) {
            return known.clone();
        }
        if !self.unassumed_bounds(s) {
            return Arc::new([]);
        }
        // The semantic views list them as a use needs them
        // ([`Typed::list_application_bounds`]).
        let mark = self.semantic_values.then(|| self.types.listing_mark());
        let bounds: Arc<[TraitRef]> = self.collect_bounds(s).into();
        if let Some(mark) = mark {
            self.types.unlist(mark);
        }
        self.item_bounds.of.insert(s, bounds.clone());
        bounds
    }

    /// Lists the item bounds of projection `s`, which no scope assumes, in
    /// declaration order, as the first use that asks them does: a trait's
    /// arguments, an equality's projection and value; those of the
    /// application `s` projects first. A projection over `s` lists them
    /// before itself (`<U::G<T> as II>::I` before `<U::G<T> as II>::J` for
    /// `type G<T>: II<I = T>`).
    pub(super) fn list_application_bounds(&mut self, s: TyId) {
        let mut subjects = vec![s];
        while let Some(&last) = subjects.last()
            && let TyKind::Projection { targs, .. } = self.types.kind(last)
            && let Some(&inner) = self.types.list(targs).first()
        {
            subjects.push(inner);
        }
        for s in subjects.into_iter().rev() {
            for r in self.application_bounds(s).iter() {
                self.list_bound(*r);
            }
        }
    }

    fn list_bound(&mut self, r: TraitRef) {
        let mut inputs = self.types.list(r.targs).to_vec();
        let member = self.traits.assoc_of.get(&r.def).copied();
        let equality = member.filter(|_| self.traits.is_equality(r.def));
        let value = equality.and_then(|t| Some((t, inputs.pop()?)));
        for &input in &inputs {
            self.types.reveal_parts(input);
        }
        if let Some((t, value)) = value {
            let targs = self.types.intern_list(&inputs);
            let goal = self.types.intern(TyKind::Projection {
                def: r.def,
                owner: self.traits.decls[t as usize].def,
                args: r.args,
                targs,
            });
            self.types.reveal(goal);
            self.types.reveal_parts(value);
        }
    }

    fn collect_bounds(&mut self, s: TyId) -> Vec<TraitRef> {
        let TyKind::Projection {
            def,
            owner,
            args,
            targs,
        } = self.types.kind(s)
        else {
            return Vec::new();
        };
        let Some(&t) = self.traits.of_def.get(&owner) else {
            return Vec::new();
        };
        let self_term = self.traits.decls[t as usize].self_term;
        let own = |typed: &Typed, r: &TraitRef| {
            let subject = typed.types.list(r.targs).first();
            subject.is_some_and(|&x| {
                matches!(typed.types.kind(x), TyKind::Projection { def: d, targs: of, .. }
                    if d == def && typed.types.list(of).first() == Some(&self_term))
            })
        };
        let mut out: Vec<TraitRef> = Vec::new();
        out.extend(self.traits.preds_of(def).iter().map(|p| p.tref));
        // Its trait's where-clauses on it (`where Self::Out: B`).
        if self.types.family_counts(def) == (0, 0) {
            out.extend(self.traits.preds_of(owner).iter().map(|p| p.tref));
        }
        out.retain(|r| own(self, r));
        let items: Vec<TyId> = self.types.list(targs).to_vec();
        let regions: Vec<Region> = self.region_list(args);
        let given = self.types.slots_given(&items, regions.iter().copied());
        for r in &mut out {
            let bound = super::quantified::after_slots(&mut self.types, *r, given);
            *r = self.applied_ref(bound, &items, &regions);
        }
        self.enclosing_bounds(s, &mut out);
        self.close_applied(&mut out);
        out
    }

    /// Adds the bounds on projection `s` that the declarations of the
    /// associated types it projects from state inside their own (rustc's
    /// `item_non_self_bounds`): `<T::K<'x> as Iterator>::Item: Copy` of
    /// `type K<'a>: Iterator<Item: Copy>`; and those an opaque type at its
    /// root states (`impl Iterator<Item: Copy>`).
    fn enclosing_bounds(&mut self, s: TyId, out: &mut Vec<TraitRef>) {
        let TyKind::Projection { def: bounded, .. } = self.types.kind(s) else {
            return;
        };
        // Few associated types' bounds speak of another's applications.
        let nested = self.records.nested_bounds.contains_key(&bounded);
        let mut inner = s;
        while let TyKind::Projection { targs, .. } = self.types.kind(inner)
            && let Some(&parent) = self.types.list(targs).first()
        {
            inner = parent;
            if let TyKind::Opaque { .. } = self.types.kind(parent) {
                for r in self.opaque_refs(parent) {
                    let subject = self.types.list(r.targs)[0];
                    if same_erased(&self.types, subject, s) && !out.contains(&r) {
                        out.push(r);
                    }
                }
            }
            let TyKind::Projection {
                def, args, targs, ..
            } = self.types.kind(parent)
            else {
                return;
            };
            if !nested {
                continue;
            }
            let nested: Vec<TraitRef> = (self.traits.preds_of(def).iter())
                .map(|p| p.tref)
                .filter(|r| {
                    let subject = self.types.list(r.targs).first();
                    subject.is_some_and(|&x| {
                        matches!(self.types.kind(x), TyKind::Projection { def: d, .. }
                            if d == bounded && d != def)
                    })
                })
                .collect();
            if nested.is_empty() {
                continue;
            }
            let items: Vec<TyId> = self.types.list(targs).to_vec();
            let regions = self.region_list(args);
            for r in nested {
                let r = self.applied_ref(r, &items, &regions);
                let subject = self.types.list(r.targs)[0];
                if same_erased(&self.types, subject, s) {
                    out.push(r);
                }
            }
        }
    }

    /// The item bounds of projection `s` of trait `trait_def`, and
    /// whether they are under its arguments already (those no scope
    /// assumes, their supertraits with them) or still its declaration's.
    pub(super) fn alias_bounds(&mut self, s: TyId, trait_def: u32) -> (Vec<TraitRef>, bool) {
        let TyKind::Projection { def, owner, .. } = self.types.kind(s) else {
            return (Vec::new(), false);
        };
        let Some(&t) = self.traits.of_def.get(&owner) else {
            return (Vec::new(), false);
        };
        if self.unassumed_bounds(s) {
            let bounds = self.application_bounds(s);
            let named = bounds.iter().filter(|r| r.def == trait_def);
            return (named.copied().collect(), true);
        }
        let self_term = self.traits.decls[t as usize].self_term;
        let named = |p: &&super::traits::TraitPred| p.tref.def == trait_def;
        let mut out: Vec<TraitRef> = Vec::new();
        out.extend(
            self.traits
                .preds_of(def)
                .iter()
                .filter(named)
                .map(|p| p.tref),
        );
        for p in self.traits.preds_of(owner).iter().filter(named) {
            let subject = self.types.list(p.tref.targs).first();
            if subject.is_some_and(|&x| {
                matches!(self.types.kind(x), TyKind::Projection { def: d, targs: of, .. }
                    if d == def && self.types.list(of).first() == Some(&self_term))
            }) {
                out.push(p.tref);
            }
        }
        (out, false)
    }

    /// [`Typed::alias_bounds`] for a body's selection, which lists those of
    /// an application in the semantic views.
    pub(super) fn used_alias_bounds(&mut self, s: TyId, trait_def: u32) -> (Vec<TraitRef>, bool) {
        let (bounds, applied) = self.alias_bounds(s, trait_def);
        if applied && self.semantic_values && !bounds.is_empty() {
            self.list_application_bounds(s);
        }
        (bounds, applied)
    }

    /// What the item bounds of projection `targs[0]` make of projection
    /// `def` of trait `owner` over `targs`: the value they give it
    /// (`<<F as Mut>::Fut<'a> as Tr>::Out` is `u8` for `type Fut<'a>:
    /// Tr<Out = u8>`), else `Some(None)` when they implement the trait,
    /// whose outputs stay rigid. A quantified one's own regions are the
    /// goal's: `<T::E<'q> as Reb<'x>>::Target` is `T::G<'x>` for `type
    /// E<'q>: for<'a> Reb<'a, Target = Self::G<'a>>`. The bounds' other
    /// arguments are compared `normal` where they are not the goal's as
    /// written: `type W<'a>: View<Self::Id>` is a `View<u32>` under `T:
    /// Set<Id = u32>`.
    pub(super) fn application_output(
        &mut self,
        (def, owner): (u32, u32),
        (args, targs): (List, List),
        normal: &mut dyn FnMut(&mut Self, TyId) -> TyId,
    ) -> Option<Option<TyId>> {
        let &s = self.types.list(targs).first()?;
        if !matches!(self.types.kind(s), TyKind::Projection { .. }) {
            return None;
        }
        let bounds = self.application_bounds(s);
        let n = self.types.list(targs).len();
        let mut implemented = false;
        for r in bounds.iter() {
            let extra = u32::from(r.def == def);
            if (extra == 0 && r.def != owner)
                || self.types.list(r.targs).len() != n + extra as usize
            {
                continue;
            }
            if !self.meets_erased(r.targs, targs) {
                let items = &self.types.list(r.targs)[1..n];
                if !items.iter().any(|&t| self.types.has_projections(t)) {
                    continue;
                }
                let mut items = self.types.list(r.targs).to_vec();
                for t in &mut items[1..n] {
                    *t = normal(self, *t);
                }
                let items = self.types.intern_list(&items);
                if !self.meets_erased(items, targs) {
                    continue;
                }
            }
            if extra == 1 {
                let mut r = *r;
                if super::quantified::ref_has_local(&self.types, &r) {
                    let goal = self.types.list(targs).to_vec();
                    let regions = self.region_list(args);
                    r = super::quantified::instantiate_in(&mut self.types, r, &goal, &regions);
                }
                return Some(self.types.list(r.targs).last().copied());
            }
            implemented = true;
        }
        implemented.then_some(None)
    }

    /// Whether `list` begins with the types of `goal`, up to regions.
    fn meets_erased(&self, list: List, goal: List) -> bool {
        let (x, y) = (self.types.list(list), self.types.list(goal));
        x.iter()
            .zip(y)
            .all(|(&p, &q)| same_erased(&self.types, p, q))
    }

    /// The regions of `args`.
    fn region_list(&self, args: List) -> Vec<Region> {
        let raws = self.types.list(args).iter();
        raws.map(|&raw| Region::from_raw(raw)).collect()
    }

    /// Predicate `r` of an item under the item's arguments.
    fn applied_ref(&mut self, r: TraitRef, types: &[TyId], regions: &[Region]) -> TraitRef {
        let s = Subst {
            regions: Some(regions),
            types,
        };
        let mut targs: Vec<TyId> = self.types.list(r.targs).to_vec();
        for t in &mut targs {
            *t = self.types.subst(*t, s);
        }
        let mut raws: Vec<u32> = self.types.list(r.args).to_vec();
        for raw in &mut raws {
            if let Some((0, i)) = Region::from_raw(*raw).as_bound() {
                let region = regions.get(i as usize).copied();
                *raw = region.unwrap_or(Region::STATIC).raw();
            }
        }
        TraitRef {
            def: r.def,
            targs: self.types.intern_list(&targs),
            args: self.types.intern_list(&raws),
        }
    }

    /// Adds the supertraits of the trait applications `out` to them, each
    /// once (`impl Derived` with `trait Derived: Base` meets `Base`,
    /// `inherited-trait`).
    pub(super) fn close_applied(&mut self, out: &mut Vec<TraitRef>) {
        let mut next = 0;
        while next < out.len() && out.len() < MAX_BOUNDS {
            let r = out[next];
            next += 1;
            if !self.traits.of_def.contains_key(&r.def) {
                continue;
            }
            let supers: Vec<TraitRef> = self.traits.supers_of(r.def).map(|p| p.tref).collect();
            if supers.is_empty() {
                continue;
            }
            let types: Vec<TyId> = self.types.list(r.targs).to_vec();
            let regions = self.region_list(r.args);
            let slots = super::quantified::local_count(&self.types, &r);
            for p in supers {
                let p = super::quantified::after_slots(&mut self.types, p, slots);
                let sup = self.applied_ref(p, &types, &regions);
                if !out.contains(&sup) {
                    out.push(sup);
                }
            }
        }
    }
}

impl Cx<'_> {
    /// Lists, in the semantic views, what the declarations of the
    /// projections in an impl's associated type definition `defined` give
    /// them: of a `plain` one, each projection the impl's assumptions
    /// know ([`Cx::written_equalities`]: `<U::B as It>::I` for `type W =
    /// V<U::B>`); of a `bounded` one that is itself a projection, those of
    /// a family's application too, which its own bounds are proved from.
    pub(super) fn list_definition(&mut self, defined: TyId, bounded: bool, plain: bool) {
        if !self.semantics || !self.out.types.has_projections(defined) {
            return;
        }
        if plain {
            self.written_equalities([defined].iter());
        }
        if bounded && matches!(self.out.types.kind(defined), TyKind::Projection { .. }) {
            self.out.list_application_bounds(defined);
        }
    }
}

impl Body<'_, '_> {
    /// Whether rigid projection `targs[0]` meets `trait_def` over `targs`
    /// by an item bound of its associated type or a where-clause of its
    /// trait on that type, its trait application holding in turn (rustc's
    /// alias-bound candidate; [`Cx::alias_bound_proves`] for
    /// declarations). The body's assumptions hold those two levels deep
    /// ([`Cx::close_results`]); this proves longer chains (`let _x:
    /// Option<<<<<<T as A<'a>>::Out as A<'a>>::Out as A<'a>>::Out as
    /// A<'a>>::Out as A<'a>>::Out>` for `type Out: A<'a>`) and generic
    /// associated types' bounds. Like an assumption it comes before every
    /// impl: `k.into()` of `type K<'a>: Into<u8>` is a `u8`, whatever
    /// `impl<T, U: From<T>> Into<U> for T` offers. The matched bound's
    /// arguments are unified with `targs`; where several fit what is open
    /// the outcome is ambiguous.
    pub(super) fn alias_bound(
        &mut self,
        trait_def: u32,
        targs: &[T],
        depth: u32,
    ) -> TResult<Outcome> {
        let Some(s) = targs.first().and_then(|&t| self.inf.shallow(t).as_canon()) else {
            return Ok(Outcome::Failed);
        };
        let TyKind::Projection {
            def,
            owner,
            args,
            targs: inner,
        } = self.cx.out.types.kind(s)
        else {
            return Ok(Outcome::Failed);
        };
        let (bounds, applied) = self.cx.out.used_alias_bounds(s, trait_def);
        if bounds.is_empty() {
            return Ok(Outcome::Failed);
        }
        let items: Vec<TyId> = self.cx.out.types.list(inner).to_vec();
        let parent: Vec<Region> = self
            .cx
            .out
            .types
            .list(args)
            .iter()
            .map(|&r| Region::from_raw(r))
            .collect();
        let generation = self.cx.out.types.rollbacks();
        if self.alias_proved.0 != generation {
            self.alias_proved = (generation, FxMap::default());
        }
        let key: (u32, Box<[TyId]>) = (owner, items.as_slice().into());
        let mut found: Option<Vec<TyId>> = None;
        let mut several = false;
        for b in bounds {
            let mut instance = match applied {
                true => self.cx.out.types.list(b.targs).to_vec(),
                false => self.cx.instantiate_pred(b, &items, Some(&parent)),
            };
            if instance.len() != targs.len() {
                continue;
            }
            if instance[1..]
                .iter()
                .any(|&t| self.cx.out.types.has_projections(t))
            {
                let env = self.env();
                for t in &mut instance[1..] {
                    *t = self.cx.normalize_keeping(*t, &env);
                }
            }
            self.inf.probe();
            let list = self.cx.out.types.intern_list(&instance);
            let fits = self.meets_clause(list, targs);
            self.inf.rollback();
            if !fits {
                continue;
            }
            // What is open may be the arguments of each (`T::K<'a>:
            // Into<_>` for `type K<'a>: Into<u8> + Into<u16>`).
            match &found {
                Some(first) => {
                    let types = &self.cx.out.types;
                    several |=
                        (first.iter().zip(&instance)).any(|(&a, &b)| !same_erased(types, a, b));
                }
                None => found = Some(instance),
            }
        }
        let Some(instance) = found else {
            return Ok(Outcome::Failed);
        };
        // The parent's `Self` is the projection's own, strictly smaller:
        // a chain recurses once per level at the same depth. Its goal
        // is canonical and its proof probed, so a proved one holds
        // for the body's other uses.
        if !self.alias_proved.1.contains_key(&key) {
            // The parent goal is the trait part (a generic associated
            // type's own arguments follow it, `<P as Pt>::S<u8>`).
            let (_, own) = self.cx.out.types.family_counts(def);
            let parts = items.len().saturating_sub(own);
            let inner: Vec<T> = items[..parts].iter().map(|&t| T::canon(t)).collect();
            self.inf.probe();
            let parent_holds = self.select_goal(owner, &inner, depth, None);
            self.inf.rollback();
            if parent_holds? != Outcome::Proved {
                return Ok(Outcome::Failed);
            }
            if self.cx.out.types.rollbacks() == generation {
                self.alias_proved.1.insert(key, ());
            }
        }
        let list = self.cx.out.types.intern_list(&instance);
        if several || self.awaits_pending_projection_arg(list, targs) {
            return Ok(Outcome::Ambiguous);
        }
        self.meets_clause(list, targs);
        Ok(Outcome::Proved)
    }
}
