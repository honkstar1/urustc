//! Associated types of opaque types whose arguments are still open.
//!
//! `fn args<T: Parse>(..) -> impl IntoIterator<Item = T>` may be called
//! before `T` is known. Its result's `IntoIter` has no definition to wait
//! for: the declared bounds say all that a use may rely on. So they decide
//! the goals and projections of its variable (`for arg in args() {
//! apply(arg) }`), and those in turn the open arguments.

use super::body::Body;
use super::infer::{Projection, T};
use super::solve::Outcome;
use super::traits::TraitRef;
use super::ty::{Region, Subst, TyId, TyKind};
use crate::names::FxMap;
use crate::short::Short;

/// The projections for which [`Body::is_open_application`] is asked while it
/// answers for another: each of a chain of calls asks for all that the one
/// before it stands for.
///
/// One that is asked for again below itself is none (`T: Add<Output = T>`).
/// A "no" that rests on that holds as long as the other one is asked for, and
/// for good if that turns out to be none either. So each of several that all
/// depend on each other is asked for once, not once for every order of them.
#[derive(Default)]
pub(super) struct Asked {
    /// Those to be answered, outermost first.
    active: Vec<usize>,
    /// The outermost of them that an answer below the innermost rests on.
    reached: Option<usize>,
    /// The answers since the outermost was asked for, each with the outermost
    /// active one that it rests on.
    known: FxMap<usize, (bool, Option<usize>)>,
    /// The answers that rest on one, in order.
    resting: Vec<usize>,
    /// How much was bound and how many projections there were then: the
    /// answers hold as long as nothing else is bound.
    state: (usize, usize),
}

impl Asked {
    /// An answer rests on active projection `on`.
    fn rest_on(&mut self, on: Option<usize>) {
        self.reached = self.reached.into_iter().chain(on).min();
    }

    /// Projection `at`, the innermost active one, was asked for when there
    /// were `mark` resting answers and the one around it rested on `outer`:
    /// notes its answer `kept`, for the others only if it is `steady`.
    fn answer(&mut self, at: usize, kept: bool, mark: usize, outer: Option<usize>, steady: bool) {
        self.active.pop();
        let own = self.reached.filter(|&r| r < self.active.len());
        self.reached = outer;
        self.rest_on(own);
        if kept || own.is_none() {
            for resting in self.resting.drain(mark..) {
                match kept {
                    true => self.known.remove(&resting),
                    false => self.known.insert(resting, (false, None)),
                };
            }
        } else {
            for resting in &self.resting[mark..] {
                self.known.insert(*resting, (false, own));
            }
            if steady {
                self.resting.push(at);
            }
        }
        if steady && !(kept && own.is_some()) {
            self.known.insert(at, (kept, own));
        }
    }
}

impl Body<'_, '_> {
    /// Whether pending projection `at` stays as it is whatever the open
    /// arguments of its `Self` become: that is an opaque type, or another
    /// such projection, whose bounds name the trait and give the item no
    /// value. So does an application of a family that an assumption's
    /// parameter has (`R::Sender<_>` where `R: Runtime`).
    pub(super) fn is_open_application(&mut self, at: usize) -> bool {
        let p = &self.inf.projections[at];
        let Some(&subject) = p.targs.first().filter(|_| !p.done) else {
            return false;
        };
        let (_, own) = self.cx.out.types.family_counts(p.def);
        if own != 0 {
            let p = self.inf.projections[at].clone();
            let parent: Option<Vec<TyId>> = (p.targs[..p.targs.len() - own].iter())
                .map(|&t| self.complete(t))
                .collect();
            return parent.is_some_and(|parent| self.assumed_parent(p.owner, &parent))
                && !self.env().iter().any(|e| e.def == p.def);
        }
        let opaque = self.inf.is_local_opaque(subject);
        if !opaque && !self.is_general(subject) {
            return false;
        }
        let state = (self.inf.undo_len(), self.inf.projections.len());
        let asked = &mut self.asked_applications;
        if let Some(active) = asked.active.iter().position(|&a| a == at) {
            asked.rest_on(Some(active));
            return false;
        }
        if asked.active.is_empty() {
            asked.known.clear();
            asked.resting.clear();
            asked.state = state;
        }
        let steady = asked.state.0 == state.0 && at < asked.state.1;
        if steady && let Some(&(kept, on)) = asked.known.get(&at) {
            asked.rest_on(on);
            return kept;
        }
        let p = self.inf.projections[at].clone();
        if self.trait_part(&p) != p.targs.len() {
            return false;
        }
        let asked = &mut self.asked_applications;
        asked.active.push(at);
        let (mark, outer) = (asked.resting.len(), asked.reached.take());
        let kept = self.keeps_application(&p, &p.targs);
        (self.asked_applications).answer(at, kept, mark, outer, steady);
        kept
    }

