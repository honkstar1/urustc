//! A stack without room ends in a trap before it reaches what lies beside it, even in
//! functions that leave their frames alone.

use std::hint::black_box;
use std::mem::MaybeUninit;

#[repr(C)]
struct Part {
    at: *const u8,
    length: usize,
}

#[link(wasm_import_module = "wasi_snapshot_preview1")]
unsafe extern "C" {
    fn fd_write(file: u32, parts: *const Part, count: usize, written: *mut usize) -> u16;
}

fn say(text: &str) {
    let part = Part {
        at: text.as_ptr(),
        length: text.len(),
    };
    unsafe { fd_write(1, &part, 1, &mut 0) };
}

/// Needs 16 KiB of the stack for each level, and writes to none of them.
#[inline(never)]
fn descend(levels: u32) -> u32 {
    let room = MaybeUninit::<[u8; 16 << 10]>::uninit();
    black_box(room.as_ptr());
    if levels == 0 {
        return 0;
    }
    descend(levels - 1) + black_box(1)
}

#[unsafe(no_mangle)]
extern "C" fn _start() {
    // The stack has 1 MiB.
    say(if descend(40) == 40 { "40 levels\n" } else { "wrong\n" });
    descend(100);
    say("100 levels\n");
}

fn main() {}
