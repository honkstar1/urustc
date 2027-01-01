//! Types with their lifetimes erased or moved between binders, and templates
//! matched and compared with types up to lifetimes.

use super::ty::{Binders, List, Region, TyId, TyKind, Types};
use crate::names::{FxMap, FxSet, NONE};
use crate::short::Short;

/// `ty` with every region outside its own function binders `'static`
/// and every binder count zero: the identity proofs compare.
pub(super) fn erase_outer(
    types: &mut Types,
    ty: TyId,
    depth: u32,
    memo: &mut FxMap<(TyId, u32), TyId>,
) -> TyId {
    let erase = |r: Region, depth: u32| match r.as_bound() {
        Some((d, _)) if d < depth => r,
        _ => Region::STATIC,
    };
    map_outer::<false, false>(types, ty, depth, &erase, memo)
}

/// [`erase_outer`] also erasing the regions of projections (a use's
/// replayed goal matches its assumptions up to regions).
pub(super) fn erase_deep(types: &mut Types, ty: TyId, memo: &mut FxMap<(TyId, u32), TyId>) -> TyId {
    let erase = |r: Region, depth: u32| match r.as_bound() {
        Some((d, _)) if d < depth => r,
        _ => Region::STATIC,
    };
    map_outer::<false, true>(types, ty, 0, &erase, memo)
}

/// `ty` (a part `amount` function binders down) as a part of the
/// binders' parent: regions bound outside them shift out (none bound by
/// them may remain); binder counts are zero.
pub(super) fn shift_out(types: &mut Types, ty: TyId, amount: u32) -> TyId {
    let shift = |r: Region, depth: u32| match r.as_bound() {
        Some((d, k)) if d >= depth + amount => Region::bound(d - amount, k),
        _ => r,
    };
    // A projection's arguments are shifted too (`fn(<<T as A<'a>>::Out
    // as A<'a>>::Out)` kept `'a` under the pointer in its `Self`).
    map_outer::<false, true>(types, ty, 0, &shift, &mut FxMap::default())
}

/// [`shift_out`] keeping the binder counts: the semantic view's goal of
/// a part below function binders (`callable-predicate-captured-outer`).
pub(super) fn shift_out_kept(types: &mut Types, ty: TyId, amount: u32) -> TyId {
    let shift = |r: Region, depth: u32| match r.as_bound() {
        Some((d, k)) if d >= depth + amount => Region::bound(d - amount, k),
        _ => r,
    };
    map_outer::<true, false>(types, ty, 0, &shift, &mut FxMap::default())
}

/// [`shift_out`] of a part one binder down, keeping the binder counts
/// and shifting a projection's arguments: a written type as its parent
/// writes it.
pub(super) fn shift_out_whole(types: &mut Types, ty: TyId) -> TyId {
    let shift = |r: Region, depth: u32| match r.as_bound() {
        Some((d, k)) if d > depth => Region::bound(d - 1, k),
        _ => r,
    };
    map_outer::<true, true>(types, ty, 0, &shift, &mut FxMap::default())
}

