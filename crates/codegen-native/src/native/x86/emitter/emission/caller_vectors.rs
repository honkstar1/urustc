//! Which vector registers a function of Windows' convention saves for its caller.
use super::*;

/// `xmm6` to `xmm15`, which a function of Windows' convention preserves.
pub(crate) const kWin64PreservedVectors: u32 = !0 << XMM6;

/// Whether `function` may run code of a convention that preserves fewer
/// registers than Windows' does. Elsewhere than on Windows, every function
/// that calls out may.
pub(crate) fn calls_other_convention(function: &Function, target: Target) -> bool {
    if !is_windows(target) {
        return calls_out(function, target);
    }
    function.calls_other_convention
        || function.insts.iter().any(|inst| match inst.opcode() {
            Op::EhCatch | Op::Resume | Op::Throw => true,
            // An unwinding call of inline assembly's; other code that it
            // runs names what it changes among its clobbers.
            Op::Asm => inst.sub & kAsmCalls != 0,
            _ => false,
        })
}

/// Decides, once the instructions of a function of Windows' convention stand,
/// which of its caller's vector registers it saves, and which two registers
/// serve the emitter.
///
/// Those two are `xmm14` and `xmm15`, which the caller would have to get back,
/// so two of `xmm2` to `xmm5` that nothing names stand in for them where there
/// are any. Later passes spread registers that are named already and no others.
pub(crate) fn keep_caller_vectors(function: &mut Function, target: Target) {
    if calls_other_convention(function, target) {
        function.saved_vectors = kWin64PreservedVectors;
        return;
    }
    let mut used = 0;
    let (mut blocks, mut scratch) = (false, false);
    for inst in &function.insts {
        for op in &inst.ops[..usize::from(inst.nops).min(3)] {
            match op.kind {
                OperandKind::Reg if op.reg < 32 => used |= 1u32 << op.reg,
                OperandKind::Mem if op.index < 32 => used |= 1u32 << op.index,
                _ => {}
            }
        }
        match inst.opcode() {
            Op::Call | Op::TailJump | Op::IndirectJump => used |= inst.aux,
            Op::CopyBytes | Op::ZeroBytes => blocks = true,
            Op::Asm => used |= inst.aux2,
            _ => scratch |= !leaves_scratch_vectors(inst),
        }
    }
    if function.assembly.is_null() {
        let mut free = (XMM2..=XMM5).rev().filter(|reg| used & 1 << reg == 0);
        // The emitter takes `xmm15` first, and for a block if no other is left.
        let [fourteen, fifteen] = &mut function.scratch_vectors;
        *fifteen = free.next().unwrap_or(XMM15);
        *fourteen = free.next().unwrap_or(XMM14);
    }
    let [fourteen, fifteen] = function.scratch_vectors;
    let explicit = 1 << XMM14 | 1 << XMM15;
    if function.assembly.is_null() && used & explicit != 0 {
        // These take the chosen registers' names.
        used &= !explicit;
        scratch = true;
    }
    if scratch {
        used |= 1 << fourteen | 1 << fifteen;
    }
    if blocks {
        used |= 1 << fifteen;
    }
    function.saved_vectors = used & kWin64PreservedVectors;
}

/// Gives the explicit uses of `xmm14` and `xmm15` the registers that
/// [`keep_caller_vectors`] chose, after the passes that know the two by number.
pub(crate) fn name_scratch_vectors(function: &mut Function) {
    let names = function.scratch_vectors;
    if names == [XMM14, XMM15] {
        return;
    }
    for inst in &mut function.insts {
        for op in &mut inst.ops[..usize::from(inst.nops).min(3)] {
            let reg = match op.kind {
                OperandKind::Reg => &mut op.reg,
                OperandKind::Mem => &mut op.index,
                _ => continue,
            };
            if (XMM14..=XMM15).contains(reg) {
                *reg = names[usize::from(*reg - XMM14)];
            }
        }
    }
}

/// Whether `inst` is emitted without the emitter's two vector registers, besides
/// those that use none at all.
pub(super) fn leaves_scratch_vectors(inst: &Inst) -> bool {
    match inst.opcode() {
        // `float_move` and `wide_move` go straight or through a general register.
        Op::FMov => true,
        // `float_arith` needs no third one for these two.
        Op::FAdd | Op::FMul => matches!(inst.r#type, TypeKind::F32 | TypeKind::F64),
        // The value goes straight to `xmm0`.
        Op::FRet => matches!(inst.r#type, TypeKind::F32 | TypeKind::F64),
        // Pads and their choice use general ones.
        Op::Landing | Op::EhSelect => true,
        _ => general_instruction(inst),
    }
}

/// Whether `inst` uses nothing but general registers and memory.
fn general_instruction(inst: &Inst) -> bool {
    let general = |kind: TypeKind| {
        !sse_value(kind) && !matches!(kind, TypeKind::I128 | TypeKind::F80 | TypeKind::Obj)
    };
    let known = matches!(
        inst.opcode(),
        Op::Mov
            | Op::Load
            | Op::Store
            | Op::Lea
            | Op::Add
            | Op::Sub
            | Op::And
            | Op::Or
            | Op::Xor
            | Op::Imul
            | Op::Neg
            | Op::Not
            | Op::Adc
            | Op::Sbb
            | Op::Bswap
            | Op::Bsf
            | Op::Bsr
            | Op::Popcnt
            | Op::Cqo
            | Op::Idiv
            | Op::Div
            | Op::MulWide
            | Op::ImulWide
            | Op::LockXadd
            | Op::LockAdd
            | Op::Xchg
            | Op::LockCmpxchg
            | Op::Mfence
            | Op::Trap
            | Op::Bare
            | Op::Asm
            | Op::Shl
            | Op::Shr
            | Op::Sar
            | Op::Rol
            | Op::Ror
            | Op::Setcc
            | Op::Cmov
            | Op::Movzx
            | Op::Sext
            | Op::Zext
            | Op::Cmp
            | Op::Test
            | Op::Bt
            | Op::Nop
            | Op::Jcc
            | Op::Jmp
            | Op::JumpTable
            | Op::Prologue
            | Op::Ret
    );
    known && general(inst.r#type) && general(inst.type2)
}