    /// Whether the bounds of `p`'s `Self`, an opaque type of open arguments or
    /// the variable of such a projection, name the trait over `targs` and
    /// give the item no value.
    pub(super) fn keeps_application(&mut self, p: &Projection, targs: &[T]) -> bool {
        self.inf.probe();
        let kept = match self.inf.is_local_opaque(targs[0]) {
            true => self.open_opaque_bound(p.owner, targs) && self.open_opaque_value(p).is_none(),
            false => {
                let ats = self.applications_of(targs[0]);
                let found = self.application_outcome(&ats, p.owner, targs);
                matches!(found, Some(Outcome::Proved)) && self.application_value(&ats, p).is_none()
            }
        };
        self.inf.rollback();
        kept
    }

    /// The open applications ([`Body::is_open_application`]) that variable
    /// `subject` stands for.
    fn applications_of(&mut self, subject: T) -> Short<usize, 4> {
        let mut ats: Short<usize, 4> = Short::new(0);
        if self.is_general(subject) {
            self.inf.pending_projections_of(subject, &mut ats);
            ats.retain(|&at| self.is_open_application(at));
        }
        ats
    }

    /// The declared bounds that name `wanted` of open applications `ats`, for
    /// which variable `subject` stands: each one's type arguments, per
    /// application.
    fn application_refs(&mut self, ats: &[usize], subject: T, wanted: u32) -> Vec<Vec<Vec<T>>> {
        let mut out = Vec::new();
        for &at in ats {
            out.push(self.item_refs(at, subject, wanted));
        }
        out
    }

    /// The declared bounds of projection `at`'s item that name `wanted`,
    /// `subject` being its variable: those that its trait gives the item, and
    /// those that the declaration of its `Self` writes for the item (`impl
    /// IntoIterator<IntoIter: ExactSizeIterator>`), or of that one's `Self`.
    fn item_refs(&mut self, at: usize, subject: T, wanted: u32) -> Vec<Vec<T>> {
        let mut out = Vec::new();
        // The items from the subject out to the declaration whose bounds
        // are read.
        let mut path: Vec<u32> = Vec::new();
        let mut next = Some(at);
        while let Some(at) = next {
            let p = &self.inf.projections[at];
            let (def, owner, args, targs) = (p.def, p.owner, p.args, p.targs.clone());
            let traits = &self.cx.out.traits;
            let Some(&of) = traits.of_def.get(&owner) else {
                break;
            };
            path.push(def);
            let self_term = traits.decls[of as usize].self_term;
            let bounds: Vec<TraitRef> = (traits.preds_of(def).iter())
                .map(|pred| pred.tref)
                .collect();
            let regions: Vec<Region> = (self.cx.out.types.list(args).iter())
                .map(|&r| Region::from_raw(r))
                .collect();
            let rest = (&targs[..], Some(&regions[..]));
            self.nested_refs(
                (bounds, wanted),
                (&path, self_term),
                rest,
                &mut out,
                subject,
            );
            let base = targs[0];
            if let Some((id, args, targs)) = self.inf.local_opaque(base) {
                let decl = &self.cx.out.opaques.decls[id as usize];
                let (app, bounds) = (decl.app, decl.refs.clone());
                let regions = super::opaque::opaque_regions(&self.cx.out.types, app, args);
                let rest = (&targs[..], regions.as_deref());
                self.nested_refs((bounds, wanted), (&path, app), rest, &mut out, subject);
                break;
            }
            next = self.applications_of(base).first().copied();
        }
        out
    }

    /// Adds to `out` what `bounds` and their supertraits say of `wanted` for
    /// the item that `path` names, from it out to one of `base`, as
    /// `subject`. They are under the arguments `targs` and `regions`.
    fn nested_refs(
        &mut self,
        (mut bounds, wanted): (Vec<TraitRef>, u32),
        (path, base): (&[u32], TyId),
        (targs, regions): (&[T], Option<&[Region]>),
        out: &mut Vec<Vec<T>>,
        subject: T,
    ) {
        let types = &self.cx.out.types;
        bounds.retain(|r| {
            let mut ty = types.list(r.targs).first().copied();
            for &item in path {
                ty = ty.and_then(|t| match types.kind(t) {
                    TyKind::Projection { def, targs, .. } if def == item => {
                        types.list(targs).first().copied()
                    }
                    _ => None,
                });
            }
            ty == Some(base)
        });
        self.cx.out.close_applied(&mut bounds);
        let subst = Subst {
            regions,
            types: &[],
        };
        for bound in bounds.into_iter().filter(|b| b.def == wanted) {
            let parts: Vec<TyId> = self.cx.out.types.list(bound.targs)[1..].to_vec();
            let mut own = vec![subject];
            for part in parts {
                let types = &mut self.cx.out.types;
                let part = types.subst(part, subst);
                own.push(self.inf.instantiate(types, part, targs));
            }
            out.push(own);
        }
    }

