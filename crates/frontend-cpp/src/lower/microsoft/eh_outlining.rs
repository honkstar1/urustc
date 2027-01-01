//! Destructors that run while a C++ exception passes, as Microsoft's runtime
//! wants them.
//!
//! The runtime calls an unwind action for each state it leaves, with another
//! frame on the stack than the function's. A landing pad's code runs from one
//! block to the next, so each stretch up to a jump becomes a state whose action
//! is a function of its own, and the jump's target the state after it. The
//! actions reach the function's locals through `env`, an array of their
//! addresses. Where a stretch only calls a function with the address of one
//! local, as most destructors are called, the action is that function itself,
//! and gets the address. In the function a landing pad only names its state.
//!
//! At the entry `__urc_eh_frame(env, help)` gives the backend the frame's two
//! slots, and `__urc_eh_states.N((mark, next, action, local)...)` the states,
//! with zero for the local of an action that gets `env`. Neither has code.
//! `__urc_eh_tries.N`, also no code, names the
//! handlers, and `__urc_eh_here()` after each `eh_try` of a `try` with handlers
//! is a call that has its landing pad, where the runtime goes on after one. `next` is -1 after the last one; `action` is 0
//! for none. A terminate region is a state whose action calls the helper.
use super::ir_symbol_model_h::IPK_ARRAY_ELEMENT;
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::{Instruction, SymbolId, Value, kNoId};
use super::lowir_model_h::ValueKind;
use super::lowir_program_h::FunctionBody;
use super::lowir_types_h::{ComparePredicate, Opcode, Type, TypeKind};
use super::microsoft_eh_handlers_cpp::{Handlers, extract};
use super::seh_outlining_cpp::{Draft, Failure, demote, slots_of};
use std::collections::{BTreeMap, BTreeSet};

/// What a called function means in a landing pad.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum EhCall {
    Other,
    /// A part of a `catch` handler or of a `throw` of the Itanium runtime.
    Handler,
    /// The test of a handler, and a way out of one.
    Catch,
    Leave,
    /// The helper of a terminate region.
    Terminate,
}

const HANDLERS: Failure = c"unsupported for x86_64-pc-windows-msvc: C++ exception handlers \
    (catch, noexcept and function-try-blocks)";

fn pointer() -> Type {
    Type::pointer(8)
}

fn word() -> Type {
    Type::scalar(TypeKind::I32)
}

fn void() -> Type {
    Type::scalar(TypeKind::Void)
}

/// One state: the blocks of its action and the state after it.
pub(crate) struct State {
    blocks: Vec<usize>,
    pub next: i32,
    /// The helper that the action calls, for a terminate region.
    terminates: Option<SymbolId>,
    /// The handlers of the `try` whose state this is.
    catches: Vec<usize>,
    /// The function that is the action, and the slot whose address it gets.
    direct: Option<(SymbolId, u32)>,
}

impl State {
    /// A `try`, or the state of its handlers: nothing is left when one is.
    pub fn acts(&self) -> bool {
        !self.blocks.is_empty() || self.terminates.is_some()
    }

    /// The function that is the action, if none needs to be made.
    pub fn calls(&self) -> Option<SymbolId> {
        self.direct.map(|(callee, _)| callee)
    }
}

/// The states of one function, and the state of each landing pad's block.
pub(crate) struct Plan {
    draft: Draft,
    pub states: Vec<State>,
    landings: BTreeMap<usize, i32>,
    env: Vec<u32>,
    pub handlers: Handlers,
}

/// Every operand of the instructions with which `plan` asks for symbols.
pub(crate) struct Symbols {
    /// The action of each state.
    pub actions: Vec<SymbolId>,
    /// The mark of each state in its landing pad.
    pub marks: Vec<SymbolId>,
    /// `__urc_eh_frame`, with the parameters of `frame_parameters`.
    pub frame: SymbolId,
    /// `__urc_eh_states.N`, with the parameters of `state_parameters`.
    pub list: SymbolId,
    /// The function of each handler.
    pub handlers: Vec<SymbolId>,
    /// `__urc_eh_tries.N`, with the parameters of `try_parameters`.
    pub tries: SymbolId,
    /// `__urc_eh_here`.
    pub here: SymbolId,
}

pub(crate) fn try_parameters(handlers: usize) -> Vec<Type> {
    [word(), word(), word(), pointer(), pointer(), pointer()].repeat(handlers)
}

pub(crate) fn frame_parameters() -> [Type; 2] {
    [pointer(), pointer()]
}

pub(crate) fn state_parameters(states: usize) -> Vec<Type> {
    [pointer(), word(), pointer(), pointer()].repeat(states)
}

