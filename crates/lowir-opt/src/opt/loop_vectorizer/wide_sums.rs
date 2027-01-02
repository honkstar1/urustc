//! Sums of narrower numbers, of comparisons, and of absolute byte differences.
//!
//! A counter is four or eight bytes wide, and lanes of that width would take
//! only four or two bytes of the text at once. The test itself needs lanes of
//! one byte. So sixteen bytes are tested together, the lanes that hold keep
//! what one byte adds, and `psadbw` adds those up to one sum for each half of
//! the register. These are the lanes of the counter while the loop runs.
//!
//! The same serves a test of wider numbers whose counter is wider still: what
//! a number adds is in the lowest byte of its lane, beside zeros. A sum of
//! numbers of two or four bytes adds neighbors in lanes of twice the width. So
//! a round always reads whole registers.
use super::*;
use urc_common::target_model_h::is_aarch64;

/// A sum whose lanes are wider than those of the numbers it adds.
#[derive(Clone, Copy)]
pub(super) enum WideSum {
    /// Add a small constant for each byte that passes a test.
    Matches {
        /// The comparison of a byte.
        test: InstId,
        /// The value between the comparison and the sum: the comparison as an
        /// integer of the sum's type, or the sum with the constant added.
        between: TempId,
        /// What a byte adds, and whether it does so where the comparison holds.
        by: i64,
        holds: bool,
    },
    /// Add the absolute distance between corresponding unsigned bytes.
    Distance([Value; 2]),
    /// Add the products of two narrower integers each, which have twice the
    /// width or less.
    Products {
        factors: [Value; 2],
        from: Type,
        signed: [bool; 2],
    },
    /// Add integers of a narrower type.
    Wider {
        value: Value,
        from: Type,
        signed: bool,
    },
}

// The signed difference of two zero-extended bytes fits in [-255, 255].
// A signed byte or a subtraction narrowed before abs needs different lanes.
pub(in super::super) fn byte_distance(p: &FunctionBody, value: Value) -> Option<[Value; 2]> {
    let def = |v: Value| {
        if !v.is(ValueKind::Temp) || v.index < p.parameter_count {
            return None;
        }
        p.instructions.get(p.temps[v.index as usize].def as usize)
    };
    let mut select = def(value)?;
    if select.op == Opcode::Copy && select.r#type.kind() == TypeKind::U32 {
        select = def(select.ops[0])?;
    }
    if select.op != Opcode::Select || select.r#type.kind() != TypeKind::I32 {
        return None;
    }
    let [condition, negative, difference] = select.ops;
    let test = def(condition)?;
    let neg = def(negative)?;
    let sub = def(difference)?;
    if test.op != Opcode::Compare
        || ComparePredicate(test.sub) != ComparePredicate::Lt
        || test.r#type != select.r#type
        || test.ops[0] != difference
        || !test.ops[1].is(ValueKind::Integer)
        || p.literals[test.ops[1].index as usize].low != 0
        || neg.op != Opcode::Unary
        || UnaryOp(neg.sub) != UnaryOp::Neg
        || neg.r#type != select.r#type
        || neg.ops[0] != difference
        || sub.op != Opcode::Binary
        || BinaryOp(sub.sub) != BinaryOp::Sub
        || sub.r#type != select.r#type
    {
        return None;
    }
    let byte = |v| {
        let ext = def(v)?;
        (ext.op == Opcode::Convert
            && ConvertOp(ext.sub) == ConvertOp::ZExt
            && ext.r#type == select.r#type
            && convert_source_type(ext).kind() == TypeKind::U8)
            .then_some(ext.ops[0])
    };
    Some([byte(sub.ops[0])?, byte(sub.ops[1])?])
}

impl LoopVectorizer<'_, '_> {
    /// Reads the reductions as sums wider than their numbers if all of them are.
    pub(super) fn read_wide_sums(&mut self) -> Result<(), BadAlloc> {
        self.wide_sums.clear();
        if is_wasm(self.c.program().target) || !self.lane_cells.is_empty() {
            return Ok(());
        }
        for k in 0..self.reductions.len() {
            let Some(sum) = self.wide_sum(&self.reductions[k]) else {
                self.wide_sums.clear();
                return Ok(());
            };
            vector::push(&mut self.wide_sums, sum)?;
        }
        Ok(())
    }

