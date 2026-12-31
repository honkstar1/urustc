//! Sums of byte comparisons and absolute byte differences.
//!
//! A counter is four or eight bytes wide, and lanes of that width would take
//! only four or two bytes of the text at once. The test itself needs lanes of
//! one byte. So sixteen bytes are tested together, the lanes that hold keep
//! what one byte adds, and `psadbw` adds those up to one sum for each half of
//! the register. These are the lanes of the counter while the loop runs.
use super::*;

/// A sum of sixteen byte contributions per vector iteration.
#[derive(Clone, Copy)]
pub(super) enum ByteCount {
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
    /// Reads the reductions as counts of bytes if all of them are.
    pub(super) fn read_byte_counts(&mut self) -> Result<(), BadAlloc> {
        self.counts.clear();
        if is_wasm(self.c.program().target)
            || is_aarch64(self.c.program().target)
            || !self.lane_cells.is_empty()
        {
            return Ok(());
        }
        for k in 0..self.reductions.len() {
            let Some(count) = self.byte_count(&self.reductions[k]) else {
                self.counts.clear();
                return Ok(());
            };
            vector::push(&mut self.counts, count)?;
        }
        Ok(())
    }

    fn byte_count(&self, r: &Reduction) -> Option<ByteCount> {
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
        let next = r!(p, instructions, r!(p, temps, r.next).def);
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
            // Neither a partial sum nor the updated counter may be observed.
            let reads_sum = |v: &Value| *v == Value::temp(r.phi) || *v == Value::temp(r.next);
            return self
                .code
                .iter()
                .all(|&id| {
                    let inst = r!(p, instructions, id);
                    inst.result == r.next || !inst.ops.iter().any(reads_sum)
                })
                .then_some(ByteCount::Distance(inputs));
        }
        let id = made(tested)?;
        let test = r!(p, instructions, id);
        if test.op != Opcode::Compare
            || lane_bytes(test.r#type) != 1
            || !test.r#type.is_integer()
            || !(1..=0xff).contains(&by)
        {
            return None;
        }
        // Nothing else in the loop reads a step of the sum.
        let steps = [r.phi, r.next, tested.index, between.index];
        let step = |v: &Value| v.is(ValueKind::Temp) && steps.contains(&v.index);
        let own = |id: InstId| steps[1..].contains(&r!(p, instructions, id).result);
        let read = |&id: &InstId| !own(id) && r!(p, instructions, id).ops.iter().any(step);
        (!self.code.iter().any(read)).then_some(ByteCount::Matches {
            test: id,
            between: between.index,
            by,
            holds,
        })
    }

    /// Marks the operands used to form each packed contribution.
    pub(super) fn mark_byte_count(&mut self, id: InstId) -> bool {
        let made = r!(self.body(), instructions, id).result;
        for k in 0..self.counts.len() {
            let update = made == self.reductions[k].next;
            match self.counts[k] {
                ByteCount::Distance(inputs) if update => {
                    for input in inputs {
                        self.mark(input, true);
                    }
                    return true;
                }
                ByteCount::Matches { test, between, .. } => {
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

    pub(super) fn counts_into(&self, sum: TempId) -> Option<usize> {
        (0..self.counts.len()).find(|&k| self.reductions[k].next == sum)
    }

    /// PSADBW produces one sum per eight pairs, each in a 64-bit lane.
    pub(super) fn widen_byte_count(&mut self, k: usize) -> Result<(), BadAlloc> {
        let r = self.reductions[k];
        let byte = Type::scalar(TypeKind::U8);
        let (a, b) = match self.counts[k] {
            ByteCount::Distance([a, b]) => (self.wide(a, byte)?, self.wide(b, byte)?),
            ByteCount::Matches {
                test, by, holds, ..
            } => {
                let test = r!(self.body(), instructions, test);
                let mut swapped = false;
                let mask = self.widen_mask(&test, &mut swapped)?;
                let by = self.literal(by)?;
                let by = self.broadcast(by, byte)?;
                let keep = match holds != swapped {
                    true => VectorOp::Pand,
                    false => VectorOp::Pandn,
                };
                let kept = self.vector(keep, mask, by, -1)?;
                let zero = self.literal(0)?;
                (kept, self.broadcast(zero, Type::scalar(TypeKind::I32))?)
            }
        };
        let added = self.vector(VectorOp::Psadbw, a, b, -1)?;
        let sum = self.wides[r.phi as usize];
        self.wides[r.next as usize] = self.vector(VectorOp::Paddq, sum, added, -1)?;
        Ok(())
    }

    /// The sum of both halves, as far as the counter's type keeps it.
    pub(super) fn total_count(&mut self, r: &Reduction) -> Result<Value, BadAlloc> {
        let sums = self.wides[r.next as usize];
        let upper = self.vector(VectorOp::Pshufd, sums, Value::none(), 0x4e)?;
        let sum = self.vector(VectorOp::Paddq, sums, upper, -1)?;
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
