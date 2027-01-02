//! SSE operations of LowIR that no single NEON instruction computes.
//!
//! The first operand is in `v16` or in a register of its own, the second in
//! `v17` or in one of its own; both scratch registers are free for the rest.
//! The destination can be the register of either operand.

use super::aarch64_mir_h::Op;
use super::aarch64_selector_h::Selector;
use super::allocation_cpp::Error;
use super::lowir_instruction_h::{InstId, Instruction, Value, kNoId};
use super::lowir_types_h::{Opcode, ValueKind, VectorOp};
use crate::compat::BadAlloc;

/// The operands' registers and the immediate.
#[derive(Clone, Copy)]
pub(super) struct Lanes {
    pub(super) dest: u32,
    pub(super) left: u32,
    pub(super) right: u32,
    pub(super) immediate: u32,
}

/// The size field for lanes of `1 << size` bytes.
const fn sized(size: u32) -> u32 {
    size << 22
}

/// `INS` of lane `from` to lane `to`, of `1 << size` bytes each.
const fn insertion(size: u32, to: u32, from: u32) -> u32 {
    (((to << 1) | 1) << (16 + size)) | (from << (11 + size))
}

/// Whether each byte of `half` is an index into a vector, or has the high bit
/// that stands for a zero.
fn indexes(half: u64) -> bool {
    half.to_ne_bytes()
        .iter()
        .all(|byte| !(16..128).contains(byte))
}

