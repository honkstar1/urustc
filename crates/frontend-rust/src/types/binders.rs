//! Comparisons of the lifetimes that binders within two types bind. Types
//! unify without regard to lifetimes, so this is asked apart.

use super::body::Body;
use super::infer::{Mismatch, T, View};
use super::ty::{List, Region, TyId, TyKind, Types};
use crate::short::Short;

/// How canonical `a` and `b` disagree on a function pointer binder: its
/// count (distinct types) or which positions its regions bind (an
/// invalid region identity); regions bound outside the types are not
/// compared, other structure is unification's.
pub fn binders_differ(types: &Types, a: TyId, b: TyId) -> Option<Mismatch> {
    binder_walk(types, a, b, true)
}

/// [`binders_differ`] for the arguments of the rigid projections `a` and
/// `b` (equal up to regions) place side by side: where those must be
/// equal types (an impl method's signature against its trait's).
pub(super) fn projection_binders_differ(types: &Types, a: TyId, b: TyId) -> Option<Mismatch> {
    binder_walk(types, a, b, false)
}

/// [`binders_differ`] for the signatures of two callable objects, whose
/// own binders are the objects' and relate by subtyping (the region
/// checker's).
pub(super) fn signature_binders_differ(types: &Types, a: TyId, b: TyId) -> Option<Mismatch> {
    let parts = |t: TyId| match types.kind(t) {
        TyKind::Function { params, result, .. } => Some((types.list(params), result)),
        _ => None,
    };
    let (Some((p, r)), Some((q, s))) = (parts(a), parts(b)) else {
        return binders_differ(types, a, b);
    };
    if p.len() != q.len() {
        return Some(Mismatch::Types);
    }
    let pairs = p.iter().copied().zip(q.iter().copied());
    (pairs.chain([(r, s)])).find_map(|(x, y)| binders_differ(types, x, y))
}

/// The binder disagreement of `a` and `b`, compared everywhere when
/// `strict`, else only inside rigid projections' type arguments (whose
/// own binders alone are compared: the enclosing signature's lifetimes
/// are the region check's).
fn binder_walk(types: &Types, a: TyId, b: TyId, strict: bool) -> Option<Mismatch> {
    // `(a, b, depth, base)`: `base` the depth comparison starts at.
    let mut stack = vec![(a, b, 0u32, strict.then_some(0u32))];
    while let Some((a, b, depth, base)) = stack.pop() {
        if a == b {
            continue;
        }
        let inner = |r: Region| match base {
            Some(base) => r.as_bound().filter(|&(d, _)| d < depth - base),
            None => None,
        };
        // (A struct expression's type lists no lifetimes, which are the
        // region check's to find: no binder inside the types has them.)
        let regions = |x: List, y: List| {
            let (x, y) = (types.list(x), types.list(y));
            let bound = |list: &[u32], at: usize| {
                let region = list.get(at).map(|&raw| Region::from_raw(raw));
                region.and_then(inner)
            };
            base.is_some() && (0..x.len().max(y.len())).any(|at| bound(x, at) != bound(y, at))
        };
        let mut children = |x: List, y: List, depth: u32, base: Option<u32>| {
            stack.extend(
                types
                    .list(x)
                    .iter()
                    .zip(types.list(y))
                    .map(|(&p, &q)| (p, q, depth, base)),
            );
        };
        match (types.kind(a), types.kind(b)) {
            (
                TyKind::Function {
                    binders: m,
                    params: p,
                    result: r,
                    ..
                },
                TyKind::Function {
                    binders: n,
                    params: q,
                    result: s,
                    ..
                },
            ) => {
                if base.is_some() && (m != n || types.list(p).len() != types.list(q).len()) {
                    return Some(Mismatch::Types);
                }
                children(p, q, depth + 1, base);
                stack.push((r, s, depth + 1, base));
            }
            (
                TyKind::Reference {
                    region: r,
                    referent: x,
                    ..
                },
                TyKind::Reference {
                    region: s,
                    referent: y,
                    ..
                },
            ) => {
                if inner(r) != inner(s) {
                    return Some(Mismatch::Binders);
                }
                stack.push((x, y, depth, base));
            }
            (
                TyKind::Projection {
                    args: r, targs: x, ..
                },
                TyKind::Projection {
                    args: s, targs: y, ..
                },
            ) => {
                if regions(r, s) {
                    return Some(Mismatch::Binders);
                }
                children(x, y, depth, Some(base.unwrap_or(depth)));
            }
            (
                TyKind::Adt {
                    args: r, targs: x, ..
                },
                TyKind::Adt {
                    args: s, targs: y, ..
                },
            )
            | (
                TyKind::Opaque {
                    args: r, targs: x, ..
                },
                TyKind::Opaque {
                    args: s, targs: y, ..
                },
            ) => {
                if regions(r, s) {
                    return Some(Mismatch::Binders);
                }
                children(x, y, depth, base);
            }
            (TyKind::Tuple(x), TyKind::Tuple(y)) => children(x, y, depth, base),
            (TyKind::Array { elem: x, .. }, TyKind::Array { elem: y, .. })
            | (TyKind::ArrayN { elem: x, .. }, TyKind::ArrayN { elem: y, .. })
            | (TyKind::Slice(x), TyKind::Slice(y))
            | (TyKind::Pointer { pointee: x, .. }, TyKind::Pointer { pointee: y, .. }) => {
                stack.push((x, y, depth, base))
            }
            _ => {}
        }
    }
    None
}

