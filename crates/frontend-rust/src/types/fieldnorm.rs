//! Region-keeping normal forms of projection fields at their uses
//! (lowir only).
//!
//! A field declared with a projection of its aggregate's parameters
//! (`struct Front<U: Seq> { front: U::Iter }`) reaches the region check
//! as that projection under the use's arguments, `<&'x u32 as
//! Seq>::Iter`, which relates nothing: `Front::<&u32> { front: a.start()
//! }` returned as `Front<&'static u32>`, `f.front` read as
//! `Cursor<'static>`, a destructuring pattern and a field assignment all
//! escaped their borrows (rustc normalizes the instantiated field type;
//! the reference rejects each). As a call's signature
//! ([`super::UseSig`]), once the body's types resolve each recorded
//! use's aggregate fields are instantiated with numbered slots (`1 + i`
//! the aggregate's lifetime `i`, then each region of its type arguments,
//! `'static` included, in the region check's fold order) and normalized
//! keeping regions; the region check reads a field there through that
//! form ([`super::Typed::field_norms`]).

use super::Cx;
use super::body::Body;
use super::infer::T;
use super::traits::TraitRef;
use super::ty::{List, Region, Subst, TyId, TyKind, Types};
use super::useneeds::Labels;
use crate::names::{FxMap, NONE};
use crate::syntax::NodeId;

/// The normalized projection fields of one aggregate instance
/// ([`super::Typed::field_norm_sets`]).
#[derive(Clone, Debug)]
pub struct FieldNorm {
    /// `(field, type)` for each field whose normal form differs, in field
    /// order; regions are the instance's slots.
    pub fields: Vec<(u32, TyId)>,
    /// The aggregate's lifetime count.
    pub lifetimes: u32,
    /// The slots of its type arguments' regions.
    pub slots: u32,
}

/// The field types of an aggregate that a body's value holds
/// ([`super::Typed::settled_fields`]).
#[derive(Clone, Debug)]
pub struct SettledFields {
    /// In variant and field order, regions erased.
    pub fields: Vec<TyId>,
    /// Its projection fields' [`FieldNorm`] in
    /// [`super::Typed::field_norm_sets`], or [`NONE`].
    pub norm: u32,
}

/// Per body, an aggregate instance's [`FieldNorm`] index (or [`NONE`]).
pub(super) type FieldCache = FxMap<(u32, List), u32>;

