//! What a parameter set's bounds are taken to imply (rustc's
//! `ContainsBevyParamSet`).
//!
//! A signature's types imply only what their own formation says of their
//! parts: `fn f(s: Set<Query<&T>>)` with `struct Set<'w, P: Param>(&'w mut
//! P::State)` and `impl<D: 'static> Param for Query<D>` is an error, since
//! nothing says that the elided lifetime is `'static`. rustc once took what
//! the implementation that decides `P::State` requires as implied, too, and
//! a widely used crate came to depend on it. So rustc still does for that
//! crate's type, named by a signature directly or behind references.

use super::Cx;
use super::ty::{List, Region, Subst, TyId, TyKind};
use super::{Predicate, Subject};

/// The type and the crate that declares it.
const PARAM_SET: (&str, &str) = ("ParamSet", "bevy_ecs");

impl Cx<'_> {
    /// Adds to `out` what the projections that the parameter sets among
    /// `implied`, the types of `owner`'s signature, require to outlive a
    /// lifetime need of it to be decided.
    pub(super) fn param_set_bounds(
        &mut self,
        owner: u32,
        implied: &[TyId],
        out: &mut Vec<Predicate>,
    ) {
        for &ty in implied {
            let mut ty = ty;
            while let TyKind::Reference { referent, .. } = self.out.types.kind(ty) {
                ty = referent;
            }
            let TyKind::Adt { def, args, targs } = self.out.types.kind(ty) else {
                continue;
            };
            if !self.is_param_set(def) {
                continue;
            }
            let regions = self.out.types.list(args).iter();
            let regions: Vec<Region> = regions.map(|&raw| Region::from_raw(raw)).collect();
            let types = self.out.types.list(targs).to_vec();
            let mut required = self.out.generics_of(def).1.to_vec();
            required.extend(self.field_outlives(def).iter().copied());
            let mut found: Vec<(u32, List, List)> = Vec::new();
            for p in required {
                let Subject::Type(subject) = p.subject else {
                    continue;
                };
                let given = Subst {
                    regions: Some(&regions),
                    types: &types,
                };
                let subject = self.out.types.subst(subject, given);
                self.applications_in(subject, &mut found);
            }
            self.proof_outlives(owner, &found, out);
        }
    }

    /// Whether aggregate `def` is the parameter set.
    fn is_param_set(&self, def: u32) -> bool {
        let (name, of) = PARAM_SET;
        self.k.name(self.k.defs[def as usize].name) == name
            && match self.k.imported.origin(def) {
                Some((c, _)) => self.k.imported.graph.crates[c as usize].name == of,
                None => self.k.root_name == of,
            }
    }

    /// Adds the trait applications that the projections in `ty` are of.
    fn applications_in(&self, ty: TyId, found: &mut Vec<(u32, List, List)>) {
        let types = &self.out.types;
        let mut stack = vec![ty];
        while let Some(t) = stack.pop() {
            if !types.has_projections(t) {
                continue;
            }
            if let TyKind::Projection {
                owner, args, targs, ..
            } = types.kind(t)
                && !found.contains(&(owner, args, targs))
            {
                found.push((owner, args, targs));
            }
            types.push_parts(t, &mut stack);
        }
    }
}
