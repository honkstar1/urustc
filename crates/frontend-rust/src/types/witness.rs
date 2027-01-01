//! What a generated body's suspensions hold, and the auto trait goals
//! that wait for it.
//!
//! A future is `Send` when its captures are and everything one of its
//! suspensions holds is (rustc's `mir_coroutine_witnesses`): an `Rc` live
//! across an `.await` makes it `!Send`, one dropped before does not. What
//! is live is known once BodyIR is built and its destruction planned
//! ([`crate::frames::witnesses`]), after typing. A goal whose proof met a
//! generated body without its witnesses holds until then, as one that met
//! a closure before its captures ([`super::capture::Owed`]), and is proved
//! again with them by the same solver, under the same assumptions
//! (rustc's `check_coroutine_obligations`).
//!
//! Which lifetimes a suspension's references have is not known outside the
//! body, not even that one is `'static`. So an implementation must hold for
//! all of them: `unsafe impl Send for Q<'static>` proves nothing of a held
//! `Q<'_>`. Each region of a held type is a placeholder of its own
//! ([`Labels`]) in a proof that records what it needs of regions, and a need
//! that no placeholder meets fails the goal.

use super::autotraits::Leak;
use super::declregions::{RNode, components};
use super::quantified::{QDEPTH, is_local, placeholders_hold, slot_count};
use super::regionfold::{RegionFold, fold_regions};
use super::traits::TraitRef;
use super::ty::{List, Region, Subst, TyId, TyKind, Types};
use super::{Cx, TResult, Typed};
use crate::expand::Expanded;
use crate::names::{FxMap, NONE};
use crate::regions::rty;

pub const NOT_GENERAL: &str = "implementation of an auto trait is not general enough";

/// The first placeholder of a held type's regions, past those that a
/// quantified predicate may bind around it.
const FIRST: u32 = 1 << 15;

/// Type `ty` as a suspension holds it, with its regions but those that
/// binders inside it bind erased.
pub fn suspended(types: &mut Types, ty: TyId) -> TyId {
    super::erased::erase_deep(types, ty, &mut FxMap::default())
}

/// A `'static` that a function's signature writes, in a type to label.
const WRITTEN: Region = Region::var(super::quantified::EXISTENTIAL - 1);

/// Gives the free regions of a type in preorder ([`rty::visit_free`]'s
/// order). A closure is named without those of its environment. With the
/// crate's declarations, an aggregate without its arguments has a region for
/// each of its parameters, and a function's future keeps the `'static` ones
/// of the function's parameters.
pub(super) struct Labels<'a, F> {
    pub declared: Option<Declared<'a>>,
    pub label: F,
}

/// The declarations [`Labels`] reads.
#[derive(Clone, Copy)]
pub(super) struct Declared<'a> {
    pub generics: &'a FxMap<u32, super::Generics>,
    pub closures: &'a [super::closure::ClosureRec],
}

impl<F: FnMut(Region) -> Region> RegionFold for Labels<'_, F> {
    fn region(&mut self, r: Region, depth: u32) -> Region {
        if matches!(r.as_bound(), Some((d, _)) if d < depth) {
            return r;
        }
        if r == WRITTEN {
            return Region::STATIC;
        }
        let r = (self.label)(r);
        match r.as_bound() {
            Some((d, k)) => Region::bound(d + depth, k),
            None => r,
        }
    }

    fn named(&self, types: &mut Types, kind: TyKind, args: List) -> List {
        let count = match (kind, self.declared) {
            _ if args != List::EMPTY => return args,
            (TyKind::Closure { id, .. }, Some(d)) if d.closures[id as usize].of_fn => {
                let mut regions = Vec::new();
                rty::visit_env(types, id, &mut |r| {
                    let fixed = r == Region::STATIC;
                    regions.push(if fixed { WRITTEN } else { r }.raw());
                });
                return types.intern_list(&regions);
            }
            (TyKind::Closure { id, .. }, _) => rty::env_regions(types, id),
            (TyKind::Adt { def, .. }, Some(d)) => {
                (d.generics.get(&def)).map_or(0, |g| (g.lifetimes.1 - g.lifetimes.0) as usize)
            }
            _ => 0,
        };
        types.intern_list(&vec![Region::STATIC.raw(); count])
    }
}

/// A goal that waits for witnesses, and what its body assumes.
#[derive(Clone)]
pub struct Waiting {
    pub goal: Leak,
    pub env: Vec<TraitRef>,
}

/// The waiting goals of a crate, with the context that proves them.
pub struct Held<'a> {
    cx: Cx<'a>,
}

