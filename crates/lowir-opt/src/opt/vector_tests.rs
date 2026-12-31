//! Tests of a whole vector where a program looks at each of its words.
//!
//! `_mm256_testz_si256` is written as an `or` of the four words of a vector,
//! and a frontend reads them from memory. A processor with AVX2 has `ptest`,
//! which finds in one step whether two vectors have a bit in common. This pass
//! follows the words from the store of the vector to the comparison of all of
//! them with zero. It comes after the pass that joins the halves of vectors, so
//! that one test is enough for 32 bytes.

use super::function_ir_h::*;
use super::loops_cpp::{locate, locate_offset};
use super::loops_h::Located;
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::*;
use super::lowir_program_h::FunctionBody;
use super::lowir_types_h::*;
use super::passes_h::{FunctionContext, PassFunction};
use crate::compat::{BadAlloc, vector};

pub static TEST_VECTORS: PassFunction = PassFunction { run: test_vectors };
pub static DROP_UNREAD_SLOTS: PassFunction = PassFunction {
    run: drop_unread_slots,
};
pub static TEST_COMMON_BITS: PassFunction = PassFunction {
    run: test_common_bits,
};

/// The bits that a number of 64 bits has from the vector stored last.
struct Words {
    temp: u32,
    /// One bit for each byte of the vector that an `or` has put in.
    bytes: u32,
}

/// The vector stored last, while memory keeps it.
struct Stored {
    vector: Value,
    place: Located,
    size: u32,
    words: Vec<Words>,
}

impl Stored {
    fn bytes_of(&self, v: Value) -> Option<u32> {
        let same = |words: &&Words| v.is(ValueKind::Temp) && words.temp == v.index;
        self.words.iter().rev().find(same).map(|words| words.bytes)
    }

    /// Whether `v` is zero only if the whole vector is.
    fn is_whole(&self, v: Value) -> bool {
        self.bytes_of(v) == Some(u32::MAX >> (32 - self.size))
    }
}

struct VectorTests<'a, 'ctx> {
    c: &'a mut FunctionContext<'ctx>,
}

impl VectorTests<'_, '_> {
    fn inst(&self, id: InstId) -> &Instruction {
        &self.c.body.instructions[id as usize]
    }