/// `ty` with each region `r` (`depth` binders down) replaced by
/// `map(r, depth)` and every binder count zero, unless `KEEP`.
pub(super) fn map_outer<const KEEP: bool, const DEEP: bool>(
    types: &mut Types,
    ty: TyId,
    depth: u32,
    map: &impl Fn(Region, u32) -> Region,
    memo: &mut FxMap<(TyId, u32), TyId>,
) -> TyId {
    if !types.has_regions(ty) {
        return ty;
    }
    if let Some(&done) = memo.get(&(ty, depth)) {
        return done;
    }
    let region = |r: Region| map(r, depth);
    let raws = |types: &mut Types, list: List| -> List {
        let items: Vec<u32> = types
            .list(list)
            .iter()
            .map(|&raw| region(Region::from_raw(raw)).raw())
            .collect();
        types.intern_list(&items)
    };
    let kind = match types.kind(ty) {
        TyKind::Tuple(items) => {
            let items: Vec<TyId> = types.list(items).to_vec();
            let mut items: Vec<TyId> = items
                .into_iter()
                .rev()
                .map(|t| map_outer::<KEEP, DEEP>(types, t, depth, map, memo))
                .collect();
            items.reverse();
            TyKind::Tuple(types.intern_list(&items))
        }
        TyKind::Array {
            elem,
            len_lo,
            len_hi,
        } => TyKind::Array {
            elem: map_outer::<KEEP, DEEP>(types, elem, depth, map, memo),
            len_lo,
            len_hi,
        },
        TyKind::ArrayN { elem, len } => TyKind::ArrayN {
            elem: map_outer::<KEEP, DEEP>(types, elem, depth, map, memo),
            len,
        },
        TyKind::Slice(elem) => {
            TyKind::Slice(map_outer::<KEEP, DEEP>(types, elem, depth, map, memo))
        }
        TyKind::Pattern { base, pat } => TyKind::Pattern {
            base: map_outer::<KEEP, DEEP>(types, base, depth, map, memo),
            pat,
        },
        TyKind::Pointer { mutable, pointee } => TyKind::Pointer {
            mutable,
            pointee: map_outer::<KEEP, DEEP>(types, pointee, depth, map, memo),
        },
        TyKind::Reference {
            mutable,
            region: r,
            referent,
        } => TyKind::Reference {
            mutable,
            region: region(r),
            referent: map_outer::<KEEP, DEEP>(types, referent, depth, map, memo),
        },
        TyKind::Function {
            binders,
            is_unsafe,
            c_abi,
            params,
            result,
        } => {
            let items: Vec<TyId> = types.list(params).to_vec();
            let items: Vec<TyId> = items
                .into_iter()
                .map(|t| map_outer::<KEEP, DEEP>(types, t, depth + 1, map, memo))
                .collect();
            TyKind::Function {
                binders: if KEEP { binders } else { Binders::NONE },
                is_unsafe,
                c_abi,
                params: types.intern_list(&items),
                result: map_outer::<KEEP, DEEP>(types, result, depth + 1, map, memo),
            }
        }
        TyKind::FnItem {
            def, sig, targs, ..
        } => {
            let items: Vec<TyId> = types.list(targs).to_vec();
            let items: Vec<TyId> = items
                .into_iter()
                .map(|t| map_outer::<KEEP, DEEP>(types, t, depth, map, memo))
                .collect();
            TyKind::FnItem {
                def,
                sig: map_outer::<KEEP, DEEP>(types, sig, depth, map, memo),
                args: List::EMPTY,
                targs: types.intern_list(&items),
            }
        }
        TyKind::Adt { def, args, targs } => {
            let items: Vec<TyId> = types.list(targs).to_vec();
            let items: Vec<TyId> = items
                .into_iter()
                .map(|t| map_outer::<KEEP, DEEP>(types, t, depth, map, memo))
                .collect();
            TyKind::Adt {
                def,
                args: raws(types, args),
                targs: types.intern_list(&items),
            }
        }
        TyKind::Projection {
            def,
            owner,
            args,
            targs,
        } if DEEP => {
            let items: Vec<TyId> = types.list(targs).to_vec();
            let items: Vec<TyId> = items
                .into_iter()
                .map(|t| map_outer::<KEEP, DEEP>(types, t, depth, map, memo))
                .collect();
            TyKind::Projection {
                def,
                owner,
                args: raws(types, args),
                targs: types.intern_list(&items),
            }
        }
        // An opaque application's captured regions (the subject of a
        // quantified opaque bound sits under its binder).
        TyKind::Opaque { id, args, targs } if DEEP => {
            let items: Vec<TyId> = types.list(targs).to_vec();
            let items: Vec<TyId> = items
                .into_iter()
                .map(|t| map_outer::<KEEP, DEEP>(types, t, depth, map, memo))
                .collect();
            TyKind::Opaque {
                id,
                args: raws(types, args),
                targs: types.intern_list(&items),
            }
        }
        // A closure names its environment's regions where a use's slots or
        // marks do (`Vec<F>: FromIterator<F>` of an async closure's
        // futures `F`, [`super::useneeds`]), as an aggregate its
        // lifetimes.
        TyKind::Closure { id, args, targs } => {
            let items: Vec<TyId> = types.list(targs).to_vec();
            let items: Vec<TyId> = items
                .into_iter()
                .map(|t| map_outer::<KEEP, DEEP>(types, t, depth, map, memo))
                .collect();
            TyKind::Closure {
                id,
                args: raws(types, args),
                targs: types.intern_list(&items),
            }
        }
        // An object's bound as an aggregate's lifetime, its arguments
        // under its binder (`impl B for dyn A`'s `'static` matches a
        // use's `dyn A + 'a` up to regions, which then relate).
        TyKind::Dynamic {
            shape,
            args,
            targs,
            region: r,
        } => {
            let inner = depth + types.object_level(types.list(shape));
            let raws: Vec<u32> = types
                .list(args)
                .iter()
                .map(|&raw| map(Region::from_raw(raw), inner).raw())
                .collect();
            let items: Vec<TyId> = types.list(targs).to_vec();
            let items: Vec<TyId> = items
                .into_iter()
                .map(|t| map_outer::<KEEP, DEEP>(types, t, inner, map, memo))
                .collect();
            TyKind::Dynamic {
                shape,
                args: types.intern_list(&raws),
                targs: types.intern_list(&items),
                region: region(r),
            }
        }
        // A family application's own arguments are mapped as an
        // aggregate's are (`P::Searcher<'b>: ReverseSearcher<'b>`
        // matches `P::Searcher<'a>` up to regions); the trait part is
        // mapped only when `DEEP`.
        TyKind::Projection {
            def,
            owner,
            args,
            targs,
        } if types.family_counts(def) != (0, 0) => {
            let (r, p) = types.family_split(def, args, targs);
            let regions: Vec<u32> = types.list(args).to_vec();
            let regions: Vec<u32> = regions
                .into_iter()
                .enumerate()
                .map(|(i, raw)| {
                    if i < r {
                        raw
                    } else {
                        region(Region::from_raw(raw)).raw()
                    }
                })
                .collect();
            let items: Vec<TyId> = types.list(targs).to_vec();
            let items: Vec<TyId> = items
                .into_iter()
                .enumerate()
                .map(|(i, t)| {
                    if i < p {
                        t
                    } else {
                        map_outer::<KEEP, DEEP>(types, t, depth, map, memo)
                    }
                })
                .collect();
            TyKind::Projection {
                def,
                owner,
                args: types.intern_list(&regions),
                targs: types.intern_list(&items),
            }
        }
        _ => return ty,
    };
    let out = types.intern(kind);
    memo.insert((ty, depth), out);
    out
}