impl<'a> Held<'a> {
    /// Keeps `cx`, its records moved to the crate's [`Typed`], when goals
    /// wait.
    pub(super) fn of(cx: Cx<'_>, expanded: &'a Expanded) -> Option<Held<'a>> {
        // (The deprecation reports end with typing, and borrow from it.)
        let owed = &cx.closure_owed;
        let waits = !owed.held.is_empty() || !owed.results.is_empty();
        let asks = !owed.opaques.is_empty() || !owed.promises.is_empty();
        (waits || asks).then(|| Held {
            cx: Cx {
                k: &expanded.krate,
                expansion: &expanded.state,
                deprecated: None,
                ..cx
            },
        })
    }

    /// Takes back what the crate's names refer to: an implementation's
    /// lifetime clauses are read from its header.
    pub(super) fn keep_refs(&mut self, refs: FxMap<u64, u32>) {
        self.cx.refs = refs.into();
    }

    /// Proves the waiting goals, now that the crate's generated bodies
    /// state their witnesses in `typed`: the first failure, by position.
    pub fn check(mut self, typed: &mut Typed) -> TResult<()> {
        self.with(typed, Cx::check_held)
    }

    /// Whether uses need something of the lifetimes that the region check
    /// chooses for hidden types ([`super::opaqueneeds`]).
    pub fn asks_lifetimes(&self) -> bool {
        self.cx.asks_opaques()
    }

    /// Records in `typed`, which states those lifetimes, what the uses need.
    /// Returns whether the crate's bodies must be region checked with it.
    pub fn settle(&mut self, typed: &mut Typed) -> bool {
        self.keep_refs(std::mem::take(&mut typed.refs));
        let changed = self.with(typed, Cx::renew_opaques);
        typed.refs = self.cx.refs.take();
        changed
    }

    /// Calls `f` with the context, whose records `typed` holds.
    fn with<R>(&mut self, typed: &mut Typed, f: impl FnOnce(&mut Cx<'a>) -> R) -> R {
        let cx = &mut self.cx;
        std::mem::swap(&mut cx.out, typed);
        cx.out.swap_records();
        // Proofs of the types BodyIR and the later phases interned since
        // start afresh.
        cx.auto_frontiers = Default::default();
        cx.proofs = Default::default();
        let found = f(cx);
        cx.out.swap_records();
        std::mem::swap(&mut cx.out, typed);
        found
    }
}