    fn stored(&self, inst: &Instruction) -> Option<Stored> {
        let size = match inst.r#type.kind() {
            TypeKind::V128 => 16,
            TypeKind::V256 => 32,
            _ => return None,
        };
        let place = locate_offset(&self.c.body, inst.ops[1], true);
        let plain = inst.flags & IF_VOLATILE.0 == 0 && place.known;
        (plain && inst.ops[0].is(ValueKind::Temp)).then(|| Stored {
            vector: inst.ops[0],
            place,
            size,
            words: Vec::new(),
        })
    }

    /// What `inst` has from the vector, if it is one of its words or an `or` of
    /// some of them.
    fn bytes(&self, stored: &Stored, inst: &Instruction) -> Option<u32> {
        if integer_bits(inst.r#type.kind()) != 64 {
            return None;
        }
        match inst.op {
            Opcode::Load if inst.flags & IF_VOLATILE.0 == 0 => {
                let from = locate_offset(&self.c.body, inst.ops[0], true);
                let at = from.offset.wrapping_sub(stored.place.offset);
                let inside = from.known
                    && stored.place.known
                    && from.root == stored.place.root
                    && (0..=i64::from(stored.size) - 8).contains(&at);
                inside.then(|| 0xff << at)
            }
            Opcode::Binary if BinaryOp(inst.sub) == BinaryOp::Or => {
                Some(stored.bytes_of(inst.ops[0])? | stored.bytes_of(inst.ops[1])?)
            }
            _ => None,
        }
    }

    fn emit(
        &mut self,
        inst: Instruction,
        block: BlockId,
        before: InstId,
    ) -> Result<(InstId, Value), BadAlloc> {
        let body = &mut *self.c.body;
        let id = append_instruction(body, inst)?;
        let result = append_temp(body, inst.r#type, id)?;
        body.instructions[id as usize].result = result;
        insert_after(body, block, before, id);
        Ok((id, Value::temp(result)))
    }

    /// Lets the comparison or the branch `at` read the answer of a test.
    fn test(
        &mut self,
        vector: Value,
        at: InstId,
        block: BlockId,
        before: InstId,
    ) -> Result<(), BadAlloc> {
        let reader = *self.inst(at);
        let mut test = make_instruction(Opcode::Vector, Type::scalar(TypeKind::I32));
        test.sub = VectorOp::Ptestz.0;
        test.location = reader.location;
        test.ops[..2].copy_from_slice(&[vector, vector]);
        let (test, none) = self.emit(test, block, before)?;
        let zero = integer_value(&mut self.c.body, Literal { low: 0, high: 0 })?;
        // The test answers whether there is no bit, so the question is reversed.
        if reader.op == Opcode::Compare {
            let compare = &mut self.c.body.instructions[at as usize];
            compare.r#type = Type::scalar(TypeKind::I32);
            compare.sub = match ComparePredicate(reader.sub) {
                ComparePredicate::Eq => ComparePredicate::Ne.0,
                _ => ComparePredicate::Eq.0,
            };
            compare.ops[..2].copy_from_slice(&[none, zero]);
            return Ok(());
        }
        let mut some = make_instruction(Opcode::Compare, Type::scalar(TypeKind::I32));
        some.sub = ComparePredicate::Eq.0;
        some.location = reader.location;
        some.ops[..2].copy_from_slice(&[none, zero]);
        let (_, some) = self.emit(some, block, test)?;
        self.c.body.instructions[at as usize].ops[0] = some;
        Ok(())
    }

    fn asks(&self, stored: &Stored, inst: &Instruction) -> bool {
        let zero =
            |v: Value| v.is(ValueKind::Integer) && self.c.body.literals[v.index as usize].low == 0;
        match inst.op {
            Opcode::Compare => {
                let equality = matches!(
                    ComparePredicate(inst.sub),
                    ComparePredicate::Eq | ComparePredicate::Ne
                );
                equality && zero(inst.ops[1]) && stored.is_whole(inst.ops[0])
            }
            Opcode::Branch => stored.is_whole(inst.ops[0]),
            _ => false,
        }
    }

    fn run_block(&mut self, block: BlockId) -> Result<bool, BadAlloc> {
        let mut changed = false;
        let mut last: Option<Stored> = None;
        let mut before = kNoId;
        let mut id = self.c.body.blocks[block as usize].first;
        while id != kNoId {
            let inst = *self.inst(id);
            if inst.op == Opcode::Store {
                last = self.stored(&inst);
            } else if let Some(stored) = &mut last {
                if let Some(bytes) = self.bytes(stored, &inst) {
                    let temp = inst.result;
                    vector::push(&mut stored.words, Words { temp, bytes })?;
                } else if self.asks(stored, &inst) {
                    let vector = stored.vector;
                    self.test(vector, id, block, before)?;
                    changed = true;
                } else if may_write_memory(self.c.program(), &inst) {
                    // What was read before stays a word of the vector.
                    stored.place.known = false;
                }
            }
            (before, id) = (id, inst.next);
        }
        Ok(changed)
    }
}

fn test_vectors(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let mut tests = VectorTests { c: context };
    let mut changed = false;
    for at in 0..tests.c.body.layout.len() {
        let block = tests.c.body.layout[at];
        changed |= tests.run_block(block)?;
    }
    Ok(changed)
}

/// The slot whose address `v` is or comes from.
fn slot_of(body: &FunctionBody, v: Value) -> Option<u32> {
    let root = locate(body, v).root;
    root.is(ValueKind::Slot).then_some(root.index)
}

/// Marks the slots that `inst` does more with than to write to them.
fn mark_read(body: &FunctionBody, inst: &Instruction, read: &mut [bool]) {
    let written = match inst.op {
        Opcode::Store if inst.flags & IF_VOLATILE.0 == 0 => slot_of(body, inst.ops[1]),
        // The users of the address say what becomes of the slot.
        Opcode::Addr | Opcode::Index | Opcode::Copy => slot_of(body, Value::temp(inst.result)),
        _ => None,
    };
    let mut seen = 0;
    let marked = for_each_operand_const(body, inst, |v| {
        if let Some(slot) = slot_of(body, *v) {
            seen += 1;
            if written != Some(slot) || seen > 1 {
                read[slot as usize] = true;
            }
        }
        Ok::<(), std::convert::Infallible>(())
    });
    let Ok(()) = marked;
}