/// Whether `ty` names a region bound by one of the `binders` function
/// binders enclosing it.
pub(super) fn escapes(types: &Types, ty: TyId, binders: u32) -> bool {
    escapes_in::<false>(types, ty, binders)
}

/// [`escapes`], projections' arguments included.
pub(super) fn escapes_deep(types: &Types, ty: TyId, binders: u32) -> bool {
    escapes_in::<true>(types, ty, binders)
}

/// [`escapes`], looking into projections' arguments too when `DEEP`: a
/// use's goal under a pointer whose `Self` is a projection naming the
/// pointer's region is not checked ([`Cx::use_holds_under`]; a matched
/// template's projections name their declaration's own lifetimes,
/// which [`escapes`] does not count).
pub(super) fn escapes_in<const DEEP: bool>(types: &Types, ty: TyId, binders: u32) -> bool {
    let mut stack = Short::<_, 16>::of(&[(ty, 0u32)], (ty, 0u32));
    while let Some((ty, depth)) = stack.pop() {
        if !types.has_regions(ty) {
            continue;
        }
        let escapes = |r: Region| {
            r.as_bound()
                .is_some_and(|(d, _)| d >= depth && d - depth < binders)
        };
        match types.kind(ty) {
            TyKind::Tuple(items) => stack.extend(types.list(items).iter().map(|&t| (t, depth))),
            TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } | TyKind::Slice(elem) => {
                stack.push((elem, depth))
            }
            TyKind::Pointer { pointee, .. } => stack.push((pointee, depth)),
            TyKind::Reference {
                region, referent, ..
            } => {
                if escapes(region) {
                    return true;
                }
                stack.push((referent, depth));
            }
            TyKind::Function { params, result, .. } => {
                stack.extend(types.list(params).iter().map(|&t| (t, depth + 1)));
                stack.push((result, depth + 1));
            }
            TyKind::FnItem { sig, targs, .. } => {
                stack.push((sig, depth));
                stack.extend(types.list(targs).iter().map(|&t| (t, depth)));
            }
            TyKind::Adt { args, targs, .. } => {
                if types
                    .list(args)
                    .iter()
                    .any(|&raw| escapes(Region::from_raw(raw)))
                {
                    return true;
                }
                stack.extend(types.list(targs).iter().map(|&t| (t, depth)));
            }
            TyKind::Dynamic {
                shape,
                args,
                targs,
                region,
            } => {
                let inner = depth + types.object_level(types.list(shape));
                let own = |r: Region| {
                    r.as_bound()
                        .is_some_and(|(d, _)| d >= inner && d - inner < binders)
                };
                if escapes(region)
                    || (types.list(args).iter()).any(|&raw| own(Region::from_raw(raw)))
                {
                    return true;
                }
                stack.extend(types.list(targs).iter().map(|&t| (t, inner)));
            }
            TyKind::Projection { args, targs, .. } if DEEP => {
                if types
                    .list(args)
                    .iter()
                    .any(|&raw| escapes(Region::from_raw(raw)))
                {
                    return true;
                }
                stack.extend(types.list(targs).iter().map(|&t| (t, depth)));
            }
            _ => {}
        }
    }
    false
}

