//! Small functions expanded in the bodies a library publishes.
//!
//! A function of the standard library mostly calls smaller ones, down to
//! `NonNull::cast` and `mem::transmute`. A client that instantiates it
//! instantiates each of those too, for every type, and an unoptimized one
//! calls them all. So an optimized provider expands the small ones where
//! they are called before it publishes its bodies, once for all clients
//! (rustc's MIR inliner does it for the same reason). The provider's own
//! code is compiled from its bodies as written.
//!
//! A body is expanded after those it calls, so a callee is whole when it is
//! spliced into a caller. A call inside a cycle of calls stays where the
//! cycle was entered. Another crate's bodies arrive expanded.
//!
//! Only the bodies that the library publishes are expanded, and those that
//! they call. A function that is expanded in one of them brings the closures
//! it is written with: their types are published there. [`Expansion::new`]
//! starts with the bodies that it expects, and [`Expansion::catch_up`] adds
//! what a first encoding asked for beside them.
//! What a body becomes does not depend on which others are expanded, but for
//! how far the calls of another crate's `const fn`s are followed (`DEPTH`).
//!
//! A call goes on into the callee's blocks. A parameter that is read once,
//! or only through its fields and referent, is the argument's value; any
//! other is a local that holds it ([`Held`]). The result is the value that
//! the callee returns, or that of a local where it returns in several
//! places. What unwinds out of the callee goes on in the call's cleanup.
//!
//! A statement keeps the place it was written at ([`Body::nodes`]): a
//! caller location, a failed check and a promoted borrow are those of the
//! function it comes from. What a function that tracks its caller calls
//! reports the call instead, so its calls take the place of the one that it
//! replaces. The body of such a function reports its caller's throughout,
//! and one that reports its own places is not expanded there.
//!
//! A constant may run the body of a `const fn`, where the library checks what
//! its unsafe functions require. A program does not, so its functions take
//! another version of that body, without the checks ([`Time`]).

mod decide;
mod draft;
mod promoted;
mod reduce;
mod splice;
#[cfg(test)]
mod tests;

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::bodies::{
    Block, Bodies, BodyKind, IMPORTED_FILE, Local, Place, ProjKind, Projection, Rvalue, Stmt,
    StmtKind, Term, Value, ViewBind,
};
use crate::lints::linkage::{
    HINT_ALWAYS, HINT_COLD, HINT_INLINE, HINT_NEVER, HINT_NO_UNWIND, Linkage,
};
use crate::names::{Crate, DefKind, FxMap, NONE};
use crate::types::conv::Conv;
use crate::types::ty::{TyId, TyKind};
use crate::types::{self, Scalar, Typed};
use decide::Time;
use draft::{Draft, Source};

/// The most an expanded function costs ([`Body::cost`]): one without a
/// hint, and one marked `#[inline]`.
const COST: u32 = 8;
const INLINE_COST: u32 = 16;
/// The most a body grows by.
const GROWTH: u32 = 400;
/// How far other crates' bodies are expanded for a program in one another,
/// and the most that one costs before.
const DEPTH: u32 = 8;
const PROGRAM_COST: u32 = 64;

/// A published body: a template's arenas
/// ([`crate::bodies::Template`]), each index relative to the body.
#[derive(Clone, Default)]
pub struct Body {
    pub locals: Vec<Local>,
    pub values: Vec<Value>,
    pub scalars: Vec<Scalar>,
    pub args: Vec<u32>,
    pub stmts: Vec<Stmt>,
    pub blocks: Vec<Block>,
    pub projections: Vec<Projection>,
    pub view_binds: Vec<ViewBind>,
    /// The file and node each statement node, from 1, was written at.
    pub nodes: Vec<(u32, u32)>,
    /// The file and literal of each text value.
    pub texts: Vec<(u32, u32)>,
    /// What an instance costs where it is called: about its instructions,
    /// a call's and its arguments' several.
    cost: u32,
    /// Whether it has an unwind edge.
    unwinds: bool,
    /// Whether it may not be spliced: it guards or suspends, or runs
    /// assembly.
    whole: bool,
    /// Whether it contains operations that [`crate::types::bymachine`]
    /// confirms on the constant machine when found in a non-library
    /// template (raw pointer dereferences, union field projections, unsafe
    /// calls, or associated constants beyond the entry chain).
    trusts: bool,
    reports: Reports,
}

