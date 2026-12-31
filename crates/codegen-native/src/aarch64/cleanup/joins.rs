//! What one instruction takes in from those before it.
use super::*;

/// What a constant shift does: the field of a shifted operand, from the
/// register it shifts.
struct Shifted {
    reg: u32,
    field: u32,
}

pub(super) fn plain(op: Op, rd: u32, rn: u32, rm: u32, field: u32) -> Instruction {
    Instruction {
        op,
        rd,
        rn,
        rm,
        field,
        fixup: Fixup::None,
        preserve_fenv: false,
        target: 0,
        addend: 0,
    }
}

fn is_copy(ins: &Instruction) -> bool {
    ins.op == Op::Orr && ins.rn == 31 && ins.field == 0 && ins.fixup == Fixup::None
}

/// The condition of a `cset`.
pub(super) fn condition_set(ins: &Instruction) -> Option<u32> {
    let is = matches!(ins.op, Op::Csinc | Op::CsincW) && ins.rn == 31 && ins.rm == 31;
    let condition = ins.field >> 12 & 15 ^ 1;
    (is && condition < 14).then_some(condition)
}

/// An instruction that works on registers alone, not on memory.
pub(super) fn computes(op: Op) -> bool {
    matches!(op.0 >> 25 & 15, 5 | 8 | 9 | 13)
}

/// Whether `ins` computes a word from words. The code of an operation says so,
/// or the field for those that count or turn round bits.
pub(super) fn has_words(ins: &Instruction) -> bool {
    computes(ins.op) && (ins.op.0 | ins.field) >> 31 == 0
}

/// Whether `ins` looks at no more than the low `bits` of what is in `reg`.
fn reads_low(ins: &Instruction, reg: u32, bits: u32) -> bool {
    match ins.op {
        // A shift by a register takes the amount modulo the width.
        Op::Lsl | Op::Lsr | Op::Asr if ins.rm == reg && ins.rn != reg => bits >= 6,
        Op::LslW | Op::LsrW | Op::AsrW if ins.rm == reg && ins.rn != reg => bits >= 5,
        // The number that is stored, unless it is the base or the index as well.
        Op::StrB | Op::SturB if ins.rn != reg && ins.rd == reg => bits >= 8,
        Op::StrH | Op::SturH if ins.rn != reg && ins.rd == reg => bits >= 16,
        Op::StrW | Op::SturW if ins.rn != reg && ins.rd == reg => bits >= 32,
        Op::StrBReg if ins.rn != reg && ins.rm != reg && ins.rd == reg => bits >= 8,
        Op::StrHReg if ins.rn != reg && ins.rm != reg && ins.rd == reg => bits >= 16,
        Op::StrWReg if ins.rn != reg && ins.rm != reg && ins.rd == reg => bits >= 32,
        Op::CbzW | Op::CbnzW => bits >= 32,
        Op::Tbz | Op::Tbnz => bits > ((ins.field >> 26 & 32) | (ins.field >> 19 & 31)),
        Op::Ubfm | Op::Sbfm => bits > (ins.field >> 10 & 63),
        Op::UbfmW | Op::SbfmW => bits >= 32 || bits > (ins.field >> 10 & 31),
        Op::Umull | Op::Smull => bits >= 32,
        Op::Umaddl | Op::Smaddl => bits >= 32 && (ins.field >> 10 & 31) != reg,
        Op::Madd | Op::Msub if matches!(ins.field >> 21 & 7, 1 | 5) => {
            bits >= 32 && (ins.field >> 10 & 31) != reg
        }
        Op::Add | Op::Sub | Op::Adds | Op::Subs
            if ins.field & (1 << 21) != 0 && ins.rn != reg && ins.rm == reg =>
        {
            match (ins.field >> 13) & 3 {
                0 => bits >= 8,
                1 => bits >= 16,
                2 => bits >= 32,
                _ => false,
            }
        }
        Op::LdrBReg
        | Op::LdrSBWReg
        | Op::LdrSBXReg
        | Op::LdrHReg
        | Op::LdrSHWReg
        | Op::LdrSHXReg
        | Op::LdrWReg
        | Op::LdrSWReg
        | Op::LdrXReg
        | Op::LdrSReg
        | Op::LdrDReg
        | Op::LdrQReg
            if ins.rn != reg && ins.rm == reg && matches!((ins.field >> 13) & 7, 2 | 6) =>
        {
            bits >= 32
        }
        Op::StrBReg | Op::StrHReg | Op::StrWReg | Op::StrXReg
            if ins.rn != reg
                && ins.rd != reg
                && ins.rm == reg
                && matches!((ins.field >> 13) & 7, 2 | 6) =>
        {
            bits >= 32
        }
        Op::StrSReg | Op::StrDReg | Op::StrQReg
            if ins.rn != reg && ins.rm == reg && matches!((ins.field >> 13) & 7, 2 | 6) =>
        {
            bits >= 32
        }
        Op::StrB | Op::SturB | Op::StrBReg => false,
        Op::StrH | Op::SturH | Op::StrHReg => false,
        Op::StrW | Op::SturW | Op::StrWReg => false,
        // The lowest set bit of the field is the number of bytes in a lane.
        Op::VDupX | Op::VDupXB => bits >= 8 << ((ins.op.0 | ins.field) >> 16).trailing_zeros(),
        _ => bits >= 32 && has_words(ins),
    }
}