/// Whether `inst` opens a region whose landing pad it names: `eh_try`, or
/// `eh_cleanup` with a block.
pub(crate) fn opens(inst: &Instruction) -> bool {
    matches!(inst.op, Opcode::EhTry | Opcode::EhCleanup) && inst.ops[0].kind == ValueKind::Block
}

fn is_marker(op: Opcode) -> bool {
    matches!(
        op,
        Opcode::EhTry
            | Opcode::EhCleanup
            | Opcode::EhCatch
            | Opcode::EhFilter
            | Opcode::EhCatchAll
            | Opcode::EhEnd
    )
}

/// The block that `block` ends in a jump to.
fn jumps_to(draft: &Draft, block: usize) -> Option<usize> {
    let last = draft.blocks[block].last()?;
    (last.op == Opcode::Jump).then(|| last.ops[0].index as usize)
}

struct Walk<'a> {
    draft: &'a Draft,
    calls: &'a dyn Fn(SymbolId) -> EhCall,
    handlers: &'a Handlers,
    /// See `outer_pads`.
    outer: BTreeMap<usize, usize>,
    states: Vec<State>,
    known: BTreeMap<usize, i32>,
    path: BTreeSet<usize>,
}

impl Walk<'_> {
    /// The terminate helper that `head` leads to, when it calls nothing else
    /// on any way there: a pad of a function that does not throw, which may
    /// reach the call through blocks with no handler marker. A handler calls
    /// `__cxa_begin_catch` first. Destructors that come first make `head` an
    /// action of its own.
    fn terminator(&self, head: usize) -> Option<SymbolId> {
        let mut found = None;
        let mut work = vec![head];
        let mut seen = BTreeSet::from([head]);
        while let Some(block) = work.pop() {
            // A handler may take the exception on the way.
            if self.handlers.tests.contains_key(&block) {
                return None;
            }
            let call = self.draft.blocks[block]
                .iter()
                .find(|inst| inst.op == Opcode::Call);
            if let Some(inst) = call {
                let symbol = inst.ops[0].index;
                if inst.ops[0].kind != ValueKind::Symbol
                    || (self.calls)(symbol) != EhCall::Terminate
                {
                    return None;
                }
                // Nothing comes back from it.
                found = Some(symbol);
                continue;
            }
            for target in self.draft.targets_but_guards(block) {
                if seen.insert(target) {
                    work.push(target);
                }
            }
        }
        found
    }

    /// The state whose action starts at `head`.
    fn state(&mut self, head: usize) -> Result<i32, Failure> {
        if let Some(&state) = self.known.get(&head) {
            return Ok(state);
        }
        self.path.insert(head);
        if self.handlers.tests.contains_key(&head) {
            return self.attempt(head);
        }
        let mut blocks = vec![head];
        let mut inside = BTreeSet::from([head]);
        let mut at = 0;
        let terminates = self.terminator(head);
        let exit = loop {
            if terminates.is_some() {
                break None;
            }
            let mut exits = BTreeSet::new();
            while at < blocks.len() {
                let block = blocks[at];
                at += 1;
                match jumps_to(self.draft, block) {
                    Some(target) => _ = exits.insert(target),
                    None => {
                        for target in self.draft.targets_but_guards(block) {
                            if inside.insert(target) {
                                blocks.push(target);
                            }
                        }
                    }
                }
            }
            exits.retain(|target| !inside.contains(target));
            let only = exits.first().copied();
            match only {
                Some(target) if exits.len() == 1 && !self.path.contains(&target) => {
                    break Some(target);
                }
                None => break None,
                // A loop, or paths that part for good: all of it is one action.
                _ => {
                    for target in exits {
                        inside.insert(target);
                        blocks.push(target);
                    }
                }
            }
        };
        if terminates.is_some() {
            blocks.clear();
        }
        let mut acts = terminates.is_some();
        for &block in &blocks {
            for inst in &self.draft.blocks[block] {
                match inst.op {
                    Opcode::Exception | Opcode::ExceptionSelector | Opcode::Throw => {
                        return Err(HANDLERS);
                    }
                    Opcode::Call
                        if inst.ops[0].kind == ValueKind::Symbol
                            && (self.calls)(inst.ops[0].index) == EhCall::Handler =>
                    {
                        return Err(HANDLERS);
                    }
                    Opcode::Jump | Opcode::Resume => {}
                    op => acts |= !is_marker(op),
                }
            }
        }
        let resumed = || {
            blocks.iter().chain([&head]).find_map(|&block| {
                let last = self.draft.blocks[block].last()?;
                (last.op == Opcode::Resume).then(|| self.outer.get(&block).copied())?
            })
        };
        let next = match exit.or_else(resumed) {
            Some(target) if !self.path.contains(&target) => self.state(target)?,
            _ => -1,
        };
        self.path.remove(&head);
        let state = if acts {
            self.states.push(State {
                blocks,
                next,
                terminates,
                catches: Vec::new(),
                direct: None,
            });
            self.states.len() as i32 - 1
        } else {
            next
        };
        self.known.insert(head, state);
        Ok(state)
    }

    /// The state of the `try` whose tests start at `head`.
    fn attempt(&mut self, head: usize) -> Result<i32, Failure> {
        let mut catches = Vec::new();
        let mut at = head;
        while let Some(test) = self.handlers.tests.get(&at) {
            catches.push(test.handler);
            at = test.next;
        }
        let next = self.state(at)?;
        self.path.remove(&head);
        self.states.push(State {
            blocks: Vec::new(),
            next,
            terminates: None,
            catches,
            direct: None,
        });
        let state = self.states.len() as i32 - 1;
        self.known.insert(head, state);
        Ok(state)
    }
}

