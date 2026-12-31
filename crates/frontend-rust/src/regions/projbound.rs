//! What a projection outlives: a region one of its bounds does, or one
//! all its components do.
//!
//! Its bounds are its declaration's and the environment's: explicit
//! clauses, and what the inputs imply (`x: &'a T::Out` gives `T::Out:
//! 'a`, and nothing of `T`). A requirement of a projection with several is
//! a disjunction (rustc's `VerifyBound::AnyBound`), which no requirement
//! between its regions can state: it is one of a region of the
//! projection's own, as a type parameter's is ([`Graph::param`]), whose
//! row holds what the bounds give and what every component's row does.
//!
//! [`Graph::param`]: super::graph::Graph::param

use super::graph::{CheckScratch, Rg, STATIC, is_variable};
use super::open::{Match, Open, Way};
use super::relate::Tests;
use super::rty::{self, RTy, RTypes};
use super::{Rx, alive};
use crate::types::ty::{Region, TyKind};

impl Rx<'_> {
    /// Pushes what projection `ty: bound` needs through its bounds
    /// ([`Self::projection_bounds`]); whether it has any (rustc's
    /// `alias_ty_must_outlive`). None is needed when one is `'static` or
    /// `bound` itself; a unique declared bound that every environment
    /// bound equals is an ordinary requirement; otherwise the projection
    /// is a type test of its own ([`Self::alias_region`]).
    pub(super) fn known_bound(
        &self,
        ty: RTy,
        bound: Rg,
        (out, params): (&mut Vec<(Rg, Rg)>, &mut Vec<RTy>),
        tests: &mut Tests,
    ) -> bool {
        let (mut item, mut env) = (Vec::new(), Vec::new());
        self.projection_bounds(ty, &mut item, &mut env);
        let certain = |w: &&Way| w.equal.is_empty();
        let bounds = || (item.iter().copied()).chain(env.iter().filter(certain).map(|w| w.bound));
        if bounds().any(|b| b == STATIC || b == bound) {
            return true;
        }
        if item.is_empty() && env.is_empty() {
            return false;
        }
        if let Some(&first) = item.first()
            && bounds().all(|b| b == first)
            && env.iter().all(|w| w.equal.is_empty())
        {
            out.push((first, bound));
            return true;
        }
        params.push(ty);
        tests.projected.push(ty);
        match item.is_empty() && self.implied.iter().any(|&(at, _)| self.matches(at, ty)) {
            true => tests.implied.push(ty),
            false => tests.verified.push(ty),
        }
        true
    }

    fn matches(&self, assumed: RTy, ty: RTy) -> bool {
        self.rt.agree(assumed, ty, 0, &mut Match::default())
    }

    /// The region of parameter or bounded projection `ty` in a requirement
    /// of it.
    pub(super) fn param_region_of(&mut self, ty: RTy) -> Rg {
        match self.rt.kind(ty) {
            TyKind::Projection { .. } | TyKind::Opaque { .. } => self.alias_region(ty),
            _ => self.g.param(ty),
        }
    }

    /// The region of projection `ty`: it outlives what a bound of the
    /// projection does, and what all its components do. Those of one that
    /// names inferred regions are judged when these are known
    /// ([`super::open`]).
    fn alias_region(&mut self, ty: RTy) -> Rg {
        if let Some(own) = self.g.known_param(ty) {
            return own;
        }
        let (mut item, mut ways) = (Vec::new(), Vec::new());
        self.projection_bounds(ty, &mut item, &mut ways);
        ways.extend(item.into_iter().map(Way::certain));
        let own = self.g.param(ty);
        if (self.body_implied).is_some_and(|of_body| self.implied.len() > of_body) {
            self.closure_aliases.insert(own, ty);
        }
        let mut inferred = ways.iter().any(|w| !w.equal.is_empty());
        self.rt.visit(ty, 0, &mut |r, _| {
            inferred |= rty::rg(r).is_some_and(is_variable);
        });
        if !inferred {
            for way in &ways {
                self.g.assume(own, way.bound, false);
            }
        }
        let (TyKind::Projection { args, targs, .. } | TyKind::Opaque { args, targs, .. }) =
            self.rt.kind(ty)
        else {
            return own;
        };
        let mut components = self.region_args(args);
        let mut pairs = Vec::new();
        // (These are no requirements: they test nothing.)
        let tests = (self.type_tests.len(), self.implied_tests.len());
        let fallback = self.g.component_pairs.len();
        for item in self.rt.list(targs).to_vec() {
            self.outlives(item, STATIC, &mut pairs);
        }
        self.type_tests.truncate(tests.0);
        self.implied_tests.truncate(tests.1);
        self.g.component_pairs.truncate(fallback);
        components.extend(pairs.into_iter().map(|(long, _)| long));
        match inferred {
            true => self.g.open_alias(own, Open { ways, components }),
            false => self.g.alias(own, components),
        }
        own
    }

    /// Lets the body decide the failed tests of projections that a closure
    /// in it made under its own bounds; whether there are any. `|a, _b: &_|
    /// need_static(a)` knows of `T::Out<'x>` that it outlives the reference
    /// and `'x`, and which of them is `'static` it can't say. The body knows
    /// the declared bound only, so that `'x` is (rustc's
    /// `try_promote_type_test`).
    pub(super) fn leave_closures(&mut self, scratch: &mut CheckScratch) -> bool {
        if self.closure_aliases.is_empty() {
            return false;
        }
        let failed = (self.g).unmet_tests(&self.closure_aliases, scratch);
        for &at in &failed {
            let edge = self.g.edges[at];
            let mut pairs = Vec::new();
            self.outlives(self.closure_aliases[&edge.long], edge.short, &mut pairs);
            // The first takes the test's place, which is the closure's.
            let mut pairs = pairs.into_iter();
            (self.g.edges[at].long, self.g.edges[at].short) = pairs.next().unwrap_or_default();
            for (long, short) in pairs {
                self.g.require(long, short, edge.source);
            }
        }
        !failed.is_empty()
    }

    /// The outlives bounds of projection `ty` (rustc's
    /// `declared_bounds_from_definition` and environment bounds), pushed to
    /// `item` and `env`. Declared (item) bounds: its declaration's (`type
    /// Out: 'a`) and the outlives bounds of the traits its declaration names
    /// and their supertraits (`type Out: Need` with `trait Need: 'static`).
    /// Environment bounds: the body's assumptions on the same projection
    /// (trait and type arguments equal), what its inputs imply of it
    /// ([`Rx::implied`]), and its trait's where-clauses on it (`where
    /// Self::Out: 'a`, `where Self::Out: Need`), implied by the trait. All
    /// under its trait's region arguments.
    fn projection_bounds(&self, ty: RTy, item: &mut Vec<Rg>, env: &mut Vec<Way>) {
        // An opaque type's are its declaration's.
        if let TyKind::Opaque { id, args, .. } = self.rt.kind(ty) {
            let captures = self.rt.list(args);
            for &b in self
                .rt
                .opaque_bounds
                .get(id as usize)
                .map_or(&[][..], Vec::as_slice)
            {
                item.extend(match b {
                    None => Some(STATIC),
                    Some(k) => captures
                        .get(k as usize)
                        .and_then(|&raw| rty::rg(Region::from_raw(raw))),
                });
            }
            return;
        }
        let TyKind::Projection {
            def, owner, args, ..
        } = self.rt.kind(ty)
        else {
            return;
        };
        for &(at, b) in &self.proj_env {
            let mut found = Match::default();
            if self.rt.agree(at, ty, 0, &mut found) {
                env.extend(found.way(b));
            }
        }
        for &(at, b) in &self.implied {
            let mut found = Match::default();
            if self.rt.agree(at, ty, 0, &mut found) {
                env.extend(found.way(rty::region(b)));
            }
        }
        let space = self.rt.list(args).iter();
        let space: Vec<Option<Region>> = space.map(|&raw| Some(Region::from_raw(raw))).collect();
        let [declared, stated] = alive::declared_bounds(self.typed, (def, owner), &space);
        item.extend(declared.into_iter().filter_map(rty::rg));
        env.extend(stated.into_iter().filter_map(rty::rg).map(Way::certain));
    }
}

