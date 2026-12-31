//! Associated types of opaque types whose arguments are still open.
//!
//! `fn args<T: Parse>(..) -> impl IntoIterator<Item = T>` may be called
//! before `T` is known. Its result's `IntoIter` has no definition to wait
//! for: the declared bounds say all that a use may rely on. So they decide
//! the goals and projections of its variable (`for arg in args() {
//! apply(arg) }`), and those in turn the open arguments.

use super::body::Body;
use super::infer::{Projection, T};
use super::traits::TraitRef;
use super::ty::{Region, Subst, TyId, TyKind};
use crate::short::Short;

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
        let p = self.inf.projections[at].clone();
        if self.trait_part(&p) != p.targs.len() {
            return false;
        }
        if self.asked_applications.contains(&at) {
            return false;
        }
        self.asked_applications.push(at);
        let kept = self.keeps_application(&p, &p.targs);
        self.asked_applications.pop();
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
                self.open_application_bound(p.owner, targs)
                    && self.open_application_value(p).is_none()
            }
        };
        self.inf.rollback();
        kept
    }

    /// The declared bounds that name `wanted` of the open applications
    /// ([`Body::is_open_application`]) that variable `subject` stands for:
    /// each one's type arguments.
    fn application_refs(&mut self, subject: T, wanted: u32) -> Vec<Vec<T>> {
        let mut out = Vec::new();
        if !self.is_general(subject) {
            return out;
        }
        let mut ats: Short<usize, 4> = Short::new(0);
        self.inf.pending_projections_of(subject, &mut ats);
        for &at in ats.iter() {
            if self.is_open_application(at) {
                self.item_refs(at, subject, wanted, &mut out);
            }
        }
        out
    }

    /// Adds the declared bounds of projection `at`'s item that name `wanted`
    /// under its arguments, `subject` being its variable.
    fn item_refs(&mut self, at: usize, subject: T, wanted: u32, out: &mut Vec<Vec<T>>) {
        let p = &self.inf.projections[at];
        let (def, owner, args, targs) = (p.def, p.owner, p.args, p.targs.clone());
        let traits = &self.cx.out.traits;
        let Some(&of) = traits.of_def.get(&owner) else {
            return;
        };
        let self_term = traits.decls[of as usize].self_term;
        let types = &self.cx.out.types;
        let own = |r: &TraitRef| {
            types.list(r.targs).first().is_some_and(|&t| {
                matches!(types.kind(t), TyKind::Projection { def: d, targs, .. }
                    if d == def && types.list(targs).first() == Some(&self_term))
            })
        };
        let mut bounds: Vec<TraitRef> = (traits.preds_of(def).iter())
            .map(|pred| pred.tref)
            .filter(own)
            .collect();
        self.cx.out.close_applied(&mut bounds);
        let regions: Vec<Region> = (self.cx.out.types.list(args).iter())
            .map(|&r| Region::from_raw(r))
            .collect();
        let subst = Subst {
            regions: Some(&regions),
            types: &[],
        };
        for bound in bounds.into_iter().filter(|b| b.def == wanted) {
            let parts: Vec<TyId> = self.cx.out.types.list(bound.targs)[1..].to_vec();
            let mut own = vec![subject];
            for part in parts {
                let types = &mut self.cx.out.types;
                let part = types.subst(part, subst);
                own.push(self.inf.instantiate(types, part, &targs));
            }
            out.push(own);
        }
    }

    /// Whether goal `trait_def` over `targs`, whose `Self` is an open
    /// application's variable, meets a declared bound of that; the
    /// arguments then meet the bound's.
    pub(super) fn open_application_bound(&mut self, trait_def: u32, targs: &[T]) -> bool {
        (self.application_refs(targs[0], trait_def).into_iter())
            .any(|own| own.len() == targs.len() && self.meets_open(&own, targs, true))
    }

    /// Projection `p` of an open application's variable through the sole
    /// blanket implementation of a trait that no declared bound names
    /// (`IntoIterator` of the `Iterator` that `args().into_iter()` is).
    pub(super) fn blanket_application(&mut self, p: &Projection) -> Option<T> {
        let &subject = p.targs.first()?;
        let mut ats: Short<usize, 4> = Short::new(0);
        self.inf.pending_projections_of(subject, &mut ats);
        if !ats.iter().any(|&at| self.is_open_application(at)) {
            return None;
        }
        let targs = &p.targs[..self.trait_part(p)];
        if self.keeps_application(p, targs) {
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
        let found = (self.application_refs(subject, p.def).into_iter())
            .find(|own| own.len() == p.targs.len() + 1 && self.meets_open(own, &p.targs, false))?;
        found.last().copied()
    }
}