impl Body<'_, '_> {
    /// Whether goal arguments `targs` have the binder identities of
    /// canonical arguments `list` (after unifying them).
    pub(super) fn list_binders(&mut self, list: List, targs: &[T]) -> bool {
        let items: Vec<TyId> = self.cx.out.types.list(list).to_vec();
        let mut budget = 4096;
        items
            .into_iter()
            .zip(targs)
            .all(|(a, &t)| self.same_binders(a, t, 0, &mut budget))
    }

    /// Whether `t` has canonical `a`'s binder identities at `depth`
    /// function binders: a region a function pointer of `a` binds is the
    /// same bound region in `t`, a free one stays free, and no inference
    /// variable stands for a part naming a bound region (unification
    /// ignores regions; rustc's higher-ranked equality does not).
    pub(super) fn same_binders(&mut self, a: TyId, t: T, depth: u32, budget: &mut u32) -> bool {
        if *budget == 0 {
            return true;
        }
        *budget -= 1;
        if self.inf.is_var(t) {
            let bound = self.inf.shallow(t);
            if bound != t && depth > 0 {
                let state = match self.cx.semantics {
                    true => self
                        .inf
                        .projection_state(t)
                        .filter(|&(at, done)| done && self.sem.pointer_normal.contains_key(&at)),
                    false => self.inf.projection_state(t),
                };
                match state {
                    Some((_, true)) => return self.same_binders(a, bound, depth, budget),
                    // A pending projection meets by its normal form, when
                    // it has one (an impl condition's, in a probe).
                    Some((at, false)) => {
                        let p = self.inf.projections[at as usize].clone();
                        return match self.normalize_one(&p) {
                            Some(n) => self.same_binders(a, n, depth, budget),
                            None => true,
                        };
                    }
                    None => return !super::erased::escapes(&self.cx.out.types, a, depth),
                }
            }
        }
        let t = self.inf.shallow(t);
        if let Some(b) = t.as_canon() {
            return same_binders_canon(&self.cx.out.types, a, b, depth, budget);
        }
        let inner = |r: Region| r.as_bound().is_some_and(|(d, _)| d < depth);
        match (
            self.cx.out.types.kind(a),
            self.inf.view(t, &self.cx.out.types),
        ) {
            (
                TyKind::Reference {
                    region, referent, ..
                },
                View::Reference(_, r, inner_t),
            ) => {
                (inner(region) == inner(r) && (!inner(region) || region == r))
                    && self.same_binders(referent, inner_t, depth, budget)
            }
            (
                TyKind::Function { params, result, .. },
                View::Function {
                    params: c,
                    result: res,
                    ..
                },
            ) => {
                let items: Vec<TyId> = self.cx.out.types.list(params).to_vec();
                for (at, p) in items.into_iter().enumerate() {
                    let child = self.inf.child(c, &self.cx.out.types, at);
                    if !self.same_binders(p, child, depth + 1, budget) {
                        return false;
                    }
                }
                self.same_binders(result, res, depth + 1, budget)
            }
            (TyKind::Tuple(items), View::Tuple(c))
            | (TyKind::Adt { targs: items, .. }, View::Adt(_, c)) => {
                let items: Vec<TyId> = self.cx.out.types.list(items).to_vec();
                for (at, p) in items.into_iter().enumerate() {
                    let child = self.inf.child(c, &self.cx.out.types, at);
                    if !self.same_binders(p, child, depth, budget) {
                        return false;
                    }
                }
                true
            }
            (TyKind::Array { elem, .. }, View::Array(e, _))
            | (TyKind::ArrayN { elem, .. }, View::ArrayN(e, _))
            | (TyKind::Slice(elem), View::Slice(e))
            | (TyKind::Pointer { pointee: elem, .. }, View::Pointer(_, e)) => {
                self.same_binders(elem, e, depth, budget)
            }
            (TyKind::Dynamic { args, targs, .. }, View::Rigid) => {
                let types = &self.cx.out.types;
                let (Some((shape, parts)), Some((own, _))) =
                    (self.inf.object_targs(t, types), self.inf.object_regions(t))
                else {
                    return true;
                };
                let Some(level) = object_levels(types, a, shape) else {
                    return false;
                };
                let depth = depth + level;
                let regions = types.list(args).iter().zip(types.list(own));
                let items: Vec<TyId> = types.list(targs).to_vec();
                same_bound(regions, depth)
                    && (items.into_iter().zip(parts))
                        .all(|(item, part)| self.same_binders(item, part, depth, budget))
            }
            _ => true,
        }
    }
}