/// Numbers the states in preorder, so that those inside a `try` follow its
/// own, and adds after them the state of its handlers.
fn in_preorder(states: Vec<State>, landings: &mut BTreeMap<usize, i32>) -> Vec<State> {
    let mut children = vec![Vec::new(); states.len()];
    let mut work = Vec::new();
    for (at, state) in states.iter().enumerate().rev() {
        match usize::try_from(state.next) {
            Ok(next) => children[next].push(at),
            Err(_) => work.push((at, false)),
        }
    }
    let mut number = vec![-1; states.len()];
    let mut old: Vec<Option<State>> = states.into_iter().map(Some).collect();
    let mut made: Vec<State> = Vec::new();
    while let Some((at, done)) = work.pop() {
        if done {
            let next = made[number[at] as usize].next;
            made.push(State {
                blocks: Vec::new(),
                next,
                terminates: None,
                catches: Vec::new(),
                direct: None,
            });
            continue;
        }
        let mut state = old[at].take().expect("a state has one parent");
        if let Ok(next) = usize::try_from(state.next) {
            state.next = number[next];
        }
        number[at] = made.len() as i32;
        if !state.catches.is_empty() {
            work.push((at, true));
        }
        made.push(state);
        work.extend(children[at].iter().map(|&child| (child, false)));
    }
    for state in landings.values_mut() {
        if *state >= 0 {
            *state = number[*state as usize];
        }
    }
    made
}

/// Calls `visit` for each instruction, with the block, its place there and the
/// pads of the regions it is in, each with whether control is in that pad
/// already. One that opens or ends a region is in it. Pads that are not
/// `entered` are left out.
fn in_regions(
    draft: &Draft,
    entered: impl Fn(usize) -> bool,
    mut visit: impl FnMut(usize, usize, &Instruction, &[(usize, bool)]),
) {
    let mut seen = BTreeSet::from([draft.layout[0]]);
    let mut work = vec![(draft.layout[0], Vec::<(usize, bool)>::new())];
    while let Some((block, mut regions)) = work.pop() {
        for (at, inst) in draft.blocks[block].iter().enumerate() {
            if opens(inst) {
                let pad = inst.ops[0].index as usize;
                if entered(pad) && seen.insert(pad) {
                    let mut inside = regions.clone();
                    inside.push((pad, true));
                    work.push((pad, inside));
                }
                regions.push((pad, false));
                visit(block, at, inst, &regions);
                continue;
            }
            visit(block, at, inst, &regions);
            if inst.op == Opcode::EhEnd {
                regions.pop();
                continue;
            }
            for (_, value) in draft.each(inst) {
                let target = value.index as usize;
                if value.kind == ValueKind::Block && seen.insert(target) {
                    work.push((target, regions.clone()));
                }
            }
        }
    }
}

/// For each block that ends in `resume` with a region still open around the
/// one whose pad led there: the pad of that region, where it goes on.
fn outer_pads(draft: &Draft) -> BTreeMap<usize, usize> {
    let mut outer = BTreeMap::new();
    in_regions(
        draft,
        |_| true,
        |block, _, inst, regions| {
            if inst.op == Opcode::Resume
                && let Some(&(pad, _)) = regions.iter().rev().find(|region| !region.1)
            {
                outer.insert(block, pad);
            }
        },
    );
    outer
}