/// Whether `a` and `b` (equal up to regions) apply one family to
/// different own arguments somewhere.
pub(super) fn family_arguments_differ(types: &Types, a: TyId, b: TyId) -> bool {
    let mut stack = Short::<_, 16>::of(&[(a, b)], (a, b));
    while let Some((a, b)) = stack.pop() {
        if a == b || !types.has_projections(a) {
            continue;
        }
        let mut both = |x: List, y: List, from: usize| {
            stack.extend(
                types
                    .list(x)
                    .iter()
                    .zip(types.list(y))
                    .skip(from)
                    .map(|(&p, &q)| (p, q)),
            );
        };
        match (types.kind(a), types.kind(b)) {
            (
                TyKind::Projection {
                    def,
                    args: r,
                    targs: x,
                    ..
                },
                TyKind::Projection {
                    def: e,
                    args: s,
                    targs: y,
                    ..
                },
            ) if def == e => {
                let (nr, np) = types.family_split(def, r, x);
                if types.list(r)[nr.min(types.list(r).len())..]
                    != types.list(s)[nr.min(types.list(s).len())..]
                {
                    return true;
                }
                // The trait part's projections, then the family's own
                // arguments as they are.
                both(x, y, 0);
                let own = types.list(x).iter().zip(types.list(y)).skip(np);
                if own.clone().any(|(p, q)| p != q) {
                    return true;
                }
            }
            (TyKind::Adt { targs: x, .. }, TyKind::Adt { targs: y, .. })
            | (TyKind::Tuple(x), TyKind::Tuple(y)) => both(x, y, 0),
            (TyKind::Reference { referent: x, .. }, TyKind::Reference { referent: y, .. })
            | (TyKind::Pointer { pointee: x, .. }, TyKind::Pointer { pointee: y, .. })
            | (TyKind::Slice(x), TyKind::Slice(y))
            | (TyKind::Array { elem: x, .. }, TyKind::Array { elem: y, .. }) => stack.push((x, y)),
            _ => {}
        }
    }
    false
}