/// The levels between object type `object` and its arguments
/// ([`Types::object_level`]), `None` when an object of `shape`
/// has them at another.
fn object_levels(types: &Types, object: TyId, shape: List) -> Option<u32> {
    let TyKind::Dynamic { shape: own, .. } = types.kind(object) else {
        return None;
    };
    let level = types.object_level(types.list(own));
    (types.object_level(types.list(shape)) == level).then_some(level)
}

/// Whether each pair of region arguments is one region that a binder
/// within `depth` levels binds, or two that none does.
fn same_bound<'a>(mut pairs: impl Iterator<Item = (&'a u32, &'a u32)>, depth: u32) -> bool {
    let inner = |r: Region| r.as_bound().is_some_and(|(d, _)| d < depth);
    pairs.all(|(&x, &y)| {
        let (x, y) = (Region::from_raw(x), Region::from_raw(y));
        inner(x) == inner(y) && (!inner(x) || x == y)
    })
}

/// Whether canonical `b` has canonical `a`'s binder identities at
/// `depth` binders of function pointers and objects (free regions may
/// differ).
fn same_binders_canon(types: &Types, a: TyId, b: TyId, depth: u32, budget: &mut u32) -> bool {
    let mut stack = Short::<_, 16>::of(&[(a, b, depth)], (a, b, depth));
    while let Some((a, b, depth)) = stack.pop() {
        if (a == b && depth == 0) || (!types.has_regions(a) && !types.has_regions(b)) {
            continue;
        }
        if *budget == 0 {
            return true;
        }
        *budget -= 1;
        let inner = |r: Region| r.as_bound().is_some_and(|(d, _)| d < depth);
        let same = |x: Region, y: Region| inner(x) == inner(y) && (!inner(x) || x == y);
        match (types.kind(a), types.kind(b)) {
            (
                TyKind::Reference {
                    region, referent, ..
                },
                TyKind::Reference {
                    region: r,
                    referent: t,
                    ..
                },
            ) => {
                if !same(region, r) {
                    return false;
                }
                stack.push((referent, t, depth));
            }
            (
                TyKind::Function { params, result, .. },
                TyKind::Function {
                    params: p,
                    result: r,
                    ..
                },
            ) => {
                stack.extend(
                    types
                        .list(params)
                        .iter()
                        .zip(types.list(p))
                        .map(|(&x, &y)| (x, y, depth + 1)),
                );
                stack.push((result, r, depth + 1));
            }
            (TyKind::Tuple(x), TyKind::Tuple(y)) => {
                stack.extend(
                    types
                        .list(x)
                        .iter()
                        .zip(types.list(y))
                        .map(|(&x, &y)| (x, y, depth)),
                );
            }
            (
                TyKind::Adt { args, targs, .. },
                TyKind::Adt {
                    args: a2,
                    targs: t2,
                    ..
                },
            ) => {
                if !same_bound(types.list(args).iter().zip(types.list(a2)), depth) {
                    return false;
                }
                stack.extend(
                    types
                        .list(targs)
                        .iter()
                        .zip(types.list(t2))
                        .map(|(&x, &y)| (x, y, depth)),
                );
            }
            (TyKind::Array { elem, .. }, TyKind::Array { elem: e, .. })
            | (TyKind::ArrayN { elem, .. }, TyKind::ArrayN { elem: e, .. })
            | (TyKind::Slice(elem), TyKind::Slice(e))
            | (TyKind::Pointer { pointee: elem, .. }, TyKind::Pointer { pointee: e, .. }) => {
                stack.push((elem, e, depth))
            }
            (
                TyKind::Dynamic { args, targs, .. },
                TyKind::Dynamic {
                    shape,
                    args: a2,
                    targs: t2,
                    ..
                },
            ) => {
                let Some(level) = object_levels(types, a, shape) else {
                    return false;
                };
                let depth = depth + level;
                if !same_bound(types.list(args).iter().zip(types.list(a2)), depth) {
                    return false;
                }
                stack.extend(
                    types
                        .list(targs)
                        .iter()
                        .zip(types.list(t2))
                        .map(|(&x, &y)| (x, y, depth)),
                );
            }
            _ => {}
        }
    }
    true
}
