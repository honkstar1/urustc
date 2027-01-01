//! The bodies' checks on several threads.
//!
//! A body's graph is its own, but its values' types are in a table that the
//! crate shares. Each thread adds to a copy of that table, made after the
//! contracts, and retains facts that name its copy's types. When every body
//! holds, the facts move to the first table, one body after the other, so
//! no number a later pass sees tells which thread checked a body.

use super::facts::{BodyFacts, FactsArenas, NodeFacts, RareFacts};
use super::graph::CheckScratch;
use super::rty::{RTy, RTypes};
use super::{Checked, Regions, Rx, published};
use crate::names::NONE;
use crate::types::ty::{List, TyKind, Types};
use std::sync::{Mutex, PoisonError};
use urc_common::compat::threads::Threads;
use urc_common::in_order::in_order_weighted;

/// How many bodies a thread should have to be worth its start and its copy
/// of the table.
const BODIES: usize = 96;

/// How many bodies a thread checks before it asks for more.
const RUN: usize = 8;

/// The facts of one run of bodies, over the types of table `table`.
#[derive(Default)]
struct Run {
    bodies: Vec<BodyFacts>,
    arenas: FactsArenas,
    hidden: published::Slots,
    table: usize,
    failed: bool,
}

/// One thread's checker, whose table goes to `tables` in the end.
struct Checker<'a> {
    rx: Rx<'a>,
    scratch: CheckScratch,
    table: usize,
    tables: &'a Mutex<Vec<RTypes>>,
}

impl Drop for Checker<'_> {
    fn drop(&mut self) {
        let mut tables = self.tables.lock().unwrap_or_else(PoisonError::into_inner);
        std::mem::swap(&mut tables[self.table], &mut self.rx.rt);
    }
}

/// Checks `bodies` on several threads and retains their facts in `rx`.
/// Returns whether it did: `rx` is as before where that does not pay, and
/// where a body fails, for what is told then depends on the bodies before.
pub(super) fn check(rx: &mut Rx<'_>, bodies: &[Checked<'_>], threads: Threads) -> bool {
    let threads = threads.for_load(bodies.len(), BODIES);
    if threads == Threads::ONE || rx.retained.is_none() {
        return false;
    }
    let tables = Mutex::new(Vec::new());
    let mut runs = Vec::new();
    let (k, typed, view) = (rx.k, rx.typed, rx.view);
    let (rt, decls) = (&rx.rt, &rx.decls);
    let start = || {
        let mut rx = Rx::with(k, typed, (rt.clone(), decls.clone()), true);
        rx.view = view;
        let mut all = tables.lock().unwrap_or_else(PoisonError::into_inner);
        all.push(RTypes::new());
        Checker {
            rx,
            scratch: CheckScratch::default(),
            table: all.len() - 1,
            tables: &tables,
        }
    };
    let run_count = bodies.len().div_ceil(RUN);
    let weights: Vec<u32> = (0..run_count)
        .map(|at| {
            let first = at * RUN;
            let slice = &bodies[first..bodies.len().min(first + RUN)];
            let mut sum = 0u32;
            for body in slice {
                let (file, node) = body.source();
                if let Some(src) = k.files.get(file as usize) {
                    let span = src.ast.node(crate::syntax::NodeId::from_index(node)).span;
                    sum = sum.saturating_add(span.hi.saturating_sub(span.lo));
                }
            }
            sum.max(1)
        })
        .collect();
    let checked = in_order_weighted(
        threads,
        run_count,
        &weights,
        start,
        |checker, at, run: &mut Run| {
            let first = at * RUN;
            let bodies = &bodies[first..bodies.len().min(first + RUN)];
            *run = checker.run(bodies);
        },
        |_, run| {
            let run = std::mem::take(run);
            if run.failed {
                return Err(());
            }
            runs.push(run);
            Ok(())
        },
    );
    if checked.is_err() {
        return false;
    }
    let tables = tables.into_inner().unwrap_or_else(PoisonError::into_inner);
    rx.adopt(&tables, runs);
    true
}

