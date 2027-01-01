//! The lifetimes of a closure's expected signature, whose places in its own
//! signature are kept as slots while the types there are open.

use super::quantified::{QDEPTH, has_local, is_local, local_slot, visit_regions};
use super::ty::{List, Region, TyId, TyKind, Types};
use crate::names::FxMap;

/// Which `QDEPTH` regions in a closure's resolved signature belong to its
/// own selected callable expectation rather than an inferred placeholder.
#[derive(Clone, Debug)]
pub enum SlotPolicy {
    /// No `QDEPTH` slots belong to this closure's expectation.
    None,
    /// Exact bound-slot structure captured from the selected predicate.
    Template {
        arena: SlotArena,
        params: Vec<u32>,
        result: u32,
    },
}

/// Compact arena of [`SlotNode`]s (`0` is always [`SlotNode::None`]).
#[derive(Clone, Debug)]
pub struct SlotArena {
    pub(super) nodes: Vec<SlotNode>,
    /// Whether any node is a [`SlotNode::PendingProj`] awaiting resolution at
    /// [`super::body::Body::finish_closures`].
    has_pending: bool,
}

impl Default for SlotArena {
    fn default() -> Self {
        Self {
            nodes: vec![SlotNode::None],
            has_pending: false,
        }
    }
}

impl SlotPolicy {
    pub(super) fn has_pending(&self) -> bool {
        matches!(self, SlotPolicy::Template { arena, .. } if arena.has_pending)
    }
}

/// Structural record of bound `QDEPTH` slots vs inferred placeholders.
#[derive(Clone, Debug)]
pub enum SlotNode {
    /// No `QDEPTH` slots allowed (inferred placeholder `Var`, unquantified
    /// type parameter, or type without bound slots).
    None,
    /// Exact per-position `QDEPTH` slots of a canonical `TyKind::Projection`
    /// (with `(mask, extra)` fallback if the projection normalized later).
    Projection {
        args: Box<[Option<u32>]>,
        targs: Box<[u32]>,
        mask: u64,
        extra: Box<[u32]>,
    },
    /// Unresolved pending projection captured at selection time (e.g.
    /// `<?Y as Yokeable<'de>>::Output` when `?Y` is still open). Resolved once
    /// at [`super::body::Body::finish_closures`] via `normalize_keeping` under
    /// a rollback mark so its exact normalized `QDEPTH` slots survive even if
    /// the closure body unified its placeholder var before `?Y` resolved.
    PendingProj {
        def: u32,
        owner: u32,
        args: List,
        targs: Box<[(super::infer::T, u32)]>,
        depth: u32,
        mask: u64,
        extra: Box<[u32]>,
        resolved: Option<u32>,
    },
    Reference {
        slot: Option<u32>,
        referent: u32,
    },
    Applied {
        args: Box<[Option<u32>]>,
        targs: Box<[u32]>,
    },
    FnItem {
        sig: u32,
        args: Box<[Option<u32>]>,
        targs: Box<[u32]>,
    },
    Dynamic {
        region: Option<u32>,
        args: Box<[Option<u32>]>,
        targs: Box<[u32]>,
    },
    Tuple(Box<[u32]>),
    Elem(u32),
    Function {
        params: Box<[u32]>,
        result: u32,
    },
}

pub(super) const MODE_STRIP: u8 = 0;
pub(super) const MODE_ALLOW_PENDING: u8 = 1;
const MODE_RESTORE: u8 = 2;

/// Adds `slot` into a `(mask, extra)` slot set.
pub(super) fn record_slot(slot: u32, mask: &mut u64, extra: &mut Vec<u32>) {
    if slot < 64 {
        *mask |= 1u64 << slot;
    } else if !extra.contains(&slot) {
        extra.push(slot);
    }
}

/// Whether `slot` is allowed by a projection fallback `(mask, extra)` set.
fn slot_allowed(slot: u32, mask: u64, extra: &[u32]) -> bool {
    if slot < 64 {
        (mask >> slot) & 1 != 0
    } else {
        extra.contains(&slot)
    }
}