impl Cx<'_> {
    /// The [`FieldNorm`] of aggregate `def` under type arguments `targs`
    /// and assumptions `env`, pushed to [`super::Typed::field_norm_sets`];
    /// [`NONE`] when no projection field normalizes.
    fn field_norm(&mut self, env: &[TraitRef], def: u32, targs: List) -> u32 {
        let items: Vec<TyId> = self.out.types.list(targs).to_vec();
        if items.iter().any(|&t| self.out.types.has_projections(t)) {
            return NONE;
        }
        let fields: Vec<(u32, TyId)> = {
            let Some(&adt) = self.out.records.of_def.get(&def) else {
                return NONE;
            };
            let a = self.out.records.adts[adt as usize];
            let types = &self.out.types;
            (a.first..a.first + a.count)
                .flat_map(|v| {
                    let v = self.out.records.variants[v as usize];
                    v.first..v.first + v.count
                })
                .map(|f| (f, self.out.records.fields[f as usize].ty))
                .filter(|&(_, ty)| types.has_projections(ty))
                .collect()
        };
        if fields.is_empty() {
            return NONE;
        }
        let lifetimes = self.out.generics_of(def).0.len() as u32;
        let regions: Vec<Region> = (0..lifetimes).map(|i| Region::var(1 + i)).collect();
        let mut next = 1 + lifetimes;
        // Every region position is a slot: the body leaves some `'static`
        // (`Front { n: 1, ..f }` for `f: Front<&'a u32>`) where the
        // region check has the value's region.
        let labels = Labels {
            keep_static: false,
            unbound: false,
        };
        let labeled: Vec<TyId> = items
            .into_iter()
            .map(|t| self.label_with(t, 0, &mut next, labels))
            .collect();
        let s = Subst {
            regions: Some(&regions),
            types: &labeled,
        };
        let mut normal = Vec::new();
        for (field, ty) in fields {
            let t = self.out.types.subst(ty, s);
            let n = self.normalize_keeping(t, env);
            let n = self.select_trait_results_keeping(n);
            if n != t {
                normal.push((field, n));
            }
        }
        if normal.is_empty() {
            return NONE;
        }
        self.out.field_norm_sets.push(FieldNorm {
            fields: normal,
            lifetimes,
            slots: next - 1 - lifetimes,
        });
        self.out.field_norm_sets.len() as u32 - 1
    }

    /// The field types of aggregate `def` under type arguments `targs` and
    /// assumptions `env`, in variant and field order. Lifetimes that are the
    /// aggregate's own parameters stay so.
    fn settled_fields(&mut self, env: &[TraitRef], def: u32, targs: List) -> Vec<TyId> {
        let Some(&adt) = self.out.records.of_def.get(&def) else {
            return Vec::new();
        };
        let a = self.out.records.adts[adt as usize];
        let declared: Vec<TyId> = (a.first..a.first + a.count)
            .flat_map(|v| self.out.records.variant_fields(v))
            .map(|f| f.ty)
            .collect();
        let items = self.out.types.list(targs).to_vec();
        let s = Subst {
            regions: None,
            types: &items,
        };
        let settle = |ty: TyId| {
            let t = self.out.types.subst(ty, s);
            if !self.out.types.has_projections(t) {
                return t;
            }
            let t = self.normalize_keeping(t, env);
            self.select_trait_results_keeping(t)
        };
        declared.into_iter().map(settle).collect()
    }
}

impl super::Typed {
    /// What the entered body settled of the fields of aggregate type `ty`
    /// ([`Self::settled_fields`]).
    pub fn held_fields(&self, ty: TyId) -> Option<&SettledFields> {
        if ty == NONE || self.settled_fields.is_empty() {
            return None;
        }
        let key = (self.adts.member()?, self.types.find_erased(ty)?);
        self.settled_fields.get(&key)
    }
}

/// Whether an argument of `ty` is a closure, whose captures and result may
/// hold lifetimes that `ty` does not name.
fn names_closure(types: &Types, ty: TyId) -> bool {
    let mut stack = vec![ty];
    while let Some(ty) = stack.pop() {
        match types.kind(ty) {
            TyKind::Closure { .. } => return true,
            TyKind::Adt { targs: items, .. } | TyKind::Tuple(items) => {
                stack.extend_from_slice(types.list(items));
            }
            TyKind::Array { elem, .. }
            | TyKind::ArrayN { elem, .. }
            | TyKind::Slice(elem)
            | TyKind::Pattern { base: elem, .. } => stack.push(elem),
            _ => {}
        }
    }
    false
}

/// How many types one body's [`Body::settle_drops`] looks into.
const SETTLED: usize = 256;

impl Body<'_, '_> {
    /// Records, at `node`, the normal forms of the projection fields of
    /// the aggregate value of type `t` built, read or matched there.
    pub(super) fn field_norms(
        &mut self,
        env: &[TraitRef],
        node: NodeId,
        t: T,
        cache: &mut FieldCache,
    ) {
        let Some(ty) = self.resolve(t) else {
            return;
        };
        let TyKind::Adt { def, targs, .. } = self.cx.out.types.kind(ty) else {
            return;
        };
        let set = match cache.get(&(def, targs)) {
            Some(&set) => set,
            None => {
                let set = self.cx.field_norm(env, def, targs);
                cache.insert((def, targs), set);
                set
            }
        };
        if set != NONE {
            let key = crate::names::node_key(self.file, node.index());
            self.cx.out.field_norms.insert(key, set);
        }
    }