impl Cx<'_> {
    /// [`Held::check`]'s proofs.
    fn check_held(&mut self) -> TResult<()> {
        let mut first: Option<((u32, u32), super::TypeError)> = None;
        let results = std::mem::take(&mut self.closure_owed.results);
        if let (Some(e), _) = self.keep_results(results)? {
            first = Some(((e.file, e.offset), e));
        }
        for Waiting { goal: g, env } in std::mem::take(&mut self.closure_owed.held) {
            let mut error = g.error.clone();
            // Most hold with the held types' lifetimes kept apart too.
            match self.holds_suspended(&g, &env)? {
                Some(true) => continue,
                Some(false) => error.message = NOT_GENERAL,
                None if self.holds_settled(&g, &env)? => continue,
                None => {}
            }
            let at = (error.file, error.offset);
            if first.as_ref().is_none_or(|&(f, _)| at < f) {
                first = Some((at, error));
            }
        }
        for promise in std::mem::take(&mut self.closure_owed.promises) {
            let (ty, def, body) = promise.goal;
            let (file, node, _) = self.item_of(body);
            let goal = Leak {
                body,
                owners: Vec::new(),
                def,
                targs: vec![ty],
                file,
                node,
                error: self.error(file, node, NOT_GENERAL),
            };
            let env = self.assumptions(body);
            if self.holds_suspended(&goal, &env)? == Some(false) {
                let at = (goal.error.file, goal.error.offset);
                if first.as_ref().is_none_or(|&(f, _)| at < f) {
                    first = Some((at, goal.error));
                }
            }
        }
        first.map_or(Ok(()), |(_, error)| Err(error))
    }

    /// Whether what the suspensions of generated bodies hold meets goal `g`
    /// whatever the lifetimes of the held types' references are; `None` when
    /// the goal fails with them. What the goal needs of the regions its own
    /// types name is the region check's.
    fn holds_suspended(&mut self, g: &Leak, env: &[TraitRef]) -> TResult<Option<bool>> {
        self.out.records.enter_body(g.body);
        let outer = std::mem::replace(&mut self.out.concrete_outputs, true);
        let mut proved = Ok(true);
        let needs = self.recorded_needs((g.file, g.node), |cx| {
            proved = cx.proves(env, g.def, &g.targs, &[], 0, g.file, g.node);
        });
        self.out.concrete_outputs = outer;
        let mut regions = Vec::new();
        let mut held = Vec::new();
        for (long, short, _) in needs {
            match (long, short) {
                (RNode::Region(a), RNode::Region(b)) => regions.push((a, b)),
                (RNode::Param(t) | RNode::Held(t), RNode::Region(r)) => {
                    self.outliving(t, r, &mut regions, &mut held);
                }
                _ => {}
            }
        }
        let general = proved?
            .then(|| placeholders_hold(&regions, &[]) && self.pairs_hold(g.body, &[], &held));
        self.out.records.enter_body(NONE);
        Ok(general)
    }

    /// Adds what `ty: bound` needs: of the regions that `ty` names, and of
    /// its parameters and projections. One of these outlives a placeholder
    /// only as it does `'static`.
    fn outliving(
        &self,
        ty: TyId,
        bound: Region,
        regions: &mut Vec<(Region, Region)>,
        held: &mut Vec<(RNode, RNode)>,
    ) {
        let types = &self.out.types;
        let mut parts = Vec::new();
        match types.kind(ty) {
            TyKind::Closure { args, targs, .. } | TyKind::Opaque { args, targs, .. } => {
                let own = types.list(args).iter().map(|&r| Region::from_raw(r));
                regions.extend(own.map(|r| (r, bound)));
                for &t in types.list(targs) {
                    components(types, t, 0, RNode::Region(bound), &mut parts);
                }
            }
            _ => components(types, ty, 0, RNode::Region(bound), &mut parts),
        }
        for (long, _) in parts {
            match long {
                RNode::Region(r) => regions.push((r, bound)),
                _ if is_local(bound) => held.push((long, RNode::Region(Region::STATIC))),
                _ => {}
            }
        }
    }

    /// The components of closure `id` under `args` and `targs` in an auto
    /// trait's proof: its environment's fields, and what the suspensions of a
    /// generated body hold. One that is not stated yet holds for now (a
    /// wait, not settled). A proof that records its needs of regions meets
    /// the environment under the lifetimes `args` gives it, or without any
    /// (see [`super::captureneeds`]), and a held type under placeholders.
    pub(super) fn closure_components(&mut self, id: u32, args: List, targs: List) -> Vec<TyId> {
        let recorded = self.proofs.needs.is_some();
        let shape = self.out.types.closures[id as usize];
        let mut parts = Vec::new();
        let mut stated = shape.copy_fields;
        if stated && !recorded {
            let fields = self.out.types.closure_fields(id, targs);
            parts.extend_from_slice(self.out.types.list(fields));
        } else if stated {
            parts = self.environment(id, args, targs);
        }
        if stated && shape.generated.is_some() {
            match recorded {
                false => match self.out.types.closure_witnesses(id, targs) {
                    Some(held) => parts.extend_from_slice(self.out.types.list(held)),
                    None => stated = false,
                },
                true => match shape.witnesses {
                    Some(held) => parts.extend(self.placeholders(held, targs)),
                    None => stated = false,
                },
            }
        }
        self.closure_owed.waits += u32::from(!stated);
        parts
    }

    /// The fields of closure `id`'s environment whose regions are `args`, in
    /// [`rty::visit_env`]'s order.
    fn environment(&mut self, id: u32, args: List, targs: List) -> Vec<TyId> {
        let types = &mut self.out.types;
        let shape = types.closures[id as usize];
        let regions: Vec<Region> = (types.list(args).iter())
            .map(|&r| Region::from_raw(r))
            .collect();
        if shape.is_call_future() && regions.iter().any(|&r| is_local(r)) {
            return self.placeholders(shape.fields, targs);
        }
        let stated = rty::env_regions(types, id) == regions.len();
        if !stated || shape.is_call_future() {
            let fields = types.closure_fields(id, targs);
            let fields = types.list(fields).to_vec();
            return (fields.into_iter())
                .map(|t| types.erase_regions(t))
                .collect();
        }
        let mut next = regions.into_iter();
        let mut labels = Labels {
            declared: None,
            label: |_| next.next().unwrap_or(Region::STATIC),
        };
        let fields = types.list(shape.fields).to_vec();
        let fields: Vec<TyId> = (fields.into_iter())
            .map(|t| fold_regions(types, t, 0, &mut labels))
            .collect();
        self.applied(&fields, targs)
    }

    /// The types `held` of a closure's shape under `targs`, each of their
    /// regions a placeholder apart from those that `targs` names.
    fn placeholders(&mut self, held: List, targs: List) -> Vec<TyId> {
        let types = &self.out.types;
        let named = (types.list(targs).iter()).map(|&t| slot_count(types, t));
        let mut next = named.fold(FIRST, u32::max);
        let held = types.list(held).to_vec();
        let out = &mut self.out;
        let mut labels = Labels {
            declared: Some(Declared {
                generics: &out.generics,
                closures: &out.closures.recs,
            }),
            label: |_| {
                next += 1;
                Region::bound(QDEPTH, next - 1)
            },
        };
        let held: Vec<TyId> = (held.into_iter())
            .map(|t| fold_regions(&mut out.types, t, 0, &mut labels))
            .collect();
        self.applied(&held, targs)
    }

    /// The types `items` of a closure's shape under type arguments `targs`.
    fn applied(&mut self, items: &[TyId], targs: List) -> Vec<TyId> {
        let types = &mut self.out.types;
        let args = types.list(targs).to_vec();
        let subst = Subst {
            regions: None,
            types: &args,
        };
        items.iter().map(|&t| types.subst(t, subst)).collect()
    }
}

/// Takes the records the rest of compilation reads from `cx`.
pub(super) fn release(cx: &mut Cx<'_>) -> Typed {
    let mut out = Typed::hollow(cx.k, cx.platform());
    out.types.recursion_limit = cx.out.types.recursion_limit;
    let mut out = std::mem::replace(&mut cx.out, out);
    // The records are the typed crate's from here on; the placeholder
    // they replace is the next ones under construction.
    out.swap_records();
    out.refs = cx.refs.take();
    out
}