impl Checker<'_> {
    fn run(&mut self, bodies: &[Checked<'_>]) -> Run {
        let rx = &mut self.rx;
        for body in bodies {
            let built = rx.build(body);
            let checked = built.and_then(|()| {
                rx.finish(body.source(), &mut self.scratch, &mut Regions::default())
            });
            if checked.is_err() || !rx.unmet.is_empty() {
                return Run {
                    failed: true,
                    ..Run::default()
                };
            }
        }
        let retained = rx.retained.as_mut().expect("retained facts");
        let (bodies, arenas) = std::mem::take(retained);
        Run {
            bodies,
            arenas,
            hidden: std::mem::take(&mut rx.chosen),
            table: self.table,
            failed: false,
        }
    }
}

impl Rx<'_> {
    /// Moves the facts of `runs`, over the types of `tables`, to this
    /// checker's own.
    fn adopt(&mut self, tables: &[RTypes], runs: Vec<Run>) {
        let first = self.rt.t.len() as u32;
        let mut moves: Vec<Move<'_>> = tables.iter().map(|rt| Move::new(&rt.t, first)).collect();
        let to = &mut self.rt;
        let (bodies, arenas) = self.retained.get_or_insert_default();
        for run in runs {
            let from = &mut moves[run.table];
            let base = arenas.lens();
            arenas.append(run.arenas, |ty| from.ty(to, ty));
            for mut body in run.bodies {
                body.shift(base);
                if let Some(rare) = &mut body.rare {
                    rare.map_types(&mut |ty| from.ty(to, ty));
                }
                bodies.push(body);
            }
            self.chosen.extend(run.hidden);
        }
        // A closure's value is made in one body.
        let mut environments: Vec<(u32, usize, (List, List))> = Vec::new();
        for (at, rt) in tables.iter().enumerate() {
            environments.extend(rt.environments.iter().map(|(&id, &lists)| (id, at, lists)));
        }
        environments.sort_unstable_by_key(|&(id, at, _)| (id, at));
        for (id, at, (args, fields)) in environments {
            let args = to.t.intern_list(tables[at].t.list(args));
            let fields = moves[at].types(to, fields);
            to.environments.insert(id, (args, fields));
        }
    }
}

/// The types of one table in another, both begun as the same `first` types.
struct Move<'a> {
    from: &'a Types,
    first: u32,
    /// The types moved so far, from `first` on, or [`NONE`].
    moved: Vec<RTy>,
}

impl<'a> Move<'a> {
    fn new(from: &'a Types, first: u32) -> Move<'a> {
        let more = from.len().saturating_sub(first as usize);
        Move {
            from,
            first,
            moved: vec![NONE; more],
        }
    }

    fn types(&mut self, to: &mut RTypes, list: List) -> List {
        let items = self.from.list(list);
        let items: Vec<RTy> = items.iter().map(|&ty| self.ty(to, ty)).collect();
        to.t.intern_list(&items)
    }

    /// Type `ty` in `to`; [`NONE`] is no type.
    fn ty(&mut self, to: &mut RTypes, ty: RTy) -> RTy {
        if ty < self.first || ty == NONE {
            return ty;
        }
        let at = (ty - self.first) as usize;
        if self.moved[at] == NONE {
            self.moved[at] = self.intern(to, self.from.kind(ty));
        }
        self.moved[at]
    }

    fn intern(&mut self, to: &mut RTypes, mut kind: TyKind) -> RTy {
        let from = self.from;
        let words = |to: &mut RTypes, list: &mut List| *list = to.t.intern_list(from.list(*list));
        match &mut kind {
            // A const term's type is type checking's.
            TyKind::ConstValue { ty, value } => return to.t.const_value(*ty, from.value(*value)),
            TyKind::Never
            | TyKind::Prim(_)
            | TyKind::Param { .. }
            | TyKind::ConstParam { .. }
            | TyKind::Foreign { .. } => {}
            TyKind::Tuple(items) => *items = self.types(to, *items),
            TyKind::Array { elem: ty, .. }
            | TyKind::Slice(ty)
            | TyKind::Pattern { base: ty, .. }
            | TyKind::Pointer { pointee: ty, .. }
            | TyKind::Reference { referent: ty, .. } => *ty = self.ty(to, *ty),
            TyKind::ArrayN { elem, len } => {
                *elem = self.ty(to, *elem);
                *len = self.ty(to, *len);
            }
            TyKind::Function { params, result, .. } => {
                *params = self.types(to, *params);
                *result = self.ty(to, *result);
            }
            TyKind::FnItem {
                sig, args, targs, ..
            } => {
                *sig = self.ty(to, *sig);
                words(to, args);
                *targs = self.types(to, *targs);
            }
            TyKind::Adt { args, targs, .. }
            | TyKind::Projection { args, targs, .. }
            | TyKind::Opaque { args, targs, .. }
            | TyKind::Closure { args, targs, .. } => {
                words(to, args);
                *targs = self.types(to, *targs);
            }
            TyKind::Dynamic {
                shape, args, targs, ..
            } => {
                words(to, shape);
                words(to, args);
                *targs = self.types(to, *targs);
            }
        }
        to.t.intern(kind)
    }
}

/// The lengths of [`FactsArenas`]' tables, in the order of their fields.
type Lens = [u32; 7];

impl FactsArenas {
    fn lens(&self) -> Lens {
        [
            self.nodes.len(),
            self.locals.len(),
            self.callees.len(),
            self.edges.len(),
            self.hidden.len(),
            self.receivers.len(),
            self.per_use.len(),
        ]
        .map(|len| len as u32)
    }

