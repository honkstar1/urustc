//! What a debugger is told of the unit's code ([`crate::lowered::places`]):
//! the source of each instruction, the variables with their scopes and, once
//! every procedure is made, the files, names and types that these name.
//!
//! A variable is in the scope of its `let`, which starts once it has its first
//! value: the `x` on the right of `let x = x + 1` is the one before. The scope
//! that it is in itself is that of the variable below it on the storage stack.

mod names;
mod types;

pub use names::DebugInfo;
pub use types::capture_name;

use super::Lower;
use super::direct::{FIRST_PARAM_SLOT, RESULT_SLOT};
use super::func::Frame;
use super::generated::FRAME_SLOT;
use super::inside::FIRST_PART_SLOT;
use crate::bodies::{
    IMPORTED_FILE, IMPORTED_NODE, Known, Place as BodyPlace, ProjKind, Role, Rvalue, StmtKind,
    Term, Told,
};
use crate::lowered::places::{Detail, File, Name, Place, Places, Variable};
use crate::lowered::{Inst, Operand, Ty};
use crate::names::{FxMap, NONE};
use crate::syntax::NodeId;
use crate::types::closure::CaptureMode;
use crate::types::ty::{TyId, TyKind};
use urc_lowir::lowir_debug_info_h::{DP_PLACE, DP_SLOT};

/// The procedure being lowered: what its instructions are for, by nodes.
#[derive(Default)]
pub(super) struct Trace {
    /// The nodes of the runs, each with its file and scope.
    nodes: Vec<(u32, u32, u32)>,
    /// Those at which nothing begins, by their indices.
    quiet: Vec<u32>,
    /// The async blocks that are values: those are made where they begin.
    made: Vec<u32>,
    runs: Vec<(u32, u32)>,
    ends: Vec<u32>,
    scopes: Vec<u32>,
    /// The scope of each local that has one, or [`NONE`].
    scope_of: Vec<u32>,
    /// The local that the code at hand is in the scope of, and where each
    /// block begins.
    within: u32,
    /// The variables that are live and wait for their first values, each with
    /// its node, and the scope outside of them, which those are stored in.
    waiting: Vec<(u32, u32)>,
    outside: u32,
    entries: FxMap<u32, u32>,
    /// The scope of the variable made live last, if nothing was evaluated
    /// since, or 0: another of the same pattern shares it.
    fresh: u32,
    /// The value evaluated last with its node, if nothing was done since, and
    /// the variable that it was in the scope of.
    value: Option<(u32, u32, u32)>,
    /// Where the instructions begin that are for whatever comes next.
    joined: Option<u32>,
    /// Whether the block at hand has instructions for a node.
    begun: bool,
    /// The slots that hold the addresses that parameters are.
    addresses: FxMap<u32, u32>,
    /// The one that holds the address of an async body's frame.
    frame: Option<u32>,
}

impl Trace {
    fn scope(&self) -> u32 {
        match self.scope_of.get(self.within as usize) {
            Some(&scope) if scope != NONE => scope,
            _ => 0,
        }
    }
}