/// The bits that `and` or `ands` with this immediate keeps.
pub(super) fn mask_of(ins: &Instruction) -> Option<u64> {
    let wide = match ins.op {
        Op::AndImm | Op::AndI | Op::AndsImm => true,
        Op::AndImmW | Op::AndsImmW => false,
        _ => return None,
    };
    let word = ins.op.0 | ins.field;
    let (n, rotate, ones) = (word >> 22 & 1, word >> 16 & 63, word >> 10 & 63);
    let length = 31 - (n << 6 | !ones & 63).leading_zeros();
    let size = 1u32 << length;
    let (rotate, ones) = (rotate & (size - 1), (ones & (size - 1)) + 1);
    let element = u64::MAX >> (64 - ones);
    let turned = if rotate == 0 {
        element
    } else {
        (element >> rotate | element << (size - rotate)) & u64::MAX >> (64 - size)
    };
    let mut mask = turned;
    let mut width = size;
    while width < 64 {
        mask |= mask << width;
        width *= 2;
    }
    Some(if wide { mask } else { mask & 0xffff_ffff })
}

/// The lowest bit and the width of what `ubfx` takes.
pub(super) fn field_taken(ins: &Instruction) -> Option<(u32, u32)> {
    if !matches!(ins.op, Op::Ubfm | Op::UbfmW) {
        return None;
    }
    let (low, high) = (ins.field >> 16 & 63, ins.field >> 10 & 63);
    (low <= high).then(|| (low, high - low + 1))
}

/// The register that a shift by a constant shifts, as an operand.
fn shift_by_constant(ins: &Instruction, wide: bool) -> Option<Shifted> {
    if ins.op != if wide { Op::Ubfm } else { Op::UbfmW } {
        return None;
    }
    let top = if wide { 63 } else { 31 };
    let (low, high) = (ins.field >> 16 & 63, ins.field >> 10 & 63);
    let field = if high == top {
        1 << 22 | low << 10
    } else if low == high + 1 {
        (top - high) << 10
    } else {
        return None;
    };
    Some(Shifted { reg: ins.rn, field })
}

