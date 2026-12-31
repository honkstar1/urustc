//! Projection fields read through their normal forms: a struct
//! expression, field expression or destructuring pattern whose
//! aggregate's fields hold projections reads each field through the form
//! type checking normalized there keeping regions
//! ([`crate::types::FieldNorm`]), so `front: U::Iter` of `Front<&'x u32>`
//! reaches the region check as `Cursor<'x>` (rustc normalizes the
//! instantiated field type; `Front::<&u32> { front: a.start() }` returned
//! as `Front<&'static u32>` escapes `a`).

use super::Walk;
use crate::names::node_key;
use crate::regions::graph::{self, Rg, STATIC};
use crate::regions::rty::{self, RTy};
use crate::syntax::NodeId;
use crate::types::ty::{self, Region};

impl Walk<'_, '_> {
    /// Field `index`'s type at `node` under aggregate region arguments
    /// `args` and type arguments `targs`: its normal form recorded there,
    /// else its declared type instantiated.
    pub(super) fn field_at(
        &mut self,
        node: NodeId,
        index: u32,
        args: &[Rg],
        targs: ty::List,
    ) -> RTy {
        if let Some(ty) = self.field_norm(node, index, args, targs) {
            return ty;
        }
        let field_ty = self.rx.typed.adts.fields[index as usize].ty;
        self.field_type(field_ty, args, targs)
    }

    /// The recorded normal form of field `index` at `node`, its slots the
    /// aggregate's regions (`args`, then each region of `targs` in fold
    /// order) and the body owner's lifetimes their aliases; `None`
    /// without one, or when the regions do not match its slots.
    fn field_norm(
        &mut self,
        node: NodeId,
        index: u32,
        args: &[Rg],
        targs: ty::List,
    ) -> Option<RTy> {
        let typed = self.rx.typed;
        let &set = typed.field_norms.get(&node_key(self.file, node.index()))?;
        let norm = &typed.field_norm_sets[set as usize];
        let &(_, ty) = norm.fields.iter().find(|&&(f, _)| f == index)?;
        if args.len() != norm.lifetimes as usize {
            return None;
        }
        let mut slots: Vec<Rg> = Vec::new();
        self.targ_slots(targs, true, &mut slots);
        if slots.len() != norm.slots as usize {
            return None;
        }
        // A closure's result has its signature's regions, as in a call's
        // ([`Walk::use_types`]).
        let universals = self.rx.g.universals;
        let item = |r: Region| match (r.as_var(), r.as_bound()) {
            (Some(n), _) if n >= 1 => match (n as usize - 1).checked_sub(args.len()) {
                None => args.get(n as usize - 1).copied(),
                Some(k) => slots.get(k).copied(),
            },
            (_, Some((0, j))) => (j < universals).then(|| graph::universal(j)),
            _ => None,
        };
        let values = (self.rx).value_regions(&[ty], node.index(), &mut |r, _| item(r));
        // The body owner's lifetimes (an assumption's equality) are their
        // universal aliases, made only when named.
        let owner = std::cell::Cell::new(false);
        let map = |r: Region, depth: u32, aliases: &[Rg]| match (r.as_var(), r.as_bound()) {
            (Some(_), _) if let Some(&(_, rg)) = values.iter().find(|v| v.0 == r) => {
                rty::region(rg)
            }
            (Some(n), _) if n >= 1 => {
                let n = n as usize - 1;
                let rg = match n.checked_sub(args.len()) {
                    None => args[n],
                    Some(k) => slots.get(k).copied().unwrap_or(STATIC),
                };
                rty::region(rg)
            }
            (_, Some((d, j))) if d == depth => {
                owner.set(true);
                aliases.get(j as usize).map_or(r, |&a| rty::region(a))
            }
            _ => r,
        };
        let read = self
            .rx
            .rt
            .import(&typed.types, ty, &mut |r, d| map(r, d, &[]));
        if !owner.get() {
            return Some(read);
        }
        let aliases = self.aliases();
        Some(
            self.rx
                .rt
                .import(&typed.types, ty, &mut |r, d| map(r, d, &aliases)),
        )
    }
}