/// The regions that each installation of a pad stands in, by block and place.
fn surroundings(draft: &Draft) -> BTreeMap<(usize, usize), Vec<(usize, bool)>> {
    let mut found = BTreeMap::new();
    in_regions(
        draft,
        |_| true,
        |block, at, inst, regions| {
            if opens(inst) {
                found.insert((block, at), regions.to_vec());
            }
        },
    );
    found
}

/// For each installation of a pad, by block and place: how many regions, from
/// the innermost on, have the state of its own. A region with nothing to do
/// when it is left has the state of the one around it, so the pad of a `try`
/// may stand for several, and going on after a handler leaves all of them.
fn same_states(draft: &Draft, landings: &BTreeMap<usize, i32>) -> BTreeMap<(usize, usize), usize> {
    let mut found = BTreeMap::new();
    in_regions(
        draft,
        |_| true,
        |block, at, inst, regions| {
            if !opens(inst) {
                return;
            }
            let state = landings.get(&(inst.ops[0].index as usize));
            let count = regions
                .iter()
                .rev()
                .take_while(|&&(pad, inside)| !inside && landings.get(&pad) == state)
                .count();
            found.insert((block, at), count);
        },
    );
    found
}

/// Takes out the regions in which nothing `throws`, and the blocks that only
/// their pads lead to. Returns whether a region is left.
pub(crate) fn drop_idle_regions(draft: &mut Draft, throws: &dyn Fn(&Instruction) -> bool) -> bool {
    // A pad is entered only if its region throws, so what a pad does counts
    // once it is known to be.
    let mut live = BTreeSet::new();
    loop {
        let mut found = live.clone();
        in_regions(
            draft,
            |pad| live.contains(&pad),
            |_, _, inst, regions| {
                if regions.iter().any(|region| !region.1) && throws(inst) {
                    found.extend(
                        regions
                            .iter()
                            .filter(|region| !region.1)
                            .map(|region| region.0),
                    );
                }
            },
        );
        if found.len() == live.len() {
            break;
        }
        live = found;
    }
    let mut idle = BTreeSet::new();
    let mut left = false;
    in_regions(
        draft,
        |pad| live.contains(&pad),
        |block, at, inst, regions| {
            if !opens(inst) && inst.op != Opcode::EhEnd {
                return;
            }
            match regions.last() {
                Some((pad, _)) if !live.contains(pad) => _ = idle.insert((block, at)),
                _ => left |= opens(inst),
            }
        },
    );
    if idle.is_empty() {
        return left;
    }
    for (block, list) in draft.blocks.iter_mut().enumerate() {
        let mut at = 0;
        list.retain(|_| {
            at += 1;
            !idle.contains(&(block, at - 1))
        });
    }
    let mut work = vec![draft.layout[0]];
    work.extend(
        draft
            .base
            .code_labels
            .iter()
            .map(|label| label.block as usize),
    );
    let mut kept: BTreeSet<usize> = work.iter().copied().collect();
    while let Some(block) = work.pop() {
        for target in draft.targets(block) {
            if kept.insert(target) {
                work.push(target);
            }
        }
    }
    draft.layout.retain(|block| kept.contains(block));
    for (block, list) in draft.blocks.iter_mut().enumerate() {
        if !kept.contains(&block) {
            list.clear();
        }
    }
    left
}

impl Draft {
    /// Where `block` goes when it runs: `EhTry` only names a landing pad.
    fn targets_but_guards(&self, block: usize) -> Vec<usize> {
        let mut out = Vec::new();
        for inst in &self.blocks[block] {
            if opens(inst) {
                continue;
            }
            for (_, value) in self.each(inst) {
                if value.kind == ValueKind::Block {
                    out.push(value.index as usize);
                }
            }
        }
        out
    }

    fn reachable(&self, from: usize) -> BTreeSet<usize> {
        let mut seen = BTreeSet::from([from]);
        let mut work = vec![from];
        while let Some(block) = work.pop() {
            for target in self.targets_but_guards(block) {
                if seen.insert(target) {
                    work.push(target);
                }
            }
        }
        seen
    }
}

/// A call of the terminate helper, and the return after it. The helper's
/// argument is not looked at.
fn terminate_call(draft: &mut Draft, helper: SymbolId) -> Vec<Instruction> {
    let mut call = make_instruction(Opcode::Call, void());
    call.ops[0] = Value::symbol(helper);
    call.extra_first = draft.base.operands.len() as u32;
    call.extra_count = 1;
    let none = draft.integer(0);
    draft.base.operands.push(none);
    call.result = kNoId;
    vec![call, make_instruction(Opcode::Return, void())]
}