/// What of a body reports the place it is at.
#[derive(Clone, Copy, Default)]
struct Reports {
    /// The call of a function that tracks its caller, or may.
    calls: bool,
    /// A check that may fail.
    checks: bool,
    /// Arithmetic that may overflow, which is checked or not as
    /// [`Overflow`] has it.
    overflows: bool,
}

/// Whether a body's arithmetic checks overflow.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Overflow {
    Checked,
    Wraps,
    /// As its client's does.
    Inherits,
}

type Versions = FxMap<u32, Rc<Body>>;

/// The expanded bodies.
#[derive(Default)]
pub struct Expanded {
    /// By their number. One that cannot be expanded has none.
    bodies: RefCell<FxMap<u32, Option<Rc<Body>>>>,
    /// Those that were asked for and are not among them.
    missed: RefCell<Vec<u32>>,
    /// Whether the library's bodies are expanded.
    any: Cell<bool>,
}

impl Expanded {
    pub fn any(&self) -> bool {
        self.any.get()
    }

    /// Body `at` with its small calls expanded.
    pub fn get(&self, at: u32) -> Option<Rc<Body>> {
        let known = self.bodies.borrow().get(&at).cloned();
        if known.is_none() && self.any() {
            self.missed.borrow_mut().push(at);
        }
        known.flatten()
    }
}

/// What the expansion needs to know beside the crate's bodies.
pub struct Request<'a> {
    /// The number of the crate's own bodies, before its instances.
    pub count: usize,
    pub linkage: &'a Linkage,
    /// Coherence head flags of local items (`HEAD_FUNDAMENTAL`).
    pub coherence: &'a FxMap<u32, u8>,
    /// By own body, whether its arithmetic checks overflow as its client's.
    pub inherits: Vec<bool>,
    /// Whether the crate checks overflow.
    pub checks: bool,
    /// Whether the crate is a staged standard library crate (`#![feature(staged_api)]`).
    pub staged: bool,
    /// The promoted borrows, by node key.
    pub promoted: &'a FxMap<u64, ()>,
}

/// The body that calls are expanded in.
#[derive(Clone, Copy)]
struct Caller {
    owner: u32,
    overflow: Overflow,
    /// Whether it tracks its caller.
    tracks: bool,
    time: Time,
}

/// A function that a call is expanded to.
struct Callee {
    def: u32,
    body: Rc<Body>,
    targs: Vec<TyId>,
    tracks: bool,
}

/// Expands bodies as they are asked for.
pub struct Expansion<'a> {
    k: &'a Crate,
    b: &'a Bodies,
    request: Request<'a>,
    into: &'a Expanded,
    known: Known,
}

/// What the expansion of one body leaves to the next.
#[derive(Default)]
struct Known {
    /// The body of each function the crate defines.
    body_of: FxMap<u32, u32>,
    /// The crate's functions and closures, each after those it calls, and
    /// the place of each body among them.
    order: Vec<u32>,
    place: Vec<u32>,
    /// The bodies of the crate that each one names.
    calls: Vec<Vec<u32>>,
    /// The closures of other functions that came into each body with a call
    /// expanded there.
    brought: FxMap<u32, Vec<u32>>,
    /// The place of the body that is expanded.
    at: u32,
    /// Other crates' expanded bodies.
    imported: FxMap<u32, Option<Rc<Body>>>,
    /// Those of the crate's `const fn`s as a program runs them, where they
    /// are others then, and other crates'.
    program: Versions,
    imported_program: Versions,
    /// How many of those it is within.
    depth: u32,
    /// Whether the body that is expanded for any time is another one as a
    /// program runs it.
    timed: bool,
    members: FxMap<(u32, TyId), Option<TyId>>,
}