    /// Whether type `ty` holds an aggregate whose storage holds projections.
    fn holds_projected(&mut self, ty: TyId) -> bool {
        let mut stack = vec![ty];
        while let Some(ty) = stack.pop() {
            let types = &self.cx.out.types;
            match types.kind(ty) {
                TyKind::Tuple(items) => stack.extend_from_slice(types.list(items)),
                TyKind::Array { elem, .. }
                | TyKind::ArrayN { elem, .. }
                | TyKind::Slice(elem)
                | TyKind::Pattern { base: elem, .. } => stack.push(elem),
                TyKind::Adt { def, targs, .. } => {
                    stack.extend_from_slice(types.list(targs));
                    if self.storage_projected(def) {
                        return true;
                    }
                }
                _ => {}
            }
        }
        false
    }

    /// Records the field types of the aggregates that the body's values
    /// hold and whose storage holds projections: the drop check reads what
    /// `Peekable<Map<I, F>>` destroys where the body's own type parameters
    /// leave it without a record, and the lifetimes in the items of a
    /// `Peekable<Lines<'a>>` ([`super::Typed::settled_fields`]).
    pub(super) fn settle_drops(&mut self) {
        let written = self.cx.out.node_types[self.file as usize].clone();
        let types = &self.cx.out.types;
        let mut values: Vec<TyId> = (self.nodes.iter())
            .filter_map(|&(node, _)| written.get(node as usize).copied())
            .filter(|&ty| ty != NONE)
            .filter(|&ty| {
                let kind = types.kind(ty);
                matches!(
                    kind,
                    TyKind::Adt { .. } | TyKind::Tuple(_) | TyKind::Array { .. }
                )
            })
            .collect();
        values.sort_unstable();
        values.dedup();
        let mut locals: Vec<(u32, T)> = self.locals.iter().map(|(&def, &t)| (def, t)).collect();
        locals.sort_unstable_by_key(|&(def, _)| def);
        for (_, t) in locals {
            values.extend(self.resolve(t));
        }
        let mut held: Vec<TyId> = Vec::new();
        for ty in values {
            if self.holds_projected(ty) {
                held.push(ty);
            }
        }
        if held.is_empty() {
            return;
        }
        let env = self.env();
        let mut met: FxMap<TyId, ()> = FxMap::default();
        while let Some(ty) = held.pop() {
            let types = &self.cx.out.types;
            if !types.has_params(ty) && !types.mentions_region(ty) && !names_closure(types, ty)
                || met.len() == SETTLED
                || met.insert(ty, ()).is_some()
            {
                continue;
            }
            match types.kind(ty) {
                TyKind::Tuple(items) => held.extend_from_slice(types.list(items)),
                TyKind::Array { elem, .. }
                | TyKind::ArrayN { elem, .. }
                | TyKind::Slice(elem)
                | TyKind::Pattern { base: elem, .. } => held.push(elem),
                TyKind::Adt { def, targs, .. } => {
                    held.extend_from_slice(types.list(targs));
                    if self.storage_projected(def) {
                        let key = (self.def, self.cx.out.types.erase_regions(ty));
                        if self.cx.out.settled_fields.contains_key(&key) {
                            continue;
                        }
                        let mut fields = self.cx.settled_fields(&env, def, targs);
                        held.extend_from_slice(&fields);
                        for ty in &mut fields {
                            *ty = self.cx.out.types.erase_regions(*ty);
                        }
                        let norm = self.cx.field_norm(&env, def, targs);
                        let settled = SettledFields { fields, norm };
                        self.cx.out.settled_fields.insert(key, settled);
                    }
                }
                _ => {}
            }
        }
    }

    /// Records, for the region check, that the aggregate value of type
    /// `t` at `node` is built, read or matched through its fields, when
    /// its storage holds projections (not for the semantic views).
    pub(super) fn region_fields(&mut self, node: NodeId, t: T, def: u32) {
        if !self.cx.semantics && self.storage_projected(def) {
            self.region_uses
                .push((node, super::useneeds::RegionUse::Fields(t)));
        }
    }
}