/// Cleanups of a function that does not throw end in the catch-all pad of that
/// rule, in their own block, which may hold nothing else: a loop over an array
/// member ends the block before. The pad's exception is replaced by a plain
/// call.
fn end_in_terminate(walk: &Walk<'_>) -> Vec<(usize, usize, SymbolId)> {
    let mut found = Vec::new();
    for (block, list) in walk.draft.blocks.iter().enumerate() {
        let Some(at) = list.iter().position(|inst| inst.op == Opcode::EhCatchAll) else {
            continue;
        };
        let helper = match list[at..].iter().find(|inst| inst.op == Opcode::Call) {
            Some(inst) => (inst.ops[0].kind == ValueKind::Symbol
                && (walk.calls)(inst.ops[0].index) == EhCall::Terminate)
                .then_some(inst.ops[0].index),
            None => jumps_to(walk.draft, block).and_then(|next| walk.terminator(next)),
        };
        if let Some(helper) = helper {
            found.push((block, at, helper));
        }
    }
    found
}

/// The function that `blocks` call with the address of a slot, and the slot,
/// if they do nothing else.
fn direct_call(draft: &Draft, blocks: &[usize]) -> Option<(SymbolId, u32)> {
    let mut addresses = BTreeMap::new();
    let mut found = None;
    for inst in blocks.iter().flat_map(|&block| &draft.blocks[block]) {
        match inst.op {
            Opcode::Addr if inst.ops[0].kind == ValueKind::Slot => {
                addresses.insert(inst.result, inst.ops[0].index);
            }
            Opcode::Call if found.is_none() => {
                let [argument] = draft.base.operands[draft.operands(inst)] else {
                    return None;
                };
                if inst.ops[0].kind != ValueKind::Symbol || argument.kind != ValueKind::Temp {
                    return None;
                }
                found = Some((inst.ops[0].index, *addresses.get(&argument.index)?));
            }
            Opcode::Jump | Opcode::Resume => {}
            op if is_marker(op) => {}
            _ => return None,
        }
    }
    found
}

/// Finds the states of a body that has landing pads.
pub(crate) fn plan(
    mut draft: Draft,
    names: [u32; 2],
    calls: &dyn Fn(SymbolId) -> EhCall,
    direct: &dyn Fn(SymbolId) -> bool,
) -> Result<Plan, Failure> {
    draft.cxx = true;
    let handlers = extract(&mut draft, names, calls)?;
    let guards: BTreeSet<usize> = draft
        .blocks
        .iter()
        .enumerate()
        .filter(|(at, _)| !handlers.catches.iter().any(|c| c.blocks.contains(at)))
        .flat_map(|(_, list)| list)
        .filter(|inst| opens(inst))
        .map(|inst| inst.ops[0].index as usize)
        .collect();
    let walk = Walk {
        draft: &draft,
        calls,
        handlers: &handlers,
        outer: outer_pads(&draft),
        states: Vec::new(),
        known: BTreeMap::new(),
        path: BTreeSet::new(),
    };
    for (block, at, helper) in end_in_terminate(&walk) {
        let call = terminate_call(&mut draft, helper);
        draft.blocks[block].truncate(at);
        draft.blocks[block].extend(call);
    }
    let mut walk = Walk {
        draft: &draft,
        calls,
        handlers: &handlers,
        outer: outer_pads(&draft),
        states: Vec::new(),
        known: BTreeMap::new(),
        path: BTreeSet::new(),
    };
    let mut landings = BTreeMap::new();
    for &block in &guards {
        landings.insert(block, walk.state(block)?);
    }
    let mut states = walk.states;
    if !handlers.catches.is_empty() {
        states = in_preorder(states, &mut landings);
    }
    // A temp that an action uses and another part defines goes through a slot.
    let mut owner = BTreeMap::new();
    for (at, state) in states.iter().enumerate() {
        for &block in &state.blocks {
            owner.insert(block, at as u32 + 1);
        }
    }
    for (at, catch) in handlers.catches.iter().enumerate() {
        for &block in &catch.blocks {
            owner.insert(block, (states.len() + at) as u32 + 1);
        }
    }
    demote(&mut draft, &owner, names[0])?;
    let mut env = Vec::new();
    for state in &mut states {
        state.direct = direct_call(&draft, &state.blocks).filter(|&(callee, _)| direct(callee));
        if state.direct.is_none() {
            slots_of(&draft, &state.blocks, &mut env);
        }
    }
    if !handlers.catches.is_empty() {
        share(&draft, &handlers, &mut env);
    }
    Ok(Plan {
        draft,
        states,
        landings,
        env,
        handlers,
    })
}