impl RTypes {
    /// Whether the subject of an assumption, `assumed`, is type `ty` once
    /// its own `for<..>` lifetimes are what `ty` names there and the
    /// regions `found` pairs are equal: one of the two is inferred, or a
    /// lifetime of its own met both.
    pub(super) fn agree(&self, assumed: RTy, ty: RTy, depth: u32, found: &mut Match) -> bool {
        if assumed == ty && !self.t.has_regions(ty) {
            return true;
        }
        let lists = |x, y, depth, found: &mut Match| {
            let (x, y) = (self.t.list(x), self.t.list(y));
            x.len() == y.len() && (x.iter().zip(y)).all(|(&x, &y)| self.agree(x, y, depth, found))
        };
        let regions = |x, y, depth, found: &mut Match| {
            let (x, y) = (self.t.list(x), self.t.list(y));
            let region = Region::from_raw;
            x.len() == y.len()
                && (x.iter().zip(y)).all(|(&x, &y)| found.region(region(x), region(y), depth))
        };
        match (self.t.kind(assumed), self.t.kind(ty)) {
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
            ) => m == n && found.region(r, s, depth) && self.agree(x, y, depth, found),
            (
                TyKind::Pointer {
                    mutable: m,
                    pointee: x,
                },
                TyKind::Pointer {
                    mutable: n,
                    pointee: y,
                },
            ) => m == n && self.agree(x, y, depth, found),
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
            )
            | (
                TyKind::Projection {
                    def: d,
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
            )
            | (
                TyKind::Opaque {
                    id: d,
                    args: r,
                    targs: x,
                },
                TyKind::Opaque {
                    id: e,
                    args: s,
                    targs: y,
                },
            ) => d == e && regions(r, s, depth, found) && lists(x, y, depth, found),
            (TyKind::Tuple(x), TyKind::Tuple(y)) => lists(x, y, depth, found),
            (TyKind::Slice(x), TyKind::Slice(y)) => self.agree(x, y, depth, found),
            (
                TyKind::Array {
                    elem: x,
                    len_lo: a,
                    len_hi: b,
                },
                TyKind::Array {
                    elem: y,
                    len_lo: c,
                    len_hi: d,
                },
            ) => (a, b) == (c, d) && self.agree(x, y, depth, found),
            (TyKind::ArrayN { elem: x, len: m }, TyKind::ArrayN { elem: y, len: n }) => {
                self.agree(x, y, depth, found) && self.agree(m, n, depth, found)
            }
            (
                TyKind::Function {
                    binders: b,
                    is_unsafe: u,
                    c_abi: k,
                    params: x,
                    result: p,
                },
                TyKind::Function {
                    binders: c,
                    is_unsafe: v,
                    c_abi: l,
                    params: y,
                    result: q,
                },
            ) => {
                (b, u, k) == (c, v, l)
                    && lists(x, y, depth + 1, found)
                    && self.agree(p, q, depth + 1, found)
            }
            (
                TyKind::Dynamic {
                    shape: d,
                    args: r,
                    targs: x,
                    region: a,
                },
                TyKind::Dynamic {
                    shape: e,
                    args: s,
                    targs: y,
                    region: b,
                },
            ) => {
                let inner = depth + self.t.object_level(self.t.list(d));
                d == e
                    && found.region(a, b, depth)
                    && regions(r, s, inner, found)
                    && lists(x, y, inner, found)
            }
            // (Another type agrees as it is written.)
            _ => assumed == ty,
        }
    }
}
