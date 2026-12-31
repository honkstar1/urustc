//! Function items made pointers where their signatures name associated
//! types. Such a type shows nothing of the lifetimes of its value (`fn
//! same<'a, T: Text>(x: T::Of<'a>) -> T::Of<'a>` with `type Of<'a> = &'a
//! str`), so the item meets the pointer's type by the signature that type
//! checking normalized where it is made one ([`crate::types::UseSig`]), as a
//! call does.

use super::Walk;
use crate::regions::graph::{Rg, STATIC};
use crate::regions::relate::Variance;
use crate::regions::rty::RTy;
use crate::syntax::NodeId;
use crate::types::ty::{List, TyKind};
use crate::types::{AdjustKind, Fact, reified_key};

impl Walk<'_, '_> {
    /// Relates function item `item`, which becomes a pointer at `node`, to
    /// the pointer's type `to`, whose own lifetimes the item holds for; the
    /// item's are chosen for them. Nothing where the item's signature names
    /// no associated type: its declared one is enough.
    pub(super) fn reify(&mut self, node: NodeId, item: RTy, to: RTy) {
        let (TyKind::FnItem { def, .. }, TyKind::Function { binders, .. }) =
            (self.rx.rt.kind(item), self.rx.rt.kind(to))
        else {
            return;
        };
        let universe = self.rx.universe + 1;
        self.rx.formed = None;
        let Some(sig) = self.reified(node, item, universe) else {
            return;
        };
        self.rx.universe = universe;
        self.item_clauses(item, sig, node.index());
        let bound = self.rx.rt.t.binder_count(binders);
        // Over what its associated types' arguments are, the signature that
        // was normalized is the one to be well formed.
        if self.applies_forms(node) {
            self.rx.formed = Some(item);
            let declared = self.rx.item(def);
            let own = self.rx.decls.early(declared).contains(&false);
            if self.rx.g.hosted && !(own && bound != 0) {
                self.rx.require_wf(sig, node.index());
            }
        }
        let bound: Vec<Option<Rg>> = (0..bound)
            .map(|_| Some(self.rx.g.hidden(universe, true)))
            .collect();
        let to = self.rx.rt.open(to, &bound);
        self.rx.relate(sig, to, Variance::Co, node.index());
    }

    /// The signature of function item `item` where it becomes a pointer or an
    /// object at `node`, with its own lifetimes in `universe`, if type
    /// checking normalized one.
    pub(super) fn reified(&mut self, node: NodeId, item: RTy, universe: u32) -> Option<RTy> {
        let key = reified_key(self.ast, self.file, node);
        if !self.rx.typed.use_sigs.contains_key(&key) {
            return None;
        }
        let (full, targs) = self.item_regions(item, (universe, false))?;
        self.keyed_sig(key, node, &full, targs)
    }

    /// The associated types that the signature of function item `item` was
    /// declared with where it becomes a pointer or an object at `node`, for
    /// all of its own lifetimes, over what their arguments are, if type
    /// checking normalized these.
    pub(super) fn reified_forms(&mut self, node: NodeId, item: RTy) -> Option<Vec<RTy>> {
        if !self.applies_forms(node) {
            return None;
        }
        let key = reified_key(self.ast, self.file, node);
        self.rx.universe += 1;
        let (full, targs) = self.item_regions(item, (self.rx.universe, true))?;
        self.keyed_forms(key, node, &full, targs)
    }

    /// Whether type checking recorded those of the item at `node`.
    fn applies_forms(&self, node: NodeId) -> bool {
        let key = reified_key(self.ast, self.file, node);
        let u = self.rx.typed.use_sigs.get(&key);
        u.is_some_and(|u| u.applied != List::EMPTY)
    }

    /// The lifetimes of function item `item`, its own ones hidden ones of
    /// `universe` (placeholders or not), and its type arguments.
    fn item_regions(
        &mut self,
        item: RTy,
        (universe, placeholders): (u32, bool),
    ) -> Option<(Vec<Rg>, List)> {
        let TyKind::FnItem {
            def, args, targs, ..
        } = self.rx.rt.kind(item)
        else {
            return None;
        };
        let declared = self.rx.item(def);
        let early: Vec<bool> = self.rx.decls.early(declared).to_vec();
        let mut given = self.rx.region_args(args).into_iter();
        let full = (early.into_iter())
            .map(|early| match early {
                true => given.next().unwrap_or(STATIC),
                false => self.rx.g.hidden(universe, placeholders),
            })
            .collect();
        Some((full, targs))
    }

    /// The pointer type that type checking gave the function item at `node`
    /// where others join it, with lifetimes of its own, if the item's
    /// declared signature does not show it ([`Walk::reify`]).
    pub(super) fn joined_pointer(&mut self, node: NodeId) -> Option<RTy> {
        let key = reified_key(self.ast, self.file, node);
        if !self.rx.typed.use_sigs.contains_key(&key) {
            return None;
        }
        let target = self.facts(node).iter().find_map(|&(_, f)| match f {
            Fact::Adjust {
                kind: AdjustKind::FunctionPointer,
                target,
            } => Some(target),
            _ => None,
        })?;
        Some(self.renewed(target))
    }
}