impl Lower<'_> {
    fn detail(&self) -> Option<Detail> {
        self.p.places.as_ref().map(|log| log.detail)
    }

    /// What the provider of imported file `file` says of it.
    fn told(&self, file: u32) -> Option<&Told> {
        let at = file.checked_sub(IMPORTED_FILE)?;
        self.sites?.get(at as usize)?.2.as_deref()
    }

    /// What local `local` of `frame`'s body is called, if it is a variable of
    /// the source.
    fn variable(&self, frame: Frame, local: usize) -> Option<Name> {
        self.named_local((frame.file, frame.locals), local)
    }

    /// As [`Self::variable`], of the body in `file` whose first local is
    /// `first`.
    fn named_local(&self, (file, first): (u32, usize), local: usize) -> Option<Name> {
        let l = &self.b.locals[first + local];
        if !l.is_variable() {
            return None;
        }
        if l.def != NONE {
            return Some(Name::Defined(l.def));
        }
        if l.known == Known::Awaited {
            return Some(Name::Awaited);
        }
        let names = &self.told(file)?.names;
        let at = names.binary_search_by_key(&(local as u32), |name| name.0);
        Some(Name::Told(file, at.ok()? as u32))
    }

    /// The name and the type of local `local` of body `at`, if it is a
    /// variable.
    fn saved_variable(&self, at: usize, local: usize) -> Option<(String, TyId)> {
        let first = self.b.ranges(at)[0].start;
        let name = self.named_local((self.b.bodies[at].source.0, first), local)?;
        Some((self.variable_name(name), self.b.locals[first + local].ty))
    }

    /// What the provider of body `at` calls each of its captures, and
    /// whether it holds a reference to that.
    fn told_captures(&self, at: usize) -> Option<&[(String, bool)]> {
        Some(&self.told(self.b.bodies[at].source.0)?.captures)
    }

    /// The names of the first `count` fields of async body `at`'s
    /// environment, parameters that it moves into locals first. One that a
    /// pattern takes apart is called as rustc calls it.
    fn held_params(&self, at: usize, count: usize) -> Vec<String> {
        let mut names: Vec<String> = (0..count).map(|index| format!("__arg{index}")).collect();
        let [_, values, stmts, _, projections] = self.b.ranges(at);
        for stmt in &self.b.stmts[stmts] {
            let StmtKind::Store {
                place: BodyPlace::Local(local),
                value,
            } = stmt.kind
            else {
                continue;
            };
            let Rvalue::Read(BodyPlace::Projection(from)) =
                self.b.values[values.start + value as usize].rvalue
            else {
                continue;
            };
            let from = self.b.projections[projections.start + from as usize];
            if let (BodyPlace::Local(0), ProjKind::Field(index)) = (from.base, from.kind)
                && let Some(name) = names.get_mut(index as usize)
                && let Some((known, _)) = self.saved_variable(at, local as usize)
            {
                *name = known;
            }
        }
        names
    }

    /// Whether the addresses of variables are kept for a debugger.
    pub(super) fn keeps_variables(&self) -> bool {
        self.detail() == Some(Detail::Everything)
    }

    /// Whether local `local` is a variable that always has a place.
    pub(super) fn keeps_variable(&self, frame: Frame, local: usize) -> bool {
        self.keeps_variables() && self.variable(frame, local).is_some()
    }

    /// Begins a procedure.
    pub(super) fn trace_begin(&mut self) {
        if self.p.places.is_some() {
            self.trace = Trace {
                within: NONE,
                scopes: vec![0],
                ..Trace::default()
            };
        }
    }

    /// The instructions from here on are for the node `node` of `frame`'s
    /// body.
    #[inline]
    pub(super) fn trace_node(&mut self, frame: Frame, node: u32) {
        if self.p.places.is_some() {
            self.trace_from((frame.file, node));
        }
    }

    fn trace_from(&mut self, node: (u32, u32)) {
        self.trace_in(self.trace.scope(), node);
    }

    fn trace_in(&mut self, scope: u32, (file, node): (u32, u32)) {
        let trace = &mut self.trace;
        let at = trace.joined.take().unwrap_or(self.p.insts.len() as u32);
        trace.begun = true;
        let entry = (file, node, scope);
        let last = (trace.nodes.len() as u32).wrapping_sub(1);
        if trace.nodes.last() == Some(&entry) && trace.quiet.last() != Some(&last) {
            return;
        }
        let id = trace.nodes.len() as u32;
        trace.nodes.push(entry);
        match trace.runs.last_mut() {
            Some(last) if last.0 == at => last.1 = id,
            _ => trace.runs.push((at, id)),
        }
    }

    /// The instructions from here on are the declaration's: those that only
    /// unwinding gets to, and a shared panic.
    #[inline]
    pub(super) fn trace_declared(&mut self) {
        if self.p.places.is_some() {
            self.trace.within = NONE;
            self.trace_from((NONE, NONE));
        }
    }

    /// The current block ends here.
    #[inline]
    pub(super) fn trace_end(&mut self) {
        if self.p.places.is_some() {
            let last = (self.trace.nodes.len() as u32).checked_sub(1);
            self.trace.ends.push(last.unwrap_or(NONE));
        }
    }

    /// Block `block` of the body begins.
    #[inline]
    pub(super) fn trace_block(&mut self, block: u32) {
        self.trace.begun = false;
        if self.detail() > Some(Detail::Lines) {
            let entries = &self.trace.entries;
            self.trace.within = entries.get(&block).copied().unwrap_or(NONE);
        }
    }

    /// Block `block` ends with `term`, which is for node `node`, and what it
    /// leads to begins as it ends. A jump belongs to what it is after: that
    /// from an arm to what follows the `match` is not at the `match`.
    #[inline]
    pub(super) fn trace_term(&mut self, frame: Frame, term: Term, node: u32) {
        // A constant is made as it is returned, when the variables are gone.
        let made = self.p.insts.len() as u32;
        if let (Term::Return(value), Some((last, _, within))) = (term, self.trace.value)
            && last == value
            && self.trace.runs.last().is_some_and(|run| run.0 == made)
        {
            self.trace.within = within;
        }
        if !(self.trace.begun && self.trace.joined.is_none() && matches!(term, Term::Jump(_))) {
            self.trace_node(frame, node);
        }
        if self.detail() > Some(Detail::Lines) {
            let next = match term {
                Term::Jump(next)
                | Term::FalseEdge { real: next, .. }
                | Term::Unwind { next, .. }
                | Term::Cleanup { next, .. }
                | Term::Suspend { next, .. } => [next, NONE],
                Term::Branch { then, els, .. } => [then, els],
                Term::Return(_)
                | Term::Unreachable
                | Term::Open
                | Term::Resume
                | Term::Cancelled => [NONE; 2],
            };
            for next in next.into_iter().filter(|&next| next != NONE) {
                let within = self.trace.within;
                self.trace.entries.entry(next).or_insert(within);
            }
        }
    }

    /// Statement `kind` of `frame`'s body, which is for node `node`, comes.
    #[inline]
    pub(super) fn trace_stmt(&mut self, frame: Frame, kind: StmtKind, node: u32) {
        let Some(detail) = self.detail() else {
            return;
        };
        if detail > Detail::Lines {
            match kind {
                StmtKind::Live(local) => self.trace_live(frame, local),
                StmtKind::Dead(local) => self.trace_dead(frame, local),
                StmtKind::EndStorage { first, .. } => self.trace_dead(frame, first),
                _ => {}
            }
        }
        if Self::is_noop_stmt(kind) {
            return;
        }
        self.trace.fresh = 0;
        let value = self.trace.value.take();
        // What takes the value of a `match` reads it: its arms had its line.
        if let StmtKind::Value(value) = kind
            && let Rvalue::Read(crate::bodies::Place::Local(local)) =
                self.b.values[frame.values + value as usize].rvalue
            && self.b.locals[frame.locals + local as usize].role == Role::Merge
        {
            self.trace.joined = Some(self.p.insts.len() as u32);
            self.trace.value = Some((value, NONE, self.trace.within));
            return;
        }
        // (A `let` is nothing itself.)
        if let StmtKind::Value(value) = kind
            && self.trace.joined.is_some()
            && let Rvalue::Unit = self.b.values[frame.values + value as usize].rvalue
        {
            return;
        }
        let scope = self.scope_of_stmt(kind, node);
        // A `let` that stores it is where the debugger already was.
        if let (StmtKind::Store { value, .. }, Some((last, NONE, _))) = (kind, value)
            && last == value
        {
            self.trace_in(scope, (frame.file, node));
            self.trace.quiet.push(self.trace.nodes.len() as u32 - 1);
            return;
        }
        let node = match (kind, value) {
            (StmtKind::Value(value), _) => {
                self.trace.value = Some((value, node, self.trace.within));
                node
            }
            // A value is stored where it is: an arm's is not at the `if`.
            (StmtKind::Store { value, .. }, Some((last, at, _))) if last == value => at,
            _ => node,
        };
        // (What a closure's body finds of its captures first is no line of it.)
        if matches!(kind, StmtKind::Project(_)) && self.trace.nodes.len() == 1 {
            return;
        }
        self.trace_in(scope, (frame.file, node));
        if let StmtKind::Value(value) = kind
            && let value = self.b.values[frame.values + value as usize]
            && matches!(value.rvalue, Rvalue::Aggregate { .. })
            && self.typed.types.generated(value.ty).is_some()
        {
            self.trace.made.push(self.trace.nodes.len() as u32 - 1);
        }
    }

    /// The scope of statement `kind` for node `node`. What gives the variables
    /// of a pattern their values comes after all of them are live.
    fn scope_of_stmt(&mut self, kind: StmtKind, node: u32) -> u32 {
        let trace = &mut self.trace;
        let stored = match kind {
            StmtKind::Store {
                place: crate::bodies::Place::Local(local),
                ..
            } => local,
            _ => NONE,
        };
        // (A part of what is matched may have to be found again first.)
        let found = matches!(kind, StmtKind::Project(_) | StmtKind::Select { .. });
        let waits = |of: &(u32, u32)| found || of.0 == stored || of.1 == node;
        if !trace.waiting.iter().any(waits) {
            trace.waiting.clear();
            return trace.scope();
        }
        trace.waiting.retain(|of| of.0 != stored);
        trace.outside
    }

    /// The variable that local `local`'s storage is above, if any.
    fn variable_below(&self, frame: Frame, local: u32) -> u32 {
        let mut at = self.b.locals[frame.locals + local as usize].parent;
        while at != NONE {
            let local = &self.b.locals[frame.locals + at as usize];
            if local.role == Role::Binding && self.variable(frame, at as usize).is_some() {
                break;
            }
            at = local.parent;
        }
        at
    }

    fn trace_live(&mut self, frame: Frame, local: u32) {
        let at = local as usize;
        if self.b.locals[frame.locals + at].role != Role::Binding
            || self.variable(frame, at).is_none()
        {
            return;
        }
        if self.trace.scope_of.len() <= at {
            self.trace.scope_of.resize(at + 1, NONE);
        }
        if self.trace.scope_of[at] == NONE {
            let below = self.variable_below(frame, local);
            let parent = match self.trace.scope_of.get(below as usize) {
                Some(&scope) if scope != NONE => scope,
                _ => 0,
            };
            let scope = match self.trace.fresh == parent && parent != 0 {
                true => parent,
                false => {
                    self.trace.scopes.push(parent);
                    self.trace.scopes.len() as u32 - 1
                }
            };
            self.trace.fresh = scope;
            self.trace.scope_of[at] = scope;
        }
        if self.trace.waiting.is_empty() {
            self.trace.outside = self.trace.scope();
        }
        let source = self.b.locals[frame.locals + at].source;
        self.trace.waiting.push((local, source));
        self.trace.within = local;
    }

    fn trace_dead(&mut self, frame: Frame, local: u32) {
        let mut at = self.trace.within;
        while at != NONE && at != local {
            at = self.b.locals[frame.locals + at as usize].parent;
        }
        if at == local {
            self.trace.within = self.variable_below(frame, local);
        }
    }

    /// Keeps the addresses of `frame`'s variables that are passed by theirs
    /// or that the caller has the object of, as the body begins.
    pub(super) fn keep_addresses(&mut self, frame: Frame) {
        if !self.keeps_variables() {
            return;
        }
        for local in 0..self.f.local_slots.len() {
            // (What a closure captures is in its first parameter.)
            if self.b.locals[frame.locals + local].role != Role::Parameter(0)
                && self.variable(frame, local).is_none()
            {
                continue;
            }
            let (slot, _) = self.in_slot(self.f.local_slots[local]);
            if let Some(param) = param_of(slot)
                && !self.trace.addresses.contains_key(&param)
            {
                let kept = self.slot(Ty::Ptr);
                self.trace.addresses.insert(param, kept);
                self.emit(Inst::Store {
                    ty: Ty::Ptr,
                    value: Operand::Param(param),
                    slot: kept,
                });
            }
        }
    }

    /// Keeps the address `base` of the frame of the async body that is being
    /// lowered.
    pub(super) fn keep_frame(&mut self, base: Operand) {
        if self.keeps_variables() {
            let slot = self.slot(Ty::Ptr);
            self.trace.frame = Some(slot);
            self.emit(Inst::Store {
                ty: Ty::Ptr,
                value: base,
                slot,
            });
        }
    }

    /// The slot that `slot` is a part of, and where.
    fn in_slot(&self, slot: u32) -> (u32, u32) {
        match slot.checked_sub(FIRST_PART_SLOT) {
            Some(part) if slot < FIRST_PARAM_SLOT => self.f.parts.place(part),
            _ => (slot, 0),
        }
    }

    /// Where the variable in slot `slot` is: a slot of the procedure, the way
    /// from there and an offset.
    fn place_of(&self, slot: u32) -> Option<(u32, u32, u32)> {
        if (FRAME_SLOT..NONE).contains(&slot) {
            let offset = *(self.f.activation.slots).get((slot - FRAME_SLOT) as usize)?;
            return Some((self.trace.frame?, DP_SLOT.0, u32::try_from(offset).ok()?));
        }
        let (slot, offset) = self.in_slot(slot);
        if (slot as usize) < self.f.slot_types.len() {
            return Some((slot, 0, offset));
        }
        let kept = self.trace.addresses.get(&param_of(slot)?)?;
        Some((*kept, DP_SLOT.0, offset))
    }

    /// Ends the procedure of body `at`, whose records the next finished
    /// function takes.
    pub(super) fn trace_finish(&mut self, frame: Frame, at: usize) {
        let Some(detail) = self.detail() else {
            return;
        };
        let trace = std::mem::take(&mut self.trace);
        let declared = self.declared(at);
        let mut places = Places {
            scopes: trace.scopes.clone(),
            ..Places::default()
        };
        // A body whose source is not known here has no places, and then no
        // variables.
        let Some(declared) = declared else {
            return;
        };
        places.list.push(declared);
        let mut ids = Vec::with_capacity(trace.nodes.len());
        let mut last = (NONE, NONE);
        let mut quiet = trace.quiet.iter().copied().peekable();
        let mut made = trace.made.iter().copied().peekable();
        for (at, &(file, node, scope)) in (0..).zip(&trace.nodes) {
            let quiet = quiet.next_if_eq(&at).is_some();
            let made = made.next_if_eq(&at).is_some();
            let known = last == (file, node);
            last = (file, node);
            let place = match places.list.last() {
                Some(&place) if known && !made => Some(place),
                _ if file == NONE => Some(declared),
                _ => self.place_in(file, node, made),
            };
            let place = place.unwrap_or(declared);
            // Code right at the declaration would be taken for what puts the
            // parameters in their places.
            let same = file != NONE && Place { scope: 0, ..place } == declared;
            let column = if quiet {
                0
            } else {
                place.column + u32::from(same)
            };
            if quiet || made || same {
                last = (NONE, NONE);
            }
            let place = Place {
                scope,
                column,
                ..place
            };
            if places.list.last() != Some(&place) {
                places.list.push(place);
            }
            ids.push(places.list.len() as u32 - 1);
        }
        let id = |node: u32| ids.get(node as usize).copied().unwrap_or(0);
        places
            .runs
            .extend(trace.runs.iter().map(|&(at, node)| (at, id(node))));
        places.ends.extend(trace.ends.iter().map(|&node| id(node)));
        if detail > Detail::Lines {
            self.variables(frame, &trace, &mut places);
            self.captured(frame, at, &mut places);
        }
        let index = self.p.functions.len() as u32;
        if let Some(log) = &mut self.p.places {
            log.made.push((index, Box::new(places)));
        }
    }

    fn variables(&mut self, frame: Frame, trace: &Trace, places: &mut Places) {
        self.trace.addresses.clone_from(&trace.addresses);
        self.trace.frame = trace.frame;
        for local in 0..self.f.local_slots.len() {
            let l = self.b.locals[frame.locals + local];
            let Some(name) = self.variable(frame, local) else {
                continue;
            };
            let Some((slot, path, offset)) = self.place_of(self.f.local_slots[local]) else {
                continue;
            };
            let (scope, parameter) = match l.role {
                Role::Parameter(at) => (0, at + 1),
                _ => match trace.scope_of.get(local) {
                    Some(&scope) if scope != NONE => (scope, 0),
                    _ => continue,
                },
            };
            let declared = self.located(frame.file, l.source);
            places.variables.push(Variable {
                slot,
                path,
                offset,
                ty: l.ty,
                name,
                declared,
                scope,
                parameter,
            });
        }
    }

    /// Adds what the closure or async body `at` captured, by the names it has
    /// for the source: it is in the environment that is the body's first
    /// parameter, or behind that.
    fn captured(&mut self, frame: Frame, at: usize, places: &mut Places) {
        let typed = self.typed;
        let Some(shape) = typed.types.closures.get(self.b.bodies[at].closure as usize) else {
            return;
        };
        let Some(&slot) = self.f.local_slots.first().filter(|_| !self.f.omit_env) else {
            return;
        };
        let Some((kept, mut path, mut offset)) = self.place_of(slot) else {
            return;
        };
        let mut env = self.b.locals[frame.locals].ty;
        if let TyKind::Reference { referent, .. } = typed.types.kind(env) {
            env = referent;
            // The slot holds its address, which can't be behind another. (An
            // async body's is its frame.)
            if slot < FRAME_SLOT {
                if path != 0 || offset != 0 {
                    return;
                }
                path = DP_SLOT.0;
            }
        }
        let mut closure = self.b.bodies[at].closure;
        // The future of an async closure's call holds the closure last.
        if shape.is_call_future() {
            let Some((last, &held)) = typed.types.product(env).iter().enumerate().next_back()
            else {
                return;
            };
            offset += typed.layouts.offset(env, last as u32) as u32;
            (env, closure) = (held, shape.maker);
        }
        let fields = typed.types.product(env).iter();
        // By its definition, and whether it is behind a reference.
        let captures: Vec<(u32, bool)> = match self.told(frame.file) {
            Some(told) => told.captures.iter().map(|c| (NONE, c.1)).collect(),
            None => (typed.closures.recs[closure as usize].captures.iter())
                .map(|c| (c.root, c.mode != CaptureMode::ByValue))
                .collect(),
        };
        for (index, (&field, &(root, by_reference))) in (0..).zip(fields.zip(&captures)) {
            let (ty, path) = match (by_reference, typed.types.kind(field)) {
                (false, _) => (field, path),
                (_, TyKind::Reference { referent, .. }) if typed.types.is_thin(referent) => {
                    (referent, path | DP_PLACE.0)
                }
                _ => continue,
            };
            let declared = self.k.defs.get(root as usize);
            let declared = declared.map(|d| (d.file, d.node));
            let declared = declared.and_then(|(file, node)| self.located(file, node));
            places.variables.push(Variable {
                slot: kept,
                path,
                offset: offset + typed.layouts.offset(env, index) as u32,
                ty,
                name: match root {
                    NONE => Name::ToldCapture(frame.file, index),
                    _ => Name::Captured(closure, index),
                },
                declared,
                scope: 0,
                parameter: 0,
            });
        }
    }

    /// The place of the node `node` of unit `file`: of a block its end.
    fn located(&mut self, file: u32, node: u32) -> Option<Place> {
        self.place_in(file, node, false)
    }

    /// As [`Self::located`], or where the node begins.
    fn place_in(&mut self, file: u32, node: u32, begins: bool) -> Option<Place> {
        if let Some(at) = file.checked_sub(IMPORTED_FILE) {
            let &(named, line, column) = self.told(file)?.places.get(node as usize)?;
            let krate = self.sites?[at as usize].0;
            return (named != NONE).then_some(Place {
                file: File { krate, file: named },
                line,
                column,
                scope: 0,
            });
        }
        if self.k.files.len() <= file as usize {
            return None;
        }
        let expansion = self.expansion?;
        let node = NodeId::from_index(node);
        let (file, line, column) =
            expansion.debug_location(self.k, (file, node), begins, &mut self.lines);
        Some(Place {
            file: File { krate: NONE, file },
            line,
            column,
            scope: 0,
        })
    }

    /// Where the function or closure of body `at` is declared.
    fn declared(&mut self, at: usize) -> Option<Place> {
        let record = self.b.bodies[at];
        if record.source.0 >= IMPORTED_FILE {
            return self.located(record.source.0, IMPORTED_NODE);
        }
        let (file, node) = match self.typed.closures.recs.get(record.closure as usize) {
            Some(closure) => (closure.file, closure.node),
            None => {
                let d = self.k.defs.get(record.def as usize)?;
                (d.file, d.node)
            }
        };
        self.located(file, node)
    }
}

/// The parameter whose object slot `slot` stands for.
fn param_of(slot: u32) -> Option<u32> {
    (FIRST_PARAM_SLOT..=RESULT_SLOT)
        .contains(&slot)
        .then(|| RESULT_SLOT - slot)
}
