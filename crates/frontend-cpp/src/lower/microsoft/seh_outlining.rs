//! `__try` regions of a lowered function become functions of their own.
//!
//! The system calls a filter or a `__finally` block with another frame on the
//! stack than the function's, and unwinds only what was called. So the guarded
//! body, and the filter or `__finally` block, are each moved into a function
//! that reaches the locals through `env`, an array of their addresses. These
//! functions are never optimized, so that no store is delayed past a fault.
use super::ir_symbol_model_h::IPK_ARRAY_ELEMENT;
use super::lowir_builder_cpp::{integer_literal, make_instruction};
use super::lowir_instruction_h::{Instruction, SymbolId, Value, kNoId};
use super::lowir_local_model_h::{BlockKind, SlotKind, TempKind};
use super::lowir_model_h::{ComparePredicate, ValueKind};
use super::lowir_program_h::{Block, FunctionBody, Slot, Temp};
use super::lowir_types_h::{Opcode, Type, TypeKind};
use std::collections::{BTreeMap, BTreeSet};

/// The blocks of one `__try` statement, as `seh_statement` lays them out: the
/// body from `body`, the filter or `__finally` block from `second`, then the
/// handler from `handler`, then `end`.
#[derive(Clone, Copy)]
pub(super) struct SehRegion {
    /// The block that ends in the branch to `body` and `second`.
    pub guard: u32,
    pub body: u32,
    pub second: u32,
    /// `kNoId` for `__finally`.
    pub handler: u32,
    pub end: u32,
    /// Objects declared outside are destroyed where the body is left early.
    pub outer_objects: bool,
}

/// What a called function means inside a region.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum SehCall {
    Other,
    ExceptionCode,
    ExceptionInfo,
    Abnormal,
    /// The marker that takes the filter's value.
    Filter,
    Setjmp,
}

/// The symbols of one region: the functions made of it and the routine that
/// calls them.
#[derive(Clone, Copy)]
pub(super) struct SehSymbols {
    pub body: SymbolId,
    pub second: SymbolId,
    pub runtime: SymbolId,
}

pub(super) type Failure = &'static std::ffi::CStr;

/// A body with its blocks' instructions in vectors.
pub(super) struct Draft {
    pub base: FunctionBody,
    pub blocks: Vec<Vec<Instruction>>,
    pub layout: Vec<usize>,
    /// The parts are C++ handlers, which may hold anything.
    pub cxx: bool,
}

impl Draft {
    pub fn open(mut base: FunctionBody) -> Self {
        let mut blocks = Vec::with_capacity(base.blocks.len());
        for block in &base.blocks {
            let mut list = Vec::new();
            let mut at = block.first;
            while at != kNoId {
                list.push(base.instructions[at as usize]);
                at = base.instructions[at as usize].next;
            }
            blocks.push(list);
        }
        let layout = base.layout.iter().map(|&block| block as usize).collect();
        base.instructions.clear();
        Self {
            base,
            blocks,
            layout,
            cxx: false,
        }
    }

    pub fn temp(&mut self, r#type: Type) -> u32 {
        self.base.temps.push(Temp {
            name: 0,
            r#type,
            def: kNoId,
            kind: TempKind::Plain,
        });
        self.base.temps.len() as u32 - 1
    }

    pub fn slot(&mut self, name: u32, r#type: Type) -> Value {
        self.base.slots.push(Slot {
            name,
            kind: SlotKind::Plain,
            reserved: 0,
            index: 0,
            r#type,
        });
        Value::slot(self.base.slots.len() as u32 - 1)
    }

    pub fn block(&mut self, name: u32) -> usize {
        self.base.blocks.push(Block {
            name,
            first: kNoId,
            last: kNoId,
            kind: BlockKind::Plain,
        });
        self.blocks.push(Vec::new());
        self.blocks.len() - 1
    }

    pub fn integer(&mut self, value: i64) -> Value {
        self.base.literals.push(integer_literal(value));
        Value::make(ValueKind::Integer, self.base.literals.len() as u32 - 1)
    }

