//! Branches that read the flags of an addition in memory.
//!
//! `old + k` sets the zero, sign and overflow flags as a comparison of `old`
//! with `-k` does, and `old - k` as one with `k`. A counter that is stepped in
//! memory and whose old value decides a branch needs no register for it then.

use super::super::lowir_types_h::{BinaryOp, ComparePredicate};
use super::*;

/// The condition for `old pred against` after `old + step` or `old - step`
/// in `bytes` bytes. The carry flag is left out: `inc` and `dec` keep it.
fn condition_on_old(
    op: BinaryOp,
    step: u64,
    pred: ComparePredicate,
    against: u64,
    bytes: u32,
) -> Option<Cond> {
    let unused = 64 - 8 * bytes;
    let signed = |x: u64| ((x << unused) as i64) >> unused;
    let (least, most) = (i64::MIN >> unused, i64::MAX >> unused);
    let step = signed(step);
    let bound = match op {
        BinaryOp::Sub => step,
        // The least value is its own negative, and `old + step` overflows
        // where a comparison with it does not.
        BinaryOp::Add if step != least => -step,
        _ => return None,
    };
    let against = signed(against);
    // An unsigned order against the middle of the range tests the sign.
    let (pred, against) = match pred {
        ComparePredicate::Ugt if against == most => (ComparePredicate::Lt, 0),
        ComparePredicate::Uge if against == least => (ComparePredicate::Lt, 0),
        ComparePredicate::Ule if against == most => (ComparePredicate::Ge, 0),
        ComparePredicate::Ult if against == least => (ComparePredicate::Ge, 0),
        _ => (pred, against),
    };
    let same = against == bound;
    let above = against != least && against - 1 == bound;
    let below = against != most && against + 1 == bound;
    match pred {
        ComparePredicate::Eq if same => Some(CC_E),
        ComparePredicate::Ne if same => Some(CC_NE),
        ComparePredicate::Lt if same => Some(CC_L),
        ComparePredicate::Lt if above => Some(CC_LE),
        ComparePredicate::Le if same => Some(CC_LE),
        ComparePredicate::Le if below => Some(CC_L),
        ComparePredicate::Ge if same => Some(CC_GE),
        ComparePredicate::Ge if above => Some(CC_G),
        ComparePredicate::Gt if same => Some(CC_G),
        ComparePredicate::Gt if below => Some(CC_GE),
        _ => None,
    }
}