/// Maps a region list with `f`, allocating and interning only on the first
/// region that changes.
pub(super) fn map_region_list_cow(
    types: &mut Types,
    list: List,
    mut f: impl FnMut(Region) -> Region,
) -> List {
    let len = types.list(list).len();
    let mut out: Option<Vec<u32>> = None;
    for i in 0..len {
        let raw = types.list(list)[i];
        let r = Region::from_raw(raw);
        let mapped = f(r);
        if let Some(buf) = out.as_mut() {
            buf.push(mapped.raw());
        } else if mapped != r {
            let mut buf = Vec::with_capacity(len);
            buf.extend_from_slice(&types.list(list)[..i]);
            buf.push(mapped.raw());
            out = Some(buf);
        }
    }
    match out {
        Some(buf) => types.intern_list(&buf),
        None => list,
    }
}

/// Maps a type list with `f(index, ty)`, allocating and interning only on the
/// first element that changes.
fn map_ty_list_cow(
    types: &mut Types,
    list: List,
    mut f: impl FnMut(&mut Types, usize, TyId) -> TyId,
) -> List {
    let len = types.list(list).len();
    let mut out: Option<Vec<TyId>> = None;
    for i in 0..len {
        let item = types.list(list)[i];
        let mapped = f(types, i, item);
        if let Some(buf) = out.as_mut() {
            buf.push(mapped);
        } else if mapped != item {
            let mut buf = Vec::with_capacity(len);
            buf.extend_from_slice(&types.list(list)[..i]);
            buf.push(mapped);
            out = Some(buf);
        }
    }
    match out {
        Some(buf) => types.intern_list(&buf),
        None => list,
    }
}

impl SlotArena {
    pub(super) fn push(&mut self, node: SlotNode) -> u32 {
        if matches!(node, SlotNode::PendingProj { .. }) {
            self.has_pending = true;
        }
        let id = self.nodes.len() as u32;
        self.nodes.push(node);
        id
    }

