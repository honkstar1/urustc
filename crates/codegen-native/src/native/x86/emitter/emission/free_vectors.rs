//! Finds registers for the emitter's own vector work among those that hold
//! nothing at that place, so that a function of Windows' convention needn't
//! save `xmm14` and `xmm15` for its caller.
use super::caller_vectors::{calls_other_convention, leaves_scratch_vectors};
use super::*;
use crate::frame_layout_h::FrameObject;
use crate::lowir_types_h::{VectorOp, VectorShape, shape_of};
use crate::mir_h::MF_COPY_DYNAMIC;

/// `xmm0` to `xmm5`, which no caller relies on, by their distance from `xmm0`.
const kFree: u32 = 0x3f;
const kScratch: u32 = 1 << XMM14 | 1 << XMM15;
/// More rounds than this over a function's blocks aren't worth it.
const kSweeps: u32 = 8;

/// What an instruction does with `xmm0` to `xmm5`.
#[derive(Clone, Copy, Default)]
struct Effect {
    /// Those it reads.
    read: u32,
    /// Those that hold something else afterwards, whatever they held before.
    written: u32,
    /// Those of `xmm14` and `xmm15` that it names, and the one that it defines.
    scratch: [bool; 2],
    defined: [bool; 2],
}

fn vector(op: &Operand) -> Option<Reg> {
    (op.kind == OperandKind::Reg && is_xmm(op.reg)).then_some(op.reg)
}

/// The effect of `inst`, or none if it isn't known.
fn effect_of(inst: &Inst) -> Option<Effect> {
    let mut effect = Effect::default();
    let arguments = (inst.aux >> XMM0) & 0xff;
    let mut defines = false;
    match inst.opcode() {
        Op::Nop => return Some(effect),
        Op::Call => {
            effect.read = arguments;
            effect.written = kFree;
        }
        Op::TailJump => effect.read = arguments,
        Op::Ret | Op::FRet => effect.read = 3,
        Op::FMov | Op::FAdd | Op::FSub | Op::FMul | Op::FDiv | Op::FNeg | Op::FAbs => {
            defines = true;
        }
        Op::Convert => {
            if inst.r#type == TypeKind::I128 || inst.type2 == TypeKind::I128 {
                return None;
            }
            defines = true;
        }
        Op::Vector => match shape_of(VectorOp(inst.sub)) {
            VectorShape::Fused => {}
            VectorShape::Blend => effect.read = 1,
            _ => defines = true,
        },
        Op::CopyBytes | Op::ZeroBytes | Op::FCmp | Op::FSetcc | Op::Landing | Op::EhSelect => {}
        _ if leaves_scratch_vectors(inst) => {}
        _ => return None,
    }
    for (k, op) in inst.ops[..usize::from(inst.nops).min(3)].iter().enumerate() {
        let Some(reg) = vector(op) else { continue };
        let defined = defines && k == 0;
        if reg >= XMM14 {
            let which = usize::from(reg - XMM14);
            if which > 1 {
                return None;
            }
            effect.scratch[which] = true;
            effect.defined[which] |= defined;
        } else if defined {
            effect.written |= 1 << (reg - XMM0);
        } else {
            effect.read |= 1 << (reg - XMM0);
        }
    }
    for (which, whole) in effect.defined.iter_mut().enumerate() {
        // (Read and then defined: what came before counts as well.)
        let named = inst.ops[1..usize::from(inst.nops).clamp(1, 3)].iter();
        let mut reads = named.filter_map(vector);
        *whole &= !reads.any(|reg| usize::from(reg - XMM0) == which + 14);
    }
    Some(effect)
}

