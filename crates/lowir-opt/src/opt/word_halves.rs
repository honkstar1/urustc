//! A name for each half of a value of two words.
//!
//! The Rust frontend passes a slice, or another value of two words, as one
//! `i128`. It arrives in two registers, and the code generator for Arm64 can
//! leave its halves there if each of them has a temporary. A function that
//! reads only one half and passes the whole on, or just passes it on, names
//! less than that. Without the other name the value would go through memory.
//! The same holds for a sum or a product that only goes on as a whole.

use super::function_ir_h::*;
use super::lowir_builder_cpp::{integer_literal, make_instruction};
use super::lowir_instruction_h::*;
use super::lowir_program_h::FunctionBody;
use super::lowir_types_h::*;
use super::passes_h::{FunctionContext, PassFunction};
use super::target_model_h::is_aarch64;
use crate::compat::{BadAlloc, vector};

pub static NAME_HALVES: PassFunction = PassFunction { run: name_halves };

/// What reads a value.
#[derive(Clone, Copy, Default)]
struct Reads {
    /// Whether the low half and the high half have a name.
    half: [bool; 2],
    /// Whether something takes the value as one.
    whole: bool,
    /// Whether something can only read it from memory.
    memory: bool,
}

fn is_pair(body: &FunctionBody, value: Value) -> bool {
    value.is(ValueKind::Temp) && body.temps[value.index as usize].r#type.kind() == TypeKind::I128
}

/// Whether `inst` shifts the upper half of an `i128` down.
fn shifts_down(body: &FunctionBody, inst: &Instruction) -> bool {
    inst.op == Opcode::Binary
        && inst.sub == BinaryOp::UShr.0
        && inst.r#type.kind() == TypeKind::I128
        && inst.ops[1].is(ValueKind::Integer)
        && body.literals[inst.ops[1].index as usize].low == 64
}

/// The value whose low or high half `inst` takes as a word.
fn half_of(body: &FunctionBody, inst: &Instruction) -> Option<(Value, usize)> {
    let source = inst.ops[0];
    if inst.op != Opcode::Convert
        || inst.sub != ConvertOp::Trunc.0
        || storage_bytes(inst.r#type) != 8
        || !is_pair(body, source)
    {
        return None;
    }
    let shift = (source.index >= body.parameter_count)
        .then(|| &body.instructions[body.temps[source.index as usize].def as usize])
        .filter(|def| shifts_down(body, def));
    Some(shift.map_or((source, 0), |shift| (shift.ops[0], 1)))
}

/// Whether the code for `inst` can take an `i128` as two words.
fn takes_words(inst: &Instruction) -> bool {
    matches!(
        inst.op,
        Opcode::Binary
            | Opcode::Unary
            | Opcode::Compare
            | Opcode::Copy
            | Opcode::Store
            | Opcode::Call
            | Opcode::Return
    )
}

/// Whether the code for `inst` leaves both words of an `i128` in registers.
fn sets_words(inst: &Instruction) -> bool {
    match inst.op {
        Opcode::Call => true,
        Opcode::Unary => inst.sub == UnaryOp::Neg.0,
        Opcode::Binary => matches!(
            BinaryOp(inst.sub),
            BinaryOp::Mul | BinaryOp::Add | BinaryOp::Sub | BinaryOp::And | BinaryOp::Xor
        ),
        _ => false,
    }
}

fn find(body: &FunctionBody, reads: &mut [Reads]) {
    for &block in &body.layout {
        let mut id = body.blocks[block as usize].first;
        while id != kNoId {
            let inst = &body.instructions[id as usize];
            id = inst.next;
            if let Some((value, half)) = half_of(body, inst) {
                if value.is(ValueKind::Temp) {
                    reads[value.index as usize].half[half] = true;
                }
            } else if !shifts_down(body, inst) {
                let words = takes_words(inst);
                let Ok(()) = for_each_operand_const(body, inst, |value| {
                    if is_pair(body, *value) {
                        let read = &mut reads[value.index as usize];
                        read.whole |= words;
                        read.memory |= !words;
                    }
                    Ok::<(), std::convert::Infallible>(())
                });
            }
        }
    }
}

/// Names half `half` of `value` behind `after`. Returns the last instruction.
fn name(
    body: &mut FunctionBody,
    block: BlockId,
    after: InstId,
    value: Value,
    half: usize,
) -> Result<InstId, BadAlloc> {
    let pair = Type::scalar(TypeKind::I128);
    let word = Type::scalar(TypeKind::I64);
    let mut last = after;
    let mut source = value;
    if half == 1 {
        let mut shift = make_instruction(Opcode::Binary, pair);
        shift.sub = BinaryOp::UShr.0;
        shift.ops[0] = value;
        shift.ops[1] = integer_value(body, integer_literal(64))?;
        let id = append_instruction(body, shift)?;
        let shifted = append_temp(body, pair, id)?;
        body.instructions[id as usize].result = shifted;
        insert_after(body, block, last, id);
        source = Value::temp(shifted);
        last = id;
    }
    let mut taken = make_instruction(Opcode::Convert, word);
    taken.sub = ConvertOp::Trunc.0;
    taken.ops[0] = source;
    set_convert_source_type(&mut taken, pair);
    let id = append_instruction(body, taken)?;
    let result = append_temp(body, word, id)?;
    body.instructions[id as usize].result = result;
    insert_after(body, block, last, id);
    Ok(id)
}

fn name_halves(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let body = &*context.body;
    let count = body.temps.len();
    if !is_aarch64(context.program().target)
        || !(0..count).any(|temp| is_pair(body, Value::temp(temp as u32)))
    {
        return Ok(false);
    }
    let mut reads = Vec::new();
    vector::resize(&mut reads, count, Reads::default())?;
    find(body, &mut reads);
    let mut changed = false;
    let body = &mut *context.body;
    let missing = |value: Value| {
        let read = reads.get(value.index as usize).copied().unwrap_or_default();
        let named = !read.whole || read.memory;
        [0, 1].map(|half| !named && !read.half[half])
    };
    let entry = body.layout[0];
    for parameter in 0..body.parameter_count {
        let value = Value::temp(parameter);
        for half in (0..2).filter(|&half| missing(value)[half]) {
            name(body, entry, kNoId, value, half)?;
            changed = true;
        }
    }
    for k in 0..body.layout.len() {
        let block = body.layout[k];
        let mut id = body.blocks[block as usize].first;
        while id != kNoId {
            let inst = body.instructions[id as usize];
            let value = Value::temp(inst.result);
            if sets_words(&inst) && inst.result != kNoId && is_pair(body, value) {
                for half in (0..2).filter(|&half| missing(value)[half]) {
                    id = name(body, block, id, value, half)?;
                    changed = true;
                }
            }
            id = body.instructions[id as usize].next;
        }
    }
    Ok(changed)
}