impl Selector<'_> {
    /// Whether the control `value` of a `pshufb` is a constant that TBL reads
    /// in the same way: two halves that `punpcklqdq` joins.
    pub(super) fn is_table_index(&self, value: Value) -> bool {
        let made = |value: Value, op: VectorOp| {
            let temp = value.is(ValueKind::Temp).then_some(value.index)?;
            let def = self.body_.temps[temp as usize].def;
            let inst = self.body_.instructions.get(def as usize)?;
            (inst.op == Opcode::Vector && inst.sub == op.0).then_some(inst.ops)
        };
        let half = |value: Value| {
            made(value, VectorOp::Fromi64).is_some_and(|[word, ..]| {
                word.is(ValueKind::Integer) && indexes(self.body_.literals[word.index as usize].low)
            })
        };
        made(value, VectorOp::Punpcklqdq).is_some_and(|[low, high, _]| half(low) && half(high))
    }

    /// Computes `op` in the register that the call returns; `None` for an
    /// operation without a sequence here.
    pub(super) fn vector_sequence(
        &mut self,
        op: VectorOp,
        lanes: Lanes,
    ) -> Result<Option<u32>, Error> {
        let within = |first: VectorOp, last: VectorOp| op >= first && op <= last;
        let Lanes {
            dest,
            left,
            right,
            immediate,
        } = lanes;
        let place = match op {
            VectorOp::Cmpps | VectorOp::Cmppd => {
                self.vector_float_compare(lanes, u32::from(op == VectorOp::Cmppd))?;
                dest
            }
            VectorOp::Movss => self.vector_blend(lanes, 0x000f)?,
            VectorOp::Movsd => self.vector_blend(lanes, 0x00ff)?,
            VectorOp::Pblendw => self.vector_blend(lanes, taken(immediate, 8))?,
            VectorOp::Blendps => self.vector_blend(lanes, taken(immediate, 4))?,
            VectorOp::Blendpd => self.vector_blend(lanes, taken(immediate, 2))?,
            VectorOp::Shufps => self.vector_shuffle_words(lanes)?,
            VectorOp::Shufpd => self.vector_shuffle_halves(lanes)?,
            VectorOp::Pslldq => {
                self.vector_zeros(17)?;
                let kept = 16 - immediate.min(16);
                self.vector_bytes(dest, 17, left, kept)?;
                dest
            }
            VectorOp::Psrldq => {
                self.vector_zeros(17)?;
                self.vector_bytes(dest, left, 17, immediate.min(16))?;
                dest
            }
            VectorOp::Palignr if immediate <= 16 => {
                self.vector_bytes(dest, right, left, immediate)?;
                dest
            }
            VectorOp::Palignr => {
                self.vector_zeros(17)?;
                self.vector_bytes(dest, left, 17, (immediate - 16).min(16))?;
                dest
            }
            VectorOp::Pshufb => {
                // TBL gives zero for an index above fifteen: keep the high
                // bit and the index of each control byte. A constant without
                // others is an index already.
                self.vector_move(17, right)?;
                self.out_.emit(Op::VBicH, 17, 0, 0, 0x30200)?;
                self.out_.emit(Op::VBicHigh, 17, 0, 0, 0x30200)?;
                self.out_.emit(Op::VTbl, dest, left, 17, 0)?;
                dest
            }
            VectorOp::Pmuludq | VectorOp::Pmuldq => {
                let multiply = match op {
                    VectorOp::Pmuldq => Op::VSmull,
                    _ => Op::VUmull,
                };
                self.out_.emit(Op::VXtn, 16, left, 0, sized(2))?;
                self.out_.emit(Op::VXtn, 17, right, 0, sized(2))?;
                self.out_.emit(multiply, dest, 16, 17, sized(2))?;
                dest
            }
            VectorOp::Psadbw => {
                self.vector_byte_sums(dest, left, Some(right))?;
                self.out_.emit(Op::VUaddlp, dest, dest, 0, sized(2))?;
                dest
            }
            VectorOp::Roundps | VectorOp::Roundpd => {
                let rounds = match immediate & 7 {
                    0 => Op::VFrintn,
                    1 => Op::VFrintm,
                    2 => Op::VFrintp,
                    3 => Op::VFrintz,
                    _ => Op::VFrinti,
                };
                let double = u32::from(op == VectorOp::Roundpd);
                self.out_.emit(rounds, dest, left, 0, sized(double))?;
                dest
            }
            _ if within(VectorOp::Pabsb, VectorOp::Pabsd) => {
                let size = u32::from(op.0 - VectorOp::Pabsb.0);
                self.out_.emit(Op::VAbs, dest, left, 0, sized(size))?;
                dest
            }
            _ if within(VectorOp::Psllw, VectorOp::Psrad) => {
                self.vector_shift_by(op, lanes)?;
                dest
            }
            _ if within(VectorOp::Pmovsxbw, VectorOp::Pmovzxdq) => {
                self.vector_widen(op, dest, left)?;
                dest
            }
            _ => return Ok(None),
        };
        Ok(Some(place))
    }

    /// The distances of the bytes, or the bytes themselves without a `right`,
    /// added up in each word of `dest`. One more step gives the sums of the
    /// two halves.
    fn vector_byte_sums(
        &mut self,
        dest: u32,
        left: u32,
        right: Option<u32>,
    ) -> Result<(), BadAlloc> {
        let bytes = match right {
            None => left,
            Some(right) => {
                self.out_.emit(Op::VUabd, dest, left, right, sized(0))?;
                dest
            }
        };
        self.out_.emit(Op::VUaddlp, dest, bytes, 0, sized(0))?;
        self.out_.emit(Op::VUaddlp, dest, dest, 0, sized(1))
    }

    /// Adds the sums of a `psadbw` to the register that holds the sums so
    /// far, with the instruction that adds up the last pairs.
    pub(super) fn byte_sum_accumulate(&mut self, inst: &Instruction) -> Result<InstId, Error> {
        if inst.next == kNoId || self.uses_[inst.result as usize] != 1 {
            return Ok(kNoId);
        }
        let sum = &self.body_.instructions[inst.next as usize];
        let added = Value::temp(inst.result);
        if sum.op != Opcode::Vector || sum.sub != VectorOp::Paddq.0 || !sum.ops.contains(&added) {
            return Ok(kNoId);
        }
        let acc = sum.ops[usize::from(sum.ops[0] == added)];
        let dest = self.vectors_[sum.result as usize];
        if !acc.is(ValueKind::Temp) || dest == kNoId || self.vectors_[acc.index as usize] != dest {
            return Ok(kNoId);
        }
        let left = self.vector_value(inst.ops[0], 16)?;
        let right = match self.is_zero_vector(inst.ops[1]) {
            true => None,
            false => Some(self.vector_value(inst.ops[1], 17)?),
        };
        self.vector_byte_sums(16, left, right)?;
        self.out_.emit(Op::VUadalp, dest, 16, 0, sized(2))?;
        Ok(inst.next)
    }

    /// Adds both halves of a register for a general one: a shuffle that swaps
    /// the halves, the sum of both forms, and the move of its low half.
    pub(super) fn sum_of_halves(&mut self, swap: &Instruction) -> Result<InstId, Error> {
        let body = self.body_;
        let after = |inst: &Instruction| {
            let once = self.uses_[inst.result as usize] == 1;
            let next = body.instructions.get(inst.next as usize)?;
            (once && next.op == Opcode::Vector).then_some(next)
        };
        let swapped = Value::temp(swap.result);
        let halves = [[swap.ops[0], swapped], [swapped, swap.ops[0]]];
        if !swap.ops[2].is(ValueKind::Integer)
            || body.literals[swap.ops[2].index as usize].low != 0x4e
        {
            return Ok(kNoId);
        }
        let Some(sum) = after(swap).filter(|sum| {
            sum.sub == VectorOp::Paddq.0 && halves.contains(&[sum.ops[0], sum.ops[1]])
        }) else {
            return Ok(kNoId);
        };
        let Some(low) = after(sum).filter(|low| {
            [VectorOp::Toi64.0, VectorOp::Toi32.0].contains(&low.sub)
                && low.ops[0] == Value::temp(sum.result)
        }) else {
            return Ok(kNoId);
        };
        let source = self.vector_value(swap.ops[0], 16)?;
        self.out_.emit(Op::VAddpD, 16, source, 0, 0)?;
        self.extract_integer(16, low.result, low.sub == VectorOp::Toi32.0)?;
        Ok(sum.next)
    }

    pub(super) fn is_zero_vector(&self, value: Value) -> bool {
        let def = |temp: u32| self.body_.temps[temp as usize].def;
        value.is(ValueKind::Temp)
            && self
                .body_
                .instructions
                .get(def(value.index) as usize)
                .is_some_and(|made| made.op == Opcode::Vector && made.sub == VectorOp::Pzero.0)
    }

    fn vector_zeros(&mut self, reg: u32) -> Result<(), BadAlloc> {
        self.out_.emit(Op::VEor, reg, reg, reg, 0)
    }

    /// Sixteen bytes of `low` and then `high`, behind the first `from`.
    fn vector_bytes(&mut self, dest: u32, low: u32, high: u32, from: u32) -> Result<(), BadAlloc> {
        match from {
            0 => self.vector_move(dest, low),
            16 => self.vector_move(dest, high),
            _ => self.out_.emit(Op::VExt, dest, low, high, from << 11),
        }
    }

    /// The predicates of `cmpps`: equal, less, less or equal, unordered, and
    /// their opposites.
    fn vector_float_compare(&mut self, lanes: Lanes, double: u32) -> Result<(), BadAlloc> {
        let Lanes {
            dest, left, right, ..
        } = lanes;
        let double = sized(double);
        match lanes.immediate & 3 {
            0 => self.out_.emit(Op::VFcmeq, dest, left, right, double)?,
            1 => self.out_.emit(Op::VFcmgt, dest, right, left, double)?,
            2 => self.out_.emit(Op::VFcmge, dest, right, left, double)?,
            _ => {
                self.out_.emit(Op::VFcmeq, 16, left, left, double)?;
                self.out_.emit(Op::VFcmeq, 17, right, right, double)?;
                self.out_.emit(Op::VAnd, dest, 16, 17, 0)?;
            }
        }
        // The first three give "ordered and", the fourth "ordered".
        if matches!(lanes.immediate & 7, 3..=6) {
            self.out_.emit(Op::VNot, dest, dest, 0, 0)?;
        }
        Ok(())
    }

    /// The bytes of the right operand where `mask` has a bit, else those of
    /// the left. Inserts the widest lanes, of the operand that gives fewer
    /// bytes.
    fn vector_blend(&mut self, lanes: Lanes, mask: u32) -> Result<u32, BadAlloc> {
        let few = mask.count_ones() <= 8;
        let (base, other, mask) = match few {
            true => (lanes.left, lanes.right, mask),
            false => (lanes.right, lanes.left, !mask & 0xffff),
        };
        let place = if lanes.dest != other || base == other {
            lanes.dest
        } else if matches!(base, 16 | 17) || other == 16 {
            base.max(17)
        } else {
            16
        };
        self.vector_move(place, base)?;
        let mut at = 0u32;
        while at < 16 {
            let size = (1..=3)
                .rev()
                .find(|size| {
                    let bytes = (1 << (1 << size)) - 1;
                    at.is_multiple_of(1 << size) && (mask >> at) & bytes == bytes
                })
                .unwrap_or(0);
            if (mask >> at) & 1 != 0 {
                let lane = at >> size;
                let field = insertion(size, lane, lane);
                self.out_.emit(Op::VIns, place, other, 0, field)?;
            }
            at += 1 << size;
        }
        Ok(place)
    }

    /// Two words of the left operand, then two of the right.
    fn vector_shuffle_words(&mut self, lanes: Lanes) -> Result<u32, BadAlloc> {
        let Lanes {
            dest, left, right, ..
        } = lanes;
        let picks = [0, 2, 4, 6].map(|at| (lanes.immediate >> at) & 3);
        let whole = match lanes.immediate & 0xff {
            0x88 => Some((Op::VUzp1, sized(2))),
            0xdd => Some((Op::VUzp2, sized(2))),
            0x44 => Some((Op::VZip1, sized(3))),
            0xee => Some((Op::VZip2, sized(3))),
            _ => None,
        };
        if let Some((op, size)) = whole {
            self.out_.emit(op, dest, left, right, size)?;
            return Ok(dest);
        }
        if picks[..2] == [0, 1] {
            // The low half stays. The high one may be a half of the other.
            let place = match dest == right && left != right {
                true => 16,
                false => dest,
            };
            if place != right {
                self.vector_move(place, left)?;
                if picks[2..] == [2, 3] {
                    self.out_
                        .emit(Op::VIns, place, right, 0, insertion(3, 1, 1))?;
                } else {
                    self.vector_words(place, right, [None, None, Some(picks[2]), Some(picks[3])])?;
                }
                return Ok(place);
            }
        }
        let free = [dest, 16, 17]
            .into_iter()
            .find(|&reg| reg != left && reg != right);
        if let Some(place) = free {
            self.out_.emit(Op::VDupS, place, left, 0, picks[0] << 19)?;
            self.vector_words(place, left, [None, Some(picks[1]), None, None])?;
            self.vector_words(place, right, [None, None, Some(picks[2]), Some(picks[3])])?;
            return Ok(place);
        }
        // Through general registers, which leaves `v16` free.
        let word = |lane: u32| ((lane << 3) | 4) << 16;
        self.out_.emit(Op::Umov, 9, left, 0, word(picks[0]))?;
        self.out_.emit(Op::Umov, 10, left, 0, word(picks[1]))?;
        self.out_.emit(Op::Orr, 9, 9, 10, 32 << 10)?;
        self.out_.emit(Op::FmovDX, 16, 9, 0, 0)?;
        self.vector_words(16, right, [None, None, Some(picks[2]), Some(picks[3])])?;
        Ok(16)
    }

    /// Inserts the given words of `from` in `place`.
    fn vector_words(
        &mut self,
        place: u32,
        from: u32,
        words: [Option<u32>; 4],
    ) -> Result<(), BadAlloc> {
        for (to, word) in (0..).zip(words) {
            if let Some(word) = word {
                let field = insertion(2, to, word);
                self.out_.emit(Op::VIns, place, from, 0, field)?;
            }
        }
        Ok(())
    }

    /// Eight bytes of the left operand, then eight of the right.
    fn vector_shuffle_halves(&mut self, lanes: Lanes) -> Result<u32, BadAlloc> {
        let Lanes {
            dest, left, right, ..
        } = lanes;
        match lanes.immediate & 3 {
            0 => self.out_.emit(Op::VZip1, dest, left, right, sized(3))?,
            1 => self.vector_bytes(dest, left, right, 8)?,
            2 => return self.vector_blend(lanes, 0xff00),
            _ => self.out_.emit(Op::VZip2, dest, left, right, sized(3))?,
        }
        Ok(dest)
    }

    /// Shifts by the low eight bytes of the right operand. A count of the
    /// lane's width or more gives zeros, or copies of the sign.
    fn vector_shift_by(&mut self, op: VectorOp, lanes: Lanes) -> Result<(), BadAlloc> {
        let (first, shift, right) = if op >= VectorOp::Psraw {
            (VectorOp::Psraw, Op::VSshl, true)
        } else if op >= VectorOp::Psrlw {
            (VectorOp::Psrlw, Op::VUshl, true)
        } else {
            (VectorOp::Psllw, Op::VUshl, false)
        };
        let size = 1 + u32::from(op.0 - first.0);
        const LOWER: u32 = 3 << 12;
        self.out_.emit(Op::FmovXD, 9, lanes.right, 0, 0)?;
        self.constant(10, 8 << size)?;
        self.out_.emit(Op::Subs, 31, 9, 10, 0)?;
        self.out_.emit(Op::Csel, 9, 9, 10, LOWER)?;
        if right {
            self.out_.emit(Op::Sub, 9, 31, 9, 0)?;
        }
        self.out_.emit(Op::VDupX, 17, 9, 0, 0x10000 << size)?;
        self.out_
            .emit(shift, lanes.dest, lanes.left, 17, sized(size))
    }

    /// `pmovsx` and `pmovzx`: one step for each doubling of the lanes.
    fn vector_widen(&mut self, op: VectorOp, dest: u32, left: u32) -> Result<(), BadAlloc> {
        let zeros = op >= VectorOp::Pmovzxbw;
        let first = match zeros {
            true => VectorOp::Pmovzxbw,
            false => VectorOp::Pmovsxbw,
        };
        let (from, to) =
            [(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)][usize::from(op.0 - first.0)];
        let widens = if zeros { Op::VUshll } else { Op::VSshll };
        let mut source = left;
        for size in from..to {
            self.out_.emit(widens, dest, source, 0, 0x80000 << size)?;
            source = dest;
        }
        Ok(())
    }

    /// The sign bits of the lanes, the first in the lowest bit, in `x9`.
    pub(super) fn vector_signs(&mut self, op: VectorOp, source: u32) -> Result<(), BadAlloc> {
        // Each step joins the signs of two neighbors in the lower one.
        let (size, steps): (u32, &[(u32, u32)]) = match op {
            VectorOp::Pmovmskb => (0, &[(1, 7), (2, 14), (3, 28)]),
            VectorOp::Movmskps => (2, &[(3, 31)]),
            _ => (3, &[]),
        };
        // The right shift by `count` of lanes of `1 << size` bytes.
        let shift = |size: u32, count: u32| ((16 << size) - count) << 16;
        let sign = (8 << size) - 1;
        self.out_
            .emit(Op::VUshr, 16, source, 0, shift(size, sign))?;
        for &(size, count) in steps {
            self.out_.emit(Op::VUsra, 16, 16, 0, shift(size, count))?;
        }
        let half = |at: u32| ((at << 4) | 1) << 16;
        self.out_.emit(Op::Umov, 9, 16, 0, half(0))?;
        self.out_.emit(Op::Umov, 10, 16, 0, half(1))?;
        self.out_.emit(Op::OrrW, 9, 9, 10, (8 >> size) << 10)
    }
}

/// The bytes of the lanes that the low `lanes` bits of `immediate` take.
fn taken(immediate: u32, lanes: u32) -> u32 {
    let size = 16 / lanes;
    (0..lanes)
        .filter(|lane| (immediate >> lane) & 1 != 0)
        .fold(0, |mask, lane| mask | ((1 << size) - 1) << (lane * size))
}
