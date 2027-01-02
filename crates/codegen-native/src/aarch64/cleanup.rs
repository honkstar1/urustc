//! Joins instructions of finished Arm64 code where nothing else reads the first one's result.
//!
//! The selector writes the code for one LowIR operation at a time and combines
//! those next to each other. Values that pass through fixed registers, results
//! that are copied to where the next block wants them and operations that other
//! code separates leave more: a flag that `cset` turns into a number to be
//! tested again, a product and a sum apart, a copy of a register to itself.
//! Here the registers are known, so it is enough to see for each of them which
//! instruction set it last, who has read it since and whether anything will.
use super::aarch64_encoder_cpp::remove_instructions;
use super::aarch64_logical_immediate_h::logical_immediate;
use super::aarch64_mir_h::{Fixup, Function, Instruction, Op, kArgumentsKnown};
use super::aarch64_pairs_cpp::{Effects, effects};
use super::aarch64_shrink_wrap_cpp::{Field, Operands, operands, reg_of, set_reg};
use super::lowir_instruction_h::kNoId;
use crate::compat::{BadAlloc, vector};

#[path = "cleanup/addresses.rs"]
mod addresses;
#[path = "cleanup/joins.rs"]
mod joins;
#[path = "cleanup/numbers.rs"]
mod numbers;
#[path = "cleanup/widths.rs"]
mod widths;

use widths::{Arrivals, Widths};

/// The temporaries that no caller or landing pad expects to be kept.
const TEMPORARIES: u32 = 0x3fe00; // x9–x17
/// What every callee may overwrite: x0, x1, x8–x11 and x15–x17.
const CLOBBERED: u32 = 0x38f03;
/// The registers with results or arguments: x0–x8.
const PASSED: u32 = 0x1ff;
/// The register with the place in a table of jumps.
const TABLE: u32 = 16;
/// Bit 31 of a set of general registers stands for the stack pointer.
const SP: usize = 31;
/// How often an instruction may take in others.
const STEPS: u32 = 8;
/// The farthest that a test of one bit is put from its target, in instructions.
const TEST_REACH: u32 = 8000;

/// Registers and the flags.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct Set {
    general: u32,
    vector: u32,
    flags: bool,
}

impl Set {
    const ALL: Self = Self {
        general: !0,
        vector: !0,
        flags: true,
    };

    fn with(self, other: Self) -> Self {
        Self {
            general: self.general | other.general,
            vector: self.vector | other.vector,
            flags: self.flags | other.flags,
        }
    }

    fn without(self, other: Self) -> Self {
        Self {
            general: self.general & !other.general,
            vector: self.vector & !other.vector,
            flags: self.flags & !other.flags,
        }
    }