impl Cleanup<'_> {
    pub(super) fn join(&mut self, pc: usize) -> bool {
        let ins = self.f.code[pc];
        if self.read_the_source(pc, &ins) {
            return true;
        }
        if ins.fixup == Fixup::Block {
            return self.join_branch(pc, &ins);
        }
        if ins.fixup != Fixup::None || ins.preserve_fenv {
            return false;
        }
        if self.compared_before(&ins) {
            self.gone[pc] = true;
            return true;
        }
        match ins.op {
            Op::MovZ | Op::MovN | Op::MovNW => self.join_number(pc, &ins),
            Op::OrrImm | Op::OrrImmW if ins.rn == 31 => self.join_number(pc, &ins),
            Op::Orr if is_copy(&ins) => self.join_copy(pc, &ins),
            Op::OrrW if ins.rn == 31 && ins.field == 0 => {
                self.width(ins.rm) <= 32 && self.copy_instead(pc, ins.rd, ins.rm)
            }
            Op::Ubfm | Op::UbfmW => field_taken(&ins).is_some_and(|(low, width)| {
                low == 0
                    && (self.width(ins.rn) <= width && self.copy_instead(pc, ins.rd, ins.rn)
                        || width == 8 && self.join_byte_range(pc, &ins))
            }),
            Op::AndImm | Op::AndImmW | Op::AndI if ins.rd != 31 => self.join_mask(pc, &ins),
            Op::EorImm | Op::EorImmW if ins.rd != 31 => self.join_inversion(pc, &ins),
            Op::Add | Op::AddW => self.join_sum(pc, &ins),
            Op::Sub | Op::SubW => self.join_difference(pc, &ins),
            Op::Madd | Op::MaddW | Op::Msub | Op::MsubW => self.join_madd(pc, &ins),
            Op::And | Op::AndW | Op::Orr | Op::OrrW | Op::Eor | Op::EorW => {
                self.join_shift(pc, &ins)
            }
            Op::SubsIX | Op::SubsIW if ins.rd == 31 && ins.rn != 31 && ins.field == 0 => {
                self.join_test(pc, &ins)
            }
            Op::Subs | Op::SubsW if ins.rd == 31 && ins.rm == 31 && ins.field == 0 => {
                self.join_test(pc, &ins)
            }
            Op::Subs => self.join_largest(pc, &ins),
            Op::FmovFP => self.join_vector_copy(pc, &ins, false),
            Op::VOrr if ins.rn == ins.rm && ins.field == 0 => self.join_vector_copy(pc, &ins, true),
            Op::FmovSW | Op::FmovI => self.join_same_move(pc, &ins),
            Op::FmovDX => self.join_same_move(pc, &ins) || self.join_splat(pc, &ins),
            _ if self.touches[pc].kind == Kind::Memory => self.join_address(pc, &ins),
            _ => false,
        }
    }

    pub(super) fn setter(&self, reg: u32) -> Option<(u32, Instruction)> {
        if reg == 31 {
            return None;
        }
        let from = self.general(reg).set_by?;
        Some((from, self.f.code[from as usize]))
    }

    /// The instruction that computes `reg` for the one at `pc` alone.
    pub(super) fn computed_for(&self, reg: u32, pc: usize) -> Option<(u32, Instruction)> {
        let from = self.feeder(reg, pc)?;
        let ins = self.f.code[from as usize];
        (self.touches[from as usize].kind == Kind::Pure && ins.fixup == Fixup::None)
            .then_some((from, ins))
    }

    /// How many of the low bits of `reg` can be set.
    pub(super) fn width(&self, reg: u32) -> u32 {
        self.widths.of(reg)
    }

    /// Reads a register that was copied where the copy came from.
    fn read_the_source(&mut self, pc: usize, ins: &Instruction) -> bool {
        if is_pinned(ins.fixup) {
            return false;
        }
        let mut rest = self.touches[pc].reads.general & !(1 << SP);
        while rest != 0 {
            let reg = rest.trailing_zeros();
            rest &= rest - 1;
            let Some((from, set)) = self.setter(reg) else {
                continue;
            };
            if set.fixup != Fixup::None {
                continue;
            }
            let source = match set.op {
                Op::Orr if is_copy(&set) => set.rm,
                Op::OrrW if set.rn == 31 && set.field == 0 && reads_low(ins, reg, 32) => set.rm,
                Op::MovZ if set.field & 0x1f_ffe0 == 0 => 31,
                Op::Ubfm | Op::UbfmW
                    if field_taken(&set)
                        .is_some_and(|(low, width)| low == 0 && reads_low(ins, reg, width)) =>
                {
                    set.rn
                }
                Op::AndImm | Op::AndImmW | Op::AndI
                    if mask_of(&set)
                        .is_some_and(|mask| reads_low(ins, reg, mask.trailing_ones())) =>
                {
                    set.rn
                }
                _ => continue,
            };
            if source == reg && self.feeder(reg, pc) == Some(from) {
                self.remove(from);
                return true;
            }
            let mut renamed = *ins;
            if source != reg && self.holds(source, from) && read_from(&mut renamed, reg, source) {
                self.replace(pc, renamed);
                return true;
            }
        }
        false
    }

    /// Whether the flags are already those of comparison `ins`.
    fn compared_before(&self, ins: &Instruction) -> bool {
        let compares = matches!(
            ins.op,
            Op::Subs | Op::SubsW | Op::SubsIX | Op::SubsIW | Op::AddsIX | Op::AddsIW
        );
        let Some(from) = self.flags.set_by.filter(|_| compares && ins.rd == 31) else {
            return false;
        };
        let set = &self.f.code[from as usize];
        let same = (set.op, set.rd, set.rn, set.rm, set.field)
            == (ins.op, ins.rd, ins.rn, ins.rm, ins.field);
        let registers = matches!(ins.op, Op::Subs | Op::SubsW);
        same && self.holds(ins.rn, from) && (!registers || self.holds(ins.rm, from))
    }

    fn copy_instead(&mut self, pc: usize, to: u32, from: u32) -> bool {
        self.replace(pc, plain(Op::Orr, to, 31, from, 0));
        true
    }

    /// Lets the instruction that computes a copied value write it where the
    /// copy goes.
    fn join_copy(&mut self, pc: usize, ins: &Instruction) -> bool {
        let (to, copied) = (ins.rd, ins.rm);
        if to == copied {
            self.gone[pc] = true;
            return true;
        }
        let Some(from) = self.feeder(copied, pc) else {
            return false;
        };
        let mut set = self.f.code[from as usize];
        let made = self.touches[from as usize];
        let target = self.general(to);
        if target.set_until > from
            || target.read_until > from + 1
            || !sets_only_rd(&set)
            || is_pinned(set.fixup)
            || made.writes.vector != 0
            || made.reads.general >> copied & 1 != 0
                && matches!(set.op, Op::MovK | Op::Bfm | Op::BfmW)
        {
            return false;
        }
        set.rd = to;
        self.replace(from as usize, set);
        self.touched_general |= 1 << to;
        self.offered.general &= !(1 << to);
        self.general[to as usize] = History {
            set_by: Some(from),
            readers: 0,
            read_until: 0,
            set_until: from + 1,
        };
        self.general[copied as usize].set_by = None;
        self.numbers[to as usize] = self.numbers[copied as usize].take();
        self.widths.rename(copied, to);
        self.gone[pc] = true;
        true
    }

    /// The same for a vector register, of which a scalar copy keeps only the
    /// lowest part.
    fn join_vector_copy(&mut self, pc: usize, ins: &Instruction, whole: bool) -> bool {
        let (to, copied) = (ins.rd, ins.rn);
        let source = self.vector(copied);
        let Some(from) = source.set_by else {
            return false;
        };
        let mut set = self.f.code[from as usize];
        // A scalar result clears the rest of the register, as the copy does.
        let double = |ins: &Instruction| (ins.op.0 | ins.field) >> 22 & 3 == 1;
        let scalar = match set.op {
            Op::LdrD | Op::LdurD | Op::LdrDReg | Op::FmovDX => whole || double(ins),
            Op::VDupXB | Op::MoviD | Op::MoviB => whole || double(ins),
            Op::LdrS | Op::LdurS | Op::LdrSReg | Op::FmovSW => whole || !double(ins),
            Op::Fadd | Op::Fsub | Op::Fmul | Op::Fdiv | Op::Fneg | Op::Fabs | Op::Fsqrt => {
                whole || double(ins) == double(&set)
            }
            _ => false,
        };
        if !scalar || set.fixup == Fixup::Block {
            return false;
        }
        if to == copied {
            self.gone[pc] = true;
            return true;
        }
        let target = self.vector(to);
        if source.readers != 0
            || self.after(pc).vector >> copied & 1 != 0
            || self.touches[from as usize].writes.vector != 1 << copied
            || target.set_until > from
            || target.read_until > from + 1
        {
            return false;
        }
        set.rd = to;
        self.replace(from as usize, set);
        self.touched_vector |= 1 << to;
        self.offered.vector &= !(1 << to);
        self.vectors[to as usize] = History {
            set_by: Some(from),
            readers: 0,
            read_until: 0,
            set_until: from + 1,
        };
        self.vectors[copied as usize].set_by = None;
        self.gone[pc] = true;
        true
    }

    /// A vector register need not get a number again that the same instruction
    /// has put there and that nothing has replaced since.
    fn join_same_move(&mut self, pc: usize, ins: &Instruction) -> bool {
        let Some(from) = self.vector(ins.rd).set_by else {
            return false;
        };
        let set = self.f.code[from as usize];
        let same = (set.op, set.rn, set.rm, set.field) == (ins.op, ins.rn, ins.rm, ins.field)
            && set.fixup == Fixup::None
            && ins.fixup == Fixup::None;
        if !same || ins.op != Op::FmovI && !self.holds(ins.rn, from) {
            return false;
        }
        self.gone[pc] = true;
        true
    }

    fn join_mask(&mut self, pc: usize, ins: &Instruction) -> bool {
        let Some(mask) = mask_of(ins) else {
            return false;
        };
        let width = self.width(ins.rn);
        if width <= mask.trailing_ones() {
            return self.copy_instead(pc, ins.rd, ins.rn);
        }
        false
    }

    /// `cset` of the opposite condition.
    fn join_inversion(&mut self, pc: usize, ins: &Instruction) -> bool {
        let one = plain(ins.op, 0, 0, 0, one_bit(0, ins.op == Op::EorImm));
        let Some((from, set)) = self.setter(ins.rn) else {
            return false;
        };
        let Some(condition) = condition_set(&set) else {
            return false;
        };
        if ins.field != one.field || self.flags.set_until > from {
            return false;
        }
        self.replace(pc, plain(Op::CsincW, ins.rd, 31, 31, condition << 12));
        true
    }

    fn join_sum(&mut self, pc: usize, ins: &Instruction) -> bool {
        if ins.rn == 31 || ins.rm == 31 {
            return false;
        }
        let wide = ins.op == Op::Add;
        if ins.field != 0 {
            if (ins.field >> 21) & 7 != 0 || ins.rn == ins.rm {
                return false;
            }
            let Some((from, set)) = self.computed_for(ins.rm, pc) else {
                return false;
            };
            let neg =
                set.op == if wide { Op::Sub } else { Op::SubW } && set.rn == 31 && set.field == 0;
            if neg && self.sources_hold(&set, from) {
                self.remove(from);
                self.replace(
                    pc,
                    plain(
                        if wide { Op::Sub } else { Op::SubW },
                        ins.rd,
                        ins.rn,
                        set.rm,
                        ins.field,
                    ),
                );
                return true;
            }
            return false;
        }
        for (other, reg) in [(ins.rn, ins.rm), (ins.rm, ins.rn)] {
            let Some((from, set)) = self.computed_for(reg, pc).filter(|_| other != reg) else {
                continue;
            };
            let joined = match set.op {
                Op::Mul if wide => plain(Op::Madd, ins.rd, set.rn, set.rm, other << 10),
                Op::MulW if !wide => plain(Op::MaddW, ins.rd, set.rn, set.rm, other << 10),
                Op::Umull if wide => plain(Op::Umaddl, ins.rd, set.rn, set.rm, other << 10),
                Op::Smull if wide => plain(Op::Smaddl, ins.rd, set.rn, set.rm, other << 10),
                Op::Sub if wide && set.rn == 31 && set.field >> 21 & 1 == 0 => {
                    plain(Op::Sub, ins.rd, other, set.rm, set.field)
                }
                Op::SubW if !wide && set.rn == 31 && set.field >> 21 & 1 == 0 => {
                    plain(Op::SubW, ins.rd, other, set.rm, set.field)
                }
                _ => match shift_by_constant(&set, wide) {
                    Some(by) => plain(ins.op, ins.rd, other, by.reg, by.field),
                    None => continue,
                },
            };
            if self.sources_hold(&set, from) {
                self.remove(from);
                self.replace(pc, joined);
                return true;
            }
        }
        false
    }

    fn join_difference(&mut self, pc: usize, ins: &Instruction) -> bool {
        if ins.rm == 31 || ins.rn == ins.rm {
            return false;
        }
        let wide = ins.op == Op::Sub;
        if ins.field != 0 {
            if (ins.field >> 21) & 7 != 0 || ins.rn == 31 {
                return false;
            }
            let Some((from, set)) = self.computed_for(ins.rm, pc) else {
                return false;
            };
            let neg =
                set.op == if wide { Op::Sub } else { Op::SubW } && set.rn == 31 && set.field == 0;
            if neg && self.sources_hold(&set, from) {
                self.remove(from);
                self.replace(
                    pc,
                    plain(
                        if wide { Op::Add } else { Op::AddW },
                        ins.rd,
                        ins.rn,
                        set.rm,
                        ins.field,
                    ),
                );
                return true;
            }
            return false;
        }
        let Some((from, set)) = self.computed_for(ins.rm, pc) else {
            return false;
        };
        if let Some(less) = condition_set(&set) {
            return self.join_order(pc, ins, (from, less));
        }
        let joined = match set.op {
            Op::Mul if wide => plain(Op::Msub, ins.rd, set.rn, set.rm, ins.rn << 10),
            Op::MulW if !wide => plain(Op::MsubW, ins.rd, set.rn, set.rm, ins.rn << 10),
            Op::Sub if wide && set.rn == 31 && set.field >> 21 & 1 == 0 => {
                plain(Op::Add, ins.rd, ins.rn, set.rm, set.field)
            }
            Op::SubW if !wide && set.rn == 31 && set.field >> 21 & 1 == 0 => {
                plain(Op::AddW, ins.rd, ins.rn, set.rm, set.field)
            }
            _ => match shift_by_constant(&set, wide) {
                Some(by) => plain(ins.op, ins.rd, ins.rn, by.reg, by.field),
                None => return false,
            },
        };
        if !self.sources_hold(&set, from) {
            return false;
        }
        self.remove(from);
        self.replace(pc, joined);
        true
    }

    fn join_madd(&mut self, pc: usize, ins: &Instruction) -> bool {
        if ins.field & !0x7c00 != 0 {
            return false;
        }
        let ra = ins.field >> 10 & 31;
        let wide = matches!(ins.op, Op::Madd | Op::Msub);
        let flipped = match ins.op {
            Op::Madd => Op::Msub,
            Op::MaddW => Op::MsubW,
            Op::Msub => Op::Madd,
            Op::MsubW => Op::MaddW,
            _ => return false,
        };
        for (reg, other, first) in [(ins.rn, ins.rm, true), (ins.rm, ins.rn, false)] {
            if reg == 31 || reg == other || reg == ra {
                continue;
            }
            let Some((from, set)) = self.computed_for(reg, pc) else {
                continue;
            };
            let neg =
                set.op == if wide { Op::Sub } else { Op::SubW } && set.rn == 31 && set.field == 0;
            if neg && self.sources_hold(&set, from) {
                self.remove(from);
                let (rn, rm) = if first {
                    (set.rm, other)
                } else {
                    (other, set.rm)
                };
                self.replace(pc, plain(flipped, ins.rd, rn, rm, ins.field));
                return true;
            }
        }
        false
    }

    /// `greater - less`, the numbers of two conditions that exclude each
    /// other, is all ones where `less` holds.
    fn join_order(&mut self, pc: usize, ins: &Instruction, (from, less): (u32, u32)) -> bool {
        let greater = self.setter(ins.rn).and_then(|(at, set)| {
            let first = at.min(from);
            condition_set(&set).filter(|_| self.flags.set_until <= first)
        });
        // Lower and higher, or less and greater, either way around.
        if !matches!(
            (less, greater),
            (3, Some(8)) | (8, Some(3)) | (11, Some(12)) | (12, Some(11))
        ) {
            return false;
        }
        let op = if ins.op == Op::Sub {
            Op::Csinv
        } else {
            Op::CsinvW
        };
        self.remove(from);
        self.replace(pc, plain(op, ins.rd, ins.rn, 31, (less ^ 1) << 12));
        true
    }

    fn join_shift(&mut self, pc: usize, ins: &Instruction) -> bool {
        if ins.field != 0 || ins.rn == 31 || ins.rm == 31 || ins.rn == ins.rm {
            return false;
        }
        let wide = ins.op.0 >> 31 != 0;
        for (other, reg) in [(ins.rn, ins.rm), (ins.rm, ins.rn)] {
            let Some((from, set)) = self.computed_for(reg, pc) else {
                continue;
            };
            if let Some(by) = shift_by_constant(&set, wide)
                && self.holds_without(by.reg, from)
            {
                self.remove(from);
                self.replace(pc, plain(ins.op, ins.rd, other, by.reg, by.field));
                return true;
            }
        }
        false
    }

    /// Whether the registers that `set` reads have the same values once it is
    /// taken out.
    fn sources_hold(&self, set: &Instruction, from: u32) -> bool {
        let one = matches!(set.op, Op::Ubfm | Op::UbfmW) || mask_of(set).is_some();
        self.holds_without(set.rn, from) && (one || self.holds_without(set.rm, from))
    }

    /// Whether no instruction between `from` and `pc` reads, writes, or
    /// branches to live flags.
    fn flags_clear_between(&self, from: u32, pc: usize) -> bool {
        for at in (from as usize + 1)..pc {
            if self.gone[at] {
                continue;
            }
            let touch = self.touches[at];
            if touch.reads.flags || touch.writes.flags || touch.kind == Kind::Opaque {
                return false;
            }
            if touch.kind == Kind::Branch
                && self
                    .target(&self.f.code[at])
                    .is_none_or(|to| self.before[to].flags)
            {
                return false;
            }
        }
        true
    }

    /// A branch on flags from a dead `tst` or `cmp #0`, turned into `tbz`/`cbz`.
    fn join_flag_branch(&mut self, pc: usize, ins: &Instruction) -> bool {
        if self.after(pc).flags {
            return false;
        }
        let Some(from) = self.flags.set_by else {
            return false;
        };
        let set = self.f.code[from as usize];
        if set.fixup != Fixup::None
            || set.rd != 31
            || set.rn >= 31
            || !self.holds(set.rn, from)
            || !self.flags_clear_between(from, pc)
        {
            return false;
        }
        let mut branch = *ins;
        if matches!(set.op, Op::AndsImm | Op::AndsImmW)
            && matches!(ins.rd, 0 | 1)
            && let Some(mask) = mask_of(&set)
            && mask.is_power_of_two()
            && self
                .target(ins)
                .is_some_and(|to| to.abs_diff(pc) < TEST_REACH as usize)
        {
            let bit = mask.trailing_zeros();
            branch.op = if ins.rd == 0 { Op::Tbz } else { Op::Tbnz };
            branch.rd = set.rn;
            branch.field = (bit & 32) << 26 | (bit & 31) << 19;
            self.remove(from);
            self.replace(pc, branch);
            return true;
        }
        let zero_cmp = (matches!(set.op, Op::SubsIX | Op::SubsIW) && set.field == 0)
            || (matches!(set.op, Op::Subs | Op::SubsW) && set.rm == 31 && set.field == 0);
        if !zero_cmp {
            return false;
        }
        let wide = matches!(set.op, Op::SubsIX | Op::Subs);
        if matches!(ins.rd, 0 | 1) {
            branch.op = match (wide, ins.rd == 0) {
                (true, true) => Op::Cbz,
                (true, false) => Op::Cbnz,
                (false, true) => Op::CbzW,
                (false, false) => Op::CbnzW,
            };
            branch.rd = set.rn;
            branch.field = 0;
            self.remove(from);
            self.replace(pc, branch);
            return true;
        }
        if matches!(ins.rd, 4 | 5 | 10 | 11)
            && self
                .target(ins)
                .is_some_and(|to| to.abs_diff(pc) < TEST_REACH as usize)
        {
            let bit = if wide { 63 } else { 31 };
            let on_zero = matches!(ins.rd, 5 | 10);
            branch.op = if on_zero { Op::Tbz } else { Op::Tbnz };
            branch.rd = set.rn;
            branch.field = (bit & 32) << 26 | (bit & 31) << 19;
            self.remove(from);
            self.replace(pc, branch);
            return true;
        }
        false
    }

    /// A branch on a register, by what the register was made from.
    fn join_branch(&mut self, pc: usize, ins: &Instruction) -> bool {
        if ins.op == Op::BCond {
            return self.join_flag_branch(pc, ins);
        }
        let (on_zero, bit) = match ins.op {
            Op::Cbz | Op::CbzW => (true, None),
            Op::Cbnz | Op::CbnzW => (false, None),
            Op::Tbz => (true, Some(ins.field >> 26 & 32 | ins.field >> 19 & 31)),
            Op::Tbnz => (false, Some(ins.field >> 26 & 32 | ins.field >> 19 & 31)),
            _ => return false,
        };
        let Some((from, set)) = self.setter(ins.rd) else {
            return false;
        };
        let mut branch = *ins;
        if let Some(number) = self.held_number(ins.rd) {
            let part = match bit {
                Some(bit) => 1 << bit,
                None if matches!(ins.op, Op::CbzW | Op::CbnzW) => numbers::LOW_WORD,
                None => u64::MAX,
            };
            if (number & part == 0) != on_zero {
                self.gone[pc] = true;
                return true;
            }
            (branch.op, branch.rd, branch.field) = (Op::B, 0, 0);
            self.replace(pc, branch);
            return true;
        }
        if let Some(condition) = condition_set(&set) {
            if bit.is_some_and(|bit| bit != 0) || self.flags.set_until > from {
                return false;
            }
            branch.op = Op::BCond;
            branch.rd = condition ^ u32::from(on_zero);
            branch.field = 0;
            self.replace(pc, branch);
            return true;
        }
        if set.fixup != Fixup::None {
            return false;
        }
        let narrow = matches!(ins.op, Op::CbzW | Op::CbnzW);
        if self.holds(set.rn, from) && set.rn != 31 {
            let tested = if let Some(mask) = mask_of(&set) {
                match bit {
                    None if mask.is_power_of_two() && !(narrow && mask >> 32 != 0) => {
                        Some(mask.trailing_zeros())
                    }
                    Some(bit) if mask >> bit & 1 != 0 => Some(bit),
                    _ => None,
                }
            } else if let Some((low, width)) = field_taken(&set) {
                match bit {
                    None if width == 1 => Some(low),
                    Some(bit) if bit < width => Some(low + bit),
                    _ => None,
                }
            } else {
                None
            };
            if let Some(tested) = tested
                && self
                    .target(ins)
                    .is_some_and(|to| to.abs_diff(pc) < TEST_REACH as usize)
            {
                branch.op = if on_zero { Op::Tbz } else { Op::Tbnz };
                branch.rd = set.rn;
                branch.field = (tested & 32) << 26 | (tested & 31) << 19;
                self.replace(pc, branch);
                return true;
            }
        }
        if bit.is_none()
            && from as usize + 1 == pc
            && !self.after(pc).flags
            && !matches!(set.op, Op::Bic | Op::BicW)
            && (!matches!(
                set.op,
                Op::Add | Op::AddW | Op::Sub | Op::SubW | Op::And | Op::AndW
            ) || set.field == 0)
            && let Some((flagged, _)) = flag_setting(&set)
        {
            let set_wide = set.op.0 >> 31 != 0;
            if set_wide == !narrow || !set_wide {
                self.replace(from as usize, flagged);
                self.flags.set_by = Some(from);
                self.flags.set_until = from + 1;
                branch.op = Op::BCond;
                branch.rd = u32::from(!on_zero);
                branch.field = 0;
                self.replace(pc, branch);
                return true;
            }
        }
        false
    }

    /// The flags of a comparison with zero, from what sets them before it.
    fn join_test(&mut self, pc: usize, ins: &Instruction) -> bool {
        if self.join_outcome(pc, ins) {
            return true;
        }
        let wide = ins.op.0 >> 31 != 0;
        if let Some((from, set)) = self.computed_for(ins.rn, pc) {
            let op = match set.op {
                Op::AndImm | Op::AndI => Some(Op::AndsImm),
                Op::AndImmW => Some(Op::AndsImmW),
                Op::And => Some(Op::Ands),
                Op::AndW => Some(Op::AndsW),
                Op::Bic => Some(Op::Bics),
                Op::BicW => Some(Op::BicsW),
                _ => None,
            };
            if let Some(op) = op {
                let same = wide == (set.op.0 >> 31 != 0);
                if (same || mask_of(&set).is_some_and(|mask| mask >> 31 == 0))
                    && self.sources_hold(&set, from)
                    && self.carry_unread(pc)
                {
                    let field = if set.op == Op::AndI {
                        set.field | 1 << 22
                    } else {
                        set.field
                    };
                    self.remove(from);
                    self.replace(pc, plain(op, 31, set.rn, set.rm, field));
                    return true;
                }
            }
        }
        let Some((from, set)) = self.setter(ins.rn) else {
            return false;
        };
        let Some((flagged, logical)) = flag_setting(&set) else {
            return false;
        };
        if set.fixup != Fixup::None || !self.flags_clear_between(from, pc) {
            return false;
        }
        let set_wide = set.op.0 >> 31 != 0;
        let same = wide == set_wide;
        let allowed = if logical && (same || mask_of(&set).is_some_and(|mask| mask >> 31 == 0)) {
            0x3cf3
        } else if same {
            0x0033
        } else if !set_wide {
            0x0003
        } else {
            return false;
        };
        if !self.conditions_in(pc, allowed) {
            return false;
        }
        self.replace(from as usize, flagged);
        self.flags.set_by = Some(from);
        self.flags.set_until = from + 1;
        self.gone[pc] = true;
        true
    }

    /// Whether what reads the flags after `pc` looks at neither the carry nor
    /// anything that an `and` sets in another way than a comparison with zero:
    /// not at `hs`, `lo`, `hi` or `ls`.
    fn carry_unread(&self, pc: usize) -> bool {
        self.conditions_in(pc, 0x3cf3)
    }
}

