//! Ranges of the integers in registers, and extensions that change nothing.

use super::super::lowir_types_h::{VectorOp, VectorShape, shape_of};
use super::*;

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct IntegerInterval {
    lo: i64,
    hi: i64,
    known: bool,
}
impl IntegerInterval {
    fn make(lo: i64, hi: i64) -> Self {
        Self {
            lo,
            hi,
            known: true,
        }
    }
}
type IntegerState = [IntegerInterval; 16];
fn interval_operand(op: &Operand, state: &IntegerState) -> IntegerInterval {
    if op.kind == OperandKind::Reg && op.reg < 16 {
        return state[op.reg as usize];
    }
    if op.kind == OperandKind::Imm {
        return IntegerInterval::make(op.imm, op.imm);
    }
    IntegerInterval::default()
}
fn interval_sum(a: IntegerInterval, b: IntegerInterval, scale: i64, disp: i64) -> IntegerInterval {
    if !a.known || !b.known {
        return IntegerInterval::default();
    }
    let lo = a.lo as i128 + b.lo as i128 * scale as i128 + disp as i128;
    let hi = a.hi as i128 + b.hi as i128 * scale as i128 + disp as i128;
    if lo < i64::MIN as i128 || hi > i64::MAX as i128 {
        return IntegerInterval::default();
    }
    IntegerInterval::make(lo as i64, hi as i64)
}
fn interval_extension(inst: &Inst) -> IntegerInterval {
    let bits = 8 * register_bytes(inst.r#type);
    if bits >= 64 {
        return IntegerInterval::default();
    }
    if opcode(inst) == Op::Sext {
        return IntegerInterval::make(-(1i64 << (bits - 1)), (1i64 << (bits - 1)) - 1);
    }
    IntegerInterval::make(0, (1i64 << bits) - 1)
}
fn transfer_integer_interval(inst: &Inst, state: &mut IntegerState, word_bytes: u8) {
    let op = opcode(inst);
    if matches!(op, Op::Nop | Op::Jcc | Op::Jmp | Op::Ret) {
        return;
    }
    if matches!(op, Op::Bsf | Op::Bsr | Op::Popcnt) {
        if plain_gpr(&inst.ops[0]) {
            let hi = (8 * register_bytes(inst.r#type)) as i64;
            state[inst.ops[0].reg as usize] = IntegerInterval::make(0, hi);
        }
        return;
    }
    if op == Op::Bswap {
        if plain_gpr(&inst.ops[0]) {
            state[inst.ops[0].reg as usize] = if register_bytes(inst.r#type) == 4 {
                IntegerInterval::make(0, u32::MAX as i64)
            } else {
                IntegerInterval::default()
            };
        }
        return;
    }
    if op == Op::Vector {
        let vop = VectorOp(inst.sub);
        if shape_of(vop) == VectorShape::Mask {
            if plain_gpr(&inst.ops[0]) {
                // One bit for each lane, and a vector of 32 bytes has twice as many.
                let wide = inst.r#type == TypeKind::V256;
                let lanes = match vop {
                    VectorOp::Movmskps => 4,
                    VectorOp::Movmskpd => 2,
                    _ => 16,
                };
                let hi = (1i64 << (lanes << u32::from(wide))) - 1;
                state[inst.ops[0].reg as usize] = IntegerInterval::make(0, hi);
            }
            return;
        }
        // Pure XMM vector ops do not write any GPR.
        if inst.nops >= 1
            && inst.ops[0].kind == OperandKind::Reg
            && inst.ops[0].reg >= 16
            && shape_of(vop) != VectorShape::ToScalar
            && shape_of(vop) != VectorShape::Test
        {
            return;
        }
    }
    if matches!(
        op,
        Op::FAdd | Op::FSub | Op::FMul | Op::FDiv | Op::FNeg | Op::FAbs | Op::FCmp
    ) || (op == Op::FMov && !(inst.nops >= 1 && plain_gpr(&inst.ops[0])))
    {
        return;
    }
    let variable_shift = matches!(op, Op::Shl | Op::Shr | Op::Sar | Op::Rol | Op::Ror)
        && inst.ops[1].kind != OperandKind::Imm;
    if !simple_inst(inst) || variable_shift {
        *state = IntegerState::default();
        return;
    }
    let d = written_reg(inst);
    if d >= 16 {
        return;
    }
    let mut value = IntegerInterval::default();
    let old = state[d as usize];
    match op {
        Op::Mov => {
            if wide_kind(inst.r#type) {
                value = interval_operand(&inst.ops[1], state);
            } else if word_bytes == 8 && matches!(inst.r#type, TypeKind::I32 | TypeKind::U32) {
                let src = interval_operand(&inst.ops[1], state);
                value = if src.known && src.lo >= 0 && src.hi <= u32::MAX as i64 {
                    src
                } else {
                    IntegerInterval::make(0, u32::MAX as i64)
                };
            }
        }
        Op::Load => match inst.r#type {
            TypeKind::U8 | TypeKind::U16 | TypeKind::U32 => {
                value = IntegerInterval::make(0, (1i64 << (8 * register_bytes(inst.r#type))) - 1)
            }
            TypeKind::I8 | TypeKind::I16 | TypeKind::I32 => {
                value = IntegerInterval::make(
                    -(1i64 << (8 * register_bytes(inst.r#type) - 1)),
                    (1i64 << (8 * register_bytes(inst.r#type) - 1)) - 1,
                )
            }
            _ => {}
        },
        Op::Sext | Op::Zext => value = interval_extension(inst),
        Op::Movzx => value = IntegerInterval::make(0, 255),
        Op::Lea => {
            if inst.ops[1].kind == OperandKind::Mem && inst.ops[1].symbol == kNoId {
                let m = &inst.ops[1];
                let a = if m.reg == kNoReg {
                    IntegerInterval::make(0, 0)
                } else if m.reg < 16 {
                    state[m.reg as usize]
                } else {
                    IntegerInterval::default()
                };
                let b = if m.index == kNoReg {
                    IntegerInterval::make(0, 0)
                } else if m.index < 16 {
                    state[m.index as usize]
                } else {
                    IntegerInterval::default()
                };
                value = interval_sum(a, b, m.scale as i64, m.disp as i64);
                if !wide_kind(inst.r#type)
                    && !(inst.r#type == TypeKind::I32
                        && value.known
                        && value.lo >= 0
                        && value.hi <= u32::MAX as i64)
                {
                    value = IntegerInterval::default();
                }
            }
        }
        Op::And => {
            if wide_kind(inst.r#type)
                || inst.r#type == TypeKind::I32
                || inst.r#type == TypeKind::U32
            {
                let lim = if wide_kind(inst.r#type) {
                    i64::MAX
                } else {
                    u32::MAX as i64
                };
                let rhs = interval_operand(&inst.ops[1], state);
                let lhs_ok = old.known && old.lo >= 0 && old.hi <= lim;
                let rhs_ok = rhs.known && rhs.lo >= 0 && rhs.hi <= lim;
                if lhs_ok && rhs_ok {
                    value = IntegerInterval::make(0, old.hi.min(rhs.hi));
                } else if lhs_ok {
                    value = IntegerInterval::make(0, old.hi);
                } else if rhs_ok {
                    value = IntegerInterval::make(0, rhs.hi);
                }
            }
        }
        Op::Add | Op::Sub
            if inst.ops[1].kind == OperandKind::Imm
                && (wide_kind(inst.r#type) || inst.r#type == TypeKind::U32) =>
        {
            let mut rhs = interval_operand(&inst.ops[1], state);
            if op == Op::Sub && rhs.lo != i64::MIN {
                rhs.lo = -rhs.lo;
                rhs.hi = -rhs.hi;
            } else if op == Op::Sub {
                rhs = IntegerInterval::default();
            }
            value = interval_sum(old, rhs, 1, 0);
            if inst.r#type == TypeKind::U32
                && value.known
                && (value.lo < 0 || value.hi > u32::MAX as i64)
            {
                value = IntegerInterval::default();
            }
        }
        _ => {}
    }
    state[d as usize] = value;
}
fn filter_integer_interval(value: IntegerInterval, bits: u32, lo: i64, hi: i64) -> IntegerInterval {
    if !value.known || bits >= 64 || lo > hi {
        return IntegerInterval::default();
    }
    let modulus = 1i64 << bits;
    let floor = |v: i64| {
        let q = v / modulus;
        q - i64::from(v < 0 && v % modulus != 0)
    };
    let first = floor(value.lo);
    let last = floor(value.hi);
    if last - first > 1 {
        return value;
    }
    let mut found = false;
    let (mut lower, mut upper) = (0, 0);
    let mut q = first;
    loop {
        let base = q as i128 * modulus as i128;
        let a = (value.lo as i128).max(base + lo as i128);
        let b = (value.hi as i128).min(base + hi as i128);
        if a <= b {
            if !found {
                lower = a as i64;
                upper = b as i64;
                found = true;
            } else {
                upper = b as i64;
            }
        }
        if q == last {
            break;
        }
        q += 1;
    }
    if found {
        IntegerInterval::make(lower, upper)
    } else {
        IntegerInterval::default()
    }
}
/// Whether every reader of the flags that the instruction before `at` sets has
/// a condition for which `allowed` holds.
fn flag_readers_ask(insts: &[Inst], at: u32, allowed: impl Fn(Cond) -> bool) -> bool {
    for k in at..insts.len() as u32 {
        let reader = &insts[k as usize];
        let op = opcode(reader);
        if matches!(op, Op::Jcc | Op::Setcc | Op::Cmov) {
            if !allowed(Cond(reader.sub)) {
                return false;
            }
            continue;
        }
        let keeps = matches!(
            op,
            Op::Nop | Op::Load | Op::Store | Op::Lea | Op::Movzx | Op::Sext
        ) || (op == Op::Zext && reader.r#type != TypeKind::I1)
            || (op == Op::Mov
                && !(reader.ops[1].kind == OperandKind::Imm && reader.ops[1].imm == 0));
        if !keeps {
            return flags_dead_after(insts, k - 1, k + 1);
        }
    }
    true
}
/// The comparison of 16 bits at `i` as one of 32, if the register holds the
/// number in 32 bits already. A prefix that shortens the constant of an
/// instruction stalls the decoder.
fn longer_comparison(
    insts: &[Inst],
    i: u32,
    end: u32,
    state: &IntegerState,
) -> Option<(TypeKind, i64)> {
    let compare = &insts[i as usize];
    if compare.nops != 2
        || !matches!(compare.r#type, TypeKind::I16 | TypeKind::U16)
        || !plain_gpr(&compare.ops[0])
        || compare.ops[1].kind != OperandKind::Imm
    {
        return None;
    }
    let value = state[compare.ops[0].reg as usize];
    let signed = i64::from(compare.ops[1].imm as i16);
    let unsigned = signed & 0xffff;
    let insts = &insts[..end as usize];
    if !value.known || value.lo < -0x8000 || value.hi > 0xffff {
        return None;
    }
    if value.lo < 0 {
        // The order of the numbers is the same with and without a sign.
        let overflow = |cond| [CC_O, CC_NO, CC_S, CC_NS].contains(&cond);
        let same = value.hi <= 0x7fff && flag_readers_ask(insts, i + 1, |cond| !overflow(cond));
        return same.then_some((TypeKind::I32, signed));
    }
    // One byte is enough for a small negative constant of 16 bits.
    if (-0x80..0).contains(&signed) {
        return None;
    }
    let small = value.hi <= 0x7fff && unsigned <= 0x7fff;
    let order = |cond| [CC_E, CC_NE, CC_B, CC_AE, CC_BE, CC_A].contains(&cond);
    let same = small || flag_readers_ask(insts, i + 1, order);
    same.then_some((TypeKind::U32, unsigned))
}
struct GuardedIntegerRanges<'a> {
    f_: &'a mut Function,
    inputs_: Vec<IntegerState>,
    reached_: Vec<u8>,
}
impl<'a> GuardedIntegerRanges<'a> {
    fn new(f: &'a mut Function) -> Result<Self, BadAlloc> {
        let mut inputs = Vec::new();
        crate::compat::cpp_try!(vector::assign(
            &mut inputs,
            f.blocks.len(),
            IntegerState::default()
        ));
        let mut reached = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut reached, f.blocks.len(), 0));
        Ok(Self {
            f_: f,
            inputs_: inputs,
            reached_: reached,
        })
    }
    fn push(&mut self, b: u32, state: &IntegerState, widen: bool) -> bool {
        let b = b as usize;
        if b >= self.inputs_.len() {
            return false;
        }
        if self.reached_[b] == 0 {
            self.inputs_[b] = *state;
            self.reached_[b] = 2;
            return true;
        }
        let mut changed = false;
        for (r, incoming) in state[..16].iter().enumerate() {
            let old = &mut self.inputs_[b][r];
            if !old.known {
                continue;
            }
            if !incoming.known {
                *old = IntegerInterval::default();
                changed = true;
            } else if incoming.lo < old.lo || incoming.hi > old.hi {
                if widen {
                    *old = IntegerInterval::default();
                } else {
                    old.lo = old.lo.min(incoming.lo);
                    old.hi = old.hi.max(incoming.hi);
                }
                changed = true;
            }
        }
        if changed {
            self.reached_[b] = 2;
        }
        changed
    }
    fn edge(
        &mut self,
        target: u32,
        state: &IntegerState,
        cmp: Option<Inst>,
        cond: Cond,
        widen: bool,
    ) -> bool {
        let mut refined = *state;
        if let Some(cmp) = cmp
            && opcode(&cmp) == Op::Cmp
            && plain_gpr(&cmp.ops[0])
            && cmp.ops[1].kind == OperandKind::Imm
        {
            let bits = 8 * register_bytes(cmp.r#type);
            if bits <= 32 {
                let mask = (1i64 << bits) - 1;
                let c = cmp.ops[1].imm & mask;
                let (mut lo, mut hi) = (0, mask);
                let mut supported = true;
                match cond {
                    CC_BE => hi = c,
                    CC_B => hi = c - 1,
                    CC_A => lo = c + 1,
                    CC_AE => lo = c,
                    CC_E => {
                        lo = c;
                        hi = c;
                    }
                    _ => supported = false,
                }
                if supported {
                    refined[cmp.ops[0].reg as usize] =
                        filter_integer_interval(state[cmp.ops[0].reg as usize], bits, lo, hi);
                }
            }
        }
        self.push(target, &refined, widen)
    }
    fn successors(&mut self, b: u32, state: &IntegerState, widen: bool) -> bool {
        let block = self.f_.blocks[b as usize];
        let mut tail = [None; 3];
        let (mut n, mut branches) = (0, 0);
        let mut i = block.first + block.count;
        while i > block.first {
            i -= 1;
            let inst = self.f_.insts[i as usize];
            if matches!(
                opcode(&inst),
                Op::Jcc | Op::Jmp | Op::WideCmpBranch | Op::JumpTable | Op::IndirectJump
            ) {
                branches += 1;
            }
            if opcode(&inst) != Op::Nop && n < 3 {
                tail[2 - n] = Some(inst);
                n += 1;
            }
        }
        if branches == 2
            && let (Some(j), Some(end)) = (tail[1], tail[2])
            && opcode(&j) == Op::Jcc
            && opcode(&end) == Op::Jmp
            && j.ops[0].kind == OperandKind::Label
            && end.ops[0].kind == OperandKind::Label
        {
            let a = self.edge(j.ops[0].symbol, state, tail[0], Cond(j.sub), widen);
            let c = self.edge(
                end.ops[0].symbol,
                state,
                tail[0],
                invert(Cond(j.sub)),
                widen,
            );
            return a || c;
        }
        if branches == 1
            && let Some(j) = tail[2]
            && opcode(&j) == Op::Jcc
            && j.ops[0].kind == OperandKind::Label
        {
            let a = self.edge(j.ops[0].symbol, state, tail[1], Cond(j.sub), widen);
            let c = self.edge(b + 1, state, tail[1], invert(Cond(j.sub)), widen);
            return a || c;
        }
        let no_fallthrough = tail[2].is_some_and(|i| {
            matches!(
                opcode(&i),
                Op::Ret
                    | Op::FRet
                    | Op::TailJump
                    | Op::Jmp
                    | Op::WideCmpBranch
                    | Op::JumpTable
                    | Op::IndirectJump
                    | Op::Trap
                    | Op::Resume
                    | Op::Throw
            )
        });
        if branches == 0 {
            return !no_fallthrough && self.push(b + 1, state, widen);
        }
        let one_terminal = branches == 1
            && tail[2]
                .is_some_and(|i| matches!(opcode(&i), Op::Jmp | Op::WideCmpBranch | Op::JumpTable));
        let outgoing = if one_terminal {
            *state
        } else {
            IntegerState::default()
        };
        let mut changed = false;
        for i in block.first..block.first + block.count {
            let inst = self.f_.insts[i as usize];
            if matches!(opcode(&inst), Op::Jcc | Op::Jmp) && inst.ops[0].kind == OperandKind::Label
            {
                changed |= self.push(inst.ops[0].symbol, &outgoing, widen);
            } else if opcode(&inst) == Op::WideCmpBranch {
                changed |= self.push(inst.ops[2].symbol, &outgoing, widen);
                changed |= self.push(inst.aux, &outgoing, widen);
            } else if opcode(&inst) == Op::JumpTable {
                for k in inst.aux..inst.aux + inst.aux2 {
                    changed |= self.push(self.f_.jump_targets[k as usize], &outgoing, widen);
                }
            }
        }
        if !no_fallthrough {
            changed |= self.push(b + 1, &IntegerState::default(), widen);
        }
        changed
    }
    fn run(&mut self) -> u32 {
        if self.f_.blocks.is_empty() {
            return 0;
        }
        let word_bytes = self.f_.word_bytes;
        let o3_layout = self.f_.o3_layout;
        self.propagate_intervals();
        let mut removed = 0u32;
        for b in 0..self.f_.blocks.len() {
            if self.reached_[b] == 0 {
                continue;
            }
            let mut state = self.inputs_[b];
            let block = self.f_.blocks[b];
            let end = block.first + block.count;
            for i in block.first..end {
                let op = opcode(&self.f_.insts[i as usize]);
                if matches!(op, Op::Sext | Op::Zext)
                    && self.f_.insts[i as usize].r#type >= TypeKind::I8
                    && self.f_.insts[i as usize].r#type <= TypeKind::U32
                    && plain_gpr(&self.f_.insts[i as usize].ops[0])
                {
                    let inst = self.f_.insts[i as usize];
                    let source = if inst.nops == 1 {
                        inst.ops[0]
                    } else {
                        inst.ops[1]
                    };
                    let value = interval_operand(&source, &state);
                    let range = interval_extension(&inst);
                    if plain_gpr(&source)
                        && value.known
                        && range.known
                        && value.lo >= range.lo
                        && value.hi <= range.hi
                    {
                        if source == inst.ops[0] {
                            let slot = &mut self.f_.insts[i as usize];
                            slot.op = Op::Nop;
                            slot.nops = 0;
                            slot.ops[1] = Operand::default();
                            slot.ops[0] = slot.ops[1];
                        } else {
                            let mut folded = false;
                            if o3_layout {
                                let dst = inst.ops[0].reg;
                                let mut next = i + 1;
                                while next < end && opcode(&self.f_.insts[next as usize]) == Op::Nop
                                {
                                    next += 1;
                                }
                                if next < end {
                                    let consumer = &mut self.f_.insts[next as usize];
                                    if matches!(opcode(consumer), Op::Bsf | Op::Bsr | Op::Popcnt)
                                        && consumer.nops == 2
                                        && plain_gpr(&consumer.ops[0])
                                        && plain_gpr(&consumer.ops[1])
                                        && consumer.ops[0].reg == dst
                                        && consumer.ops[1].reg == dst
                                    {
                                        consumer.ops[1] = source;
                                        let slot = &mut self.f_.insts[i as usize];
                                        slot.op = Op::Nop;
                                        slot.nops = 0;
                                        slot.ops[1] = Operand::default();
                                        slot.ops[0] = slot.ops[1];
                                        folded = true;
                                    }
                                }
                            }
                            if !folded {
                                let slot = &mut self.f_.insts[i as usize];
                                slot.op = Op::Mov;
                                slot.r#type = TypeKind::Void;
                                slot.nops = 2;
                                slot.ops[1] = source;
                            }
                        }
                        removed = removed.wrapping_add(1);
                    }
                } else if o3_layout
                    && word_bytes == 8
                    && ((op == Op::Test
                        && self.f_.insts[i as usize].nops == 2
                        && plain_gpr(&self.f_.insts[i as usize].ops[0])
                        && plain_gpr(&self.f_.insts[i as usize].ops[1])
                        && self.f_.insts[i as usize].ops[0].reg
                            == self.f_.insts[i as usize].ops[1].reg)
                        || (op == Op::Cmp
                            && self.f_.insts[i as usize].nops == 2
                            && plain_gpr(&self.f_.insts[i as usize].ops[0])
                            && self.f_.insts[i as usize].ops[1].kind == OperandKind::Imm
                            && self.f_.insts[i as usize].ops[1].imm == 0))
                {
                    let inst = self.f_.insts[i as usize];
                    let bytes = register_bytes(inst.r#type);
                    if bytes > 0 && bytes < 8 {
                        let r = inst.ops[0].reg;
                        let value = state[r as usize];
                        let max_val = (1i64 << (8 * bytes)) - 1;
                        if value.known && value.lo >= 0 && value.hi <= max_val {
                            let equality = |cond| cond == CC_E || cond == CC_NE;
                            let only_zf =
                                flag_readers_ask(&self.f_.insts[..end as usize], i + 1, equality);
                            if only_zf {
                                let mut drop_test = false;
                                if i > block.first {
                                    let mut at = i - 1;
                                    while at > block.first
                                        && simple_inst(&self.f_.insts[at as usize])
                                        && (opcode(&self.f_.insts[at as usize]) == Op::Nop
                                            || opcode(&self.f_.insts[at as usize]) == Op::Store
                                            || opcode(&self.f_.insts[at as usize]) == Op::Lea
                                            || opcode(&self.f_.insts[at as usize]) == Op::Load
                                            || (opcode(&self.f_.insts[at as usize]) == Op::Mov
                                                && !(self.f_.insts[at as usize].ops[1].kind
                                                    == OperandKind::Imm
                                                    && self.f_.insts[at as usize].ops[1].imm == 0)))
                                        && written_reg(&self.f_.insts[at as usize]) != r
                                    {
                                        at -= 1;
                                    }
                                    let prior = self.f_.insts[at as usize];
                                    if prior.nops >= 2
                                        && plain_gpr(&prior.ops[0])
                                        && prior.ops[0].reg == r
                                        && matches!(
                                            opcode(&prior),
                                            Op::And | Op::Or | Op::Xor | Op::Add | Op::Sub
                                        )
                                    {
                                        let alu_width = if prior.r#type == TypeKind::Void
                                            || prior.r#type == TypeKind::Ptr
                                        {
                                            8
                                        } else {
                                            register_bytes(prior.r#type)
                                        };
                                        if alu_width == bytes || alu_width >= 4 {
                                            drop_test = true;
                                        }
                                    }
                                }
                                if drop_test {
                                    let slot = &mut self.f_.insts[i as usize];
                                    slot.op = Op::Nop;
                                    slot.nops = 0;
                                    slot.ops[0] = Operand::default();
                                    slot.ops[1] = Operand::default();
                                    removed = removed.wrapping_add(1);
                                } else if bytes == 2 {
                                    self.f_.insts[i as usize].r#type = TypeKind::U32;
                                    removed = removed.wrapping_add(1);
                                }
                            }
                        }
                    }
                } else if o3_layout
                    && word_bytes == 8
                    && op == Op::Cmp
                    && let Some((kind, imm)) = longer_comparison(&self.f_.insts, i, end, &state)
                {
                    let compare = &mut self.f_.insts[i as usize];
                    compare.r#type = kind;
                    compare.ops[1].imm = imm;
                    removed = removed.wrapping_add(1);
                }
                transfer_integer_interval(&self.f_.insts[i as usize], &mut state, word_bytes);
            }
        }
        removed
    }
    fn propagate_intervals(&mut self) {
        let word_bytes = self.f_.word_bytes;
        let o3_layout = self.f_.o3_layout;

        self.push(0, &IntegerState::default(), false);
        for b in 0..self.f_.blocks.len() as u32 {
            if self.f_.blocks[b as usize].landing {
                self.push(b, &IntegerState::default(), false);
            }
        }
        if o3_layout {
            if self.f_.blocks.len() > 1 {
                let mut converged = false;
                for sweep in 0..16u32 {
                    let widen = sweep >= 2;
                    let mut changed = false;
                    for b in 0..self.f_.blocks.len() as u32 {
                        if self.reached_[b as usize] != 2 {
                            continue;
                        }
                        self.reached_[b as usize] = 1;
                        let mut state = self.inputs_[b as usize];
                        let block = self.f_.blocks[b as usize];
                        for i in block.first..block.first + block.count {
                            transfer_integer_interval(
                                &self.f_.insts[i as usize],
                                &mut state,
                                word_bytes,
                            );
                        }
                        if self.successors(b, &state, widen) {
                            changed = true;
                        }
                    }
                    if !changed {
                        converged = true;
                        break;
                    }
                }
                if !converged {
                    self.inputs_.fill(IntegerState::default());
                    self.reached_.fill(0);
                    self.push(0, &IntegerState::default(), false);
                    for b in 0..self.f_.blocks.len() as u32 {
                        if self.f_.blocks[b as usize].landing {
                            self.push(b, &IntegerState::default(), false);
                        }
                    }
                    for b in 0..self.f_.blocks.len() as u32 {
                        let mut state = IntegerState::default();
                        let block = self.f_.blocks[b as usize];
                        for i in block.first..block.first + block.count {
                            transfer_integer_interval(
                                &self.f_.insts[i as usize],
                                &mut state,
                                word_bytes,
                            );
                        }
                        self.successors(b, &state, false);
                    }
                }
            }
        } else {
            for b in 0..self.f_.blocks.len() as u32 {
                let mut state = IntegerState::default();
                let block = self.f_.blocks[b as usize];
                for i in block.first..block.first + block.count {
                    transfer_integer_interval(&self.f_.insts[i as usize], &mut state, word_bytes);
                }
                self.successors(b, &state, false);
            }
        }
    }
}
impl Drop for GuardedIntegerRanges<'_> {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.reached_));
        drop(std::mem::take(&mut self.inputs_));
    }
}
pub fn drop_guarded_integer_extensions(f: &mut Function) -> Result<u32, BadAlloc> {
    let mut any = false;
    for inst in &f.insts {
        if opcode(inst) == Op::IndirectJump
            || (opcode(inst) == Op::Jmp && inst.ops[0].kind != OperandKind::Label)
        {
            return Ok(0);
        }
        any |= matches!(opcode(inst), Op::Sext | Op::Zext)
            || (f.word_bytes == 8
                && f.o3_layout
                && matches!(opcode(inst), Op::Test | Op::Cmp)
                && matches!(inst.r#type, TypeKind::I16 | TypeKind::U16));
    }
    if !any || f.blocks.len() > 65536 {
        return Ok(0);
    }
    let mut ranges = crate::compat::cpp_try!(GuardedIntegerRanges::new(f));
    Ok(ranges.run())
}