struct Pass<'a> {
    k: &'a Crate,
    typed: &'a mut Typed,
    b: &'a Bodies,
    request: &'a Request<'a>,
    into: &'a Expanded,
    known: &'a mut Known,
}

impl<'a> Expansion<'a> {
    /// Expands into `into` those of the bodies `b` whose function's is
    /// `expected`.
    pub fn new(
        (k, typed): (&'a Crate, &mut Typed),
        (b, into): (&'a Bodies, &'a Expanded),
        request: Request<'a>,
        expected: impl Fn(&Typed, usize) -> bool,
    ) -> Expansion<'a> {
        let mut known = Known::default();
        for (at, body) in b.bodies[..request.count].iter().enumerate() {
            if published(b, at) && body.closure == NONE {
                known.body_of.insert(body.def, at as u32);
            }
        }
        into.any.set(true);
        // A closure is published with the function that it is written in.
        let function = |at: usize| match b.bodies[at].closure {
            NONE => at,
            _ => (known.body_of.get(&b.bodies[at].def)).map_or(at, |&own| own as usize),
        };
        let first =
            (0..request.count).filter(|&at| published(b, at) && expected(typed, function(at)));
        let first = first.map(|at| at as u32).collect();
        let mut expansion = Expansion {
            k,
            b,
            request,
            into,
            known,
        };
        typed.with_settled_instances(|typed| {
            expansion.pass(typed).callees_first();
            expansion.pass(typed).expand_all(first);
        });
        expansion
    }

    /// Expands those that were asked for and are not. Whether there were any:
    /// a constant's initializer is asked for too, and stays as it is.
    pub fn catch_up(&mut self, typed: &mut Typed) -> bool {
        let missed = self.into.missed.take();
        typed.with_settled_instances(|typed| self.pass(typed).expand_all(missed))
    }

    fn pass<'p>(&'p mut self, typed: &'p mut Typed) -> Pass<'p> {
        Pass {
            k: self.k,
            typed,
            b: self.b,
            request: &self.request,
            into: self.into,
            known: &mut self.known,
        }
    }
}

/// Whether function `def` is an intrinsic, which an instance's own
/// instructions do.
fn free(k: &Crate, typed: &Typed, def: u32) -> bool {
    k.is_intrinsic_fn(def) || crate::lower::intrinsic_decl(k, typed, def)
}

/// Whether function `def` is an intrinsic that never unwinds.
fn quiet(k: &Crate, typed: &Typed, def: u32) -> bool {
    crate::lower::intrinsic_decl(k, typed, def)
        && k.name(k.defs[def as usize].name) != "const_eval_select"
}

/// Whether body `at` is a function's or a closure's of the crate's own.
fn published(b: &Bodies, at: usize) -> bool {
    let body = &b.bodies[at];
    matches!(body.kind, BodyKind::Function { .. })
        && body.inline == NONE
        && body.source.0 < IMPORTED_FILE
}