/// Adds to `env` the slots that a handler shares with another part.
fn share(draft: &Draft, handlers: &Handlers, env: &mut Vec<u32>) {
    let copied: BTreeSet<usize> = handlers
        .catches
        .iter()
        .flat_map(|catch| catch.blocks.iter().copied())
        .collect();
    let rest: Vec<usize> = draft
        .layout
        .iter()
        .copied()
        .filter(|block| !copied.contains(block))
        .collect();
    let mut uses = BTreeMap::new();
    let mut parent = Vec::new();
    slots_of(draft, &rest, &mut parent);
    for &slot in &parent {
        *uses.entry(slot).or_insert(0) += 1;
    }
    for catch in &handlers.catches {
        let mut own = Vec::new();
        slots_of(draft, &catch.blocks, &mut own);
        for slot in own {
            *uses.entry(slot).or_insert(0) += 1;
        }
        for &slot in &catch.shared {
            *uses.entry(slot).or_insert(0) += 2;
        }
    }
    let had: BTreeSet<u32> = env.iter().copied().collect();
    env.extend(
        uses.into_iter()
            .filter(|&(slot, count)| count > 1 && !had.contains(&slot))
            .map(|(slot, _)| slot),
    );
}

impl Plan {
    /// The function of state `at`, made of `empty`, which has one parameter.
    pub(crate) fn action(
        &mut self,
        at: usize,
        empty: FunctionBody,
        name: u32,
    ) -> Result<FunctionBody, Failure> {
        let blocks = self.states[at].blocks.clone();
        let inside: BTreeSet<usize> = blocks.iter().copied().collect();
        if let Some(helper) = self.states[at].terminates {
            let end = self.draft.block(name);
            self.draft.blocks[end] = terminate_call(&mut self.draft, helper);
            let parameter = self.draft.temp(pointer());
            return self.draft.function(empty, &[end], &[], &[parameter], &|_| {
                super::seh_outlining_cpp::SehCall::Other
            });
        }
        let end = self.draft.block(name);
        self.draft.blocks[end].push(make_instruction(Opcode::Return, void()));
        let copies: BTreeMap<usize, usize> = blocks
            .iter()
            .map(|&block| (block, self.draft.block(name)))
            .collect();
        for &block in &blocks {
            let mut list = Vec::new();
            for mut inst in self.draft.blocks[block].clone() {
                if is_marker(inst.op) {
                    continue;
                }
                if inst.op == Opcode::Resume {
                    inst = make_instruction(Opcode::Return, void());
                }
                // The copy's operands are its own, since they get rewritten.
                let first = self.draft.base.operands.len() as u32;
                let others = self.draft.base.operands[self.draft.operands(&inst)].to_vec();
                self.draft.base.operands.extend(others);
                inst.extra_first = first;
                for (place, value) in self.draft.each(&inst) {
                    if value.kind != ValueKind::Block {
                        continue;
                    }
                    let target = value.index as usize;
                    let copy = if inside.contains(&target) {
                        copies[&target]
                    } else {
                        end
                    };
                    self.draft.set(&mut inst, place, Value::block(copy as u32));
                }
                list.push(inst);
            }
            self.draft.blocks[copies[&block]] = list;
        }
        // The first state's blocks begin with its head.
        let mut layout: Vec<usize> = blocks.iter().map(|block| copies[block]).collect();
        layout.push(end);
        let parameter = self.draft.temp(pointer());
        self.draft
            .function(empty, &layout, &self.env, &[parameter], &|_| {
                super::seh_outlining_cpp::SehCall::Other
            })
    }

    /// The function of handler `at`, made of `empty`, which has one
    /// parameter.
    pub(crate) fn handler(
        &mut self,
        at: usize,
        empty: FunctionBody,
    ) -> Result<FunctionBody, Failure> {
        let blocks = self.handlers.catches[at].blocks.clone();
        let parameter = self.draft.temp(pointer());
        self.draft
            .function(empty, &blocks, &self.env, &[parameter], &|_| {
                super::seh_outlining_cpp::SehCall::Other
            })
    }