/// Takes out what is written to the slots that nothing reads.
fn drop_unread_slots(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let body = &mut *context.body;
    let mut read = Vec::new();
    vector::assign(&mut read, body.slots.len(), false)?;
    for &block in &body.layout {
        let mut id = body.blocks[block as usize].first;
        while id != kNoId {
            let inst = &body.instructions[id as usize];
            mark_read(body, inst, &mut read);
            id = inst.next;
        }
    }
    let mut changed = false;
    for at in 0..body.layout.len() {
        let block = body.layout[at];
        let mut before = kNoId;
        let mut id = body.blocks[block as usize].first;
        while id != kNoId {
            let inst = &body.instructions[id as usize];
            let next = inst.next;
            let unread = inst.op == Opcode::Store
                && slot_of(body, inst.ops[1]).is_some_and(|slot| !read[slot as usize]);
            if unread {
                unlink_after(body, block, before, id);
                changed = true;
            } else {
                before = id;
            }
            id = next;
        }
    }
    Ok(changed)
}

/// A test of the bits that two vectors have in common.
struct Common {
    test: InstId,
    block: BlockId,
    /// The vector of these bits, and what computes it.
    vector: u32,
    both: InstId,
}

/// The tests of a vector that is the intersection of two others.
fn intersections(body: &FunctionBody) -> Result<Vec<Common>, BadAlloc> {
    let mut found = Vec::new();
    for &block in &body.layout {
        let mut test = body.blocks[block as usize].first;
        while test != kNoId {
            let inst = &body.instructions[test as usize];
            if inst.op == Opcode::Vector
                && VectorOp(inst.sub) == VectorOp::Ptestz
                && inst.ops[0] == inst.ops[1]
                && inst.ops[0].is(ValueKind::Temp)
            {
                let vector = inst.ops[0].index;
                let both = body.temps[vector as usize].def;
                let made = body.instructions.get(both as usize);
                let common = |inst: &&Instruction| {
                    inst.op == Opcode::Vector
                        && VectorOp(inst.sub) == VectorOp::Pand
                        && inst.ops[..2].iter().all(|v| v.is(ValueKind::Temp))
                };
                if made.filter(common).is_some() {
                    let common = Common {
                        test,
                        block,
                        vector,
                        both,
                    };
                    vector::push(&mut found, common)?;
                }
            }
            test = inst.next;
        }
    }
    Ok(found)
}

/// The successor of `block` that all of `readers` come after, if `block` alone
/// leads there.
fn way_to(body: &FunctionBody, cfg: &Cfg, block: BlockId, readers: &[BlockId]) -> Option<BlockId> {
    let after = |&&to: &&BlockId| {
        let first = body.blocks[to as usize].first;
        cfg.pred.row_slice(to) == [block]
            && cfg.flags[to as usize] & BF_HANDLER == 0
            && first != kNoId
            && body.instructions[first as usize].op != Opcode::Phi
            && readers.iter().all(|&reader| cfg.dominates(to, reader))
    };
    cfg.succ.row_slice(block).iter().find(after).copied()
}

/// The instruction of `block` in front of `id`, which may be the first one.
fn place_in(body: &FunctionBody, block: BlockId, id: InstId) -> Option<InstId> {
    let mut before = kNoId;
    let mut at = body.blocks[block as usize].first;
    while at != kNoId && at != id {
        (before, at) = (at, body.instructions[at as usize].next);
    }
    (at == id).then_some(before)
}

/// Tests two vectors for common bits without their intersection. Where a hit
/// is the only one to look at it, it is computed after a hit.
fn test_common_bits(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let found = intersections(&context.body)?;
    if found.is_empty() {
        return Ok(false);
    }
    let (cfg, body) = context.ensure_cfg_and_body()?;
    let mut changed = false;
    for common in &found {
        let mut readers = Vec::new();
        for &block in &body.layout {
            let mut id = body.blocks[block as usize].first;
            while id != kNoId {
                let inst = &body.instructions[id as usize];
                if id != common.test {
                    for_each_operand_const(body, inst, |v| {
                        match v.is(ValueKind::Temp) && v.index == common.vector {
                            true => vector::push(&mut readers, block),
                            false => Ok(()),
                        }
                    })?;
                }
                id = inst.next;
            }
        }
        if !readers.is_empty() {
            let Some(to) = way_to(body, cfg, common.block, &readers) else {
                continue;
            };
            let Some(before) = place_in(body, common.block, common.both) else {
                continue;
            };
            unlink_after(body, common.block, before, common.both);
            insert_after(body, to, kNoId, common.both);
        }
        let [a, b, _] = body.instructions[common.both as usize].ops;
        let test = &mut body.instructions[common.test as usize];
        test.ops[..2].copy_from_slice(&[a, b]);
        changed = true;
    }
    Ok(changed)
}