    /// Adds the facts of `other`, each type as `ty` gives it.
    fn append(&mut self, mut other: FactsArenas, mut ty: impl FnMut(RTy) -> RTy) {
        self.nodes.extend(other.nodes.iter().map(|&(node, facts)| {
            let facts = NodeFacts {
                value: ty(facts.value),
                coerced: ty(facts.coerced),
                ..facts
            };
            (node, facts)
        }));
        let locals = other.locals.iter().map(|&(def, local)| (def, ty(local)));
        self.locals.extend(locals);
        let callees = other.callees.iter().map(|&(node, item)| (node, ty(item)));
        self.callees.extend(callees);
        self.edges.append(&mut other.edges);
        self.hidden.append(&mut other.hidden);
        self.receivers.append(&mut other.receivers);
        self.per_use.append(&mut other.per_use);
    }
}

impl BodyFacts {
    /// Moves the body's ranges past tables of lengths `by`.
    fn shift(&mut self, by: Lens) {
        let ranges = [
            &mut self.nodes,
            &mut self.locals,
            &mut self.callees,
            &mut self.edges,
            &mut self.hidden,
            &mut self.receivers,
            &mut self.per_use,
        ];
        for (range, by) in ranges.into_iter().zip(by) {
            *range = (range.0 + by, range.1 + by);
        }
    }
}

impl RareFacts {
    /// Gives each type as `ty` does.
    fn map_types(&mut self, ty: &mut dyn FnMut(RTy) -> RTy) {
        // (Every field is named here: one with types must not be missed.)
        let RareFacts {
            raised: _,
            operands: _,
            own_blocks,
            capture_at: _,
            capture_loans: _,
            for_results,
            try_results,
            await_results,
            deref_steps,
            coerce_steps,
            closure_sigs: _,
            receiver_formals,
            live_clauses,
            values: _,
        } = self;
        let block = own_blocks.values_mut();
        for of in block.flat_map(|facts| [&mut facts.value, &mut facts.coerced]) {
            *of = ty(*of);
        }
        let single = for_results.values_mut();
        for of in single.chain(receiver_formals.values_mut()) {
            *of = ty(*of);
        }
        let pairs = try_results.values_mut();
        for (a, b) in pairs.chain(await_results.values_mut()) {
            (*a, *b) = (ty(*a), ty(*b));
        }
        for steps in [deref_steps, coerce_steps] {
            for (_, of) in steps.values_mut().flatten() {
                *of = ty(*of);
            }
        }
        for (subject, _) in live_clauses {
            *subject = ty(*subject);
        }
    }
}