    /// What the declared bounds of the open application that `Self` of goal
    /// `trait_def` over `targs` stands for say of the goal. One that meets it
    /// proves it, and the arguments then meet the bound's. If two do, the goal
    /// waits: rustc takes none of them while the arguments are open, though
    /// they may say the same.
    pub(super) fn open_application_outcome(
        &mut self,
        trait_def: u32,
        targs: &[T],
    ) -> Option<Outcome> {
        let ats = self.applications_of(targs[0]);
        self.application_outcome(&ats, trait_def, targs)
    }

    /// [`Self::open_application_outcome`] of open applications `ats`.
    fn application_outcome(
        &mut self,
        ats: &[usize],
        trait_def: u32,
        targs: &[T],
    ) -> Option<Outcome> {
        let refs = self.application_refs(ats, targs[0], trait_def);
        if self.refs_wait(&refs, targs) {
            return Some(Outcome::Ambiguous);
        }
        (refs.into_iter().flatten())
            .any(|own| own.len() == targs.len() && self.meets_open(&own, targs, true))
            .then_some(Outcome::Proved)
    }

    /// Whether goal `trait_def` over `targs` waits for the arguments of open
    /// applications `ats` ([`Self::open_application_outcome`]).
    fn application_waits(&mut self, ats: &[usize], trait_def: u32, targs: &[T]) -> bool {
        let refs = self.application_refs(ats, targs[0], trait_def);
        self.refs_wait(&refs, targs)
    }

    /// Whether two of one application's bounds `refs` meet `targs`.
    fn refs_wait(&mut self, refs: &[Vec<Vec<T>>], targs: &[T]) -> bool {
        refs.iter().any(|refs| {
            let meets =
                |own: &&Vec<T>| own.len() == targs.len() && self.meets_open(own, targs, false);
            refs.len() > 1 && refs.iter().filter(meets).count() > 1
        })
    }

    /// Projection `p` of an open application's variable through the sole
    /// blanket implementation of a trait that no declared bound names
    /// (`IntoIterator` of the `Iterator` that `args().into_iter()` is).
    pub(super) fn blanket_application(&mut self, p: &Projection) -> Option<T> {
        let &subject = p.targs.first()?;
        let ats = self.applications_of(subject);
        if ats.is_empty() {
            return None;
        }
        let targs = &p.targs[..self.trait_part(p)];
        if self.application_waits(&ats, p.owner, targs) || self.keeps_application(p, targs) {
            return None;
        }
        let logs = &self.cx.ready;
        let declared = (logs.declared_log.len(), logs.elaborated_log.len());
        let mut impls = self.goal_candidates(p.owner, None);
        let (types, traits) = (&self.cx.out.types, &self.cx.out.traits);
        impls.retain(|&imp| {
            let header = types.list(traits.impls[imp as usize].tref.targs);
            matches!(types.kind(header[0]), TyKind::Param { .. })
        });
        impls.retain(|&imp| self.impl_may_apply(imp, targs, true));
        let [imp] = impls[..] else {
            return None;
        };
        let mut vars = self.match_impl(imp, targs)?;
        vars.extend_from_slice(&p.targs[targs.len()..]);
        self.normalize_selected(p, imp, vars, declared)
    }

    /// The value that a declared bound gives projection `p` of an open
    /// application's variable (`IntoIter: Iterator<Item = Self::Item>`).
    pub(super) fn open_application_value(&mut self, p: &Projection) -> Option<T> {
        let &subject = p.targs.first()?;
        let ats = self.applications_of(subject);
        self.application_value(&ats, p)
    }

    /// [`Self::open_application_value`] of open applications `ats`.
    fn application_value(&mut self, ats: &[usize], p: &Projection) -> Option<T> {
        let &subject = p.targs.first()?;
        if self.application_waits(ats, p.owner, &p.targs[..self.trait_part(p)]) {
            return None;
        }
        let found = (self
            .application_refs(ats, subject, p.def)
            .into_iter()
            .flatten())
        .find(|own| own.len() == p.targs.len() + 1 && self.meets_open(own, &p.targs, false))?;
        found.last().copied()
    }
}