    /// Interns a [`SlotNode`] subtree from canonical template `ty` at binder
    /// depth `depth`, memoized by `(ty, depth)`.
    pub(super) fn intern_ty(
        &mut self,
        types: &Types,
        ty: TyId,
        depth: u32,
        memo: &mut FxMap<(TyId, u32), u32>,
    ) -> u32 {
        if !has_local(types, ty) {
            return 0;
        }
        if let Some(&cached) = memo.get(&(ty, depth)) {
            return cached;
        }
        let region_slots = |list: List, d: u32| -> Box<[Option<u32>]> {
            types
                .list(list)
                .iter()
                .map(|&raw| local_slot(Region::from_raw(raw), d))
                .collect()
        };
        let out = match types.kind(ty) {
            TyKind::Projection { args, targs, .. } => {
                let (mut mask, mut extra) = (0u64, Vec::new());
                let arg_slots = region_slots(args, depth);
                for &slot in &arg_slots {
                    if let Some(s) = slot {
                        record_slot(s, &mut mask, &mut extra);
                    }
                }
                let roots: Vec<(TyId, u32)> =
                    types.list(targs).iter().map(|&t| (t, depth)).collect();
                visit_regions(types, &roots, true, false, &mut |r, d| {
                    if let Some(slot) = local_slot(r, d) {
                        record_slot(slot, &mut mask, &mut extra);
                    }
                    false
                });
                let targ_slots: Box<[u32]> = types
                    .list(targs)
                    .iter()
                    .map(|&t| self.intern_ty(types, t, depth, memo))
                    .collect();
                if mask == 0 && extra.is_empty() {
                    0
                } else {
                    self.push(SlotNode::Projection {
                        args: arg_slots,
                        targs: targ_slots,
                        mask,
                        extra: extra.into_boxed_slice(),
                    })
                }
            }
            TyKind::Reference {
                region, referent, ..
            } => {
                let slot = local_slot(region, depth);
                let ref_id = self.intern_ty(types, referent, depth, memo);
                if slot.is_none() && ref_id == 0 {
                    0
                } else {
                    self.push(SlotNode::Reference {
                        slot,
                        referent: ref_id,
                    })
                }
            }
            TyKind::Adt { args, targs, .. }
            | TyKind::Opaque { args, targs, .. }
            | TyKind::Closure { args, targs, .. } => {
                let args = region_slots(args, depth);
                let targs: Box<[u32]> = types
                    .list(targs)
                    .iter()
                    .map(|&t| self.intern_ty(types, t, depth, memo))
                    .collect();
                if args.iter().all(Option::is_none) && targs.iter().all(|&s| s == 0) {
                    0
                } else {
                    self.push(SlotNode::Applied { args, targs })
                }
            }
            TyKind::FnItem {
                sig, args, targs, ..
            } => {
                let args = if args != List::EMPTY && args != types.item_marker {
                    region_slots(args, depth)
                } else {
                    Box::new([])
                };
                let sig_id = self.intern_ty(types, sig, depth, memo);
                let targs: Box<[u32]> = types
                    .list(targs)
                    .iter()
                    .map(|&t| self.intern_ty(types, t, depth, memo))
                    .collect();
                if sig_id == 0 && args.iter().all(Option::is_none) && targs.iter().all(|&s| s == 0)
                {
                    0
                } else {
                    self.push(SlotNode::FnItem {
                        sig: sig_id,
                        args,
                        targs,
                    })
                }
            }
            TyKind::Dynamic {
                shape,
                args,
                targs,
                region,
            } => {
                let reg_slot = local_slot(region, depth);
                let inner = depth + types.object_level(types.list(shape));
                let args = region_slots(args, inner);
                let targs: Box<[u32]> = types
                    .list(targs)
                    .iter()
                    .map(|&t| self.intern_ty(types, t, inner, memo))
                    .collect();
                if reg_slot.is_none()
                    && args.iter().all(Option::is_none)
                    && targs.iter().all(|&s| s == 0)
                {
                    0
                } else {
                    self.push(SlotNode::Dynamic {
                        region: reg_slot,
                        args,
                        targs,
                    })
                }
            }
            TyKind::Tuple(items) => {
                let kids: Box<[u32]> = types
                    .list(items)
                    .iter()
                    .map(|&t| self.intern_ty(types, t, depth, memo))
                    .collect();
                if kids.iter().all(|&s| s == 0) {
                    0
                } else {
                    self.push(SlotNode::Tuple(kids))
                }
            }
            TyKind::Array { elem, .. }
            | TyKind::ArrayN { elem, .. }
            | TyKind::Slice(elem)
            | TyKind::Pointer { pointee: elem, .. }
            | TyKind::Pattern { base: elem, .. } => {
                let inner = self.intern_ty(types, elem, depth, memo);
                if inner == 0 {
                    0
                } else {
                    self.push(SlotNode::Elem(inner))
                }
            }
            TyKind::Function { params, result, .. } => {
                let ps: Box<[u32]> = types
                    .list(params)
                    .iter()
                    .map(|&t| self.intern_ty(types, t, depth + 1, memo))
                    .collect();
                let res = self.intern_ty(types, result, depth + 1, memo);
                if ps.iter().all(|&s| s == 0) && res == 0 {
                    0
                } else {
                    self.push(SlotNode::Function {
                        params: ps,
                        result: res,
                    })
                }
            }
            TyKind::Never
            | TyKind::Prim(_)
            | TyKind::Foreign { .. }
            | TyKind::Param { .. }
            | TyKind::ConstParam { .. }
            | TyKind::ConstValue { .. } => 0,
        };
        memo.insert((ty, depth), out);
        out
    }
}

