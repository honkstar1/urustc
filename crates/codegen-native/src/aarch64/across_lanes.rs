//! One instruction for what LowIR says in several steps of whole registers.
//!
//! LowIR combines all lanes of a register with shuffles and shifts that bring
//! the other half down, and chooses between two registers with an `and`, an
//! `and` with the inverted mask and an `or`. It adds neighbors in lanes of
//! twice the width by making two wider registers of one.

use super::aarch64_mir_h::Op;
use super::aarch64_selector_h::Selector;
use super::allocation_cpp::Error;
use super::lowir_instruction_h::{InstId, Instruction, Value, kNoId};
use super::lowir_types_h::{ConvertOp, Opcode, ValueKind, VectorOp};
use urc_lowir::lowir_types_h::storage_bytes;

/// The instruction that combines all lanes with `op`, and the lane's size as a
/// power of two.
fn across(op: VectorOp) -> Option<(Op, u32)> {
    let sizes = |first: VectorOp| u32::from(op.0 - first.0);
    Some(match op {
        VectorOp::Paddb => (Op::VAddv, 0),
        VectorOp::Paddw => (Op::VAddv, 1),
        VectorOp::Paddd => (Op::VAddv, 2),
        VectorOp::Pmaxsb | VectorOp::Pmaxsw | VectorOp::Pmaxsd => {
            (Op::VSmaxv, sizes(VectorOp::Pmaxsb))
        }
        VectorOp::Pmaxub | VectorOp::Pmaxuw | VectorOp::Pmaxud => {
            (Op::VUmaxv, sizes(VectorOp::Pmaxub))
        }
        VectorOp::Pminsb | VectorOp::Pminsw | VectorOp::Pminsd => {
            (Op::VSminv, sizes(VectorOp::Pminsb))
        }
        VectorOp::Pminub | VectorOp::Pminuw | VectorOp::Pminud => {
            (Op::VUminv, sizes(VectorOp::Pminub))
        }
        _ => return None,
    })
}

