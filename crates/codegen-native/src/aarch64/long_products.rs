//! Products with lanes of twice the width of their factors.
//!
//! LowIR extends one half of each register and multiplies the longer lanes.
//! `SMULL` and `UMULL` do both with the lower halves, `SMULL2` and `UMULL2`
//! with the upper ones, and `SMLAL` and `UMLAL` also add the products.
use super::aarch64_mir_h::Op;
use super::aarch64_selector_h::Selector;
use super::allocation_cpp::Error;
use super::lowir_instruction_h::{InstId, Instruction, Value, kNoId};
use super::lowir_types_h::{Opcode, ValueKind, VectorOp};

/// The lanes of half a register, extended.
struct Half {
    extended: Instruction,
    source: Value,
    upper: bool,
}

impl<'a> Selector<'a> {
    /// Multiplies the halves of two registers that the instructions from
    /// `first` on extend.
    pub(super) fn multiply_long(&mut self, first: &Instruction) -> Result<InstId, Error> {
        let Some((left, right, product)) = self.long_product(first) else {
            return Ok(kNoId);
        };
        let extend = VectorOp(left.extended.sub);
        let signed = extend < VectorOp::Pmovzxbw;
        let (size, add) = match extend {
            VectorOp::Pmovsxbw | VectorOp::Pmovzxbw => (0, VectorOp::Paddw),
            VectorOp::Pmovsxwd | VectorOp::Pmovzxwd => (1, VectorOp::Paddd),
            _ => (2, VectorOp::Paddq),
        };
        let bits = size << 22 | u32::from(left.upper) << 30;
        let a = self.vector_value(left.source, 16)?;
        let b = match right == left.source {
            true => a,
            false => self.vector_value(right, 17)?,
        };
        if let Some(so_far) = self.added_in_place(product, add) {
            let op = if signed { Op::VSmlal } else { Op::VUmlal };
            self.out_.emit(op, so_far, a, b, bits)?;
            return Ok(product.next);
        }
        let dest = match self.vectors_[product.result as usize] {
            kNoId => 16,
            reg => reg,
        };
        let op = if signed { Op::VSmull } else { Op::VUmull };
        self.out_.emit(op, dest, a, b, bits)?;
        self.save_vector(dest, product.result)?;
        Ok(self.body_.temps[product.result as usize].def)
    }

    /// The first factor, the register with the second one, and the product.
    fn long_product(&self, first: &Instruction) -> Option<(Half, Value, &'a Instruction)> {
        let body = self.body_;
        let left = self.extended_half(first)?;
        let made = Value::temp(left.extended.result);
        let op = match VectorOp(left.extended.sub) {
            VectorOp::Pmovsxbw | VectorOp::Pmovzxbw => VectorOp::Pmullw,
            VectorOp::Pmovsxwd | VectorOp::Pmovzxwd => VectorOp::Pmulld,
            VectorOp::Pmovsxdq => VectorOp::Pmuldq,
            VectorOp::Pmovzxdq => VectorOp::Pmuludq,
            _ => return None,
        };
        if let Some(square) = self.sole_reader(&left.extended, 2) {
            let squares = Self::joins(square, op, made, made);
            let source = left.source;
            return squares.then_some((left, source, square));
        }
        let second = body.instructions.get(left.extended.next as usize)?;
        let right = self.extended_half(second)?;
        let product = self.sole_reader(&right.extended, 1)?;
        (self.uses_[left.extended.result as usize] == 1
            && right.extended.sub == left.extended.sub
            && right.upper == left.upper
            && Self::joins(product, op, made, Value::temp(right.extended.result)))
        .then_some((left, right.source, product))
    }

    /// Reads an extension of the lower half, or a shuffle that brings the upper
    /// half down and the extension behind it.
    fn extended_half(&self, first: &Instruction) -> Option<Half> {
        if first.op != Opcode::Vector {
            return None;
        }
        let upper = first.sub == VectorOp::Pshufd.0;
        let extended = match upper {
            true => *self.sole_reader(first, 1)?,
            false => *first,
        };
        // The third and the fourth word, whatever the two behind them are.
        let down = |bits| bits & 15 == 14;
        let moved = !upper
            || (first.ops[2].is(ValueKind::Integer)
                && down(self.body_.literals[first.ops[2].index as usize].low));
        moved.then_some(Half {
            extended,
            source: first.ops[0],
            upper,
        })
    }
}
