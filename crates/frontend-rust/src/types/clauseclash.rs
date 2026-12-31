//! Where-clauses that are apart in their lifetimes alone: `T: A<'a>` beside
//! `T: A<'b>`. Each clause is a goal of its declaration, and one that names
//! no lifetime of its own (`for<'x>`) has two answers here, whose choice no
//! rule decides. A quantified clause's goal is not judged so.

use super::declproof::{erase_deep, match_erased};
use super::traits::{Lang, TraitPred, TraitRef};
use super::ty::{List, Region, TyId, TyKind};
use super::{Cx, TResult};
use crate::names::FxMap;
use crate::syntax::NodeId;

const AMBIGUOUS: &str = "ambiguous trait assumptions in declaration";

impl Cx<'_> {
    /// Requires that no two of `owner`'s clauses are apart in lifetimes
    /// alone, `own` being the ones it writes. Gives `owner`'s environment if
    /// that took one.
    pub(super) fn check_clause_lifetimes(
        &mut self,
        owner: u32,
        own: &[TraitPred],
    ) -> TResult<Option<std::sync::Arc<Vec<TraitRef>>>> {
        let clauses = self.compared_clauses(owner, own);
        if clauses.len() < 2 {
            return Ok(None);
        }
        // Free regions are erased; a function pointer's bound regions
        // keep the predicates apart (`trait-binder-different-assumptions`).
        let mut memo = FxMap::default();
        let mut seen: FxMap<(u32, TyId), (usize, TraitRef)> = FxMap::default();
        let mut projected_env: Option<std::sync::Arc<Vec<TraitRef>>> = None;
        for (at, p) in clauses.iter().enumerate() {
            // Equalities apart in their values (lifetimes included) are
            // ambiguous only where a use demands their projection
            // ([`super::assoc::conflicting_equality`]; rustc and the
            // reference accept `T: A<Out = &'a u8>, T: A<Out = &'b u8>`
            // alone). Their trait applications are compared here.
            if self.out.traits.is_equality(p.tref.def) {
                continue;
            }
            let mut items: Vec<TyId> = self.out.types.list(p.tref.targs).to_vec();
            // Assumptions compare in normal form (rustc normalizes the
            // environment: `B<'b, <T as A>::Out>` is `B<'b, u8>` beside
            // `B<'a, u8>`, `independent-assumptions/lifetime-projected`).
            if items.iter().any(|&t| self.out.types.has_projections(t)) {
                let env = match &projected_env {
                    Some(env) => std::sync::Arc::clone(env),
                    None => {
                        let env = std::sync::Arc::new(self.assumptions(owner));
                        projected_env = Some(std::sync::Arc::clone(&env));
                        env
                    }
                };
                for t in &mut items {
                    *t = self.normalize_assuming(*t, &env);
                }
            }
            let normal = TraitRef {
                targs: self.out.types.intern_list(&items),
                ..p.tref
            };
            let normal = self.alpha_normal(normal);
            let erased: Vec<TyId> = items
                .into_iter()
                .map(|t| erase_deep(&mut self.out.types, t, &mut memo))
                .collect();
            let key = (p.tref.def, self.out.types.tuple(&erased));
            // Equal normal forms are one assumption (`explicit`).
            let &mut (first, other) = seen.entry(key).or_insert((at, normal));
            if other == normal || self.bounded_marker(&normal) {
                continue;
            }
            let goal = [first, at]
                .into_iter()
                .find(|&k| !self.binds_lifetimes(&clauses[k].tref));
            // Bounds of a trait's own associated type are no assumptions of
            // the trait: a use takes one that holds for all lifetimes beside
            // one that does not.
            if goal.is_some()
                && self.declares_subject(owner, p)
                && self.declares_subject(owner, &clauses[first])
                && [first, at]
                    .iter()
                    .any(|&k| self.binds_lifetimes(&clauses[k].tref))
            {
                continue;
            }
            if let Some(goal) = goal {
                let q = clauses[goal];
                return Err(self.error(q.file, NodeId::from_index(q.node), AMBIGUOUS));
            }
            if !self.proofs.apart.contains(&(other, normal)) {
                self.proofs.apart.push((other, normal));
            }
        }
        Ok(projected_env)
    }

    /// Whether the clause `a` of `env`, which meets a use's goal over the
    /// erased `goal`, is apart from another that does in lifetimes alone. (A
    /// goal for all lifetimes takes the clause that holds for them.)
    pub(super) fn clause_of_two(
        &mut self,
        env: &[TraitRef],
        a: TraitRef,
        (goal, regions): (&[TyId], &[Region]),
    ) -> bool {
        if regions.iter().any(|&r| super::quantified::is_local(r)) {
            return false;
        }
        let a = self.alpha_normal(a);
        let mut memo = FxMap::default();
        for &other in env.iter().filter(|r| r.def == a.def) {
            let normal = self.alpha_normal(other);
            let pair = |p: &(TraitRef, TraitRef)| *p == (a, normal) || *p == (normal, a);
            if !self.proofs.apart.iter().any(pair) {
                continue;
            }
            let items: Vec<TyId> = self.out.types.list(other.targs).to_vec();
            let met = items.iter().zip(goal).all(|(&t, &g)| {
                let t = erase_deep(&mut self.out.types, t, &mut memo);
                match_erased(&mut self.out.types, t, g, &[], &mut [])
            });
            if met {
                return true;
            }
        }
        false
    }

    /// Bounds `bounds` of a trait's associated types, each with a number,
    /// the last of those of one type that are apart in lifetimes alone
    /// first: of `type V: A<'a> + for<'x> A<'x>` rustc takes the last one
    /// that holds, and a use here the first one. One that a bound implies
    /// (`for<'x> B<'x>` with `trait B<'x>: A<'x>`) is where that bound is.
    /// Before them come those that say what an associated type is: a use of
    /// that type has the lifetimes of the bound that says it. What the others
    /// of one type say is left out.
    pub(super) fn last_bounds_first(
        &mut self,
        bounds: Vec<(TraitRef, u32)>,
    ) -> Vec<(TraitRef, u32)> {
        let named = |b: &&(TraitRef, u32)| self.implies_lifetimes(&b.0);
        if bounds.iter().filter(named).count() < 2 {
            return bounds;
        }
        let mut all: Vec<(TraitRef, u32)> = Vec::with_capacity(bounds.len());
        for &(bound, of) in &bounds {
            all.push((bound, of));
            if self.supers_name_lifetimes(bound.def) {
                for implied in self.close_supers(vec![bound]).split_off(1) {
                    if self.applies_lifetimes(&implied) {
                        all.push((implied, of));
                    }
                }
            }
        }
        let mut memo = FxMap::default();
        let mut places: FxMap<(u32, Vec<TyId>), Vec<usize>> = FxMap::default();
        for (at, (bound, _)) in all.iter().enumerate() {
            if self.out.traits.is_equality(bound.def) || !self.applies_lifetimes(bound) {
                continue;
            }
            let items: Vec<TyId> = self.out.types.list(bound.targs).to_vec();
            let items = (items.into_iter())
                .map(|t| erase_deep(&mut self.out.types, t, &mut memo))
                .collect();
            places.entry((bound.def, items)).or_default().push(at);
        }
        let mut turned = false;
        let mut unused: Vec<TraitRef> = Vec::new();
        for places in places.into_values().filter(|places| places.len() > 1) {
            let mut order: Vec<(TraitRef, u32)> = places.iter().rev().map(|&at| all[at]).collect();
            order.sort_by_key(|(bound, _)| !self.has_equality(bound, &bounds));
            unused.extend(order[1..].iter().map(|b| b.0).filter(|b| *b != order[0].0));
            for (at, bound) in places.into_iter().zip(order) {
                turned |= all[at].0 != bound.0;
                all[at] = bound;
            }
        }
        if !turned && unused.is_empty() {
            return bounds;
        }
        all.retain(|(e, _)| !unused.iter().any(|b| self.is_equality_of(e, b)));
        all
    }

    /// Whether one of `bounds` says what an associated type of the
    /// application `bound` is.
    fn has_equality(&self, bound: &TraitRef, bounds: &[(TraitRef, u32)]) -> bool {
        bounds.iter().any(|(e, _)| self.is_equality_of(e, bound))
    }

    /// Whether `e` says what an associated type of the application `bound`
    /// is.
    fn is_equality_of(&self, e: &TraitRef, bound: &TraitRef) -> bool {
        let (types, traits) = (&self.out.types, &self.out.traits);
        (traits.assoc_of.get(&e.def)).is_some_and(|&at| traits.decls[at as usize].def == bound.def)
            && e.args == bound.args
            && types.list(e.targs).split_last().map(|(_, inputs)| inputs)
                == Some(types.list(bound.targs))
    }

    /// Whether the goal over `raw` at lifetimes `regions`, some of them of
    /// its own `for<..>`, which the clause `a` of `env` meets but for these,
    /// finds one after it that holds for all.
    pub(super) fn holds_for_all_later(
        &self,
        env: &[TraitRef],
        a: TraitRef,
        (raw, regions): (&[TyId], &[Region]),
    ) -> bool {
        let types = &self.out.types;
        let quantified = regions.iter().any(|&r| super::quantified::is_local(r))
            || raw.iter().any(|&t| super::quantified::has_local(types, t));
        if !quantified || self.binds_lifetimes(&a) {
            return false;
        }
        let at = env
            .iter()
            .position(|&b| b == a)
            .map_or(env.len(), |at| at + 1);
        let subject = types.list(a.targs).first();
        (env[at..].iter()).any(|b| {
            b.def == a.def && types.list(b.targs).first() == subject && self.binds_lifetimes(b)
        })
    }

    /// The entry of `env` among `matched` that a goal over `targs` takes: the
    /// first one, which holds for all lifetimes where the goal is for all.
    pub(super) fn quantified_bound(
        &self,
        env: &[TraitRef],
        matched: &[usize],
        targs: &[super::infer::T],
    ) -> usize {
        let types = &self.out.types;
        let local = |t: &super::infer::T| {
            (t.as_canon()).is_some_and(|t| super::quantified::has_local(types, t))
        };
        let mut picked = matched.iter().copied();
        match targs.iter().any(local) {
            true => picked.find(|&at| self.binds_lifetimes(&env[at])),
            false => None,
        }
        .unwrap_or(matched[0])
    }

    /// Whether `r` names lifetimes of a `for<..>` of its own.
    fn binds_lifetimes(&self, r: &TraitRef) -> bool {
        self.out.traits.quantified_refs.contains_key(r)
            || super::quantified::ref_has_local(&self.out.types, r)
    }

    /// The clauses to compare in `owner`, which writes `own`: those that name
    /// lifetimes, after those of the trait or impl it is a member of if one
    /// of its own does (of the trait's that bound it, for an associated type),
    /// and each with the supertraits that name one.
    fn compared_clauses(&mut self, owner: u32, own: &[TraitPred]) -> Vec<TraitPred> {
        let traits = &self.out.traits;
        let mut clauses = match self.holder_of(owner) {
            Some(holder) if own.iter().any(|p| self.implies_lifetimes(&p.tref)) => {
                let of_trait = traits.of_def.contains_key(&holder);
                let bounds_member = |p: &&TraitPred| of_trait && self.bounds_member(p);
                let shared = traits.preds_of(holder).iter();
                shared.filter(|p| !bounds_member(p)).copied().collect()
            }
            // The trait's clauses on an associated type are its bounds.
            _ => match traits.assoc_of.get(&owner) {
                Some(&at) if own.iter().any(|p| self.implies_lifetimes(&p.tref)) => {
                    let shared = traits.preds_of(traits.decls[at as usize].def).iter();
                    let of_owner = |p: &&TraitPred| self.declares_subject(owner, p);
                    shared.filter(of_owner).copied().collect()
                }
                _ => Vec::new(),
            },
        };
        // A member assumes the trait itself of `Self` (`trait A<'a> { fn f()
        // where Self: A<'static>; }`).
        let holder = match traits.member_of.get(&owner) {
            None => traits.assoc_of.get(&owner),
            at => at,
        };
        if let (Some(&at), Some(first)) = (holder, own.first()) {
            let tref = self.trait_of_self(at);
            if tref.args != List::EMPTY && own.iter().any(|p| self.implies_lifetimes(&p.tref)) {
                clauses.push(TraitPred { tref, ..*first });
            }
        }
        clauses.extend_from_slice(own);
        for at in 0..clauses.len() {
            let p = clauses[at];
            if !self.implies_lifetimes(&p.tref) {
                continue;
            }
            for tref in self.close_supers(vec![p.tref]).split_off(1) {
                if self.applies_lifetimes(&tref) {
                    clauses.push(TraitPred { tref, ..p });
                }
            }
        }
        // (A projection's value may name one.)
        clauses.retain(|p| {
            let types = &self.out.types;
            let mut targs = types.list(p.tref.targs).iter();
            self.applies_lifetimes(&p.tref) || targs.any(|&t| types.has_projections(t))
        });
        clauses
    }

    /// The trait or impl that function `def` is a member of.
    pub(super) fn holder_of(&self, def: u32) -> Option<u32> {
        let traits = &self.out.traits;
        match traits.member_of.get(&def) {
            Some(&at) => Some(traits.decls[at as usize].def),
            None => self.impl_of_member(def),
        }
    }

    /// Whether the clause `r` or what it implies names a lifetime.
    fn implies_lifetimes(&self, r: &TraitRef) -> bool {
        self.applies_lifetimes(r) || self.supers_name_lifetimes(r.def)
    }

    fn applies_lifetimes(&self, r: &TraitRef) -> bool {
        let types = &self.out.types;
        let mut targs = types.list(r.targs).iter();
        r.args != List::EMPTY || targs.any(|&t| types.mentions_region(t))
    }

    /// Whether a supertrait of trait `def`, however far, is applied to
    /// lifetimes.
    fn supers_name_lifetimes(&self, def: u32) -> bool {
        if let Some(&named) = self.proofs.lifetime_supers.borrow().get(&def) {
            return named;
        }
        let mut seen: FxMap<u32, ()> = FxMap::default();
        let mut stack = vec![def];
        let mut named = false;
        while let Some(t) = stack.pop() {
            if seen.insert(t, ()).is_none() {
                for p in self.out.traits.supers_of(t) {
                    named |= self.applies_lifetimes(&p.tref);
                    stack.push(p.tref.def);
                }
            }
        }
        (self.proofs.lifetime_supers.borrow_mut()).insert(def, named);
        named
    }

    /// Whether the clause `p` of a trait is about one of its associated
    /// types, whose bound it is then (`where Self::Item: A<'a>`).
    fn bounds_member(&self, p: &TraitPred) -> bool {
        let types = &self.out.types;
        let subject = types.list(p.tref.targs).first();
        subject.is_some_and(|&t| matches!(types.kind(t), TyKind::Projection { .. }))
    }

    /// Whether the clause `p` of `owner` bounds an associated type that it
    /// declares: a trait's, or the type itself.
    fn declares_subject(&self, owner: u32, p: &TraitPred) -> bool {
        let types = &self.out.types;
        let traits = &self.out.traits;
        let subject = types.list(p.tref.targs).first().map(|&t| types.kind(t));
        matches!(subject, Some(TyKind::Projection { def, .. })
            if def == owner
                || (traits.assoc_of.get(&def))
                    .is_some_and(|&at| traits.decls[at as usize].def == owner))
    }

    /// Whether something decides `r` before any clause does: `Sized`, and
    /// an auto trait that its subject's own bounds state.
    fn bounded_marker(&mut self, r: &TraitRef) -> bool {
        if self.out.traits.lang_of(r.def) == Some(Lang::Sized) {
            return true;
        }
        let subject = self.out.types.list(r.targs).first().copied();
        self.out.traits.is_auto(r.def)
            && subject.is_some_and(|t| !self.out.alias_bounds(t, r.def).0.is_empty())
    }
}