impl<'a> Selector<'a> {
    /// The operation after `inst`, if it is the `count`th and last reader.
    pub(super) fn sole_reader(&self, inst: &Instruction, count: u32) -> Option<&'a Instruction> {
        let body = self.body_;
        let next = body.instructions.get(inst.next as usize)?;
        (self.uses_[inst.result as usize] == count && next.op == Opcode::Vector).then_some(next)
    }

    /// Whether `inst` is `op` of the two values, in either order.
    pub(super) fn joins(inst: &Instruction, op: VectorOp, a: Value, b: Value) -> bool {
        inst.sub == op.0 && [[a, b], [b, a]].contains(&[inst.ops[0], inst.ops[1]])
    }

    pub(super) fn immediate_is(&self, inst: &Instruction, bits: u64) -> bool {
        inst.ops[2].is(ValueKind::Integer)
            && self.body_.literals[inst.ops[2].index as usize].low == bits
    }

    /// A tree of shuffles whose lowest lane alone is read combines all lanes.
    pub(super) fn combine_all_lanes(&mut self, first: &Instruction) -> Result<InstId, Error> {
        let Some((op, size, last, word)) = self.lane_tree(first) else {
            return Ok(kNoId);
        };
        let source = self.vector_value(first.ops[0], 16)?;
        self.out_.emit(op, 16, source, 0, size << 22)?;
        self.extract_integer(16, word, true)?;
        Ok(last)
    }

    /// The instruction for the tree that starts at `first`, its lane size, the
    /// operation that reads the lowest lane, and that one's result.
    fn lane_tree(&self, first: &Instruction) -> Option<(Op, u32, InstId, u32)> {
        let joined = VectorOp(self.sole_reader(first, 1)?.sub);
        let (op, size) = across(joined)?;
        let steps = [
            (VectorOp::Pshufd, 0x4e),
            (VectorOp::Pshufd, 0xb1),
            (VectorOp::Psrldi, 16),
            (VectorOp::Psrlwi, 8),
        ];
        let steps = &steps[..4 - size as usize];
        let mut whole = first.ops[0];
        let mut other = first;
        for (k, &(shuffle, bits)) in steps.iter().enumerate() {
            if other.sub != shuffle.0 || other.ops[0] != whole || !self.immediate_is(other, bits) {
                return None;
            }
            let join = self.sole_reader(other, 1)?;
            if !Self::joins(join, joined, whole, Value::temp(other.result)) {
                return None;
            }
            whole = Value::temp(join.result);
            let last = k + 1 == steps.len();
            other = self.sole_reader(join, if last { 1 } else { 2 })?;
            if last {
                let read = other.sub == VectorOp::Toi32.0 && other.ops[0] == whole;
                let narrow = size == 2 || self.only_low_lane(other, 1 << size);
                return (read && narrow).then_some((op, size, join.next, other.result));
            }
        }
        None
    }

    /// Whether the next operation alone reads `word`, and its low `bytes` only.
    fn only_low_lane(&self, word: &Instruction, bytes: u64) -> bool {
        let next = self.body_.instructions.get(word.next as usize);
        next.is_some_and(|next| {
            self.uses_[word.result as usize] == 1
                && next.op == Opcode::Convert
                && ConvertOp(next.sub) == ConvertOp::Trunc
                && next.ops[0] == Value::temp(word.result)
                && storage_bytes(self.body_.temps[next.result as usize].r#type) <= bytes
        })
    }

    /// The two halves of a register, each with its lanes extended, add up to
    /// the sums of neighbors. A register of sums so far can take them directly.
    pub(super) fn add_neighbors(&mut self, first: &Instruction) -> Result<InstId, Error> {
        let Some((at, source, signed, size)) = self.neighbor_sum(first) else {
            return Ok(kNoId);
        };
        let sum = &self.body_.instructions[at as usize];
        let lanes = self.vector_value(source, 16)?;
        if let Some(so_far) = self.added_in_place(sum, VectorOp(sum.sub)) {
            let op = if signed { Op::VSadalp } else { Op::VUadalp };
            self.out_.emit(op, so_far, lanes, 0, size << 22)?;
            return Ok(sum.next);
        }
        let dest = match self.vectors_[sum.result as usize] {
            kNoId => 16,
            reg => reg,
        };
        let op = if signed { Op::VSaddlp } else { Op::VUaddlp };
        self.out_.emit(op, dest, lanes, 0, size << 22)?;
        self.save_vector(dest, sum.result)?;
        Ok(at)
    }

    /// The register to which the next instruction adds `inst`, if the sum stays
    /// in it and nothing else reads `inst`.
    pub(super) fn added_in_place(&self, inst: &Instruction, add: VectorOp) -> Option<u32> {
        let sum = self.sole_reader(inst, 1)?;
        let added = Value::temp(inst.result);
        let other = match sum.ops {
            [other, own, _] | [own, other, _] if own == added => other,
            _ => return None,
        };
        let held = |v: u32| Some(self.vectors_[v as usize]).filter(|&reg| reg != kNoId);
        let so_far = held(other.is(ValueKind::Temp).then_some(other.index)?)?;
        (sum.sub == add.0 && other != added && held(sum.result)? == so_far).then_some(so_far)
    }

    /// The sum that the sequence from `first` on makes, the register whose
    /// neighbors it adds, whether they have signs, and the lanes' size.
    fn neighbor_sum(&self, first: &Instruction) -> Option<(InstId, Value, bool, u32)> {
        let signed = [VectorOp::Psrawi.0, VectorOp::Psradi.0].contains(&first.sub);
        let low = match signed {
            true => self.sole_reader(first, 2)?,
            false => first,
        };
        let (size, shift, upper, add) = match VectorOp(low.sub) {
            VectorOp::Punpcklwd => (1, VectorOp::Psrawi, VectorOp::Punpckhwd, VectorOp::Paddd),
            VectorOp::Punpckldq => (2, VectorOp::Psradi, VectorOp::Punpckhdq, VectorOp::Paddq),
            _ => return None,
        };
        let [source, signs, _] = low.ops;
        let extends = match signed {
            true => {
                first.sub == shift.0
                    && signs == Value::temp(first.result)
                    && first.ops[0] == source
                    && self.immediate_is(first, (8 << size) - 1)
            }
            false => self.is_zero_vector(signs),
        };
        let high = self.sole_reader(low, 1)?;
        let sum = self.sole_reader(high, 1)?;
        let pair = [low, high].map(|half| Value::temp(half.result));
        (extends
            && high.sub == upper.0
            && high.ops[..2] == [source, signs]
            && Self::joins(sum, add, pair[0], pair[1]))
        .then_some((high.next, source, signed, size))
    }

    /// `(mask & a) | (!mask & b)` takes each bit from `a` or from `b`.
    pub(super) fn choose_bits(&mut self, taken: &Instruction) -> Result<InstId, Error> {
        let Some((other, mask, a)) = self.sole_reader(taken, 1).and_then(|other| {
            let mask = other.ops[0];
            let a = match taken.ops {
                [first, a, _] if first == mask => a,
                [a, second, _] if second == mask => a,
                _ => return None,
            };
            (other.sub == VectorOp::Pandn.0).then_some((other, mask, a))
        }) else {
            return Ok(kNoId);
        };
        let pair = [Value::temp(taken.result), Value::temp(other.result)];
        let Some(chosen) = self
            .sole_reader(other, 1)
            .filter(|or| Self::joins(or, VectorOp::Por, pair[0], pair[1]))
        else {
            return Ok(kNoId);
        };
        let home = |v: Value| match v.is(ValueKind::Temp) {
            true => self.vectors_[v.index as usize],
            false => kNoId,
        };
        let [mask, a, b] = [mask, a, other.ops[1]].map(home);
        if [mask, a, b].contains(&kNoId) {
            return Ok(kNoId);
        }
        let dest = match self.vectors_[chosen.result as usize] {
            kNoId => 16,
            reg => reg,
        };
        if dest == b {
            self.out_.emit(Op::VBit, dest, a, mask, 0)?;
        } else if dest == a {
            self.out_.emit(Op::VBif, dest, b, mask, 0)?;
        } else {
            self.vector_move(dest, mask)?;
            self.out_.emit(Op::VBsl, dest, a, b, 0)?;
        }
        self.save_vector(dest, chosen.result)?;
        Ok(other.next)
    }
}