/// Matches `template` (over the parameters `params`, binding `out` by
/// ordinal) against `ty`, both with outer regions erased.
pub(super) fn match_erased(
    types: &mut Types,
    template: TyId,
    ty: TyId,
    params: &[u32],
    out: &mut [TyId],
) -> bool {
    match_erased_in(types, template, ty, params, out, None)
}

/// [`match_erased`] that sets aside, with `aside`, each projection part of
/// `template` over the parameters meeting another type than an application
/// of its item, for the caller to normalize once the rest binds them
/// (release repair, repair review: `impl<'de, A: Seq<'de>> Convert<'de,
/// W2<A::Error>> for D<A>` proves `D<S>: Convert<'static, W2<u16>>`
/// `rv_h04`).
pub(super) fn match_erased_in(
    types: &mut Types,
    template: TyId,
    ty: TyId,
    params: &[u32],
    out: &mut [TyId],
    mut aside: Option<&mut Vec<(TyId, TyId)>>,
) -> bool {
    let mut pairs = Short::<_, 16>::of(&[(template, ty)], (template, ty));
    while let Some((a, b)) = pairs.pop() {
        if a == b && !types.has_params(a) {
            continue;
        }
        match (types.kind(a), types.kind(b)) {
            (TyKind::Param { def, index } | TyKind::ConstParam { def, index, .. }, _)
                if params.contains(&def) =>
            {
                // Outer regions are erased: any bound one is captured.
                if escapes(types, b, u32::MAX) {
                    return false;
                }
                let slot = &mut out[index as usize];
                if *slot == NONE {
                    *slot = b;
                } else if *slot != b {
                    return false;
                }
            }
            (
                TyKind::Adt {
                    def: d,
                    args: r,
                    targs: x,
                },
                TyKind::Adt {
                    def: e,
                    args: s,
                    targs: y,
                },
            ) if d == e => {
                // (A struct expression's type lists no lifetimes, which
                // are erased here.)
                let erased = |r: List| {
                    let mut regions = types.list(r).iter();
                    regions.all(|&r| r == Region::STATIC.raw())
                };
                if r != s && !(types.list(s).is_empty() && erased(r)) {
                    return false;
                }
                pairs.extend(
                    types
                        .list(x)
                        .iter()
                        .copied()
                        .zip(types.list(y).iter().copied()),
                );
            }
            (TyKind::Tuple(x), TyKind::Tuple(y)) if types.list(x).len() == types.list(y).len() => {
                pairs.extend(
                    types
                        .list(x)
                        .iter()
                        .copied()
                        .zip(types.list(y).iter().copied()),
                );
            }
            (
                TyKind::Reference {
                    mutable: m,
                    region: r,
                    referent: x,
                },
                TyKind::Reference {
                    mutable: n,
                    region: s,
                    referent: y,
                },
            ) if m == n && r == s => pairs.push((x, y)),
            (
                TyKind::Pointer {
                    mutable: m,
                    pointee: x,
                },
                TyKind::Pointer {
                    mutable: n,
                    pointee: y,
                },
            ) if m == n => {
                pairs.push((x, y));
            }
            (TyKind::Slice(x), TyKind::Slice(y)) => pairs.push((x, y)),
            // A header projection over the impl's parameters matches a
            // rigid one of the same item (tinyvec's `impl<A: Array>
            // Borrow<[A::Item]> for ArrayVec<A>` for its `BorrowMut`
            // impl's supertrait).
            (
                TyKind::Projection {
                    def: d,
                    owner: o,
                    args: r,
                    targs: x,
                },
                TyKind::Projection {
                    def: e,
                    owner: p,
                    args: s,
                    targs: y,
                },
            ) if d == e
                && o == p
                && types.list(r) == types.list(s)
                && types.list(x).len() == types.list(y).len() =>
            {
                pairs.extend(
                    types
                        .list(x)
                        .iter()
                        .copied()
                        .zip(types.list(y).iter().copied()),
                );
            }
            (
                TyKind::Array {
                    elem: x,
                    len_lo: l,
                    len_hi: h,
                },
                TyKind::Array {
                    elem: y,
                    len_lo: m,
                    len_hi: i,
                },
            ) if (l, h) == (m, i) => {
                pairs.push((x, y));
            }
            (
                TyKind::ArrayN { elem: x, len },
                TyKind::Array {
                    elem: y,
                    len_lo,
                    len_hi,
                },
            ) => {
                let n = u128::from(len_lo) | u128::from(len_hi) << 32;
                let value = types.const_value(super::ty::USIZE, n);
                pairs.push((x, y));
                pairs.push((len, value));
            }
            (TyKind::ArrayN { elem: x, len: n }, TyKind::ArrayN { elem: y, len: m }) => {
                pairs.push((x, y));
                pairs.push((n, m));
            }
            (
                TyKind::Function {
                    is_unsafe: u,
                    c_abi: c,
                    params: x,
                    result: r,
                    ..
                },
                TyKind::Function {
                    is_unsafe: v,
                    c_abi: d,
                    params: y,
                    result: q,
                    ..
                },
            ) if (u, c) == (v, d) && types.list(x).len() == types.list(y).len() => {
                pairs.extend(
                    types
                        .list(x)
                        .iter()
                        .copied()
                        .zip(types.list(y).iter().copied()),
                );
                pairs.push((r, q));
            }
            // An object by its traits, their arguments and what it equates
            // (`impl<F: Fn() -> R, R> Build<dyn Fn() -> R> for F`).
            (
                TyKind::Dynamic {
                    shape: d,
                    args: r,
                    targs: x,
                    region: l,
                },
                TyKind::Dynamic {
                    shape: e,
                    args: s,
                    targs: y,
                    region: m,
                },
            ) if types.list(d) == types.list(e)
                && types.list(r) == types.list(s)
                && l == m
                && types.list(x).len() == types.list(y).len() =>
            {
                pairs.extend(
                    types
                        .list(x)
                        .iter()
                        .copied()
                        .zip(types.list(y).iter().copied()),
                );
            }
            (TyKind::Projection { .. }, _) if types.has_params(a) && aside.is_some() => {
                if let Some(list) = aside.as_mut() {
                    list.push((a, b));
                }
            }
            _ => {
                if a != b {
                    return false;
                }
            }
        }
    }
    true
}