/// Finalizes any `QDEPTH` regions in closure signature `sig` once against the
/// closure's retained [`SlotPolicy`], memoized by `(ty, slot_key, depth)`
/// and reusing unchanged interned lists without allocation.
pub(super) fn finalize_qdepth(
    types: &mut Types,
    sig: TyId,
    policy: &SlotPolicy,
    strip_result: bool,
    (param_annot, ret_annot): (u32, bool),
) -> TyId {
    if sig == crate::names::NONE || (!has_local(types, sig) && !policy.has_pending()) {
        return sig;
    }
    let mut memo = FxMap::default();
    match policy {
        SlotPolicy::None => {
            let empty = SlotArena::default();
            rewrite_slot_ty(types, sig, 0, 0, MODE_STRIP, &empty, &mut memo)
        }
        SlotPolicy::Template {
            arena,
            params: p_slots,
            result: r_slot,
        } => {
            let TyKind::Function {
                binders,
                is_unsafe,
                c_abi,
                params,
                result,
            } = types.kind(sig)
            else {
                return rewrite_slot_ty(types, sig, 0, 0, MODE_STRIP, arena, &mut memo);
            };
            let new_params = map_ty_list_cow(types, params, |types, i, item| {
                let slot = p_slots.get(i).copied().unwrap_or(0);
                let mode = if (param_annot >> i.min(31)) & 1 == 0 {
                    MODE_ALLOW_PENDING
                } else {
                    MODE_STRIP
                };
                rewrite_slot_ty(types, item, slot, 0, mode, arena, &mut memo)
            });
            let res_slot = if strip_result { 0 } else { *r_slot };
            let res_mode = if ret_annot {
                MODE_STRIP
            } else {
                MODE_ALLOW_PENDING
            };
            let new_result =
                rewrite_slot_ty(types, result, res_slot, 0, res_mode, arena, &mut memo);
            if new_params == params && new_result == result {
                return sig;
            }
            let ps: Vec<TyId> = types.list(new_params).to_vec();
            types.function_abi(binders, &ps, new_result, is_unsafe, c_abi)
        }
    }
}

fn apply_slot_region(r: Region, expected: Option<u32>, depth: u32, mode: u8) -> Region {
    if mode == MODE_RESTORE {
        return match expected {
            Some(slot) => Region::bound(QDEPTH + depth, slot),
            None if is_local(r) => Region::AUTOREF,
            None => r,
        };
    }
    if !is_local(r) {
        return r;
    }
    match (expected, local_slot(r, depth)) {
        (Some(want), Some(have)) if want == have => r,
        _ => Region::AUTOREF,
    }
}

fn keep_projected_region(r: Region, mask: u64, extra: &[u32], depth: u32) -> Region {
    if !is_local(r) {
        return r;
    }
    match local_slot(r, depth) {
        Some(slot) if slot_allowed(slot, mask, extra) => r,
        _ => Region::AUTOREF,
    }
}

fn rewrite_region_list_slots(
    types: &mut Types,
    args: List,
    expected: &[Option<u32>],
    depth: u32,
    mode: u8,
) -> List {
    if mode == MODE_RESTORE && args == List::EMPTY && !expected.is_empty() {
        let raws: Vec<u32> = expected
            .iter()
            .map(|&slot| match slot {
                Some(s) => Region::bound(QDEPTH + depth, s).raw(),
                None => Region::AUTOREF.raw(),
            })
            .collect();
        return types.intern_list(&raws);
    }
    let mut idx = 0usize;
    map_region_list_cow(types, args, |r| {
        let want = expected.get(idx).copied().flatten();
        idx += 1;
        apply_slot_region(r, want, depth, mode)
    })
}

fn rewrite_ty_list_slots(
    types: &mut Types,
    list: List,
    slots: &[u32],
    depth: u32,
    mode: u8,
    arena: &SlotArena,
    memo: &mut FxMap<(TyId, u32, u32), TyId>,
) -> List {
    map_ty_list_cow(types, list, |types, i, item| {
        let slot = slots.get(i).copied().unwrap_or(0);
        rewrite_slot_ty(types, item, slot, depth, mode, arena, memo)
    })
}