impl<'q> Selecting<'q> {
    /// The next instruction of the block after `id` that code is made for.
    fn next_work(&self, id: u32) -> Option<u32> {
        let body = self.body();
        let mut next = body.instructions.get(id as usize)?.next;
        while let Some(step) = body.instructions.get(next as usize) {
            if self.state_.marks_[next as usize] & IM_DEAD == 0
                && (step.result == kNoId
                    || self.state_.temps_[step.result as usize].flags & TF_ALIAS == 0)
            {
                return Some(next);
            }
            next = step.next;
        }
        None
    }
    /// The comparison with a literal that decides the branch after `id`, if
    /// the flags that `id` sets are still there at the branch.
    pub(super) fn compare_at_branch(&self, id: u32) -> Option<u32> {
        let body = self.body();
        let first = self.next_work(id)?;
        let compared = body.instructions[first as usize].op == Opcode::Compare;
        let last = if compared {
            self.next_work(first)?
        } else {
            first
        };
        let branch = &body.instructions[last as usize];
        let cond = self.resolve(branch.ops[0]);
        if branch.op != Opcode::Branch || cond.kind != ValueKind::Temp {
            return None;
        }
        let t = self.state_.temps_[cond.index as usize];
        let def = body.temps[cond.index as usize].def;
        if t.flags & TF_FUSED == 0
            || t.flags & (TF_ALIAS | TF_GLOBAL | TF_TESTED) != 0
            || t.uses != 1
            || def == kNoId
            || (compared && def != first)
        {
            return None;
        }
        let compare = &body.instructions[def as usize];
        let against = self.resolve(compare.ops[1]);
        (compare.op == Opcode::Compare
            && compare.r#type.is_integer()
            && compare.r#type.kind() != TypeKind::I128
            && self.resolve(compare.ops[0]).kind == ValueKind::Temp
            && against.kind == ValueKind::Integer)
            .then_some(def)
    }
    /// The condition for `compare` after `op` stepped the value it reads.
    pub(super) fn condition_after_step(
        &self,
        op: BinaryOp,
        step: Value,
        compare: &Instruction,
    ) -> Result<Option<Cond>, Error> {
        let step = self.resolve(step);
        if step.kind != ValueKind::Integer {
            return Ok(None);
        }
        Ok(condition_on_old(
            op,
            self.literal(step).low,
            ComparePredicate(compare.sub),
            self.literal(self.resolve(compare.ops[1])).low,
            crate::compat::cpp_try!(value_bytes(compare.r#type)),
        ))
    }
    /// Keeps the condition under which the branch on `compare` is taken, for
    /// flags that are set before it.
    pub(super) fn keep_condition(
        &mut self,
        compare: &Instruction,
        cond: Cond,
    ) -> Result<(), BadAlloc> {
        let count = self.state_.temps_.len();
        let kept = &mut self.state_.kept_condition_;
        if kept.is_empty() {
            crate::compat::cpp_try!(vector::assign(kept, count, 0u8));
        }
        kept[compare.result as usize] = cond.0 + 1;
        Ok(())
    }
    pub(in super::super) fn kept_condition(&self, compare: &Instruction) -> Option<Cond> {
        let kept = self.state_.kept_condition_.get(compare.result as usize)?;
        kept.checked_sub(1).map(Cond)
    }
    /// `atomic_add_fetch` gives the new value. Where the old one is formed
    /// from it again, only to decide the next branch, `lock add` is enough.
    pub(super) fn find_fetched_test(&mut self, id: u32) -> Result<(), Error> {
        let body = self.body();
        let atomic = &body.instructions[id as usize];
        let ty = atomic.r#type;
        if atomic.result == kNoId
            || self.state_.marks_[id as usize] & IM_DEAD != 0
            || !ty.is_integer()
            || ty.kind() == TypeKind::I128
        {
            return Ok(());
        }
        let bytes = crate::compat::cpp_try!(value_bytes(ty));
        let single = |this: &Self, temp: u32, user: u32| {
            let t = this.state_.temps_[temp as usize];
            t.uses == 1
                && t.user == user
                && t.flags
                    & (TF_ALIAS
                        | TF_GLOBAL
                        | TF_DEAD
                        | TF_LAZY
                        | TF_FOLDED
                        | TF_FUSED
                        | TF_TESTED
                        | TF_ROTATED
                        | TF_RMW)
                    == 0
        };
        let (Some(back_id), true) = (self.next_work(id), !self.state_.i386_ || bytes < 8) else {
            return Ok(());
        };
        let back = &body.instructions[back_id as usize];
        let Some(compare_id) = self.compare_at_branch(back_id) else {
            return Ok(());
        };
        let compare = &body.instructions[compare_id as usize];
        let undo = self.resolve(back.ops[1]);
        let step = self.resolve(atomic.ops[1]);
        if back.op != Opcode::Binary
            || back.r#type != ty
            || compare.r#type != ty
            || undo.kind != ValueKind::Integer
            || step.kind != ValueKind::Integer
            || self.resolve(back.ops[0]) != Value::temp(atomic.result)
            || self.resolve(compare.ops[0]) != Value::temp(back.result)
            || !single(self, atomic.result, back_id)
            || !single(self, back.result, compare_id)
        {
            return Ok(());
        }
        let (step_by, undo_by) = (self.literal(step).low, self.literal(undo).low);
        let left = match BinaryOp(back.sub) {
            BinaryOp::Sub => step_by.wrapping_sub(undo_by),
            BinaryOp::Add => step_by.wrapping_add(undo_by),
            _ => return Ok(()),
        };
        if left << (64 - 8 * bytes) != 0 {
            return Ok(());
        }
        if let Some(cond) = self.condition_after_step(BinaryOp::Add, step, compare)? {
            self.state_.temps_[atomic.result as usize].flags |= TF_TESTED;
            self.state_.temps_[back.result as usize].flags |= TF_TESTED;
            crate::compat::cpp_try!(self.keep_condition(compare, cond));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn holds(cond: Cond, sum: i64, old: i64, by: i64, op: BinaryOp, bits: u32) -> bool {
        let wide = match op {
            BinaryOp::Sub => i128::from(old) - i128::from(by),
            _ => i128::from(old) + i128::from(by),
        };
        let fits = -(1i128 << (bits - 1))..(1i128 << (bits - 1));
        let (zero, sign, overflow) = (sum == 0, sum < 0, !fits.contains(&wide));
        match cond {
            CC_E => zero,
            CC_NE => !zero,
            CC_L => sign != overflow,
            CC_GE => sign == overflow,
            CC_LE => zero || sign != overflow,
            CC_G => !zero && sign == overflow,
            _ => unreachable!("a condition that needs the carry"),
        }
    }

    /// Every old value, step and bound of a byte, against the processor's
    /// definition of the flags.
    #[test]
    fn a_byte_that_was_stepped() {
        let mut found = 0;
        for op in [BinaryOp::Add, BinaryOp::Sub] {
            for step in 0..=255u8 {
                for against in 0..=255u8 {
                    for pred in [
                        ComparePredicate::Eq,
                        ComparePredicate::Ne,
                        ComparePredicate::Lt,
                        ComparePredicate::Le,
                        ComparePredicate::Gt,
                        ComparePredicate::Ge,
                        ComparePredicate::Ult,
                        ComparePredicate::Ule,
                        ComparePredicate::Ugt,
                        ComparePredicate::Uge,
                    ] {
                        let Some(cond) = condition_on_old(op, step.into(), pred, against.into(), 1)
                        else {
                            continue;
                        };
                        found += 1;
                        for old in 0..=255u8 {
                            let (a, c) = (old as i8, against as i8);
                            let wanted = match pred {
                                ComparePredicate::Eq => a == c,
                                ComparePredicate::Ne => a != c,
                                ComparePredicate::Lt => a < c,
                                ComparePredicate::Le => a <= c,
                                ComparePredicate::Gt => a > c,
                                ComparePredicate::Ge => a >= c,
                                ComparePredicate::Ult => old < against,
                                ComparePredicate::Ule => old <= against,
                                ComparePredicate::Ugt => old > against,
                                _ => old >= against,
                            };
                            let sum = if op == BinaryOp::Sub {
                                old.wrapping_sub(step)
                            } else {
                                old.wrapping_add(step)
                            };
                            let got = holds(
                                cond,
                                (sum as i8).into(),
                                a.into(),
                                (step as i8).into(),
                                op,
                                8,
                            );
                            assert_eq!(got, wanted, "{old} {op:?} {step}, {pred:?} {against}");
                        }
                    }
                }
            }
        }
        assert!(found > 4000, "only {found} conditions");
    }
}