/// How many function binders deeper goal region arguments `goal` sit
/// than an assumption's `assumed` (the same bound regions shifted), if one
/// tells.
pub(super) fn binder_shift(types: &Types, assumed: List, goal: List) -> Option<u32> {
    let pairs = types.list(assumed).iter().zip(types.list(goal));
    for (&a, &g) in pairs {
        if let (Some((d, i)), Some((e, j))) = (
            Region::from_raw(a).as_bound(),
            Region::from_raw(g).as_bound(),
        ) && i == j
            && e >= d
        {
            return Some(e - d);
        }
    }
    None
}

/// Whether where-clause template type `t` (over an impl's type
/// parameters, `known` by ordinal, and its lifetimes `bound(0, k)`) is
/// assumption type `a` but for regions, appending each impl lifetime's
/// index paired with the assumption's region. Interns nothing.
pub(super) fn template_pairs(
    types: &Types,
    t: TyId,
    a: TyId,
    known: &[TyId],
    out: &mut Vec<(u32, Region)>,
) -> bool {
    let mut stack = vec![(t, a)];
    let lifetimes = |r: Region, s: Region, out: &mut Vec<(u32, Region)>| {
        if let Some((0, k)) = r.as_bound() {
            out.push((k, s));
        }
    };
    while let Some((t, a)) = stack.pop() {
        match (types.kind(t), types.kind(a)) {
            (TyKind::Param { index, .. }, _) => match known.get(index as usize) {
                Some(&k) if same_erased(types, k, a) => {}
                _ => return false,
            },
            (
                TyKind::Reference {
                    mutable: m,
                    region: r,
                    referent: x,
                },
                TyKind::Reference {
                    mutable: n,
                    region: s,
                    referent: y,
                },
            ) if m == n => {
                lifetimes(r, s, out);
                stack.push((x, y));
            }
            (
                TyKind::Adt {
                    def: d,
                    args: r,
                    targs: x,
                },
                TyKind::Adt {
                    def: e,
                    args: s,
                    targs: y,
                },
            ) if d == e && types.list(x).len() == types.list(y).len() => {
                for (&p, &q) in types.list(r).iter().zip(types.list(s)) {
                    lifetimes(Region::from_raw(p), Region::from_raw(q), out);
                }
                stack.extend(
                    types
                        .list(x)
                        .iter()
                        .zip(types.list(y))
                        .map(|(&p, &q)| (p, q)),
                );
            }
            (TyKind::Tuple(x), TyKind::Tuple(y)) if types.list(x).len() == types.list(y).len() => {
                stack.extend(
                    types
                        .list(x)
                        .iter()
                        .zip(types.list(y))
                        .map(|(&p, &q)| (p, q)),
                );
            }
            (
                TyKind::Pointer {
                    mutable: m,
                    pointee: x,
                },
                TyKind::Pointer {
                    mutable: n,
                    pointee: y,
                },
            ) if m == n => stack.push((x, y)),
            (TyKind::Slice(x), TyKind::Slice(y)) => stack.push((x, y)),
            _ if same_erased(types, t, a) => {}
            _ => return false,
        }
    }
    true
}

