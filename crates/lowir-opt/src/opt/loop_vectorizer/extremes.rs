//! The greatest or least of two values in lanes, and of the values of all rounds.
//!
//! A processor may have the operation for a lane, or only for numbers of the
//! same size with the other sign. Turning the sign bit over in both operands
//! makes the one order into the other. Where neither is there, a comparison
//! chooses each lane. A loop that keeps the greatest value keeps it turned over.
use super::*;
use urc_common::target_model_h::is_x86_64;

/// What a select keeps of two integers.
#[derive(Clone, Copy, PartialEq)]
pub(super) struct Extreme {
    greatest: bool,
    unsigned: bool,
}

/// How to get an extreme of two registers.
#[derive(Clone, Copy)]
struct Way {
    /// Without it, a comparison and the lanes that it chooses.
    op: Option<VectorOp>,
    /// Whether the operands and the result have their sign bits turned over.
    flips: bool,
}

impl LoopVectorizer<'_, '_> {
    /// Reads `select` as the greater or lesser of its two operands.
    pub(super) fn extreme(&self, select: &Instruction) -> Option<Extreme> {
        let p = self.body();
        if select.op != Opcode::Select
            || !select.r#type.is_integer()
            || !self.in_body(select.ops[0])
        {
            return None;
        }
        let test = &p.instructions[p.temps[select.ops[0].index as usize].def as usize];
        if test.op != Opcode::Compare
            || !test.r#type.is_integer()
            || lane_bytes(test.r#type) != lane_bytes(select.r#type)
            || lane_bytes(select.r#type) == 0
        {
            return None;
        }
        let [_, a, b] = select.ops;
        let predicate = match test.ops {
            [x, y, _] if (x, y) == (a, b) => ComparePredicate(test.sub),
            [x, y, _] if (x, y) == (b, a) => swapped_operands(ComparePredicate(test.sub)),
            _ => return None,
        };
        let (greatest, unsigned) = match predicate {
            ComparePredicate::Gt | ComparePredicate::Ge => (true, false),
            ComparePredicate::Lt | ComparePredicate::Le => (false, false),
            ComparePredicate::Ugt | ComparePredicate::Uge => (true, true),
            ComparePredicate::Ult | ComparePredicate::Ule => (false, true),
            _ => return None,
        };
        let e = Extreme { greatest, unsigned };
        self.way(e, select.r#type).map(|_| e)
    }

    /// Whether the function may use `op`.
    pub(super) fn has(&self, op: VectorOp) -> bool {
        let program = self.c.program();
        let facts = &program.symbols[self.c.symbol as usize].metadata.facts;
        vector_is_baseline(op) || facts.avx2 || !is_x86_64(program.target)
    }

    fn way(&self, e: Extreme, r#type: Type) -> Option<Way> {
        let bytes = lane_bytes(r#type);
        let op = |unsigned| {
            let bytes_first = match (e.greatest, unsigned) {
                (true, false) => VectorOp::Pmaxsb,
                (true, true) => VectorOp::Pmaxub,
                (false, false) => VectorOp::Pminsb,
                (false, true) => VectorOp::Pminub,
            };
            let op = VectorOp(bytes_first.0 + bytes.trailing_zeros() as u8);
            (bytes < 8 && self.has(op)).then_some(op)
        };
        let (own, other) = (op(e.unsigned), op(!e.unsigned));
        let compares = bytes == 4 || (bytes == 8 && self.has(VectorOp::Pcmpgtq));
        (own.is_some() || other.is_some() || compares).then_some(Way {
            op: own.or(other),
            flips: own.is_none() && (other.is_some() || e.unsigned),
        })
    }

    /// Turns the sign bits of all lanes over.
    pub(super) fn flipped(&mut self, v: Value, r#type: Type) -> Result<Value, BadAlloc> {
        let sign = self.literal((1u64 << (lane_bytes(r#type) * 8 - 1)) as i64)?;
        let signs = self.broadcast(sign, r#type)?;
        self.vector(VectorOp::Pxor, v, signs, -1)
    }

    /// The extreme of `a` and `b`, which are turned over if `way` says so.
    fn pick(
        &mut self,
        (e, way): (Extreme, Way),
        r#type: Type,
        a: Value,
        b: Value,
    ) -> Result<Value, BadAlloc> {
        if let Some(op) = way.op {
            return self.vector(op, a, b, -1);
        }
        let greater = match lane_bytes(r#type) {
            8 => VectorOp::Pcmpgtq,
            _ => VectorOp::Pcmpgtd,
        };
        let (high, low) = if e.greatest { (a, b) } else { (b, a) };
        let first = self.vector(greater, high, low, -1)?;
        let taken = self.vector(VectorOp::Pand, first, a, -1)?;
        let other = self.vector(VectorOp::Pandn, first, b, -1)?;
        self.vector(VectorOp::Por, taken, other, -1)
    }

    /// Whether `select` is the next value of an extreme that the loop keeps.
    pub(super) fn keeps_extreme(&self, select: &Instruction) -> bool {
        let kept = |r: &Reduction| r.next == select.result && r.extreme.is_some();
        self.reductions.iter().any(kept)
    }

    /// Writes a select that keeps an extreme, if there is a better way than to
    /// compare and choose.
    pub(super) fn widen_extreme(&mut self, select: &Instruction) -> Result<bool, BadAlloc> {
        let Some(e) = self.extreme(select) else {
            return Ok(false);
        };
        let r#type = select.r#type;
        let way = self.way(e, r#type).unwrap();
        let kept = |r: &&Reduction| r.next == select.result && r.extreme.is_some();
        let own = self
            .reductions
            .iter()
            .find(kept)
            .map(|r| (r.phi, r.operand));
        let out = if let Some((phi, operand)) = own {
            let mut x = self.wide(operand, r#type)?;
            if way.flips {
                x = self.flipped(x, r#type)?;
            }
            self.pick((e, way), r#type, self.wides[phi as usize], x)?
        } else if way.op.is_some() && (!way.flips || e.unsigned) {
            let mut a = self.wide(select.ops[1], r#type)?;
            let mut b = self.wide(select.ops[2], r#type)?;
            if way.flips {
                a = self.flipped(a, r#type)?;
                b = self.flipped(b, r#type)?;
            }
            let most = self.pick((e, way), r#type, a, b)?;
            if way.flips {
                self.flipped(most, r#type)?
            } else {
                most
            }
        } else {
            return Ok(false);
        };
        self.wides[select.result as usize] = out;
        Ok(true)
    }

    /// The value before the loop in every lane, as the loop keeps it.
    pub(super) fn extreme_start(&mut self, r: &Reduction, e: Extreme) -> Result<Value, BadAlloc> {
        let wide = self.broadcast(r.start, r.r#type)?;
        if !self.way(e, r.r#type).unwrap().flips {
            return Ok(wide);
        }
        let (block, tail) = (self.block, self.tail);
        let sign = self.literal((1u64 << (lane_bytes(r.r#type) * 8 - 1)) as i64)?;
        let signs = self.broadcast(sign, r.r#type)?;
        self.at(self.vector_pre, self.pre_tail);
        let out = self.vector(VectorOp::Pxor, wide, signs, -1)?;
        self.pre_tail = self.tail;
        self.at(block, tail);
        Ok(out)
    }

    /// The operation that puts the results of two lanes together.
    pub(super) fn join(&mut self, r: &Reduction, a: Value, b: Value) -> Result<Value, BadAlloc> {
        if let Some(e) = r.extreme {
            let way = self.way(e, r.r#type).unwrap();
            return self.pick((e, way), r.r#type, a, b);
        }
        let mut op = VectorOp::Pzero;
        let sum = match r.op {
            BinaryOp::Sub => BinaryOp::Add,
            op => op,
        };
        lane_operation(sum, r.r#type, &mut op);
        self.vector(op, a, b, -1)
    }

    /// Turns what the loop kept back into the value, here or in all lanes.
    pub(super) fn turned_back(&mut self, r: &Reduction, v: Value) -> Result<Value, BadAlloc> {
        match r.extreme {
            Some(e) if self.way(e, r.r#type).unwrap().flips => self.flipped(v, r.r#type),
            _ => Ok(v),
        }
    }

    /// Whether the loop keeps an extreme of 64-bit numbers. To compare and to
    /// choose takes longer than all else in the loop, and a register has two.
    pub(super) fn keeps_wide_extreme(&self) -> bool {
        matches!(self.reductions.as_slice(), [r] if r.extreme.is_some() && lane_bytes(r.r#type) == 8)
            && !is_wasm(self.c.program().target)
    }
}