    /// Appends to the pad `head` of the `try` state `state` what the parent
    /// does when the runtime comes back from a handler: it leaves the `regions`
    /// of that state, and goes on where the way that the handler took does.
    fn dispatch(&mut self, state: usize, head: usize, regions: usize, name: u32) {
        let exits: Vec<(i64, usize)> = self.states[state]
            .catches
            .iter()
            .flat_map(|&at| self.handlers.catches[at].exits.iter().copied())
            .collect();
        let caught = Value::slot(self.handlers.caught);
        let draft = &mut self.draft;
        for _ in 0..regions {
            draft.blocks[head].push(make_instruction(Opcode::EhEnd, void()));
        }
        let mut at = head;
        for (code, rest) in exits {
            let mut list = Vec::new();
            let value = draft.value(&mut list, Opcode::Load, word(), word(), &[caught]);
            let number = draft.integer(code);
            let found = draft.value(&mut list, Opcode::Compare, word(), word(), &[value, number]);
            list.last_mut().unwrap().sub = ComparePredicate::Eq.0;
            let next = draft.block(name);
            let mut branch = make_instruction(Opcode::Branch, void());
            branch.ops = [found, Value::block(rest as u32), Value::block(next as u32)];
            list.push(branch);
            draft.blocks[at].append(&mut list);
            at = next;
        }
        // The runtime comes back only after a handler has written its way.
        let last = draft.block(name);
        let mut stay = make_instruction(Opcode::Jump, void());
        stay.ops[0] = Value::block(last as u32);
        draft.blocks[last] = vec![stay];
        draft.blocks[at].push(stay);
    }