    fn wide_sum(&self, r: &Reduction) -> Option<WideSum> {
        let p = self.body();
        if r.op != BinaryOp::Add
            || !matches!(
                r.r#type.kind(),
                TypeKind::I32 | TypeKind::U32 | TypeKind::I64
            )
            || r.load != kNoId
            || r.store != kNoId
        {
            return None;
        }
        let made = |v: Value| self.in_body(v).then(|| r!(p, temps, v.index).def);
        // Neither a partial sum nor the updated counter may be observed.
        let unread = || {
            let reads_sum = |v: &Value| *v == Value::temp(r.phi) || *v == Value::temp(r.next);
            self.code.iter().all(|&id| {
                let inst = r!(p, instructions, id);
                inst.result == r.next || !inst.ops.iter().any(reads_sum)
            })
        };
        let next = r!(p, instructions, r!(p, temps, r.next).def);
        if !r.conditional
            && let Some(id) = made(r.operand)
        {
            let wide = r!(p, instructions, id);
            let signed = ConvertOp(wide.sub) == ConvertOp::SExt;
            let value = wide.ops[0];
            let compared =
                made(value).is_some_and(|id| r!(p, instructions, id).op == Opcode::Compare);
            if wide.op == Opcode::Convert
                && (signed || ConvertOp(wide.sub) == ConvertOp::ZExt)
                && self.in_body(value)
                && !compared
            {
                let from = convert_source_type(&wide);
                let width = lane_bytes(from);
                return (from.is_integer()
                    && (1..lane_bytes(r.r#type)).contains(&width)
                    && unread()
                    && self.has_lanes_of(width))
                .then_some(WideSum::Wider {
                    value,
                    from,
                    signed,
                });
            }
        }
        if !r.conditional
            && let Some(products) = self.products(r)
        {
            return unread().then_some(products);
        }
        let (tested, between, by, holds) = if r.conditional {
            let left = next.ops[1] == Value::temp(r.phi);
            let by = (r.operand.is(ValueKind::Integer))
                .then(|| r!(p, literals, r.operand.index).low as i64)?;
            (next.ops[0], next.ops[1 + usize::from(left)], by, !left)
        } else {
            let part = r!(p, instructions, made(r.operand)?);
            let converts = part.op == Opcode::Convert
                && matches!(ConvertOp(part.sub), ConvertOp::ZExt | ConvertOp::Trunc);
            let tested = if converts { part.ops[0] } else { r.operand };
            (tested, r.operand, 1, true)
        };
        if !r.conditional
            && matches!(r.r#type.kind(), TypeKind::I32 | TypeKind::U32)
            && let Some(inputs) = byte_distance(p, r.operand)
        {
            return unread().then_some(WideSum::Distance(inputs));
        }
        let id = made(tested)?;
        let test = r!(p, instructions, id);
        let width = lane_bytes(test.r#type);
        if test.op != Opcode::Compare
            || !(1..=0xff).contains(&by)
            || !(width == 1 && test.r#type.is_integer()
                || (2..lane_bytes(r.r#type)).contains(&width) && self.has_lanes_of(width))
        {
            return None;
        }
        // Nothing else in the loop reads a step of the sum.
        let steps = [r.phi, r.next, tested.index, between.index];
        let step = |v: &Value| v.is(ValueKind::Temp) && steps.contains(&v.index);
        let own = |id: InstId| steps[1..].contains(&r!(p, instructions, id).result);
        let read = |&id: &InstId| !own(id) && r!(p, instructions, id).ops.iter().any(step);
        (!self.code.iter().any(read)).then_some(WideSum::Matches {
            test: id,
            between: between.index,
            by,
            holds,
        })
    }

    /// Reads what `r` adds as a product of two extended numbers.
    fn products(&self, r: &Reduction) -> Option<WideSum> {
        let p = self.body();
        let product = self.product_of(r)?;
        let factor = |v: Value| {
            let wide = self
                .in_body(v)
                .then(|| r!(p, instructions, r!(p, temps, v.index).def))?;
            let signed = ConvertOp(wide.sub) == ConvertOp::SExt;
            (wide.op == Opcode::Convert
                && (signed || ConvertOp(wide.sub) == ConvertOp::ZExt)
                && self.in_body(wide.ops[0]))
            .then(|| (wide.ops[0], convert_source_type(&wide), signed))
        };
        let (a, b) = (factor(product.ops[0])?, factor(product.ops[1])?);
        let (width, to) = (lane_bytes(a.1), lane_bytes(r.r#type));
        let arm = is_aarch64(self.c.program().target);
        // A single sum of signed products takes half a register of bytes, or
        // words, in a shorter round of its own (`can_pair_products`).
        if !arm && to == 4 && a.2 && b.2 && self.reductions.len() == 1 {
            return None;
        }
        let multiplies = match (width, a.2 && b.2) {
            // The product of a signed and an unsigned byte fits in a word.
            (1, _) | (2, true) => to >= 4,
            (2, false) => a.2 == b.2 && to >= 4,
            (4, true) => to == 8 && self.has(VectorOp::Pmuldq),
            (4, false) => a.2 == b.2 && to == 8,
            _ => false,
        };
        (multiplies
            && lane_bytes(b.1) == width
            && a.1.is_integer()
            && b.1.is_integer()
            && self.has_lanes_of(width))
        .then_some(WideSum::Products {
            factors: [a.0, b.0],
            from: a.1,
            signed: [a.2, b.2],
        })
    }

    /// The multiplication in the loop whose result `r` adds.
    fn product_of(&self, r: &Reduction) -> Option<Instruction> {
        let p = self.body();
        let product = self
            .in_body(r.operand)
            .then(|| r!(p, instructions, r!(p, temps, r.operand.index).def))?;
        (product.op == Opcode::Binary && BinaryOp(product.sub) == BinaryOp::Mul).then_some(product)
    }

    /// Whether the loop reads and stores only numbers of `width` bytes, and no
    /// other number than what a sum adds or multiplies is the wider form of one.
    fn has_lanes_of(&self, width: u32) -> bool {
        let p = self.body();
        self.code.iter().all(|&id| {
            let inst = r!(p, instructions, id);
            let made = Value::temp(inst.result);
            match inst.op {
                Opcode::Load | Opcode::Store => lane_bytes(inst.r#type) == width,
                Opcode::Convert => self.reductions.iter().any(|r| {
                    let product = self.product_of(r);
                    r.operand == made || product.is_some_and(|p| p.ops[..2].contains(&made))
                }),
                _ => true,
            }
        })
    }

    /// The width of the lanes that `sum` reads.
    fn added_bytes(&self, sum: &WideSum) -> u32 {
        match sum {
            WideSum::Matches { test, .. } => {
                lane_bytes(r!(self.body(), instructions, *test).r#type)
            }
            WideSum::Wider { from, .. } | WideSum::Products { from, .. } => lane_bytes(*from),
            WideSum::Distance(_) => 1,
        }
    }

    /// Whether all sums read lanes of the width that the loop works with.
    pub(super) fn wide_sums_fit(&self) -> bool {
        let fits = |sum| self.added_bytes(sum) == self.lane_bytes;
        self.wide_sums.iter().all(fits)
    }

    /// Marks the operands used to form each packed contribution.
    pub(super) fn mark_wide_sum(&mut self, id: InstId) -> bool {
        let made = r!(self.body(), instructions, id).result;
        for k in 0..self.wide_sums.len() {
            let update = made == self.reductions[k].next;
            match self.wide_sums[k] {
                WideSum::Distance(inputs)
                | WideSum::Products {
                    factors: inputs, ..
                } if update => {
                    for input in inputs {
                        self.mark(input, true);
                    }
                    return true;
                }
                WideSum::Wider { value, .. } if update => {
                    self.mark(value, true);
                    return true;
                }
                WideSum::Matches { test, between, .. } => {
                    if id == test {
                        let test = r!(self.body(), instructions, test);
                        self.mark(test.ops[0], true);
                        self.mark(test.ops[1], true);
                        return true;
                    }
                    if update || made == between {
                        return true;
                    }
                }
                _ => {}
            }
        }
        false
    }

    pub(super) fn wide_sum_into(&self, sum: TempId) -> Option<usize> {
        (0..self.wide_sums.len()).find(|&k| self.reductions[k].next == sum)
    }

    /// The width of the lanes that hold the `k`th sum. Where the numbers reach
    /// four bytes on the way to eight, a sum of four bytes ends there.
    fn summed_bytes(&self, k: usize) -> u32 {
        match self.wide_sums[k] {
            WideSum::Wider { from, .. } if lane_bytes(from) == 2 => {
                lane_bytes(self.reductions[k].r#type)
            }
            WideSum::Products { .. } => lane_bytes(self.reductions[k].r#type),
            _ => 8,
        }
    }

    /// The sums of all lanes of `width` bytes in `v` that share one lane of `to`.
    fn lane_sums(
        &mut self,
        mut v: Value,
        mut width: u32,
        signed: bool,
        to: u32,
    ) -> Result<Value, BadAlloc> {
        if width == 1 {
            let byte = Type::scalar(TypeKind::U8);
            if signed {
                v = self.flipped(v, byte)?;
            }
            let zero = self.zeros()?;
            let sums = self.vector(VectorOp::Psadbw, v, zero, -1)?;
            if !signed {
                return Ok(sums);
            }
            // Each of the eight bytes was 128 more than it is.
            let less = self.literal(-8 * 128)?;
            let less = self.broadcast(less, Type::scalar(TypeKind::I64))?;
            return self.vector(VectorOp::Paddq, sums, less, -1);
        }
        while width < to {
            v = self.neighbors(v, width, signed)?;
            width *= 2;
        }
        Ok(v)
    }

    /// Adds each two neighbors in a lane of twice their width.
    fn neighbors(&mut self, v: Value, width: u32, signed: bool) -> Result<Value, BadAlloc> {
        let words = width == 2;
        if words && signed && !is_aarch64(self.c.program().target) {
            let one = self.literal(1)?;
            let ones = self.broadcast(one, Type::scalar(TypeKind::I16))?;
            return self.vector(VectorOp::Pmaddwd, v, ones, -1);
        }
        let [sign, low, high, add] = match words {
            true => [
                VectorOp::Psrawi,
                VectorOp::Punpcklwd,
                VectorOp::Punpckhwd,
                VectorOp::Paddd,
            ],
            false => [
                VectorOp::Psradi,
                VectorOp::Punpckldq,
                VectorOp::Punpckhdq,
                VectorOp::Paddq,
            ],
        };
        let upper = match signed {
            true => self.vector(sign, v, Value::none(), width as i32 * 8 - 1)?,
            false => self.zeros()?,
        };
        let first = self.vector(low, v, upper, -1)?;
        let second = self.vector(high, v, upper, -1)?;
        self.vector(add, first, second, -1)
    }

    /// The sums, in lanes of `to` bytes, of the products of all lanes.
    fn product_sums(
        &mut self,
        [a, b]: [Value; 2],
        width: u32,
        [first, second]: [bool; 2],
        to: u32,
    ) -> Result<Value, BadAlloc> {
        let signed = first || second;
        let arm = is_aarch64(self.c.program().target);
        let add = match to {
            4 => VectorOp::Paddd,
            _ => VectorOp::Paddq,
        };
        let mut sums = [Value::none(); 2];
        if width == 4 && !arm {
            // The instruction multiplies the even lanes.
            let multiply = match signed {
                true => VectorOp::Pmuldq,
                false => VectorOp::Pmuludq,
            };
            sums[0] = self.vector(multiply, a, b, -1)?;
            let odd = self.vector(VectorOp::Psrlqi, a, Value::none(), 32)?;
            let other = match a == b {
                true => odd,
                false => self.vector(VectorOp::Psrlqi, b, Value::none(), 32)?,
            };
            sums[1] = self.vector(multiply, odd, other, -1)?;
        } else if width == 2 && !arm && signed && to == 4 {
            return self.vector(VectorOp::Pmaddwd, a, b, -1);
        } else if width == 2 && !arm {
            let upper = match signed {
                true => VectorOp::Pmulhw,
                false => VectorOp::Pmulhuw,
            };
            let low = self.vector(VectorOp::Pmullw, a, b, -1)?;
            let high = self.vector(upper, a, b, -1)?;
            for (sum, join) in sums
                .iter_mut()
                .zip([VectorOp::Punpcklwd, VectorOp::Punpckhwd])
            {
                let products = self.vector(join, low, high, -1)?;
                *sum = self.lane_sums(products, 4, signed, to)?;
            }
        } else {
            // PMADDWD adds two products of words that were bytes.
            let (multiply, made) = match (arm, width) {
                (false, _) => (VectorOp::Pmaddwd, to),
                (true, 1) => (VectorOp::Pmullw, 2),
                (true, 2) => (VectorOp::Pmulld, 4),
                (true, _) if signed => (VectorOp::Pmuldq, 8),
                (true, _) => (VectorOp::Pmuludq, 8),
            };
            for (half, sum) in sums.iter_mut().enumerate() {
                let left = self.extended_half(a, width, first, half != 0)?;
                let right = match a == b && first == second {
                    true => left,
                    false => self.extended_half(b, width, second, half != 0)?,
                };
                let products = self.vector(multiply, left, right, -1)?;
                *sum = self.lane_sums(products, made, signed, to)?;
            }
            if !arm {
                let both = self.vector(VectorOp::Paddd, sums[0], sums[1], -1)?;
                return self.lane_sums(both, 4, signed, to);
            }
        }
        self.vector(add, sums[0], sums[1], -1)
    }

    /// The lower or the upper half of a register with lanes of `width` bytes,
    /// each extended to twice the width. Only Arm64 has more than bytes.
    fn extended_half(
        &mut self,
        mut v: Value,
        width: u32,
        signed: bool,
        upper: bool,
    ) -> Result<Value, BadAlloc> {
        if is_aarch64(self.c.program().target) {
            if upper {
                v = self.vector(VectorOp::Pshufd, v, Value::none(), 0xee)?;
            }
            let extend = match (width, signed) {
                (1, true) => VectorOp::Pmovsxbw,
                (1, false) => VectorOp::Pmovzxbw,
                (2, true) => VectorOp::Pmovsxwd,
                (2, false) => VectorOp::Pmovzxwd,
                (_, true) => VectorOp::Pmovsxdq,
                (_, false) => VectorOp::Pmovzxdq,
            };
            return self.vector(extend, v, Value::none(), -1);
        }
        let join = match upper {
            true => VectorOp::Punpckhbw,
            false => VectorOp::Punpcklbw,
        };
        if !signed {
            let zero = self.zeros()?;
            return self.vector(join, v, zero, -1);
        }
        let twice = self.vector(join, v, v, -1)?;
        self.vector(VectorOp::Psrawi, twice, Value::none(), 8)
    }

    fn zeros(&mut self) -> Result<Value, BadAlloc> {
        let zero = self.literal(0)?;
        self.broadcast(zero, Type::scalar(TypeKind::I32))
    }

    /// Adds what a round contributes to the `k`th sum.
    pub(super) fn add_to_wide_sum(&mut self, k: usize) -> Result<(), BadAlloc> {
        let r = self.reductions[k];
        let byte = Type::scalar(TypeKind::U8);
        let lanes = self.summed_bytes(k);
        let added = match self.wide_sums[k] {
            WideSum::Distance([a, b]) => {
                let (a, b) = (self.wide(a, byte)?, self.wide(b, byte)?);
                self.vector(VectorOp::Psadbw, a, b, -1)?
            }
            WideSum::Wider {
                value,
                from,
                signed,
            } => {
                let v = self.wide(value, from)?;
                self.lane_sums(v, lane_bytes(from), signed, lanes)?
            }
            WideSum::Products {
                factors: [a, b],
                from,
                signed,
            } => {
                let v = [self.wide(a, from)?, self.wide(b, from)?];
                self.product_sums(v, lane_bytes(from), signed, lanes)?
            }
            WideSum::Matches {
                test, by, holds, ..
            } => {
                let test = r!(self.body(), instructions, test);
                let mut swapped = false;
                let mask = self.widen_mask(&test, &mut swapped)?;
                let by = self.literal(by)?;
                let by = self.broadcast(by, self.added_type(&test))?;
                let keep = match holds != swapped {
                    true => VectorOp::Pand,
                    false => VectorOp::Pandn,
                };
                let kept = self.vector(keep, mask, by, -1)?;
                // The bytes of a wider lane are its number and zeros.
                let width = match is_aarch64(self.c.program().target) {
                    true => lane_bytes(test.r#type),
                    false => 1,
                };
                self.lane_sums(kept, width, false, lanes)?
            }
        };
        let add = match lanes {
            4 => VectorOp::Paddd,
            _ => VectorOp::Paddq,
        };
        let sum = self.wides[r.phi as usize];
        self.wides[r.next as usize] = self.vector(add, sum, added, -1)?;
        Ok(())
    }

    /// The integers with the width of what `test` compares.
    fn added_type(&self, test: &Instruction) -> Type {
        Type::scalar(match lane_bytes(test.r#type) {
            1 => TypeKind::U8,
            2 => TypeKind::U16,
            _ => TypeKind::I32,
        })
    }

    /// The sum of all lanes, as far as the counter's type keeps it.
    pub(super) fn wide_total(&mut self, k: usize) -> Result<Value, BadAlloc> {
        let r = self.reductions[k];
        let mut sum = self.wides[r.next as usize];
        let steps: &[(VectorOp, i32)] = match self.summed_bytes(k) {
            4 => &[(VectorOp::Paddd, 0x4e), (VectorOp::Paddd, 0xb1)],
            _ => &[(VectorOp::Paddq, 0x4e)],
        };
        for &(add, order) in steps {
            let other = self.vector(VectorOp::Pshufd, sum, Value::none(), order)?;
            sum = self.vector(add, sum, other, -1)?;
        }
        let whole = lane_bytes(r.r#type) == 8;
        let taken = match whole {
            true => VectorOp::Toi64,
            false => VectorOp::Toi32,
        };
        let total = self.vector(taken, sum, Value::none(), -1)?;
        if r.r#type.kind() != TypeKind::U32 {
            return Ok(total);
        }
        let mut copy = make_instruction(Opcode::Copy, r.r#type);
        copy.ops[0] = total;
        self.emit(copy, r.r#type)
    }
}