fn rewrite_ty_list_uniform(
    types: &mut Types,
    list: List,
    slot: u32,
    depth: u32,
    arena: &SlotArena,
    memo: &mut FxMap<(TyId, u32, u32), TyId>,
) -> List {
    map_ty_list_cow(types, list, |types, _, item| {
        rewrite_slot_ty(types, item, slot, depth, MODE_STRIP, arena, memo)
    })
}

/// Rewrites `ty` at binder depth `depth` according to `arena.nodes[slot_idx]`,
/// memoized by `(ty, slot_key, depth)` and copy-on-write over all interned
/// lists. `mode` is `MODE_STRIP` (never restore), `MODE_ALLOW_PENDING` (enter
/// `MODE_RESTORE` on resolved [`SlotNode::PendingProj`]), or `MODE_RESTORE`
/// (restore exact normalized `QDEPTH` slots inside a resolved pending
/// projection).
pub(super) fn rewrite_slot_ty(
    types: &mut Types,
    ty: TyId,
    slot_idx: u32,
    depth: u32,
    mode: u8,
    arena: &SlotArena,
    memo: &mut FxMap<(TyId, u32, u32), TyId>,
) -> TyId {
    if !types.has_regions(ty) && (slot_idx == 0 || mode == MODE_STRIP) {
        return ty;
    }
    let key = (slot_idx << 2) | u32::from(mode);
    if let Some(&cached) = memo.get(&(ty, key, depth)) {
        return cached;
    }
    let out = match &arena.nodes[slot_idx as usize] {
        SlotNode::None => rewrite_uniform(types, ty, 0, depth, arena, memo, |r, _| {
            if is_local(r) { Region::AUTOREF } else { r }
        }),
        SlotNode::PendingProj {
            mask,
            extra,
            resolved,
            ..
        } => match *resolved {
            Some(res_idx) => {
                let next_mode = if mode >= MODE_ALLOW_PENDING {
                    MODE_RESTORE
                } else {
                    MODE_STRIP
                };
                rewrite_slot_ty(types, ty, res_idx, depth, next_mode, arena, memo)
            }
            None => {
                let mask = *mask;
                let extra = extra.as_ref();
                rewrite_uniform(types, ty, slot_idx, depth, arena, memo, |r, d| {
                    keep_projected_region(r, mask, extra, d)
                })
            }
        },
        SlotNode::Projection {
            args: sa,
            targs: st,
            mask,
            extra,
        } => match types.kind(ty) {
            TyKind::Projection {
                def,
                owner,
                args,
                targs,
            } => {
                let args2 = rewrite_region_list_slots(types, args, sa, depth, mode);
                let targs2 = rewrite_ty_list_slots(types, targs, st, depth, mode, arena, memo);
                if args2 == args && targs2 == targs {
                    ty
                } else {
                    types.intern(TyKind::Projection {
                        def,
                        owner,
                        args: args2,
                        targs: targs2,
                    })
                }
            }
            _ => {
                let mask = *mask;
                let extra = extra.as_ref();
                rewrite_uniform(types, ty, slot_idx, depth, arena, memo, |r, d| {
                    keep_projected_region(r, mask, extra, d)
                })
            }
        },
        SlotNode::Reference { slot, referent } => match types.kind(ty) {
            TyKind::Reference {
                mutable,
                region,
                referent: inner,
            } => {
                let r2 = apply_slot_region(region, *slot, depth, mode);
                let inner2 = rewrite_slot_ty(types, inner, *referent, depth, mode, arena, memo);
                if r2 == region && inner2 == inner {
                    ty
                } else {
                    types.intern(TyKind::Reference {
                        mutable,
                        region: r2,
                        referent: inner2,
                    })
                }
            }
            _ => rewrite_slot_ty(types, ty, 0, depth, MODE_STRIP, arena, memo),
        },
        SlotNode::Applied {
            args: sa,
            targs: st,
        } => match types.kind(ty) {
            TyKind::Adt { def, args, targs } => {
                let args2 = rewrite_region_list_slots(types, args, sa, depth, mode);
                let targs2 = rewrite_ty_list_slots(types, targs, st, depth, mode, arena, memo);
                if args2 == args && targs2 == targs {
                    ty
                } else {
                    types.intern(TyKind::Adt {
                        def,
                        args: args2,
                        targs: targs2,
                    })
                }
            }
            TyKind::Opaque { id, args, targs } => {
                let args2 = rewrite_region_list_slots(types, args, sa, depth, mode);
                let targs2 = rewrite_ty_list_slots(types, targs, st, depth, mode, arena, memo);
                if args2 == args && targs2 == targs {
                    ty
                } else {
                    types.intern(TyKind::Opaque {
                        id,
                        args: args2,
                        targs: targs2,
                    })
                }
            }
            TyKind::Closure { id, args, targs } => {
                let args2 = rewrite_region_list_slots(types, args, sa, depth, mode);
                let targs2 = rewrite_ty_list_slots(types, targs, st, depth, mode, arena, memo);
                if args2 == args && targs2 == targs {
                    ty
                } else {
                    types.intern(TyKind::Closure {
                        id,
                        args: args2,
                        targs: targs2,
                    })
                }
            }
            _ => rewrite_slot_ty(types, ty, 0, depth, MODE_STRIP, arena, memo),
        },
        SlotNode::FnItem {
            sig: ss,
            args: sa,
            targs: st,
        } => match types.kind(ty) {
            TyKind::FnItem {
                def,
                sig,
                args,
                targs,
            } => {
                let args2 = if args != List::EMPTY && args != types.item_marker {
                    rewrite_region_list_slots(types, args, sa, depth, mode)
                } else {
                    args
                };
                let sig2 = rewrite_slot_ty(types, sig, *ss, depth, mode, arena, memo);
                let targs2 = rewrite_ty_list_slots(types, targs, st, depth, mode, arena, memo);
                if args2 == args && sig2 == sig && targs2 == targs {
                    ty
                } else {
                    types.intern(TyKind::FnItem {
                        def,
                        sig: sig2,
                        args: args2,
                        targs: targs2,
                    })
                }
            }
            _ => rewrite_slot_ty(types, ty, 0, depth, MODE_STRIP, arena, memo),
        },
        SlotNode::Dynamic {
            region: sr,
            args: sa,
            targs: st,
        } => match types.kind(ty) {
            TyKind::Dynamic {
                shape,
                args,
                targs,
                region,
            } => {
                let r2 = apply_slot_region(region, *sr, depth, mode);
                let inner = depth + types.object_level(types.list(shape));
                let args2 = rewrite_region_list_slots(types, args, sa, inner, mode);
                let targs2 = rewrite_ty_list_slots(types, targs, st, inner, mode, arena, memo);
                if r2 == region && args2 == args && targs2 == targs {
                    ty
                } else {
                    types.intern(TyKind::Dynamic {
                        shape,
                        args: args2,
                        targs: targs2,
                        region: r2,
                    })
                }
            }
            _ => rewrite_slot_ty(types, ty, 0, depth, MODE_STRIP, arena, memo),
        },
        SlotNode::Tuple(kids) => match types.kind(ty) {
            TyKind::Tuple(items) => {
                let items2 = rewrite_ty_list_slots(types, items, kids, depth, mode, arena, memo);
                if items2 == items {
                    ty
                } else {
                    let slice: Vec<TyId> = types.list(items2).to_vec();
                    types.tuple(&slice)
                }
            }
            _ => rewrite_slot_ty(types, ty, 0, depth, MODE_STRIP, arena, memo),
        },
        SlotNode::Elem(kid) => rewrite_elem(types, ty, *kid, depth, mode, arena, memo),
        SlotNode::Function {
            params: sp,
            result: sr,
        } => match types.kind(ty) {
            TyKind::Function {
                binders,
                is_unsafe,
                c_abi,
                params,
                result,
            } => {
                let ps2 = rewrite_ty_list_slots(types, params, sp, depth + 1, mode, arena, memo);
                let res2 = rewrite_slot_ty(types, result, *sr, depth + 1, mode, arena, memo);
                if ps2 == params && res2 == result {
                    ty
                } else {
                    let ps: Vec<TyId> = types.list(ps2).to_vec();
                    types.function_abi(binders, &ps, res2, is_unsafe, c_abi)
                }
            }
            _ => rewrite_slot_ty(types, ty, 0, depth, MODE_STRIP, arena, memo),
        },
    };
    memo.insert((ty, key, depth), out);
    out
}

