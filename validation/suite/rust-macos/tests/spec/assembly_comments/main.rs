//! Comments in assembly for Macs. On Arm64 a `;` begins one wherever it stands, and a `#` where a
//! statement could begin. Both go on to the end of the line, also past `%%`.

use std::arch::{asm, global_asm};

#[cfg(target_arch = "aarch64")]
global_asm!(
    "# A \" or a ' or a /* means nothing here",
    "; nor \" does ' here /*",
    ".globl _add_numbers",
    "  # one behind spaces %% brk #1",
    "_add_numbers: # one behind a label",
    "add x0, x0, x1 %% # one behind two percent signs %% brk #2",
    "#",
    "ret ; # the end",
    // A character is a number, and no comment begins in it.
    ".globl _characters",
    "_characters: mov x0, #';' %% add x0, x0, #'\"' ; \" one",
    "ret",
);

#[cfg(target_arch = "x86_64")]
global_asm!(
    "# A \" or a ' or a /* means nothing here",
    ".globl _add_numbers",
    "_add_numbers: # one behind a label; ud2",
    "lea rax, [rdi + rsi] # one behind an instruction; ud2",
    "ret ## the end",
    ".globl _characters",
    "_characters: mov eax, ';'; add eax, '\"' # \" one",
    "ret",
);

unsafe extern "C" {
    safe fn add_numbers(left: u64, right: u64) -> u64;
    safe fn characters() -> u64;
}

fn twice(number: u64) -> u64 {
    let result;
    unsafe {
        #[cfg(target_arch = "aarch64")]
        asm!("# {0} %% brk #3", "add {0}, {1}, {1} %% # {1}", out(reg) result, in(reg) number);
        #[cfg(target_arch = "x86_64")]
        asm!("# {0}; ud2", "lea {0}, [{1} + {1}]; # {1}", out(reg) result, in(reg) number);
        #[cfg(all(behind_an_instruction, target_arch = "aarch64"))]
        asm!("nop # no operation");
        #[cfg(all(behind_an_instruction, target_arch = "x86_64"))]
        asm!("nop ! no operation");
    }
    result
}

fn main() {
    println!("{} {} {}", add_numbers(5, 4), characters(), twice(21));
}