    /// An instruction with a result, to be placed in `out`.
    pub fn value(
        &mut self,
        out: &mut Vec<Instruction>,
        op: Opcode,
        r#type: Type,
        result: Type,
        ops: &[Value],
    ) -> Value {
        let temp = self.temp(result);
        let mut inst = make_instruction(op, r#type);
        inst.ops[..ops.len()].copy_from_slice(ops);
        inst.result = temp;
        out.push(inst);
        Value::temp(temp)
    }

    pub fn operands(&self, inst: &Instruction) -> std::ops::Range<usize> {
        inst.extra_first as usize..(inst.extra_first + inst.extra_count) as usize
    }

    /// Every operand, in the order of its place.
    pub fn values(&self, inst: &Instruction) -> impl Iterator<Item = Value> + '_ {
        let others = self.base.operands[self.operands(inst)].iter().copied();
        inst.ops.into_iter().chain(others)
    }

    /// Every operand, with its place: 0 to 2, or 3 and on for the others.
    pub fn each(&self, inst: &Instruction) -> Vec<(usize, Value)> {
        self.values(inst).enumerate().collect()
    }

    pub fn set(&mut self, inst: &mut Instruction, place: usize, value: Value) {
        if place < 3 {
            inst.ops[place] = value;
        } else {
            let at = inst.extra_first as usize + place - 3;
            self.base.operands[at] = value;
        }
    }

    pub fn targets(&self, block: usize) -> Vec<usize> {
        let mut out = Vec::new();
        for inst in &self.blocks[block] {
            let blocks = self.values(inst).filter(|v| v.kind == ValueKind::Block);
            out.extend(blocks.map(|value| value.index as usize));
        }
        out
    }

    /// The body of the blocks of `layout`, with temps and blocks renumbered.
    pub fn finish(&self, layout: &[usize]) -> FunctionBody {
        let from = &self.base;
        let parameters = from.parameter_count;
        let mut body = FunctionBody::default();
        body.parameter_count = parameters;
        body.construction_state = from.construction_state;
        body.pointer_bytes = from.pointer_bytes;
        body.literals = from.literals.clone();
        body.locations = from.locations.clone();
        body.argument_facts = from.argument_facts.clone();
        body.temps
            .extend_from_slice(&from.temps[..parameters as usize]);
        body.slots.extend_from_slice(&from.slots);
        self.fill(
            body,
            (0..parameters).map(|t| (t, t)).collect(),
            layout,
            None,
        )
    }

    /// Puts the blocks of `layout` in `body`, which has the temps of its
    /// parameters, for which those of `temps` stand. A `part` takes from the
    /// tables of this body only what its blocks name, since a function may have
    /// thousands of parts. A value that no block of `layout` makes is one of a
    /// path that a constant condition rules out. What uses it, such as the
    /// cleanup that the path would have asked for, never runs, and takes zero.
    fn fill(
        &self,
        mut body: FunctionBody,
        mut temps: BTreeMap<u32, u32>,
        layout: &[usize],
        mut part: Option<Taken>,
    ) -> FunctionBody {
        let from = &self.base;
        let mut blocks = BTreeMap::new();
        for (new, &old) in layout.iter().enumerate() {
            blocks.insert(old as u32, new as u32);
            for inst in &self.blocks[old] {
                if inst.result != kNoId {
                    temps.insert(inst.result, body.temps.len() as u32);
                    body.temps.push(from.temps[inst.result as usize]);
                }
            }
        }
        for (new, &old) in layout.iter().enumerate() {
            let mut block = from.blocks[old];
            (block.first, block.last) = (kNoId, kNoId);
            for inst in &self.blocks[old] {
                let mut inst = *inst;
                let first = body.operands.len() as u32;
                body.operands
                    .extend_from_slice(&from.operands[self.operands(&inst)]);
                inst.extra_first = first;
                for value in inst
                    .ops
                    .iter_mut()
                    .chain(&mut body.operands[first as usize..])
                {
                    match (value.kind, &mut part) {
                        (ValueKind::Temp, _) => match temps.get(&value.index) {
                            Some(&temp) => value.index = temp,
                            None => {
                                body.literals.push(integer_literal(0));
                                let zero = body.literals.len() as u32 - 1;
                                *value = Value::make(ValueKind::Integer, zero);
                            }
                        },
                        (ValueKind::Block, _) => value.index = blocks[&value.index],
                        (ValueKind::Slot, Some(part)) => {
                            take(
                                &mut part.slots,
                                &mut value.index,
                                &from.slots,
                                &mut body.slots,
                            );
                        }
                        (ValueKind::Integer | ValueKind::Float, Some(part)) => {
                            let (have, own) = (&from.literals, &mut body.literals);
                            take(&mut part.literals, &mut value.index, have, own);
                        }
                        _ => {}
                    }
                }
                if let Some(part) = &mut part
                    && inst.location != 0
                {
                    let mut at = inst.location - 1;
                    take(
                        &mut part.locations,
                        &mut at,
                        &from.locations,
                        &mut body.locations,
                    );
                    inst.location = at + 1;
                }
                let id = body.instructions.len() as u32;
                if inst.result != kNoId {
                    inst.result = temps[&inst.result];
                    body.temps[inst.result as usize].def = id;
                }
                inst.next = kNoId;
                body.instructions.push(inst);
                if block.first == kNoId {
                    block.first = id;
                } else {
                    body.instructions[block.last as usize].next = id;
                }
                block.last = id;
            }
            body.blocks.push(block);
            body.layout.push(new as u32);
        }
        for label in &from.code_labels {
            if let Some(&block) = blocks.get(&label.block) {
                let mut label = *label;
                label.block = block;
                body.code_labels.push(label);
            }
        }
        body
    }

