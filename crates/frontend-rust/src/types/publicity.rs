//! What an associated type may name (rustc's E0446).
//!
//! An impl is visible wherever its trait and the types of its header are, and
//! whoever sees it can name its associated types. So no such type may be one, or
//! hold one, that is visible in fewer places. (For the signature of a function
//! or the type of a field that is a lint.)

use super::ty::{TyId, TyKind};
use super::{Cx, TResult};
use crate::names::{NONE, PUBLIC};

const PRIVATE: &str = "private type or trait in public interface";

impl Cx<'_> {
    /// Checks the associated types of every impl and the where-clauses of
    /// those that the crate's traits declare.
    pub(super) fn check_publicity(&self) -> TResult<()> {
        for imp in &self.out.traits.impls {
            if imp.tref.def == NONE || imp.assoc_defined.is_empty() {
                continue;
            }
            if self.k.defs[imp.self_def as usize].file == NONE {
                continue;
            }
            let mut narrowest = self.access_of(imp.tref.def);
            let header = self.out.types.list(imp.tref.targs);
            self.accesses(header, false, &mut |access| {
                narrowest = self.k.narrower(narrowest, access);
                true
            });
            for &own in &imp.assoc_defined {
                let value = self.out.traits.assoc_ty.get(&own).copied();
                self.check_public(own, value, narrowest)?;
            }
        }
        for decl in &self.out.traits.decls {
            if decl.def == NONE || self.k.defs[decl.def as usize].file == NONE {
                continue;
            }
            for &own in &decl.assoc {
                self.check_public(own, None, self.access_of(decl.def))?;
            }
        }
        Ok(())
    }

    /// Checks that whoever sees what is visible from `visible` also sees all
    /// that associated type `own` names: its `value` and its where-clauses. The
    /// bounds of a declaration may be private.
    fn check_public(&self, own: u32, value: Option<TyId>, visible: u32) -> TResult<()> {
        let mut seen = |access: u32| {
            access == PUBLIC || (visible != PUBLIC && self.k.accessible(access, visible))
        };
        let mut fine = value.is_none_or(|ty| self.accesses(&[ty], true, &mut seen));
        if let Some(family) = self.out.traits.families.get(&own) {
            for clause in family.trefs(&self.out.traits.preds) {
                let parts = self.out.types.list(clause.targs);
                fine &= seen(self.access_of(clause.def)) && self.accesses(parts, true, &mut seen);
            }
        }
        match fine {
            true => Ok(()),
            false => {
                let (file, node, _) = self.item_of(own);
                Err(self.error(file, node, PRIVATE))
            }
        }
    }

    fn access_of(&self, def: u32) -> u32 {
        self.k.defs.get(def as usize).map_or(PUBLIC, |d| d.access)
    }

    /// Gives `each` the access of every type and trait that `roots` name, until
    /// it returns false. Whether it never did. What a projection names counts
    /// only with `projected`.
    fn accesses(&self, roots: &[TyId], projected: bool, each: &mut dyn FnMut(u32) -> bool) -> bool {
        let types = &self.out.types;
        let mut stack = crate::short::Short::<TyId, 8>::of(roots, 0);
        while let Some(t) = stack.pop() {
            let fine = match types.kind(t) {
                TyKind::Adt { def, targs, .. } => {
                    stack.extend(types.list(targs).iter().copied());
                    each(self.access_of(def))
                }
                TyKind::Foreign { def } => each(self.access_of(def)),
                TyKind::Dynamic { shape, targs, .. } => {
                    stack.extend(types.list(targs).iter().copied());
                    let shape = types.dyn_shape(shape);
                    let traits = [shape.principal]
                        .into_iter()
                        .chain(shape.autos.iter().copied());
                    let mut named = traits.chain(shape.assoc.iter().copied());
                    named.all(|def| each(self.access_of(def)))
                }
                TyKind::Projection { def, targs, .. } if projected => {
                    stack.extend(types.list(targs).iter().copied());
                    each(self.access_of(def))
                }
                TyKind::Tuple(list) => {
                    stack.extend(types.list(list).iter().copied());
                    true
                }
                TyKind::Function { params, result, .. } => {
                    stack.extend(types.list(params).iter().copied());
                    stack.push(result);
                    true
                }
                TyKind::Array { elem, .. }
                | TyKind::ArrayN { elem, .. }
                | TyKind::Slice(elem)
                | TyKind::Pattern { base: elem, .. } => {
                    stack.push(elem);
                    true
                }
                TyKind::Pointer { pointee, .. } => {
                    stack.push(pointee);
                    true
                }
                TyKind::Reference { referent, .. } => {
                    stack.push(referent);
                    true
                }
                TyKind::ConstValue { ty, .. } => {
                    stack.push(ty);
                    true
                }
                _ => true,
            };
            if !fine {
                return false;
            }
        }
        true
    }
}