fn rewrite_elem(
    types: &mut Types,
    ty: TyId,
    kid: u32,
    depth: u32,
    mode: u8,
    arena: &SlotArena,
    memo: &mut FxMap<(TyId, u32, u32), TyId>,
) -> TyId {
    match types.kind(ty) {
        TyKind::Array {
            elem,
            len_lo,
            len_hi,
        } => {
            let e2 = rewrite_slot_ty(types, elem, kid, depth, mode, arena, memo);
            if e2 == elem {
                ty
            } else {
                types.intern(TyKind::Array {
                    elem: e2,
                    len_lo,
                    len_hi,
                })
            }
        }
        TyKind::ArrayN { elem, len } => {
            let e2 = rewrite_slot_ty(types, elem, kid, depth, mode, arena, memo);
            if e2 == elem {
                ty
            } else {
                types.array_of(e2, len)
            }
        }
        TyKind::Slice(elem) => {
            let e2 = rewrite_slot_ty(types, elem, kid, depth, mode, arena, memo);
            if e2 == elem {
                ty
            } else {
                types.intern(TyKind::Slice(e2))
            }
        }
        TyKind::Pointer { mutable, pointee } => {
            let p2 = rewrite_slot_ty(types, pointee, kid, depth, mode, arena, memo);
            if p2 == pointee {
                ty
            } else {
                types.intern(TyKind::Pointer {
                    mutable,
                    pointee: p2,
                })
            }
        }
        TyKind::Pattern { base, pat } => {
            let b2 = rewrite_slot_ty(types, base, kid, depth, mode, arena, memo);
            if b2 == base {
                ty
            } else {
                types.intern(TyKind::Pattern { base: b2, pat })
            }
        }
        _ => rewrite_slot_ty(types, ty, 0, depth, MODE_STRIP, arena, memo),
    }
}