    /// The new function of `blocks`, with the parameters of `empty`, for which
    /// `takes` stand. The last one holds the addresses in `env`.
    pub fn function(
        &mut self,
        empty: FunctionBody,
        blocks: &[usize],
        env: &Env,
        takes: &[u32],
        calls: &dyn Fn(SymbolId) -> SehCall,
    ) -> Result<FunctionBody, Failure> {
        reach_through_env(self, blocks, env, takes[takes.len() - 1], calls)?;
        // The parameters are the first temps of a body.
        let mut body = FunctionBody::default();
        body.parameter_count = empty.parameter_count;
        body.construction_state = empty.construction_state;
        body.pointer_bytes = self.base.pointer_bytes;
        body.temps
            .extend_from_slice(&empty.temps[..empty.parameter_count as usize]);
        let temps = takes.iter().copied().zip(0..).collect();
        Ok(self.fill(body, temps, blocks, Some(Taken::default())))
    }
}

/// What a part took from the tables of its parent, and its places there.
#[derive(Default)]
struct Taken {
    slots: BTreeMap<u32, u32>,
    literals: BTreeMap<u32, u32>,
    locations: BTreeMap<u32, u32>,
}

/// Renumbers `index`, which names an entry of `from`, for `own`, and copies the
/// entry when it is the first use.
fn take<T: Copy>(taken: &mut BTreeMap<u32, u32>, index: &mut u32, from: &[T], own: &mut Vec<T>) {
    let entry = from[*index as usize];
    *index = *taken.entry(*index).or_insert_with(|| {
        own.push(entry);
        own.len() as u32 - 1
    });
}

/// The parent's slots that its parts use, in the order of their addresses in
/// the array that the parts get.
#[derive(Default)]
pub(super) struct Env {
    slots: Vec<u32>,
    places: BTreeMap<u32, u32>,
}

impl Env {
    pub fn add(&mut self, slot: u32) {
        let next = self.slots.len() as u32;
        if *self.places.entry(slot).or_insert(next) == next {
            self.slots.push(slot);
        }
    }

    pub fn slots(&self) -> &[u32] {
        &self.slots
    }
}

fn call_of(inst: &Instruction, calls: &dyn Fn(SymbolId) -> SehCall) -> SehCall {
    if inst.op == Opcode::Call && inst.ops[0].kind == ValueKind::Symbol {
        calls(inst.ops[0].index)
    } else {
        SehCall::Other
    }
}

/// Whether a marker or an exception intrinsic is left in `body`.
pub(super) fn stray_calls(body: &FunctionBody, calls: &dyn Fn(SymbolId) -> SehCall) -> bool {
    body.layout.iter().any(|&block| {
        let mut at = body.blocks[block as usize].first;
        while at != kNoId {
            let inst = &body.instructions[at as usize];
            let call = call_of(inst, calls);
            if !matches!(call, SehCall::Other | SehCall::Setjmp) {
                return true;
            }
            at = inst.next;
        }
        false
    })
}

fn pointer() -> Type {
    Type::pointer(8)
}

fn word() -> Type {
    Type::scalar(TypeKind::I32)
}

fn void() -> Type {
    Type::scalar(TypeKind::Void)
}