/// The flag-setting twin of `ins`, and whether it is a bitwise operation
/// (which clears C and V so signed inequalities agree with `cmp #0`).
fn flag_setting(ins: &Instruction) -> Option<(Instruction, bool)> {
    if ins.rd >= 31 {
        return None;
    }
    let (op, logical, field) = match ins.op {
        Op::AndImm => (Op::AndsImm, true, ins.field),
        Op::AndI => (Op::AndsImm, true, ins.field | (1 << 22)),
        Op::AndImmW => (Op::AndsImmW, true, ins.field),
        Op::And => (Op::Ands, true, ins.field),
        Op::AndW => (Op::AndsW, true, ins.field),
        Op::Bic => (Op::Bics, true, ins.field),
        Op::BicW => (Op::BicsW, true, ins.field),
        Op::Add => (Op::Adds, false, ins.field),
        Op::AddW => (Op::AddsW, false, ins.field),
        Op::AddI => (Op::AddsIX, false, ins.field),
        Op::AddIW => (Op::AddsIW, false, ins.field),
        Op::Sub => (Op::Subs, false, ins.field),
        Op::SubW => (Op::SubsW, false, ins.field),
        Op::SubI => (Op::SubsIX, false, ins.field),
        Op::SubIW => (Op::SubsIW, false, ins.field),
        _ => return None,
    };
    Some((plain(op, ins.rd, ins.rn, ins.rm, field), logical))
}