/// Uniform region-policy rewrite (used by [`SlotNode::None`] and projection
/// fallbacks), handling all type kinds with memoization and copy-on-write
/// list reuse.
fn rewrite_uniform(
    types: &mut Types,
    ty: TyId,
    slot_idx: u32,
    depth: u32,
    arena: &SlotArena,
    memo: &mut FxMap<(TyId, u32, u32), TyId>,
    map_r: impl Fn(Region, u32) -> Region,
) -> TyId {
    match types.kind(ty) {
        TyKind::Reference {
            mutable,
            region,
            referent,
        } => {
            let r2 = map_r(region, depth);
            let ref2 = rewrite_slot_ty(types, referent, slot_idx, depth, MODE_STRIP, arena, memo);
            if r2 == region && ref2 == referent {
                ty
            } else {
                types.intern(TyKind::Reference {
                    mutable,
                    region: r2,
                    referent: ref2,
                })
            }
        }
        TyKind::Adt { def, args, targs } => {
            let args2 = map_region_list_cow(types, args, |r| map_r(r, depth));
            let targs2 = rewrite_ty_list_uniform(types, targs, slot_idx, depth, arena, memo);
            if args2 == args && targs2 == targs {
                ty
            } else {
                types.intern(TyKind::Adt {
                    def,
                    args: args2,
                    targs: targs2,
                })
            }
        }
        TyKind::Projection {
            def,
            owner,
            args,
            targs,
        } => {
            let args2 = map_region_list_cow(types, args, |r| map_r(r, depth));
            let targs2 = rewrite_ty_list_uniform(types, targs, slot_idx, depth, arena, memo);
            if args2 == args && targs2 == targs {
                ty
            } else {
                types.intern(TyKind::Projection {
                    def,
                    owner,
                    args: args2,
                    targs: targs2,
                })
            }
        }
        TyKind::Opaque { id, args, targs } => {
            let args2 = map_region_list_cow(types, args, |r| map_r(r, depth));
            let targs2 = rewrite_ty_list_uniform(types, targs, slot_idx, depth, arena, memo);
            if args2 == args && targs2 == targs {
                ty
            } else {
                types.intern(TyKind::Opaque {
                    id,
                    args: args2,
                    targs: targs2,
                })
            }
        }
        TyKind::Closure { id, args, targs } => {
            let args2 = map_region_list_cow(types, args, |r| map_r(r, depth));
            let targs2 = rewrite_ty_list_uniform(types, targs, slot_idx, depth, arena, memo);
            if args2 == args && targs2 == targs {
                ty
            } else {
                types.intern(TyKind::Closure {
                    id,
                    args: args2,
                    targs: targs2,
                })
            }
        }
        TyKind::FnItem {
            def,
            sig,
            args,
            targs,
        } => {
            let args2 = if args != List::EMPTY && args != types.item_marker {
                map_region_list_cow(types, args, |r| map_r(r, depth))
            } else {
                args
            };
            let sig2 = rewrite_slot_ty(types, sig, slot_idx, depth, MODE_STRIP, arena, memo);
            let targs2 = rewrite_ty_list_uniform(types, targs, slot_idx, depth, arena, memo);
            if args2 == args && sig2 == sig && targs2 == targs {
                ty
            } else {
                types.intern(TyKind::FnItem {
                    def,
                    sig: sig2,
                    args: args2,
                    targs: targs2,
                })
            }
        }
        TyKind::Dynamic {
            shape,
            args,
            targs,
            region,
        } => {
            let r2 = map_r(region, depth);
            let inner = depth + types.object_level(types.list(shape));
            let args2 = map_region_list_cow(types, args, |r| map_r(r, inner));
            let targs2 = rewrite_ty_list_uniform(types, targs, slot_idx, inner, arena, memo);
            if r2 == region && args2 == args && targs2 == targs {
                ty
            } else {
                types.intern(TyKind::Dynamic {
                    shape,
                    args: args2,
                    targs: targs2,
                    region: r2,
                })
            }
        }
        TyKind::Tuple(items) => {
            let items2 = rewrite_ty_list_uniform(types, items, slot_idx, depth, arena, memo);
            if items2 == items {
                ty
            } else {
                let slice: Vec<TyId> = types.list(items2).to_vec();
                types.tuple(&slice)
            }
        }
        TyKind::Function {
            binders,
            is_unsafe,
            c_abi,
            params,
            result,
        } => {
            let ps2 = rewrite_ty_list_uniform(types, params, slot_idx, depth + 1, arena, memo);
            let res2 = rewrite_slot_ty(types, result, slot_idx, depth + 1, MODE_STRIP, arena, memo);
            if ps2 == params && res2 == result {
                ty
            } else {
                let ps: Vec<TyId> = types.list(ps2).to_vec();
                types.function_abi(binders, &ps, res2, is_unsafe, c_abi)
            }
        }
        TyKind::Array { .. }
        | TyKind::ArrayN { .. }
        | TyKind::Slice(_)
        | TyKind::Pointer { .. }
        | TyKind::Pattern { .. } => {
            rewrite_elem(types, ty, slot_idx, depth, MODE_STRIP, arena, memo)
        }
        TyKind::Never
        | TyKind::Prim(_)
        | TyKind::Foreign { .. }
        | TyKind::Param { .. }
        | TyKind::ConstParam { .. }
        | TyKind::ConstValue { .. } => ty,
    }
}
