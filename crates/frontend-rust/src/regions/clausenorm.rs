//! Lifetime clauses of aggregates read through the normal forms of the
//! associated types they name ([`crate::types::ClauseNorm`]): `I::Item:
//! 'a` of `Splice<'a, Bytes<'x>>` is `u8: 'a` in the body whose type
//! checking normalized it.

use super::Rx;
use super::graph::{self, Rg, STATIC};
use super::rty::{self, RTy, Src};
use crate::names::FxMap;
use crate::types::ClauseNorm;
use crate::types::ty::{List, Region, TyKind};

/// The current body's [`ClauseNorm`]s by aggregate type, regions erased.
pub(super) type ClauseNorms<'a> = FxMap<RTy, &'a ClauseNorm>;

fn erased(r: Region, depth: u32) -> Region {
    match r.as_bound() {
        Some((d, _)) if d < depth => r,
        _ => Region::STATIC,
    }
}

impl Rx<'_> {
    /// Reads the clauses recorded for the body of `def`.
    pub(super) fn enter_clauses(&mut self, def: u32) {
        let typed = self.typed;
        for norm in typed.clause_norms.get(&def).into_iter().flatten() {
            let strip = std::mem::replace(&mut self.rt.strip, true);
            let of = self.rt.import(&typed.types, norm.of, &mut erased);
            self.rt.strip = strip;
            self.clause_norms.insert(of, norm);
        }
    }

    /// Pushes the pairs of the lifetime clauses `preds` of aggregate `def`
    /// under `args` (raw regions) and `targs`, where the body has normal
    /// forms for them; whether it does.
    pub(super) fn normal_pairs(
        &mut self,
        (def, preds): (u32, (u32, u32)),
        args: &[u32],
        targs: List,
        out: &mut Vec<(Rg, Rg)>,
    ) -> bool {
        if self.clause_norms.is_empty()
            || targs == List::EMPTY
            || self.rt.list(targs).iter().any(|&t| self.escapes(t))
        {
            return false;
        }
        let list = self.rt.t.intern_list(args);
        let of = self.rt.t.intern(TyKind::Adt {
            def,
            args: list,
            targs,
        });
        let strip = std::mem::replace(&mut self.rt.strip, true);
        let of = self.rt.fold(Src::Own, of, 0, &mut erased);
        self.rt.strip = strip;
        let Some(&norm) = self.clause_norms.get(&of) else {
            return false;
        };
        let bound: Vec<bool> = args
            .iter()
            .map(|&raw| Region::from_raw(raw).as_bound().is_some())
            .collect();
        let regions: Vec<Rg> = args
            .iter()
            .map(|&raw| rty::rg(Region::from_raw(raw)).unwrap_or(STATIC))
            .collect();
        let mut slots = regions.clone();
        for &t in self.rt.list(targs) {
            self.rt.visit_labeled(t, 0, &mut |r, depth| {
                if !matches!(r.as_bound(), Some((d, _)) if d < depth) {
                    slots.extend(rty::rg(r));
                }
            });
        }
        if slots.len() != (norm.lifetimes + norm.slots) as usize {
            return false;
        }
        let typed = self.typed;
        for at in preds.0..preds.1 {
            let p = self.decls.preds[at as usize];
            let form = match p.subject {
                Err(ty) if self.rt.t.has_projections(ty) => {
                    (norm.forms.iter()).find(|form| self.rt.import_same(&typed.types, form.0) == ty)
                }
                _ => None,
            };
            let quantified = crate::types::quantified::local_slot(p.bound, 0).is_some();
            let Some(&(_, form)) = form.filter(|_| !quantified) else {
                self.applied_pairs((at, at + 1), args, targs, out);
                continue;
            };
            if self.names_argument(p, &bound) {
                continue;
            }
            let Some(short) = Self::param_region(p.bound, &regions) else {
                continue;
            };
            let slot = |r: Region| match (r.as_var(), r.as_bound()) {
                (Some(n), _) if n >= 1 => slots.get(n as usize - 1).copied(),
                (_, Some((0, j))) => Some(graph::universal(j)),
                _ => None,
            };
            let values = self.value_regions(&[form], crate::names::NONE, &mut |r, _| slot(r));
            let ty = self.rt.import(&typed.types, form, &mut |r, depth| {
                if let Some(&(_, rg)) = values.iter().find(|v| v.0 == r) {
                    return rty::region(rg);
                }
                match (r.as_var(), r.as_bound()) {
                    (Some(_), _) => rty::region(slot(r).unwrap_or(STATIC)),
                    (_, Some((d, j))) if d == depth => rty::region(graph::universal(j)),
                    _ => r,
                }
            });
            self.outlives(ty, short, out);
        }
        true
    }
}
