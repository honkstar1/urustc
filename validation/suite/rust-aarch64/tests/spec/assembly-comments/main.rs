//! Comments in assembly. On Arm64 a `#` stands in front of a number. Where a statement could
//! begin, it begins a comment instead, which goes on to the end of the line.

use std::arch::{asm, global_asm, naked_asm};
use std::hint::black_box;

global_asm!(
    "# The unit has comments, too: 1f \"and ' mean nothing",
    ".globl add_numbers",
    "  # one behind spaces; brk #1",
    "add_numbers: # one behind a label",
    "#add x0, x0, #100",
    "add x0, x0, x1 // # one of the other kind",
    "# 12 \"other.s\"",
    "add x0, x0, #1; # one behind a semicolon; brk #2",
    "#",
    "ret /* # one",
    "# more */",
    // A macro's lines follow the same rule once its arguments are in them.
    ".macro more register, amount",
    "# to \\register, \\amount; brk #3",
    "add \\register, \\register, \\amount",
    ".endm",
    ".globl add_ten",
    "add_ten: more x0, #10",
    "ret",
);

unsafe extern "C" {
    safe fn add_numbers(left: u64, right: u64) -> u64;
    safe fn add_ten(number: u64) -> u64;
}

/// Keeps `value` in memory up to here. The operand is in the comment alone.
fn keep<T>(value: &T) {
    unsafe {
        asm!("# {}", in(reg) value, options(readonly, preserves_flags, nostack));
    }
}

#[unsafe(naked)]
extern "C" fn halve(number: u64) -> u64 {
    naked_asm!("# of {number}", "lsr x0, x0, # 1;#", "ret", number = const 2);
}

fn twice(number: u64) -> u64 {
    let result;
    unsafe {
        asm!(
            "# {0} = {1} * 2; brk #4",
            "2: #{0}",
            "lsl {0}, {1}, #1",
            "\t# the end",
            out(reg) result,
            in(reg) number,
        );
        // It is no comment behind an instruction.
        #[cfg(behind_an_instruction)]
        asm!("nop # no operation");
        #[cfg(behind_an_operand)]
        asm!("mov {}, #5 # five", out(reg) _);
        #[cfg(before_a_comma)]
        asm!("add {0}, {0} # two, #2", inout(reg) number => _);
    }
    result
}

#[cfg(behind_a_directive)]
global_asm!(".byte 1 # one");

fn main() {
    let number = black_box(5);
    keep(&number);
    println!("{number} {} {}", add_numbers(number, 4), add_ten(number));
    println!("{} {}", halve(number), twice(number));
}