fn store(r#type: Type, value: Value, place: Value) -> Instruction {
    let mut inst = make_instruction(Opcode::Store, r#type);
    inst.ops = [value, place, Value::none()];
    inst
}

fn jump(target: usize) -> Instruction {
    let mut inst = make_instruction(Opcode::Jump, void());
    inst.ops[0] = Value::block(target as u32);
    inst
}

fn give(r#type: Type, value: Value) -> Instruction {
    let mut inst = make_instruction(Opcode::Return, r#type);
    inst.ops[0] = value;
    inst
}

/// Temps that one part defines and another uses go through slots.
pub(super) fn demote(
    draft: &mut Draft,
    owner: &BTreeMap<usize, u32>,
    name: u32,
) -> Result<(), Failure> {
    let part = |block: usize| owner.get(&block).copied().unwrap_or(0);
    let parameters = draft.base.parameter_count;
    let mut defined = vec![0; draft.base.temps.len()];
    for &block in &draft.layout {
        for inst in &draft.blocks[block] {
            if inst.result != kNoId {
                defined[inst.result as usize] = part(block);
            }
        }
    }
    let enters = |value: Value, here: u32| {
        value.kind == ValueKind::Temp && defined[value.index as usize] != here
    };
    let mut crossing: BTreeMap<u32, Value> = BTreeMap::new();
    for at in 0..draft.layout.len() {
        let block = draft.layout[at];
        let here = part(block);
        if !draft.blocks[block]
            .iter()
            .any(|inst| draft.values(inst).any(|value| enters(value, here)))
        {
            continue;
        }
        let mut list = Vec::new();
        for mut inst in std::mem::take(&mut draft.blocks[block]) {
            for (place, value) in draft.each(&inst) {
                if !enters(value, here) {
                    continue;
                }
                if inst.op == Opcode::Phi {
                    return Err(c"a value that enters a __try block in this form");
                }
                let r#type = draft.base.temps[value.index as usize].r#type;
                let slot = match crossing.get(&value.index) {
                    Some(&slot) => slot,
                    None => {
                        let slot = draft.slot(name, r#type);
                        crossing.insert(value.index, slot);
                        slot
                    }
                };
                let loaded = draft.value(&mut list, Opcode::Load, r#type, r#type, &[slot]);
                draft.set(&mut inst, place, loaded);
            }
            list.push(inst);
        }
        draft.blocks[block] = list;
    }
    if crossing.is_empty() {
        return Ok(());
    }
    let entry = draft.layout[0];
    for block in draft.layout.clone() {
        let mut list = Vec::new();
        if block == entry {
            for (&temp, &slot) in crossing.range(..parameters) {
                let r#type = draft.base.temps[temp as usize].r#type;
                list.push(store(r#type, Value::temp(temp), slot));
            }
        }
        for inst in std::mem::take(&mut draft.blocks[block]) {
            list.push(inst);
            if inst.result != kNoId
                && let Some(&slot) = crossing.get(&inst.result)
            {
                let r#type = draft.base.temps[inst.result as usize].r#type;
                list.push(store(r#type, Value::temp(inst.result), slot));
            }
        }
        draft.blocks[block] = list;
    }
    Ok(())
}

/// Whether `inst` takes the operand at `place` as the address of its object.
fn addresses(inst: &Instruction, place: usize) -> bool {
    match inst.op {
        Opcode::Load
        | Opcode::Addr
        | Opcode::Index
        | Opcode::AtomicLoad
        | Opcode::AtomicAddFetch
        | Opcode::AtomicExchange
        | Opcode::AtomicCompareExchange
        | Opcode::ZeroInit
        | Opcode::VaArg => place == 0,
        Opcode::Store | Opcode::AtomicStore => place == 1,
        Opcode::CopyObject => place < 2,
        _ => false,
    }
}

fn refuse(inst: &Instruction, call: SehCall, has_slot: bool) -> Result<(), Failure> {
    match inst.op {
        Opcode::StackAlloc | Opcode::StackSave | Opcode::StackRestore => {
            Err(c"alloca or a variable-length array inside __try")
        }
        Opcode::FrameAddress => Err(c"the frame's address inside __try"),
        Opcode::VaStart => Err(c"va_start inside __try"),
        Opcode::IndirectJump => Err(c"a computed goto inside __try"),
        Opcode::Asm if has_slot => Err(c"inline assembly with local operands inside __try"),
        Opcode::EhTry
        | Opcode::EhCleanup
        | Opcode::EhCatch
        | Opcode::EhFilter
        | Opcode::EhCatchAll
        | Opcode::EhEnd
        | Opcode::Exception
        | Opcode::ExceptionSelector
        | Opcode::Throw
        | Opcode::Resume => Err(c"C++ exception handling inside __try (use -fno-exceptions)"),
        _ if call == SehCall::Setjmp => Err(c"setjmp inside __try"),
        _ => Ok(()),
    }
}

/// Lets the blocks of a part, moved into a function with `env` as parameter
/// `parameter`, reach the parent's slots through it.
fn reach_through_env(
    draft: &mut Draft,
    blocks: &[usize],
    env: &Env,
    parameter: u32,
    calls: &dyn Fn(SymbolId) -> SehCall,
) -> Result<(), Failure> {
    for &block in blocks {
        let mut list = Vec::new();
        for mut inst in std::mem::take(&mut draft.blocks[block]) {
            let has_slot = draft
                .values(&inst)
                .any(|value| value.kind == ValueKind::Slot);
            if !draft.cxx {
                refuse(&inst, call_of(&inst, calls), has_slot)?;
            }
            if !has_slot {
                list.push(inst);
                continue;
            }
            for (place, value) in draft.each(&inst) {
                if value.kind != ValueKind::Slot {
                    continue;
                }
                // A slot that no other part uses is the function's own.
                let Some(&at) = env.places.get(&value.index) else {
                    continue;
                };
                let offset = draft.integer(at as i64 * 8);
                let base = Value::temp(parameter);
                let i8 = Type::scalar(TypeKind::I8);
                let entry = draft.value(&mut list, Opcode::Index, i8, pointer(), &[base, offset]);
                list.last_mut().unwrap().sub = IPK_ARRAY_ELEMENT.0;
                let mut address =
                    draft.value(&mut list, Opcode::Load, pointer(), pointer(), &[entry]);
                let r#type = draft.base.slots[value.index as usize].r#type;
                // A call takes an object in memory by its address.
                let object = r#type.kind() == TypeKind::Obj && inst.op == Opcode::Call;
                if !addresses(&inst, place) && !object {
                    address = draft.value(&mut list, Opcode::Load, r#type, r#type, &[address]);
                }
                if inst.op == Opcode::Addr {
                    inst.op = Opcode::Copy;
                    inst.r#type = pointer();
                }
                draft.set(&mut inst, place, address);
            }
            list.push(inst);
        }
        draft.blocks[block] = list;
    }
    Ok(())
}

pub(super) fn slots_of(draft: &Draft, blocks: &[usize], env: &mut Env) {
    for inst in blocks.iter().flat_map(|&block| &draft.blocks[block]) {
        for value in draft.values(inst).filter(|v| v.kind == ValueKind::Slot) {
            env.add(value.index);
        }
    }
}

/// Replaces the calls of the intrinsics in `blocks`; `replace` gets the call
/// and puts what stands for it.
fn rewrite_calls(
    draft: &mut Draft,
    blocks: &[usize],
    calls: &dyn Fn(SymbolId) -> SehCall,
    wanted: SehCall,
    replace: &mut dyn FnMut(&mut Draft, &mut Vec<Instruction>, Instruction),
) -> bool {
    let mut found = false;
    for &block in blocks {
        let mut list = Vec::new();
        for inst in std::mem::take(&mut draft.blocks[block]) {
            if call_of(&inst, calls) == wanted {
                found = true;
                replace(draft, &mut list, inst);
            } else {
                list.push(inst);
            }
        }
        draft.blocks[block] = list;
    }
    found
}

/// `result = op operands`, for the result that `call` had.
fn instead(out: &mut Vec<Instruction>, call: Instruction, op: Opcode, operand: Value) {
    let mut inst = make_instruction(op, call.r#type);
    inst.ops[0] = operand;
    inst.result = call.result;
    inst.location = call.location;
    out.push(inst);
}

/// The layout positions of a region and the edges into and out of it.
struct Parts {
    body: Vec<usize>,
    second: Vec<usize>,
    handler: Vec<usize>,
    /// Where the body goes besides `end`.
    exits: Vec<usize>,
}

fn parts(draft: &Draft, region: &SehRegion) -> Result<Parts, Failure> {
    const SHAPE: Failure = c"the control flow of this __try statement";
    let find = |block: u32| {
        let at = draft.layout.iter().position(|&own| own == block as usize);
        at.ok_or(SHAPE)
    };
    let (body, second, end) = (find(region.body)?, find(region.second)?, find(region.end)?);
    let handler = if region.handler == kNoId {
        end
    } else {
        find(region.handler)?
    };
    if !(body < second && second <= handler && handler <= end) {
        return Err(SHAPE);
    }
    let mut parts = Parts {
        body: draft.layout[body..second].to_vec(),
        second: draft.layout[second..handler].to_vec(),
        handler: draft.layout[handler..end].to_vec(),
        exits: Vec::new(),
    };
    let inside_body: BTreeSet<usize> = parts.body.iter().copied().collect();
    let inside_second: BTreeSet<usize> = parts.second.iter().copied().collect();
    for &block in &draft.layout {
        for target in draft.targets(block) {
            if inside_body.contains(&target) && !inside_body.contains(&block) {
                if target != region.body as usize {
                    return Err(c"a jump into a __try block");
                }
            } else if inside_second.contains(&target) && !inside_second.contains(&block) {
                if target != region.second as usize {
                    return Err(c"a jump into a filter or __finally block");
                }
            } else if inside_body.contains(&block)
                && !inside_body.contains(&target)
                && target != region.end as usize
                && !parts.exits.contains(&target)
            {
                parts.exits.push(target);
            }
        }
    }
    let labelled = |block: &usize| {
        let labels = &draft.base.code_labels;
        labels.iter().any(|label| label.block as usize == *block)
    };
    if parts.body.iter().chain(&parts.second).any(labelled) {
        return Err(c"a label's address inside __try");
    }
    Ok(parts)
}

/// The filter or `__finally` block leaves only at its end.
fn check_second(draft: &Draft, parts: &Parts, leaves_to: usize) -> Result<(), Failure> {
    let inside: BTreeSet<usize> = parts.second.iter().copied().collect();
    for &block in &parts.second {
        let out = draft.targets(block);
        let returns = draft.blocks[block]
            .iter()
            .any(|inst| inst.op == Opcode::Return);
        if returns || out.iter().any(|t| !inside.contains(t) && *t != leaves_to) {
            return Err(c"a jump out of a filter or __finally block");
        }
    }
    Ok(())
}

/// The function of the body returns where it left: 0 to the end, then one code
/// for each other target, then one for a return. Returns the parent's targets.
fn body_exits(
    draft: &mut Draft,
    region: &SehRegion,
    parts: &mut Parts,
    result: Type,
    names: &[u32; 3],
) -> Result<Vec<(i64, usize)>, Failure> {
    let returns = parts
        .body
        .iter()
        .any(|&block| draft.blocks[block].iter().any(|i| i.op == Opcode::Return));
    if region.outer_objects && region.handler == kNoId && (returns || !parts.exits.is_empty()) {
        return Err(c"__finally left early in the scope of an object with a destructor");
    }
    let mut targets = Vec::new();
    let mut stubs = BTreeMap::new();
    let all = std::iter::once(region.end as usize).chain(parts.exits.clone());
    for (code, target) in all.enumerate() {
        let stub = draft.block(names[1]);
        let value = draft.integer(code as i64);
        draft.blocks[stub].push(give(word(), value));
        stubs.insert(target, stub);
        if code != 0 {
            targets.push((code as i64, target));
        }
    }
    let code = stubs.len() as i64;
    let kept = returns && !result.is_void();
    let slot = if kept {
        draft.slot(names[0], result)
    } else {
        Value::none()
    };
    for &block in &parts.body {
        let mut list = Vec::new();
        for mut inst in std::mem::take(&mut draft.blocks[block]) {
            for (place, value) in draft.each(&inst) {
                if value.kind == ValueKind::Block
                    && let Some(&stub) = stubs.get(&(value.index as usize))
                {
                    draft.set(&mut inst, place, Value::block(stub as u32));
                }
            }
            if inst.op == Opcode::Return {
                if kept {
                    list.push(store(result, inst.ops[0], slot));
                }
                let value = draft.integer(code);
                let mut left = give(word(), value);
                left.location = inst.location;
                list.push(left);
            } else {
                list.push(inst);
            }
        }
        draft.blocks[block] = list;
    }
    parts.body.extend(stubs.values().copied());
    if returns {
        let target = draft.block(names[1]);
        let mut list = Vec::new();
        let value = if kept {
            draft.value(&mut list, Opcode::Load, result, result, &[slot])
        } else {
            Value::none()
        };
        list.push(give(result, value));
        draft.blocks[target] = list;
        targets.push((code, target));
    }
    Ok(targets)
}

/// The parent's blocks that call the routine and go on where the code says.
/// The first is the block that asked the guard.
fn dispatch(
    draft: &mut Draft,
    guard: usize,
    env: &[u32],
    symbols: SehSymbols,
    codes: &[(i64, usize)],
    otherwise: usize,
    names: &[u32; 3],
) -> Vec<usize> {
    let mut list = Vec::new();
    let r#type = Type::object(env.len().max(1) as u64 * 8, 3);
    let array = draft.slot(names[2], r#type);
    let base = draft.value(&mut list, Opcode::Addr, pointer(), pointer(), &[array]);
    for (at, &slot) in env.iter().enumerate() {
        let slot = Value::slot(slot);
        let address = draft.value(&mut list, Opcode::Addr, pointer(), pointer(), &[slot]);
        let offset = draft.integer(at as i64 * 8);
        let i8 = Type::scalar(TypeKind::I8);
        let entry = draft.value(&mut list, Opcode::Index, i8, pointer(), &[base, offset]);
        list.last_mut().unwrap().sub = IPK_ARRAY_ELEMENT.0;
        list.push(store(pointer(), address, entry));
    }
    let first = draft.base.operands.len() as u32;
    draft.base.operands.extend([
        base,
        Value::symbol(symbols.body),
        Value::symbol(symbols.second),
    ]);
    let runtime = Value::symbol(symbols.runtime);
    let code = draft.value(&mut list, Opcode::Call, word(), word(), &[runtime]);
    let call = list.last_mut().unwrap();
    (call.extra_first, call.extra_count) = (first, 3);
    let mut current = guard;
    let mut made = Vec::new();
    for &(value, target) in codes {
        let next = draft.block(names[1]);
        let value = draft.integer(value);
        let bit = Type::scalar(TypeKind::I1);
        let equal = draft.value(&mut list, Opcode::Compare, word(), bit, &[code, value]);
        list.last_mut().unwrap().sub = ComparePredicate::Eq.0;
        let mut branch = make_instruction(Opcode::Branch, void());
        branch.ops = [
            equal,
            Value::block(target as u32),
            Value::block(next as u32),
        ];
        list.push(branch);
        draft.blocks[current].append(&mut list);
        current = next;
        made.push(next);
    }
    list.push(jump(otherwise));
    draft.blocks[current].append(&mut list);
    made
}

/// Cuts the branch off the block that enters the region.
fn cut_guard(draft: &mut Draft, region: &SehRegion) -> usize {
    draft.blocks[region.guard as usize].pop();
    region.guard as usize
}

/// The function's frame and return address are asked before the region, whose
/// functions have their own.
fn ask_frame(draft: &mut Draft, parts: &Parts, guard: usize) {
    for &block in parts.body.iter().chain(&parts.second) {
        for inst in std::mem::take(&mut draft.blocks[block]) {
            let asked = inst.op == Opcode::FrameAddress
                && draft
                    .each(&inst)
                    .iter()
                    .all(|(_, value)| value.kind != ValueKind::Temp);
            draft.blocks[if asked { guard } else { block }].push(inst);
        }
    }
}

/// The three bodies that a region turns the function's body into.
pub(super) struct Outlined {
    pub parent: FunctionBody,
    /// The numbers that the parent's blocks have now.
    pub blocks: BTreeMap<u32, u32>,
    pub body: FunctionBody,
    pub second: FunctionBody,
}

/// Moves the parts of `region` out of `parent`. `empty` are the new functions'
/// bodies, which have only their parameters; `names` name a slot, a block and
/// the array of addresses.
pub(super) fn outline(
    parent: FunctionBody,
    region: &SehRegion,
    result: Type,
    symbols: SehSymbols,
    empty: [FunctionBody; 2],
    names: [u32; 3],
    calls: &dyn Fn(SymbolId) -> SehCall,
) -> Result<Outlined, Failure> {
    let mut draft = Draft::open(parent);
    let finally = region.handler == kNoId;
    let mut parts = parts(&draft, region)?;
    // The filter or `__finally` block ends in a jump to what follows it.
    let leaves_to = if finally { region.end } else { region.handler } as usize;
    check_second(&draft, &parts, leaves_to)?;
    let guard = cut_guard(&mut draft, region);
    ask_frame(&mut draft, &parts, guard);

    // What the handler and the filter or `__finally` block ask about.
    let mut code_slot = None;
    let handler = parts.handler.clone();
    rewrite_calls(
        &mut draft,
        &handler,
        calls,
        SehCall::ExceptionCode,
        &mut |draft, out, call| {
            let slot = *code_slot.get_or_insert_with(|| draft.slot(names[0], word()));
            instead(out, call, Opcode::Load, slot);
        },
    );
    let owner: BTreeMap<usize, u32> = parts
        .body
        .iter()
        .map(|&block| (block, 1))
        .chain(parts.second.iter().map(|&block| (block, 2)))
        .collect();
    demote(&mut draft, &owner, names[0])?;
    let targets = body_exits(&mut draft, region, &mut parts, result, &names)?;

    // The second function takes `(pointers or abnormal, env)`, the body
    // `(env)`. Temps stand for those parameters until the functions are made.
    let first_type = if finally { word() } else { pointer() };
    let takes = [draft.temp(first_type), draft.temp(pointer())];
    let env_of_body = draft.temp(pointer());
    let entry = draft.block(names[1]);
    let mut list = Vec::new();
    let first = Value::temp(takes[0]);
    if finally {
        rewrite_calls(
            &mut draft,
            &parts.second,
            calls,
            SehCall::Abnormal,
            &mut |_, out, call| instead(out, call, Opcode::Copy, first),
        );
    } else {
        let read_code = |draft: &mut Draft, list: &mut Vec<Instruction>| {
            let record = draft.value(list, Opcode::Load, pointer(), pointer(), &[first]);
            draft.value(list, Opcode::Load, word(), word(), &[record])
        };
        if let Some(slot) = code_slot {
            let code = read_code(&mut draft, &mut list);
            list.push(store(word(), code, slot));
        }
        rewrite_calls(
            &mut draft,
            &parts.second,
            calls,
            SehCall::ExceptionCode,
            &mut |draft, out, call| {
                let record = draft.value(out, Opcode::Load, pointer(), pointer(), &[first]);
                instead(out, call, Opcode::Load, record);
            },
        );
        rewrite_calls(
            &mut draft,
            &parts.second,
            calls,
            SehCall::ExceptionInfo,
            &mut |_, out, call| instead(out, call, Opcode::Copy, first),
        );
    }
    list.push(jump(region.second as usize));
    draft.blocks[entry] = list;
    let mut second_blocks = vec![entry];
    second_blocks.extend(&parts.second);

    // Where the filter's value went, the function returns it; a `__finally`
    // block returns where it would have gone on.
    for &block in &parts.second {
        let mut list = std::mem::take(&mut draft.blocks[block]);
        if finally {
            for inst in &mut list {
                if inst.op == Opcode::Jump && inst.ops[0].index as usize == leaves_to {
                    *inst = give(void(), Value::none());
                }
            }
        } else if let Some(at) = list
            .iter()
            .position(|i| call_of(i, calls) == SehCall::Filter)
        {
            let value = draft.base.operands[list[at].extra_first as usize];
            list.truncate(at);
            list.push(give(word(), value));
        }
        draft.blocks[block] = list;
    }

    let body_entry = draft.block(names[1]);
    draft.blocks[body_entry].push(jump(region.body as usize));
    let mut body_blocks = vec![body_entry];
    body_blocks.extend(&parts.body);

    let mut env = Env::default();
    slots_of(&draft, &body_blocks, &mut env);
    slots_of(&draft, &second_blocks, &mut env);
    let [empty_body, empty_second] = empty;
    let body = draft.function(empty_body, &body_blocks, &env, &[env_of_body], calls)?;
    let second = draft.function(empty_second, &second_blocks, &env, &takes, calls)?;

    let (mut codes, otherwise) = (targets, region.end as usize);
    if !finally {
        codes.push((-1, region.handler as usize));
    }
    let made = dispatch(
        &mut draft,
        guard,
        env.slots(),
        symbols,
        &codes,
        otherwise,
        &names,
    );
    let gone: BTreeSet<usize> = parts.body.iter().chain(&parts.second).copied().collect();
    let mut layout = Vec::new();
    for &block in &draft.layout {
        if gone.contains(&block) {
            continue;
        }
        layout.push(block);
        if block == guard {
            layout.extend(&made);
        }
    }
    // The blocks that return for the body were added at the end of the list.
    for &(_, target) in &codes {
        if !draft.layout.contains(&target) {
            layout.push(target);
        }
    }
    let numbers = layout.iter().enumerate();
    Ok(Outlined {
        blocks: numbers
            .map(|(new, &old)| (old as u32, new as u32))
            .collect(),
        parent: draft.finish(&layout),
        body,
        second,
    })
}