impl Pass<'_> {
    /// Orders the crate's functions and closures, each after those it calls.
    fn callees_first(&mut self) {
        let count = self.request.count;
        self.known.calls = vec![Vec::new(); count];
        self.known.place = vec![NONE; count];
        let mut seen = vec![false; count];
        let mut stack: Vec<(u32, usize)> = Vec::new();
        for root in 0..count {
            if !published(self.b, root) || std::mem::replace(&mut seen[root], true) {
                continue;
            }
            stack.push((root as u32, self.calls(root)));
            while let Some((at, left)) = stack.last_mut() {
                let at = *at as usize;
                if *left == 0 {
                    self.known.place[at] = self.known.order.len() as u32;
                    self.known.order.push(at as u32);
                    stack.pop();
                    continue;
                }
                *left -= 1;
                let callee = self.known.calls[at][*left];
                if !std::mem::replace(&mut seen[callee as usize], true) {
                    let calls = self.calls(callee as usize);
                    stack.push((callee, calls));
                }
            }
        }
    }

    /// Expands the bodies `asked`, before each one those it calls, and then
    /// the closures that calls brought into it. Whether there was one to
    /// expand.
    fn expand_all(&mut self, mut asked: Vec<u32>) -> bool {
        let mut any = false;
        while !asked.is_empty() {
            any |= self.expand_each(&asked);
            let brought = &self.known.brought;
            let brought = asked.iter().filter_map(|at| brought.get(at)).flatten();
            let bodies = self.into.bodies.borrow();
            asked = brought
                .copied()
                .filter(|at| !bodies.contains_key(at))
                .collect();
        }
        any
    }

    fn expand_each(&mut self, asked: &[u32]) -> bool {
        let mut found = asked.to_vec();
        let mut places = Vec::new();
        while let Some(at) = found.pop() {
            let mut bodies = self.into.bodies.borrow_mut();
            if bodies.contains_key(&at) {
                continue;
            }
            bodies.insert(at, None);
            let place = |at: u32| self.known.place.get(at as usize).copied();
            if let Some(own) = place(at).filter(|&own| own != NONE) {
                places.push(own);
                let calls = self.known.calls[at as usize].iter();
                found.extend(calls.filter(|&&callee| place(callee) < Some(own)));
            }
        }
        places.sort_unstable();
        let any = !places.is_empty();
        // (It may be asked for one while another is expanded.)
        let outer = (self.known.at, std::mem::take(&mut self.known.depth));
        for place in places {
            self.known.at = place;
            self.expand_body(self.known.order[place as usize] as usize);
        }
        (self.known.at, self.known.depth) = outer;
        any
    }

    /// Notes which of the crate's own functions body `at` names, and gives
    /// their number.
    fn calls(&mut self, at: usize) -> usize {
        let owner = self.b.bodies[at].def;
        let values = &self.b.values[self.b.values_of(at)];
        let own = |value: &Value| {
            let item = self.item(owner, value)?;
            let TyKind::FnItem { def, .. } = self.typed.types.kind(item) else {
                return None;
            };
            self.known.body_of.get(&def).copied()
        };
        let calls: Vec<u32> = values.iter().filter_map(own).collect();
        let count = calls.len();
        self.known.calls[at] = calls;
        count
    }

    /// The function item that function value `value` is at every instance:
    /// for a trait's member, that of the implementation it selects.
    fn item(&mut self, caller: u32, value: &Value) -> Option<TyId> {
        let Rvalue::Function(def) = value.rvalue else {
            return None;
        };
        if !self.typed.traits.member_of.contains_key(&def) {
            return Some(value.ty);
        }
        if let Some(&known) = self.known.members.get(&(caller, value.ty)) {
            return known;
        }
        let k = self.k;
        let coherence = self.request.coherence;
        let is_fundamental = |d: u32| {
            k.imported.fundamental(d)
                || coherence
                    .get(&d)
                    .is_some_and(|&f| f & super::HEAD_FUNDAMENTAL != 0)
        };
        let member = self
            .typed
            .settled_member(k, caller, value.ty, &is_fundamental);
        self.known.members.insert((caller, value.ty), member);
        member
    }

    fn expand_body(&mut self, at: usize) {
        let load = |b: &Bodies| Draft::load(&Source::own(b, at));
        let Some(draft) = load(self.b) else {
            return;
        };
        let own = &self.b.bodies[at];
        let constant = types::is_const_fn(self.k, self.typed, own.def);
        let mut caller = Caller {
            owner: own.def,
            overflow: self.overflow(self.request.inherits[at], self.request.checks),
            tracks: own.closure == NONE && self.tracks(own.def),
            time: if constant { Time::Any } else { Time::Program },
        };
        let outer = std::mem::take(&mut self.known.timed);
        let mut body = self.expand(draft, caller);
        let timed = std::mem::replace(&mut self.known.timed, outer);
        if constant && own.closure == NONE && (timed || cfg!(debug_assertions)) {
            let mut version = |time| {
                caller.time = time;
                let body = self.expand(load(self.b)?, caller);
                Some(Rc::new(body))
            };
            let program = version(Time::Program).expect("it loaded before");
            assert!(timed || same(&program, &body), "it is another one");
            // One that always answers the same needs no more than that.
            if let Some(answer) = program.answer()
                && version(Time::Constant).is_some_and(|body| body.answer() == Some(answer))
            {
                body = Body::clone(&program);
            } else if timed {
                self.known.program.insert(at as u32, program);
            }
        }
        let body = Some(Rc::new(body));
        self.into.bodies.borrow_mut().insert(at as u32, body);
    }

    /// `draft`, a body's of `caller`, with its small calls expanded.
    fn expand(&mut self, mut draft: Draft, caller: Caller) -> Body {
        let (k, typed) = (self.k, &*self.typed);
        draft.construct(typed, &|def| quiet(k, typed, def));
        if draft.decide(k, typed, caller.time) && caller.time == Time::Any {
            self.known.timed = true;
        }
        let mut more = draft.simplify(self.typed);
        let mut grown = 0;
        let mut block = 0;
        while block < draft.blocks.len() {
            let mut from = 0;
            while let Some((stmt, v)) = draft.next_call(block, from) {
                from = stmt + 1;
                let Some(callee) = self.callee(&draft, v, caller) else {
                    continue;
                };
                if grown + callee.body.cost > GROWTH {
                    continue;
                }
                let site = (block as u32, stmt, v);
                let Callee { body, targs, .. } = &callee;
                if let Some(next) =
                    splice::splice(self.typed, &mut draft, site, (body, callee.tracks), targs)
                {
                    grown += callee.body.cost;
                    from = next;
                    more = true;
                    self.bring(callee.def);
                }
            }
            block += 1;
        }
        if more {
            draft.simplify(self.typed);
        } else if cfg!(debug_assertions) {
            let before = draft.shape();
            draft.simplify(self.typed);
            assert_eq!(before, draft.shape(), "a second look found more");
        }
        self.finish(draft, caller.overflow)
    }

    /// Notes that function `def` is expanded in the body at hand.
    fn bring(&mut self, def: u32) {
        let Some(&at) = self.known.body_of.get(&def) else {
            return;
        };
        let own = self.b.bodies[at as usize + 1..].iter();
        let own = own.take_while(|body| body.def == def && body.closure != NONE);
        let mut closures: Vec<u32> = (at + 1..).zip(own).map(|(at, _)| at).collect();
        closures.extend(self.known.brought.get(&at).into_iter().flatten());
        if !closures.is_empty() {
            let into = self.known.order[self.known.at as usize];
            let brought = self.known.brought.entry(into).or_default();
            closures.retain(|at| !brought.contains(at));
            brought.extend(closures);
        }
    }

    fn finish(&self, draft: Draft, overflow: Overflow) -> Body {
        let mut body = draft.finish(&|def| free(self.k, self.typed, def));
        body.trusts = self.trusts(&body);
        body.reports = self.reports(&body, overflow);
        body
    }

    /// Whether `body` contains operations that [`crate::types::bymachine`]
    /// confirms on the constant machine in a non-library template.
    fn trusts(&self, body: &Body) -> bool {
        let types = &self.typed.types;
        let adts = &self.typed.adts;
        for p in &body.projections {
            let base = match p.base {
                Place::Local(at) => body.locals[at as usize].ty,
                Place::Temporary(at) => body.values[at as usize].ty,
                Place::Projection(at) => body.projections[at as usize].ty,
                Place::Static(def) => self.typed.def_ty[def as usize],
            };
            if base == NONE {
                continue;
            }
            match (p.kind, types.kind(base)) {
                (ProjKind::Deref { .. }, TyKind::Pointer { .. }) => return true,
                (ProjKind::Field(_), TyKind::Adt { def, .. })
                    if adts
                        .of_def
                        .get(&def)
                        .is_some_and(|&at| adts.adts[at as usize].is_union) =>
                {
                    return true;
                }
                _ => {}
            }
        }
        let mut assoc = 0usize;
        for value in &body.values {
            match value.rvalue {
                Rvalue::Call { signature, .. } => {
                    if let TyKind::Function {
                        is_unsafe: true, ..
                    } = types.kind(signature)
                    {
                        return true;
                    }
                }
                Rvalue::Assoc { .. } => assoc += 1,
                _ => {}
            }
        }
        if assoc > 0 {
            let (mut run, mut at) = (0, 0);
            let mut seen = vec![false; body.blocks.len()];
            while !std::mem::replace(&mut seen[at as usize], true) {
                let block = body.blocks[at as usize];
                let stmts = &body.stmts[block.first as usize..block.end as usize];
                run += (stmts.iter())
                    .filter(|stmt| {
                        matches!(
                            stmt.kind,
                            StmtKind::Value(v)
                                if matches!(body.values[v as usize].rvalue, Rvalue::Assoc { .. })
                        )
                    })
                    .count();
                at = match block.term {
                    Term::Jump(next)
                    | Term::FalseEdge { real: next, .. }
                    | Term::Unwind { next, .. }
                    | Term::Cleanup { next, .. } => next,
                    _ => break,
                };
            }
            if run < assoc {
                return true;
            }
        }
        false
    }

    fn overflow(&self, inherits: bool, checks: bool) -> Overflow {
        match (inherits, checks) {
            (true, _) => Overflow::Inherits,
            (false, true) => Overflow::Checked,
            (false, false) => Overflow::Wraps,
        }
    }

    /// How the arithmetic of function `def` checks overflow.
    fn overflow_of(&self, def: u32) -> Overflow {
        let imported = &self.k.imported;
        match (self.known.body_of.get(&def), imported.origin(def)) {
            (Some(&at), _) => {
                self.overflow(self.request.inherits[at as usize], self.request.checks)
            }
            (None, Some((provider, _))) => {
                let checks = imported.artifact(provider).link.checks;
                self.overflow(imported.inherits_checks(def), checks)
            }
            (None, None) => self.overflow(false, self.request.checks),
        }
    }

    /// What of `body` reports its place, whose arithmetic checks `overflow`.
    fn reports(&self, body: &Body, overflow: Overflow) -> Reports {
        let (traits, k) = (&self.typed.traits, self.k);
        let mut found = Reports::default();
        for s in &body.stmts {
            match s.kind {
                StmtKind::Value(v) => match body.values[v as usize] {
                    Value {
                        rvalue: Rvalue::Call { callee, .. },
                        ..
                    } => {
                        if let Rvalue::Function(def) = body.values[callee as usize].rvalue {
                            found.calls |= self.tracks(def)
                                || traits.member_of.contains_key(&def)
                                || crate::lower::caller_location(k, def);
                        }
                    }
                    value => {
                        let checks = |overflows| super::template::checks(value, overflows);
                        let (always, checked) = (checks(false), checks(true));
                        found.overflows |= checked && !always;
                        found.checks |= always || checked && overflow != Overflow::Wraps;
                    }
                },
                // An index checks its bound.
                StmtKind::Project(p) => {
                    let kind = body.projections[p as usize].kind;
                    found.checks |= kind.operands().next().is_some();
                }
                _ => {}
            }
        }
        found
    }

    fn tracks(&self, def: u32) -> bool {
        self.typed.callers.tracked.contains_key(&def)
    }

    /// The function that call `v` of `draft` is expanded to, if it is a
    /// small one.
    fn callee(&mut self, draft: &Draft, v: u32, caller: Caller) -> Option<Callee> {
        let Rvalue::Call { callee, args, .. } = draft.values[v as usize].rvalue else {
            return None;
        };
        let item = self.item(caller.owner, &draft.values[draft.is(callee) as usize])?;
        let TyKind::FnItem {
            def, sig, targs, ..
        } = self.typed.types.kind(item)
        else {
            return None;
        };
        let TyKind::Function { c_abi, .. } = self.typed.types.kind(sig) else {
            return None;
        };
        if c_abi != Conv::Rust {
            return None;
        }
        let limit = self.limit(def)?;
        if self.typed.is_promotable(self.k, def) && draft.promotes(v, self.request.promoted) {
            return None;
        }
        let body = self.body(def, caller.time)?;
        // Do not splice a trusted standard library body that contains unsafe
        // operations or skipped associated constants into a non-library
        // `const fn`'s shared template: downstream constant evaluation trusts
        // staged callees by origin, whereas inlining them into a user template
        // would mark that template doubtful and force a full constant-machine
        // confirmation on every call. `Time::Program` still expands them.
        let staged_callee = self
            .k
            .imported
            .origin(def)
            .is_some_and(|(c, _)| self.k.imported.is_staged(c));
        if staged_callee && body.trusts && !self.request.staged && caller.time != Time::Program {
            if caller.time == Time::Any {
                self.known.timed = true;
            }
            return None;
        }
        let count = draft.args[args as usize];
        if body.whole
            || body.cost > limit
            || !body.takes(count)
            || body.reports.overflows && self.overflow_of(def) != caller.overflow
        {
            return None;
        }
        // The checks of a function that tracks its caller report its call,
        // which is no place of a check.
        let (tracks, reports) = (self.tracks(def), body.reports);
        if match (caller.tracks, tracks) {
            (true, false) => reports.calls || reports.checks,
            (false, true) => reports.checks,
            _ => false,
        } {
            return None;
        }
        // One that is called as a value reports its definition.
        let args = &draft.args[args as usize + 1..=(args + count) as usize];
        if args.iter().any(|&arg| {
            let value = draft.values[draft.is(arg) as usize].rvalue;
            matches!(value, Rvalue::Function(def) if self.tracks(def))
        }) {
            return None;
        }
        Some(Callee {
            def,
            body,
            targs: self.typed.types.list(targs).to_vec(),
            tracks,
        })
    }

    /// The most the body of function `def` may cost to be expanded, or
    /// `None` for one that is always called.
    fn limit(&self, def: u32) -> Option<u32> {
        let (k, typed) = (self.k, &*self.typed);
        let d = k.defs.get(def as usize)?;
        let imported = &k.imported;
        if d.kind != DefKind::Function
            || def == typed.drop_glue
            || typed.defines_opaque(def)
            || typed.naked.contains_key(&def)
            || typed.fn_features.contains_key(&def)
            || typed.async_fns.contains_key(&def)
            || k.foreign.contains_key(&def)
            || k.is_intrinsic_fn(def)
            || crate::lower::intrinsic_decl(k, typed, def)
        {
            return None;
        }
        let hints = match self.known.body_of.contains_key(&def) {
            true => self.request.linkage.hints.get(&def).copied().unwrap_or(0),
            false => {
                imported.origin(def)?;
                imported.hints(def)
            }
        };
        // (A panic that would leave a body which states that it does not
        // unwind aborts there, not in its caller.)
        if hints & (HINT_NEVER | HINT_COLD | HINT_NO_UNWIND) != 0 {
            return None;
        }
        Some(match hints & (HINT_INLINE | HINT_ALWAYS) {
            0 => COST,
            _ => INLINE_COST,
        })
    }

    /// The body of function `def`, for a caller that runs at `time`.
    fn body(&mut self, def: u32, time: Time) -> Option<Rc<Body>> {
        let program = time == Time::Program;
        if let Some(&at) = self.known.body_of.get(&def) {
            // (One that comes later is in a cycle with this one.)
            if self.known.place[at as usize] >= self.known.at {
                return None;
            }
            // A callee's arguments may select a function that no body names.
            if !self.into.bodies.borrow().contains_key(&at) {
                self.expand_all(vec![at]);
            }
            let version = self.known.program.get(&at);
            self.known.timed |= version.is_some() && time == Time::Any;
            let version = version.filter(|_| program).cloned();
            return version.or_else(|| self.into.bodies.borrow().get(&at)?.clone());
        }
        let body = self.import(def)?;
        if !self.k.imported.const_fn(def) || body.cost > PROGRAM_COST {
            return Some(body);
        }
        if !program {
            self.known.timed |= time == Time::Any;
            return Some(body);
        }
        if let Some(known) = self.known.imported_program.get(&def) {
            return Some(Rc::clone(known));
        }
        if self.known.depth == DEPTH {
            return Some(body);
        }
        // (Within itself, it is as its provider expanded it.)
        self.known.imported_program.insert(def, body);
        let caller = Caller {
            owner: def,
            overflow: self.overflow_of(def),
            tracks: self.tracks(def),
            time,
        };
        let draft = self.imported_draft(def)?;
        self.known.depth += 1;
        let body = Rc::new(self.expand(draft, caller));
        self.known.depth -= 1;
        self.known.imported_program.insert(def, Rc::clone(&body));
        Some(body)
    }

    fn imported_draft(&self, def: u32) -> Option<Draft> {
        let &at = self.typed.template_of.get(&def)?;
        let template = &self.typed.imported_templates[at as usize];
        Draft::load(&Source::imported(template, IMPORTED_FILE + at))
    }

    /// Another crate's function `def`, whose provider expanded it.
    fn import(&mut self, def: u32) -> Option<Rc<Body>> {
        if let Some(known) = self.known.imported.get(&def) {
            return known.clone();
        }
        self.typed.demand_body(def);
        let body = self.imported_draft(def);
        let body = body.map(|draft| Rc::new(self.finish(draft, self.overflow_of(def))));
        self.known.imported.insert(def, body.clone());
        body
    }
}