    fn meets(self, other: Self) -> bool {
        self.general & other.general != 0
            || self.vector & other.vector != 0
            || self.flags && other.flags
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// It only computes, so it can go when nothing reads the result.
    Pure,
    /// It reads or writes memory.
    Memory,
    /// It ends a block. Code may follow on two paths.
    Branch,
    /// A call, or anything that this pass knows nothing about.
    Opaque,
}

#[derive(Clone, Copy)]
struct Touch {
    reads: Set,
    writes: Set,
    kind: Kind,
}

/// Linkers replace instructions with these fixups by others, and find them by
/// their registers.
fn is_pinned(fixup: Fixup) -> bool {
    matches!(
        fixup,
        Fixup::GotPage
            | Fixup::GotLoad
            | Fixup::TlsPage
            | Fixup::TlsGotLoad
            | Fixup::TlsDescriptorPage
            | Fixup::TlsDescriptorLoad
            | Fixup::TlsDescriptorOffset
            | Fixup::TlsDescriptorCall
            | Fixup::TlvPage
            | Fixup::TlvLoad
    )
}

fn is_conditional(op: Op) -> bool {
    matches!(
        op,
        Op::BCond | Op::Cbz | Op::CbzW | Op::Cbnz | Op::CbnzW | Op::Tbz | Op::Tbnz
    )
}

fn reads_flags(op: Op) -> bool {
    matches!(
        op,
        Op::Csel
            | Op::CselW
            | Op::Csinc
            | Op::CsincW
            | Op::Csinv
            | Op::CsinvW
            | Op::Fcsel
            | Op::Ccmp
            | Op::CcmpW
            | Op::CcmpI
            | Op::CcmpIW
            | Op::Adc
            | Op::Sbc
            | Op::Sbcs
            | Op::BCond
    )
}

fn writes_flags(op: Op) -> bool {
    matches!(
        op,
        Op::Adds
            | Op::AddsW
            | Op::Subs
            | Op::SubsW
            | Op::AddsIW
            | Op::AddsIX
            | Op::SubsIW
            | Op::SubsIX
            | Op::AndsImm
            | Op::AndsImmW
            | Op::Ands
            | Op::AndsW
            | Op::Bics
            | Op::BicsW
            | Op::Ccmp
            | Op::CcmpW
            | Op::CcmpI
            | Op::CcmpIW
            | Op::Sbcs
            | Op::Fcmp
            | Op::FcmpZero
    )
}

fn touch(ins: &Instruction) -> Touch {
    let opaque = Touch {
        reads: Set::ALL,
        writes: Set::ALL,
        kind: Kind::Opaque,
    };
    match ins.fixup {
        Fixup::Assembly => return opaque,
        Fixup::TlsDescriptorCall => {
            return Touch {
                reads: Set {
                    general: 1 << SP | 3 | 1 << ins.rn,
                    ..Set::default()
                },
                writes: Set::default(),
                kind: Kind::Opaque,
            };
        }
        Fixup::Call | Fixup::Resume if ins.op != Op::B => {
            let known = ins.fixup == Fixup::Call && ins.field & kArgumentsKnown != 0;
            return Touch {
                reads: Set {
                    general: 1 << SP | if known { ins.field & 0x1ff } else { 0x1ff },
                    vector: if known { ins.field >> 16 & 0xff } else { 0xff },
                    flags: false,
                },
                // Callers rely on some callees to keep the others.
                writes: Set {
                    general: CLOBBERED,
                    vector: 0,
                    flags: true,
                },
                kind: Kind::Opaque,
            };
        }
        _ => {}
    }
    let one = |reg: u32| if reg < 31 { 1 << reg } else { 0 };
    let general = |reads, writes, kind| Touch {
        reads: Set {
            general: reads,
            ..Set::default()
        },
        writes: Set {
            general: writes,
            ..Set::default()
        },
        kind,
    };
    match ins.op {
        Op::Ret => Touch {
            reads: Set {
                general: !TEMPORARIES,
                vector: 0xffff,
                flags: false,
            },
            writes: Set::default(),
            kind: Kind::Opaque,
        },
        Op::Brk => general(0, 0, Kind::Opaque),
        Op::B if ins.fixup == Fixup::Block => general(0, 0, Kind::Branch),
        Op::BCond => Touch {
            reads: Set {
                flags: true,
                ..Set::default()
            },
            writes: Set::default(),
            kind: Kind::Branch,
        },
        op if is_conditional(op) => general(one(ins.rd), 0, Kind::Branch),
        Op::Ldar | Op::Ldxr => general(one(ins.rn) | sp_of(ins.rn), one(ins.rd), Kind::Memory),
        Op::Stxr => general(
            one(ins.rn) | sp_of(ins.rn) | one(ins.rd),
            one(ins.rm),
            Kind::Memory,
        ),
        Op::ReadThreadPointer => general(0, one(ins.rd), Kind::Pure),
        Op::Clrex | Op::Dmb => general(0, 0, Kind::Memory),
        Op::Blr => Touch {
            reads: Set {
                general: 1 << SP | PASSED | one(ins.rn),
                vector: 0xff,
                flags: false,
            },
            writes: Set::default(),
            kind: Kind::Opaque,
        },
        Op::Stlr => general(one(ins.rn) | sp_of(ins.rn) | one(ins.rd), 0, Kind::Memory),
        // A jump out of the function leaves everything as its return does.
        Op::B => Touch {
            reads: Set {
                general: !TEMPORARIES,
                ..Set::ALL
            },
            writes: Set::default(),
            kind: Kind::Opaque,
        },
        op => {
            let mut e = Effects::default();
            if !effects(ins, &mut e) {
                return opaque;
            }
            Touch {
                reads: Set {
                    general: e.gp_use,
                    vector: e.fp_use,
                    flags: reads_flags(op),
                },
                writes: Set {
                    general: e.gp_def,
                    vector: e.fp_def,
                    flags: writes_flags(op),
                },
                kind: if e.reads || e.writes {
                    Kind::Memory
                } else {
                    Kind::Pure
                },
            }
        }
    }
}

fn sp_of(reg: u32) -> u32 {
    if reg == 31 { 1 << SP } else { 0 }
}

/// What a block has done so far to one register, or to the flags.
#[derive(Clone, Copy)]
struct History {
    /// The instruction that set it, unless that is before the block.
    set_by: Option<u32>,
    /// How many have read it since.
    readers: u32,
    /// The last instruction that read or set it, plus one.
    read_until: u32,
    set_until: u32,
}

const UNTOUCHED: History = History {
    set_by: None,
    readers: 0,
    read_until: 0,
    set_until: 0,
};

struct Cleanup<'a> {
    f: &'a mut Function,
    first: usize,
    /// The general registers with the function's result.
    returned: u32,
    touches: Vec<Touch>,
    /// What is read later of what each instruction finds.
    before: Vec<Set>,
    /// Where a jump leads or a landing pad starts.
    starts: Vec<bool>,
    gone: Vec<bool>,
    /// The registers that this block has touched. The history of any other is
    /// from an earlier block.
    touched_general: u32,
    touched_vector: u32,
    general: [History; 32],
    vectors: [History; 32],
    flags: History,
    /// The numbers that this block has put into registers and that are still there.
    numbers: [Option<u64>; 32],
    /// What other blocks read of what they get from this one, as far as it has
    /// not been set again, and the last jump there, plus one.
    offered: Set,
    left_until: u32,
    widths: Widths,
    arrivals: Arrivals,
}