/// Whether the register that `ins` sets is the one in its first field. A
/// store or a load of a vector register sets its base when it moves that.
fn sets_only_rd(ins: &Instruction) -> bool {
    computes(ins.op) || ins.op.0 >> 26 & 1 == 0 && ins.op.0 >> 22 & 3 != 0
}

/// The field of a logical immediate with only this bit.
fn one_bit(bit: u32, wide: bool) -> u32 {
    let mut field = 0;
    logical_immediate(1 << bit, if wide { 64 } else { 32 }, &mut field);
    field
}

/// Lets `ins` read `to` where it reads `from`.
fn read_from(ins: &mut Instruction, from: u32, to: u32) -> bool {
    let mut renamed = *ins;
    if matches!(ins.op, Op::Ldar | Op::Stlr | Op::Ldxr | Op::Stxr) {
        if to == 31 || ins.rm == from && ins.op == Op::Stxr {
            return false;
        }
        if ins.rn == from {
            renamed.rn = to;
        }
        if ins.rd == from && matches!(ins.op, Op::Stlr | Op::Stxr) {
            renamed.rd = to;
        }
        let read = renamed.rn != ins.rn || renamed.rd != ins.rd;
        *ins = renamed;
        return read;
    }
    let mut found = Operands::default();
    if operands(ins, &mut found) {
        let mut read = false;
        for operand in found.all() {
            if reg_of(ins, operand.field) != from || !operand.use_ {
                continue;
            }
            if operand.def || to == 31 && operand.sp {
                return false;
            }
            set_reg(&mut renamed, operand.field, to);
            read = true;
        }
        *ins = renamed;
        return read;
    }
    // A vector register in memory: only the address is in general registers.
    let memory = ins.op.0 & 0x0e00_0000 == 0x0c00_0000;
    let indexed = ins.op.0 & 0x0120_0c00 == 0x0020_0800;
    if !memory || to == 31 || ins.op.0 >> 24 & 1 == 0 && !indexed {
        return false;
    }
    if ins.rn == from {
        renamed.rn = to;
    }
    if indexed && ins.rm == from {
        renamed.rm = to;
    }
    let read = renamed.rn != ins.rn || renamed.rm != ins.rm;
    *ins = renamed;
    read
}
