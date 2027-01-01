//! The switch between the process's stack and the private one.
//!
//! A suspended stack is its stack pointer: below it lie, from the top, the
//! return address, the registers a Windows x64 callee keeps, the stack's
//! bounds from the thread environment block and the floating-point control
//! words.

use std::arch::{asm, global_asm};
use std::ffi::c_void;

global_asm!(
    ".globl urc_region_switch",
    "urc_region_switch:",
    "push rbp",
    "push rbx",
    "push rdi",
    "push rsi",
    "push r12",
    "push r13",
    "push r14",
    "push r15",
    "push qword ptr gs:[0x08]",
    "push qword ptr gs:[0x10]",
    "push qword ptr gs:[0x1478]",
    "sub rsp, 176",
    "movaps [rsp + 0], xmm6",
    "movaps [rsp + 16], xmm7",
    "movaps [rsp + 32], xmm8",
    "movaps [rsp + 48], xmm9",
    "movaps [rsp + 64], xmm10",
    "movaps [rsp + 80], xmm11",
    "movaps [rsp + 96], xmm12",
    "movaps [rsp + 112], xmm13",
    "movaps [rsp + 128], xmm14",
    "movaps [rsp + 144], xmm15",
    "stmxcsr [rsp + 160]",
    "fnstcw [rsp + 164]",
    "mov [rcx], rsp",
    "mov rsp, rdx",
    "ldmxcsr [rsp + 160]",
    "fldcw [rsp + 164]",
    "movaps xmm6, [rsp + 0]",
    "movaps xmm7, [rsp + 16]",
    "movaps xmm8, [rsp + 32]",
    "movaps xmm9, [rsp + 48]",
    "movaps xmm10, [rsp + 64]",
    "movaps xmm11, [rsp + 80]",
    "movaps xmm12, [rsp + 96]",
    "movaps xmm13, [rsp + 112]",
    "movaps xmm14, [rsp + 128]",
    "movaps xmm15, [rsp + 144]",
    "add rsp, 176",
    "pop qword ptr gs:[0x1478]",
    "pop qword ptr gs:[0x10]",
    "pop qword ptr gs:[0x08]",
    "pop r15",
    "pop r14",
    "pop r13",
    "pop r12",
    "pop rsi",
    "pop rdi",
    "pop rbx",
    "pop rbp",
    "ret",
    // A new stack starts here, its argument in r12.
    ".globl urc_region_start",
    "urc_region_start:",
    "mov rcx, r12",
    "mov rax, r13",
    "xor r12d, r12d",
    "xor r13d, r13d",
    "sub rsp, 32",
    "call rax",
    "ud2",
);

unsafe extern "C" {
    fn urc_region_start();
}

unsafe extern "win64" {
    /// Stores this stack's pointer in `save` and continues on the stack
    /// `resume` was stored for.
    ///
    /// # Safety
    /// `resume` is a suspended stack that no one else resumes, and its
    /// frames are still valid.
    pub(super) fn urc_region_switch(save: *mut usize, resume: usize);
}

/// Where the saved stack limit lies from a suspended stack's pointer.
pub(super) const LIMIT_AT: usize = 184;
const CONTEXT: usize = 336;

/// Lays out a suspended stack that calls `entry(argument)` when resumed, with
/// its first frame below `start`; its stack pointer.
///
/// # Safety
/// `start` is 16-byte aligned and not above the stack's `top`, `limit` to
/// `start` is committed memory no one uses with more than [`CONTEXT`] bytes,
/// `bottom` starts its reservation, and `entry` never returns.
pub(super) unsafe fn prepare(
    start: usize,
    top: usize,
    limit: usize,
    bottom: usize,
    entry: unsafe extern "win64" fn(*mut c_void) -> !,
    argument: *mut c_void,
) -> usize {
    let mut mxcsr = 0_u32;
    let mut control = 0_u16;
    // SAFETY: both instructions only store the current control words.
    unsafe {
        asm!("stmxcsr [{m}]", "fnstcw [{c}]", m = in(reg) &raw mut mxcsr,
             c = in(reg) &raw mut control, options(nostack));
    }
    let stack = start - CONTEXT;
    // SAFETY: the caller's contract; the writes stay within `CONTEXT` bytes.
    unsafe {
        (stack as *mut u8).write_bytes(0, CONTEXT);
        ((stack + 160) as *mut u32).write(mxcsr);
        ((stack + 164) as *mut u16).write(control);
        let word = |at: usize, value: usize| ((stack + at) as *mut usize).write(value);
        word(176, bottom);
        word(LIMIT_AT, limit);
        word(192, top);
        word(216, entry as *const () as usize);
        word(224, argument as usize);
        word(264, urc_region_start as *const () as usize);
    }
    stack
}