impl Cleanup<'_> {
    fn target(&self, ins: &Instruction) -> Option<usize> {
        let to = *self.f.labels.get(ins.target as usize)? as usize;
        (ins.fixup == Fixup::Block && to < self.f.code.len()).then_some(to)
    }

    /// The jumps of the table behind the `br` at `pc`, if it takes one of them.
    fn table(&self, pc: usize) -> Option<&[Set]> {
        let start = pc + 1;
        let adr = self.f.code.get(pc.checked_sub(3)?)?;
        let at = self.f.labels.get(adr.target as usize).copied();
        let ends = start + usize::try_from(adr.addend).ok()?;
        let is_table = self.f.code[pc].rn == TABLE
            && adr.op == Op::Adr
            && adr.fixup == Fixup::Block
            && at == Some(start as u32)
            && (self.f.code.get(start..ends)?.iter()).all(|jump| jump.op == Op::B);
        (is_table && ends > start).then(|| &self.before[start..ends])
    }

    /// What is read after the instruction at `pc`, on any path.
    fn after(&self, pc: usize) -> Set {
        let ins = &self.f.code[pc];
        let next = || self.before.get(pc + 1).copied().unwrap_or(Set::ALL);
        match ins.op {
            Op::Ret | Op::Brk => Set::default(),
            Op::Br => (self.table(pc)).map_or(Set::ALL, |jumps| {
                (jumps.iter()).fold(Set::default(), |all, &one| all.with(one))
            }),
            Op::B if ins.fixup != Fixup::Block => Set::default(),
            Op::B => self.target(ins).map_or(Set::ALL, |to| self.before[to]),
            op if is_conditional(op) => {
                next().with(self.target(ins).map_or(Set::ALL, |to| self.before[to]))
            }
            _ => next(),
        }
    }

    fn find_readers(&mut self) -> Result<(), BadAlloc> {
        let count = self.f.code.len();
        vector::reserve(&mut self.touches, count)?;
        self.touches.extend(self.f.code.iter().map(touch));
        for (touch, ins) in self.touches.iter_mut().zip(&self.f.code) {
            if ins.op == Op::Ret {
                touch.reads.general = touch.reads.general & !PASSED | self.returned;
            }
        }
        vector::resize(&mut self.before, count, Set::default())?;
        for pc in 0..count {
            if self.f.code[pc].op == Op::Br && self.table(pc).is_some() {
                self.touches[pc].reads = Set {
                    general: 1 << TABLE,
                    ..Set::default()
                };
                self.touches[pc].writes = Set::default();
            }
        }
        vector::resize(&mut self.starts, count + 1, false)?;
        vector::resize(&mut self.gone, count, false)?;
        // Where a jump leads back to. What is read there is not known yet
        // when a walk from the end comes to the jump.
        let mut again = Vec::new();
        vector::resize(&mut again, count, false)?;
        for at in 0..count {
            if let Some(to) = self.target(&self.f.code[at]) {
                self.starts[to] = true;
                again[to] |= to <= at;
            }
        }
        if (self.f.code.iter()).any(|ins| ins.fixup == Fixup::Assembly) {
            // It may jump to any of them.
            for &label in &self.f.labels {
                if let Some(again) = again.get_mut(label as usize) {
                    *again = true;
                    self.starts[label as usize] = true;
                }
            }
        }
        let pads: Vec<usize> = (self.f.pads.iter())
            .filter(|&&pad| pad != kNoId)
            .map(|&pad| (pad / 4) as usize)
            .filter(|&pad| pad < count)
            .collect();
        for &pad in &pads {
            self.starts[pad] = true;
            again[pad] = true;
        }
        loop {
            let mut changed = false;
            let caught = (pads.iter()).fold(Set::default(), |all, &pad| all.with(self.before[pad]));
            for pc in (0..count).rev() {
                let touch = self.touches[pc];
                let mut set = self.after(pc).without(touch.writes).with(touch.reads);
                if touch.kind == Kind::Opaque {
                    set = set.with(caught);
                }
                if set != self.before[pc] {
                    self.before[pc] = set;
                    changed |= again[pc];
                }
            }
            if !changed {
                return self.arrivals.expect(&self.starts, &again);
            }
        }
    }

    /// Goes past the instruction at `pc` with what is known about the widths.
    fn pass(&mut self, pc: usize) {
        let ins = &self.f.code[pc];
        self.widths.pass(ins, self.touches[pc]);
        if let Some(to) = self.target(ins) {
            self.arrivals.arrive(to, self.widths, ins.op);
        }
    }

    /// Finds out what is known about the widths where a block starts.
    fn arrive(&mut self, pc: usize) {
        let before = pc.checked_sub(1).map(|at| self.f.code[at].op);
        let falls = !matches!(before, Some(Op::B | Op::Br | Op::Ret | Op::Brk));
        self.widths = self.arrivals.at(pc, falls.then_some(self.widths));
    }

    fn forget(&mut self) {
        self.touched_general = 0;
        self.touched_vector = 0;
        self.flags = UNTOUCHED;
        self.numbers = [None; 32];
        self.offered = Set::default();
    }

    /// `history` with the readers in other blocks.
    fn with_others(&self, mut history: History, offered: u32) -> History {
        if offered & 1 != 0 {
            history.readers += 1;
            history.read_until = history.read_until.max(self.left_until);
        }
        history
    }

    fn general(&self, reg: u32) -> History {
        let history = match self.touched_general >> reg & 1 {
            0 => UNTOUCHED,
            _ => self.general[reg as usize],
        };
        self.with_others(history, self.offered.general >> reg)
    }

    fn vector(&self, reg: u32) -> History {
        let history = match self.touched_vector >> reg & 1 {
            0 => UNTOUCHED,
            _ => self.vectors[reg as usize],
        };
        self.with_others(history, self.offered.vector >> reg)
    }

    /// Takes the instruction at `pc` into the history of its block.
    fn record(&mut self, pc: usize) {
        let touch = self.touches[pc];
        let reads = touch.reads;
        let at = pc as u32;
        self.keep_number(pc);
        self.offered = self.offered.without(touch.writes);
        if touch.kind == Kind::Branch
            && let Some(to) = self.target(&self.f.code[pc])
        {
            self.offered = self.offered.with(self.before[to]);
            self.left_until = at + 1;
        }
        for (all, touched, reads, writes) in [
            (
                &mut self.general,
                &mut self.touched_general,
                reads.general,
                touch.writes.general,
            ),
            (
                &mut self.vectors,
                &mut self.touched_vector,
                reads.vector,
                touch.writes.vector,
            ),
        ] {
            let mut rest = reads | writes;
            while rest != 0 {
                let reg = rest.trailing_zeros() as usize;
                rest &= rest - 1;
                if *touched >> reg & 1 == 0 {
                    *touched |= 1 << reg;
                    all[reg] = UNTOUCHED;
                }
                if reads >> reg & 1 != 0 {
                    all[reg].readers += 1;
                    all[reg].read_until = at + 1;
                }
                if writes >> reg & 1 != 0 {
                    all[reg].set_by = Some(at);
                    all[reg].readers = 0;
                    all[reg].set_until = at + 1;
                }
            }
        }
        if touch.writes.flags {
            self.flags.set_by = Some(at);
            self.flags.set_until = at + 1;
        }
    }

    /// Whether `reg` still holds what the instruction at `from` found in it,
    /// if that one goes. Register 31 is zero here.
    fn holds(&self, reg: u32, from: u32) -> bool {
        reg == 31 || self.general(reg).set_until <= from
    }

    /// Whether `reg` holds what the instruction at `from` found in it once
    /// that one is taken out, which may have set `reg` itself.
    fn holds_without(&self, reg: u32, from: u32) -> bool {
        self.holds(reg, from) || self.general(reg).set_by == Some(from)
    }

    /// The instruction that sets `reg` for the one at `pc` alone.
    fn feeder(&self, reg: u32, pc: usize) -> Option<u32> {
        let bit = 1u32.checked_shl(reg).filter(|_| reg < 31)?;
        let history = self.general(reg);
        let from = history.set_by?;
        let alone = history.readers == 0
            && !self.touches[from as usize].writes.flags
            && (self.touches[pc].writes.general | !self.after(pc).general) & bit != 0
            && self.touches[from as usize].writes.general == bit;
        alone.then_some(from)
    }

    /// Takes the instruction at `from` out, which is in the history. What it
    /// read has a reader less. (One that is not in it yet only has to go.)
    fn remove(&mut self, from: u32) {
        self.gone[from as usize] = true;
        let touch = self.touches[from as usize];
        let mut rest = touch.reads.general;
        while rest != 0 {
            let reg = rest.trailing_zeros();
            rest &= rest - 1;
            let history = &mut self.general[reg as usize];
            if self.touched_general >> reg & 1 != 0 && history.set_until <= from {
                history.readers = history.readers.saturating_sub(1);
            }
        }
        let mut rest = touch.writes.general;
        while rest != 0 {
            let reg = rest.trailing_zeros();
            let history = &mut self.general[reg as usize];
            rest &= rest - 1;
            if history.set_by == Some(from) {
                history.set_by = None;
                self.numbers[reg as usize] = None;
                self.widths.forget(reg);
            }
        }
        if self.flags.set_by == Some(from) {
            self.flags.set_by = None;
        }
    }

    fn replace(&mut self, pc: usize, ins: Instruction) {
        self.f.code[pc] = ins;
        self.touches[pc] = touch(&ins);
    }

    fn run(&mut self) -> Result<(), BadAlloc> {
        self.find_readers()?;
        self.forget();
        // The code before narrows the arguments.
        for pc in 0..self.first {
            if self.starts[pc] {
                self.arrive(pc);
            }
            self.pass(pc);
        }
        for pc in self.first..self.f.code.len() {
            if self.starts[pc] {
                self.forget();
                self.arrive(pc);
            }
            for _ in 0..STEPS {
                if self.gone[pc] || self.touches[pc].kind == Kind::Opaque || !self.join(pc) {
                    break;
                }
            }
            if self.gone[pc] {
                continue;
            }
            self.pass(pc);
            if self.touches[pc].kind == Kind::Opaque || self.f.code[pc].op == Op::B {
                self.forget();
            } else {
                self.record(pc);
            }
        }
        self.drop_unread();
        let mut removed = Vec::new();
        for (pc, _) in self.gone.iter().enumerate().filter(|&(_, &gone)| gone) {
            vector::push(&mut removed, pc as u32)?;
        }
        remove_instructions(self.f, &removed);
        Ok(())
    }

    /// Drops what only computes a value that nothing reads any more.
    fn drop_unread(&mut self) {
        let mut set = Set::ALL;
        for pc in (self.first..self.f.code.len()).rev() {
            if self.starts[pc + 1] {
                set = self.before.get(pc + 1).copied().unwrap_or(Set::ALL);
            }
            if self.gone[pc] {
                continue;
            }
            let touch = self.touches[pc];
            let ins = &self.f.code[pc];
            if touch.kind == Kind::Opaque {
                set = self.before[pc];
                continue;
            }
            if ins.op == Op::B {
                set = Set::default();
            }
            if touch.kind == Kind::Branch {
                set = set.with(self.target(ins).map_or(Set::ALL, |to| self.before[to]));
            }
            if touch.kind == Kind::Pure
                && !set.meets(touch.writes)
                && touch.writes.general >> SP == 0
            {
                self.gone[pc] = true;
                continue;
            }
            set = set.without(touch.writes).with(touch.reads);
        }
    }
}

/// Cleans the code from `first` on, where the prologue ends.
pub fn clean_up(f: &mut Function, first: u32, returned: u32) -> Result<(), BadAlloc> {
    let first = first as usize;
    if f.code.len() < first + 2 || f.code.len() > 1 << 18 {
        return Ok(());
    }
    Cleanup {
        f,
        first,
        returned,
        touches: Vec::new(),
        before: Vec::new(),
        starts: Vec::new(),
        gone: Vec::new(),
        touched_general: 0,
        touched_vector: 0,
        general: [UNTOUCHED; 32],
        vectors: [UNTOUCHED; 32],
        flags: UNTOUCHED,
        numbers: [None; 32],
        offered: Set::default(),
        left_until: 0,
        widths: Widths::UNKNOWN,
        arrivals: Arrivals::default(),
    }
    .run()
}