/// Whether the emitter takes registers of its own for `inst`, and how many.
fn wanted(inst: &Inst) -> u32 {
    let scalar = matches!(inst.r#type, TypeKind::F32 | TypeKind::F64);
    match inst.opcode() {
        Op::Nop | Op::Call | Op::TailJump => 0,
        Op::CopyBytes | Op::ZeroBytes => u32::from(inst.flags & MF_COPY_DYNAMIC.0 == 0),
        Op::Convert => 2,
        Op::FNeg | Op::FAbs if scalar => 0,
        // (The result takes the place of what is subtracted or divided by.)
        Op::FSub | Op::FDiv if scalar => {
            let [result, first, second] = [0, 1, 2].map(|k| vector(&inst.ops[k]));
            u32::from(result == second && result != first)
        }
        _ => u32::from(!leaves_scratch_vectors(inst)),
    }
}

/// The registers that are needed before the block `b`, given `live_in`.
/// `visit` sees each instruction with what is needed after it.
fn walk_block(
    function: &Function,
    b: usize,
    live_in: &[u32],
    mut visit: impl FnMut(usize, &Inst, &Effect, u32) -> Option<()>,
) -> Option<u32> {
    let entry = |block: u32| live_in.get(block as usize).copied().unwrap_or(0);
    let block = &function.blocks[b];
    // (An ending that goes elsewhere replaces this.)
    let mut live = entry(b as u32 + 1);
    for at in (block.first as usize..(block.first + block.count) as usize).rev() {
        let inst = &function.insts[at];
        let effect = effect_of(inst)?;
        match inst.opcode() {
            Op::Jmp if inst.ops[0].kind == OperandKind::Label => live = entry(inst.ops[0].symbol),
            Op::Jcc if inst.ops[0].kind == OperandKind::Label => live |= entry(inst.ops[0].symbol),
            Op::Jmp | Op::Jcc => return None,
            Op::JumpTable => {
                let targets = inst.aux as usize..(inst.aux + inst.aux2) as usize;
                let targets = function.jump_targets.get(targets)?;
                live = targets.iter().fold(0, |live, &target| live | entry(target));
            }
            Op::Ret | Op::FRet | Op::TailJump | Op::Trap => live = 0,
            _ => {}
        }
        visit(at, inst, &effect, live)?;
        live = live & !effect.written | effect.read & kFree;
    }
    Some(live)
}

enum Change {
    /// The instruction takes these for itself.
    Take(usize, [Reg; 2]),
    /// A use of `xmm14` or `xmm15` from a definition to the last one.
    Rename([usize; 2], Reg, Reg),
}

/// A stretch of instructions that uses `xmm14` or `xmm15`.
#[derive(Clone, Copy)]
struct Stretch {
    last: usize,
    /// The registers that hold something in it.
    busy: u32,
}

fn highest(free: u32) -> Option<Reg> {
    let free = free & kFree;
    (free != 0).then(|| XMM0 + (31 - free.leading_zeros()) as Reg)
}

/// What takes the place of `xmm14` and `xmm15` throughout `function`.
fn plan(function: &Function) -> Option<Vec<Change>> {
    let mut live_in = Vec::new();
    vector::resize(&mut live_in, function.blocks.len(), 0u32).ok()?;
    let mut changed = true;
    let mut sweeps = 0;
    while changed {
        if sweeps == kSweeps {
            return None;
        }
        sweeps += 1;
        changed = false;
        for b in (0..function.blocks.len()).rev() {
            let live = walk_block(function, b, &live_in, |_, _, _, _| Some(()))?;
            changed |= live != live_in[b];
            live_in[b] = live;
        }
    }
    let mut changes = Vec::new();
    for b in 0..function.blocks.len() {
        let mut open: [Option<Stretch>; 2] = [None; 2];
        walk_block(function, b, &live_in, |at, inst, effect, live| {
            let mut busy = live | effect.read | effect.written;
            let wanted = wanted(inst);
            if wanted != 0 {
                let first = highest(!busy)?;
                busy |= 1 << (first - XMM0);
                let second = if wanted == 2 { highest(!busy)? } else { first };
                busy |= 1 << (second - XMM0);
                vector::push(&mut changes, Change::Take(at, [second, first])).ok()?;
            }
            for (which, stretch) in open.iter_mut().enumerate() {
                if effect.scratch[which] && stretch.is_none() {
                    *stretch = Some(Stretch { last: at, busy });
                }
                if let Some(stretch) = stretch {
                    stretch.busy |= busy;
                }
            }
            for which in 0..2 {
                let Some(stretch) = open[which] else { continue };
                if !effect.defined[which] {
                    continue;
                }
                let reg = highest(!stretch.busy)?;
                let from = XMM14 + which as Reg;
                vector::push(&mut changes, Change::Rename([at, stretch.last], from, reg)).ok()?;
                open[which] = None;
                if let Some(other) = &mut open[1 - which] {
                    other.busy |= 1 << (reg - XMM0);
                }
            }
            Some(())
        })?;
        if open.iter().any(Option::is_some) {
            return None;
        }
    }
    Some(changes)
}

/// Gives each instruction of `function` that needs `xmm14` or `xmm15`
/// registers that are free there, if all of them find some, and then saves the
/// two no more. `objects` has the part of the frame for that.
pub(crate) fn use_free_vectors(
    function: &mut Function,
    target: Target,
    objects: &mut Vec<FrameObject>,
) {
    if function.saved_vectors & kScratch == 0
        || !function.assembly.is_null()
        || calls_other_convention(function, target)
    {
        return;
    }
    let Some(changes) = plan(function) else {
        return;
    };
    for change in changes {
        match change {
            Change::Take(at, [fourteen, fifteen]) => {
                let pair = (fourteen - XMM0 + 1) << 4 | (fifteen - XMM0 + 1);
                function.insts[at].detail = pair;
            }
            Change::Rename([first, last], from, to) => {
                for inst in &mut function.insts[first..=last] {
                    let count = usize::from(inst.nops).min(3);
                    for op in &mut inst.ops[..count] {
                        if op.kind == OperandKind::Reg && op.reg == from {
                            op.reg = to;
                        }
                    }
                }
            }
        }
    }
    function.saved_vectors &= !kScratch;
    let bytes = 16 * function.saved_vectors.count_ones();
    let area = function.vector_saves;
    if let Some(k) = objects.iter().position(|object| object.offset == area) {
        match bytes {
            0 => drop(objects.remove(k)),
            _ => objects[k].bytes = bytes,
        }
    }
}