/// Whether the bodies have the same statements.
fn same(a: &Body, b: &Body) -> bool {
    let kinds = |body: &Body| -> Vec<StmtKind> { body.stmts.iter().map(|s| s.kind).collect() };
    let terms = |body: &Body| -> Vec<Term> { body.blocks.iter().map(|b| b.term).collect() };
    kinds(a) == kinds(b) && terms(a) == terms(b)
}

impl Body {
    /// Whether it takes `count` parameters, a variadic tail not among them.
    fn takes(&self, count: u32) -> bool {
        let is = |l: &Local, at| l.role == crate::bodies::Role::Parameter(at);
        let taken = (self.locals.iter())
            .filter(|l| matches!(l.role, crate::bodies::Role::Parameter(_)))
            .count();
        taken == count as usize && (0..count).all(|at| self.locals.iter().any(|l| is(l, at)))
    }

    /// The truth that it gives at every call and does nothing else for.
    fn answer(&self) -> Option<bool> {
        let &[
            Block {
                term: Term::Return(v),
                ..
            },
        ] = &self.blocks[..]
        else {
            return None;
        };
        if v == NONE {
            return None;
        }
        match (self.values[v as usize].rvalue, &self.stmts[..]) {
            (Rvalue::Scalar(at), &[_]) => match self.scalars[at as usize] {
                Scalar::Bool(answer) => Some(answer),
                _ => None,
            },
            _ => None,
        }
    }

    /// The file and node of statement node `node`.
    pub fn origin(&self, node: u32) -> (u32, u32) {
        self.nodes[node as usize - 1]
    }

    fn term_of(&self, block: u32) -> Term {
        self.blocks[block as usize].term
    }
}
