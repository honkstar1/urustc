//! Calls through memory: the target's address loads in the call itself.
use super::*;

/// How far before a call its target is looked for.
const kReach: u32 = 16;

fn bit(r: Reg) -> u32 {
    if r < 16 { 1 << r } else { 0 }
}

/// The general registers that a run of instructions reads and writes.
#[derive(Clone, Copy, Default)]
struct Touched {
    read: u32,
    written: u32,
}

impl Touched {
    /// Adds `inst`, if a load of other memory may move past it: one that
    /// passes an argument. The stack below the frame is the arguments' alone.
    fn pass(&mut self, inst: &Inst, i386: bool) -> bool {
        let [to, from] = [&inst.ops[0], &inst.ops[1]];
        let outgoing = |op: &Operand| {
            op.kind == OperandKind::Mem && op.reg == RSP && op.index == kNoReg && op.symbol == kNoId
        };
        let passes = match opcode(inst) {
            Op::Nop => return true,
            Op::Mov | Op::Lea | Op::Load | Op::Movzx | Op::Sext | Op::Zext => {
                inst.nops == 2 && plain_gpr(to)
            }
            Op::FMov => inst.nops == 2 && (to.kind == OperandKind::Reg || outgoing(to)),
            Op::Store => inst.nops == 2 && outgoing(to),
            Op::Sub => to.kind == OperandKind::Reg && to.reg == RSP,
            _ => false,
        };
        if !passes || inst.flags & MF_VOLATILE.0 != 0 {
            return false;
        }
        for op in [to, from] {
            if op.kind == OperandKind::Mem {
                self.read |= bit(op.reg) | bit(op.index);
            }
        }
        if plain_gpr(from) {
            self.read |= bit(from.reg);
        }
        if plain_gpr(to) {
            self.written |= bit(to.reg);
        }
        for &r in super::super::mir_facts_h::scratch_taken(inst, i386) {
            self.written |= bit(r);
        }
        true
    }
    fn touches(&self, regs: u32) -> bool {
        (self.read | self.written) & regs != 0
    }
}

/// A plain load of a whole register.
fn loads(inst: &Inst, r: Reg) -> bool {
    opcode(inst) == Op::Load
        && wide_kind(inst.r#type)
        && plain_gpr(&inst.ops[0])
        && inst.ops[0].reg == r
        && inst.flags & MF_VOLATILE.0 == 0
}

fn registers_of(at: &Operand) -> u32 {
    bit(at.reg) | bit(at.index)
}

fn erase(inst: &mut Inst) {
    inst.op = Op::Nop;
    inst.nops = 0;
    inst.ops[0] = Operand::default();
    inst.ops[1] = Operand::default();
}

pub fn fold_call_targets(function: &mut Function) -> u32 {
    let i386 = function.word_bytes < 8;
    let insts = &mut function.insts;
    let mut removed = 0;
    for block in &function.blocks {
        for i in block.first..block.first + block.count {
            let call = insts[i as usize];
            if opcode(&call) != Op::Call || !plain_gpr(&call.ops[0]) {
                continue;
            }
            let target = call.ops[0].reg;
            // Registers whose values end with the call.
            let free = call_clobbers(&call) & !call.aux;
            if free & bit(target) == 0 {
                continue;
            }
            let mut since = Touched::default();
            for j in (block.first..i).rev().take(kReach as usize) {
                let prior = insts[j as usize];
                if loads(&prior, target) {
                    let from = prior.ops[1];
                    let base = from.kind == OperandKind::Mem && from.reg < 16 && from.reg != RSP;
                    if base && since.written & registers_of(&from) == 0 {
                        insts[i as usize].ops[0] = from;
                        erase(&mut insts[j as usize]);
                        removed += 1;
                    }
                    break;
                }
                let copied = opcode(&prior) == Op::Mov
                    && prior.nops == 2
                    && wide_kind(prior.r#type)
                    && prior.ops.iter().take(2).all(plain_gpr)
                    && prior.ops[0].reg == target;
                if copied && !i386 {
                    let first = block.first;
                    removed += fold_copied_target(insts, [first, j, i], since, free);
                    break;
                }
                if !since.pass(&prior, i386) || since.touches(bit(target)) {
                    break;
                }
            }
        }
    }
    removed
}

/// Folds the target of the call at `i` that the instruction at `j` takes from
/// a register an argument needs: what was loaded is not copied, but the address
/// it is at. `since` is what the instructions between the two touch, and
/// `free` the registers whose values end with the call.
fn fold_copied_target(
    insts: &mut [Inst],
    [first, j, i]: [u32; 3],
    since: Touched,
    free: u32,
) -> u32 {
    let ends = |r: Reg| since.read & bit(r) == 0 && (since.written | free) & bit(r) != 0;
    let loaded = insts[j as usize].ops[1].reg;
    if loaded == RSP || !ends(loaded) {
        return 0;
    }
    // Finds the load of `r`, past instructions that leave it alone.
    let find = |insts: &[Inst], below: u32, r: Reg| {
        let mut between = Touched::default();
        for at in (first..below).rev().take(kReach as usize) {
            let inst = &insts[at as usize];
            if loads(inst, r) {
                let from = inst.ops[1];
                let stays = from.kind == OperandKind::Mem
                    && from.reg != RSP
                    && between.written & registers_of(&from) == 0;
                return stays.then_some((at, between));
            }
            if !between.pass(inst, false) || between.touches(bit(r)) {
                return None;
            }
        }
        None
    };
    let Some((at, between)) = find(insts, j, loaded) else {
        return 0;
    };
    let from = insts[at as usize].ops[1];
    if from.reg >= 16 || from.index != kNoReg || from.symbol != kNoId {
        return 0;
    }
    let base = from.reg;
    let mut target = insts[j as usize].ops[0].reg;
    if free & bit(RAX) != 0 && !since.touches(bit(RAX)) {
        // It has shorter instructions than the registers arguments leave.
        target = RAX;
    }
    insts[i as usize].ops[0] = Operand {
        reg: target,
        ..from
    };
    erase(&mut insts[at as usize]);
    insts[j as usize].ops = [
        Operand::make_reg(target),
        Operand::make_reg(base),
        insts[j as usize].ops[2],
    ];
    // An object's table of functions is itself loaded for the call alone.
    if (base == loaded || ends(base) && between.read & bit(base) == 0)
        && let Some((table, past)) = find(insts, at, base)
    {
        let load = insts[table as usize];
        if (past.written | between.written) & registers_of(&load.ops[1]) == 0 {
            insts[j as usize].op = load.op;
            insts[j as usize].r#type = load.r#type;
            insts[j as usize].flags = load.flags;
            insts[j as usize].ops[1] = load.ops[1];
            erase(&mut insts[table as usize]);
            return 2;
        }
    }
    1
}