    /// The function's own body: landing pads that name their states, and at
    /// the entry the addresses and the states.
    pub(crate) fn parent(mut self, symbols: &Symbols, names: [u32; 3]) -> FunctionBody {
        let keeps = !self.handlers.catches.is_empty();
        let regions = match keeps {
            true => same_states(&self.draft, &self.landings),
            false => BTreeMap::new(),
        };
        // A pad of a `try` is one installation's. Those that only name a state
        // are shared by the installations of that state in the same regions:
        // the host analysis refuses a pad that stands under different ones.
        let around = surroundings(&self.draft);
        let mut shared = BTreeMap::new();
        for at in 0..self.draft.blocks.len() {
            let mut next = 0;
            // The calls put in, which `regions` does not count.
            let mut added = 0;
            while let Some(&own) = self.draft.blocks[at].get(next) {
                let inst = next;
                next += 1;
                if !opens(&own) {
                    continue;
                }
                let Some(&state) = self.landings.get(&(own.ops[0].index as usize)) else {
                    continue;
                };
                let draft = &mut self.draft;
                let attempt = usize::try_from(state)
                    .ok()
                    .filter(|&state| !self.states[state].catches.is_empty());
                // Only the runtime's tables are made of a pad's mark: nothing
                // runs it. A pad with nothing to do guards nothing.
                let mut mark = None;
                // One that nothing reaches is in no region.
                let left = regions.get(&(at, inst - added)).copied().unwrap_or(1);
                if state >= 0 {
                    let mut catch = make_instruction(Opcode::EhCatch, void());
                    catch.ops[0] = Value::symbol(symbols.marks[state as usize]);
                    catch.immediate = i64::from(state) + 1;
                    catch.flags |= super::lowir_types_h::IF_SELECTOR.0;
                    mark = Some(catch);
                }
                if attempt.is_some() {
                    let mut call = make_instruction(Opcode::Call, void());
                    call.ops[0] = Value::symbol(symbols.here);
                    call.extra_first = draft.base.operands.len() as u32;
                    call.result = kNoId;
                    draft.blocks[at].insert(next, call);
                    added += 1;
                }
                let pad = match attempt {
                    Some(state) => {
                        let stub = draft.block(names[1]);
                        draft.blocks[stub].extend(mark);
                        self.dispatch(state, stub, left, names[1]);
                        stub
                    }
                    None => {
                        // Around it only such pads: a `try` around it has
                        // one of its own for each installation.
                        let shares = |&&(pad, _): &&(usize, bool)| {
                            self.landings.get(&pad).is_none_or(|&outer| {
                                outer < 0 || self.states[outer as usize].catches.is_empty()
                            })
                        };
                        let key = around
                            .get(&(at, inst - added))
                            .and_then(|regions| regions.split_last())
                            .filter(|(_, outer)| outer.iter().all(|region| shares(&region)))
                            .map(|(_, outer)| (state.max(-1), outer));
                        match key.and_then(|key| shared.get(&key).copied()) {
                            Some(pad) => pad,
                            None => {
                                let pad = draft.block(names[1]);
                                draft.blocks[pad].extend(mark);
                                let end = make_instruction(Opcode::Unreachable, void());
                                draft.blocks[pad].push(end);
                                if let Some(key) = key {
                                    shared.insert(key, pad);
                                }
                                pad
                            }
                        }
                    }
                };
                self.draft.blocks[at][inst].ops[0] = Value::block(pad as u32);
            }
        }
        let draft = &mut self.draft;

        let mut list = Vec::new();
        let r#type = Type::object(self.env.len().max(1) as u64 * 8, 3);
        let array = draft.slot(names[2], r#type);
        let base = draft.value(&mut list, Opcode::Addr, pointer(), pointer(), &[array]);
        for (at, &slot) in self.env.iter().enumerate() {
            let slot = Value::slot(slot);
            let address = draft.value(&mut list, Opcode::Addr, pointer(), pointer(), &[slot]);
            let offset = draft.integer(at as i64 * 8);
            let i8 = Type::scalar(TypeKind::I8);
            let entry = draft.value(&mut list, Opcode::Index, i8, pointer(), &[base, offset]);
            list.last_mut().unwrap().sub = IPK_ARRAY_ELEMENT.0;
            let mut store = make_instruction(Opcode::Store, pointer());
            store.ops = [address, entry, Value::none()];
            list.push(store);
        }
        // Where the runtime notes the state it has unwound to.
        let help = draft.slot(names[0], Type::scalar(TypeKind::I64));
        let mut store = make_instruction(Opcode::Store, Type::scalar(TypeKind::I64));
        store.ops = [draft.integer(-2), help, Value::none()];
        list.push(store);
        let help = draft.value(&mut list, Opcode::Addr, pointer(), pointer(), &[help]);
        let frame = vec![base, help];
        let mut states = Vec::new();
        for (at, state) in self.states.iter().enumerate() {
            states.push(Value::symbol(symbols.marks[at]));
            states.push(draft.integer(i64::from(state.next)));
            states.push(match state.acts() {
                true => Value::symbol(symbols.actions[at]),
                false => draft.integer(0),
            });
            states.push(match state.direct {
                Some((_, slot)) => {
                    let slot = Value::slot(slot);
                    draft.value(&mut list, Opcode::Addr, pointer(), pointer(), &[slot])
                }
                None => draft.integer(0),
            });
        }
        let mut tries = Vec::new();
        for (low, state) in self.states.iter().enumerate() {
            if state.catches.is_empty() {
                continue;
            }
            // The handlers' state is the one after the last that is inside.
            let mut high = low;
            while self
                .states
                .get(high + 1)
                .is_some_and(|next| next.next >= low as i32)
            {
                high += 1;
            }
            for &at in &state.catches {
                let catch = &self.handlers.catches[at];
                tries.push(draft.integer(low as i64));
                tries.push(draft.integer(high as i64));
                tries.push(draft.integer(catch.adjectives));
                tries.push(match catch.r#type {
                    Some(r#type) => Value::symbol(r#type),
                    None => draft.integer(0),
                });
                // An address, as the optimizer numbers slots anew.
                tries.push(match catch.slot {
                    Some(slot) => {
                        let slot = Value::slot(slot);
                        draft.value(&mut list, Opcode::Addr, pointer(), pointer(), &[slot])
                    }
                    None => draft.integer(0),
                });
                tries.push(Value::symbol(symbols.handlers[at]));
            }
        }
        // The list also says that the function's landing pads are seen to.
        let frame = (!self.states.is_empty()).then_some((symbols.frame, frame));
        let tries = keeps.then_some((symbols.tries, tries));
        let lists = [(symbols.list, states)].into_iter().chain(tries);
        for (callee, arguments) in frame.into_iter().chain(lists) {
            let mut call = make_instruction(Opcode::Call, void());
            call.ops[0] = Value::symbol(callee);
            call.extra_first = draft.base.operands.len() as u32;
            call.extra_count = arguments.len() as u32;
            draft.base.operands.extend(arguments);
            call.result = kNoId;
            list.push(call);
        }
        let entry = draft.layout[0];
        list.append(&mut draft.blocks[entry]);
        draft.blocks[entry] = list;

        // The landing pads are reached only through the markers.
        let mut kept = draft.reachable(entry);
        // A pad may open regions of its own.
        let mut work: Vec<usize> = kept.iter().copied().collect();
        while let Some(block) = work.pop() {
            for inst in draft.blocks[block].iter().filter(|inst| opens(inst)) {
                let pad = inst.ops[0].index as usize;
                if !kept.contains(&pad) {
                    let reached = draft.reachable(pad);
                    work.extend(reached.into_iter().filter(|&found| kept.insert(found)));
                }
            }
        }
        let mut layout: Vec<usize> = draft
            .layout
            .iter()
            .copied()
            .filter(|block| kept.remove(block))
            .collect();
        layout.extend(kept);
        draft.finish(&layout, false)
    }
}