/// Whether `a` and `b` are the same type up to regions, without interning
/// the erased types (the semantic view's type order). Uses an iterative
/// worklist with lazy pair deduplication so shared type DAGs take linear
/// work in the number of distinct pairs rather than exponential recursion.
pub(super) fn same_erased(types: &Types, a: TyId, b: TyId) -> bool {
    if a == b || !(types.has_regions(a) || types.has_regions(b)) {
        return a == b;
    }
    let mut stack: Short<(TyId, TyId), 16> = Short::of(&[(a, b)], (a, b));
    let mut seen: Option<FxSet<(TyId, TyId)>> = None;
    let mut steps = 0usize;
    while let Some((x, y)) = stack.pop() {
        if x == y {
            continue;
        }
        if !(types.has_regions(x) || types.has_regions(y)) {
            return false;
        }
        steps += 1;
        if steps > 16 {
            let set = seen.get_or_insert_with(FxSet::default);
            if !set.insert((x, y)) {
                continue;
            }
        }
        if !same_erased_step(types, x, y, &mut stack) {
            return false;
        }
    }
    true
}

/// Bounded variant of [`same_erased`] sharing `work`/`limit` and `seen`
/// scratch across a larger header-unification query. Returns `Err(())` if
/// `*work` exceeds `limit`.
pub(super) fn same_erased_bounded(
    types: &Types,
    a: TyId,
    b: TyId,
    work: &mut usize,
    limit: usize,
    seen: &mut FxMap<(TyId, TyId), ()>,
) -> Result<bool, ()> {
    if a == b || !(types.has_regions(a) || types.has_regions(b)) {
        return Ok(a == b);
    }
    let mut stack: Short<(TyId, TyId), 16> = Short::of(&[(a, b)], (a, b));
    while let Some((x, y)) = stack.pop() {
        if x == y {
            continue;
        }
        if !(types.has_regions(x) || types.has_regions(y)) {
            return Ok(false);
        }
        if seen.contains_key(&(x, y)) {
            continue;
        }
        *work += 1;
        if *work > limit {
            return Err(());
        }
        seen.insert((x, y), ());
        if !same_erased_step(types, x, y, &mut stack) {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Checks one pair `(a, b)` of [`same_erased`] / [`same_erased_bounded`]
/// and pushes child pairs onto `stack`.
fn same_erased_step(types: &Types, a: TyId, b: TyId, stack: &mut Short<(TyId, TyId), 16>) -> bool {
    let push_lists = |x: List, y: List, stack: &mut Short<(TyId, TyId), 16>| {
        let (x, y) = (types.list(x), types.list(y));
        if x.len() != y.len() {
            return false;
        }
        for (&p, &q) in x.iter().zip(y) {
            stack.push((p, q));
        }
        true
    };
    match (types.kind(a), types.kind(b)) {
        (TyKind::Tuple(x), TyKind::Tuple(y)) => push_lists(x, y, stack),
        (
            TyKind::Array {
                elem: e,
                len_lo: l,
                len_hi: h,
            },
            TyKind::Array {
                elem: f,
                len_lo: m,
                len_hi: i,
            },
        ) => {
            if l != m || h != i {
                return false;
            }
            stack.push((e, f));
            true
        }
        (TyKind::ArrayN { elem: e, len: l }, TyKind::ArrayN { elem: f, len: m }) => {
            stack.push((e, f));
            stack.push((l, m));
            true
        }
        (TyKind::Slice(e), TyKind::Slice(f)) => {
            stack.push((e, f));
            true
        }
        // An object's regions (its own lifetime arguments and bound) are
        // erased too, so is its binder's region count.
        (TyKind::Dynamic { targs: x, .. }, TyKind::Dynamic { targs: y, .. }) => {
            types.same_object(a, b) && push_lists(x, y, stack)
        }
        (
            TyKind::Pointer {
                mutable: m,
                pointee: p,
            },
            TyKind::Pointer {
                mutable: n,
                pointee: q,
            },
        )
        | (
            TyKind::Reference {
                mutable: m,
                referent: p,
                ..
            },
            TyKind::Reference {
                mutable: n,
                referent: q,
                ..
            },
        ) => {
            if m != n {
                return false;
            }
            stack.push((p, q));
            true
        }
        (
            TyKind::Function {
                is_unsafe: u,
                c_abi: c,
                params: p,
                result: r,
                ..
            },
            TyKind::Function {
                is_unsafe: v,
                c_abi: d,
                params: q,
                result: t,
                ..
            },
        ) => {
            if (u, c) != (v, d) || !types.same_binding(a, b) {
                return false;
            }
            stack.push((r, t));
            push_lists(p, q, stack)
        }
        (
            TyKind::FnItem {
                def: d, targs: x, ..
            },
            TyKind::FnItem {
                def: e, targs: y, ..
            },
        )
        | (
            TyKind::Adt {
                def: d, targs: x, ..
            },
            TyKind::Adt {
                def: e, targs: y, ..
            },
        )
        | (
            TyKind::Projection {
                def: d, targs: x, ..
            },
            TyKind::Projection {
                def: e, targs: y, ..
            },
        )
        | (
            TyKind::Opaque {
                id: d, targs: x, ..
            },
            TyKind::Opaque {
                id: e, targs: y, ..
            },
        )
        | (
            TyKind::Closure {
                id: d, targs: x, ..
            },
            TyKind::Closure {
                id: e, targs: y, ..
            },
        ) => d == e && push_lists(x, y, stack),
        // The rest are their interned identities.
        _ => false,
    }
}
