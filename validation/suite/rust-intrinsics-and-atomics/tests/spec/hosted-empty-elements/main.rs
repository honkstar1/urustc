//! Elements without a size: however many a fill or a copy is asked for, it
//! touches no byte. The pointers must still be aligned.

use std::ptr;

const FILLED: () = {
    let mut unit = ();
    unsafe { ptr::write_bytes(&raw mut unit, 255, usize::MAX) };
    unit
};

const COPIED: [[u8; 0]; 2] = {
    let from = [[]; 2];
    let mut to: [[u8; 0]; 2] = [[]; 2];
    unsafe { ptr::copy_nonoverlapping(from.as_ptr(), to.as_mut_ptr(), usize::MAX) };
    to
};

const MOVED: u8 = {
    let mut row: [[u16; 0]; 2] = [[]; 2];
    let first = row.as_mut_ptr();
    unsafe { ptr::copy(first, first.add(1), usize::MAX / 2) };
    row.len() as u8
};

const LEN: usize = {
    let mut unit = ();
    unsafe { (&raw mut unit).write_bytes(1, usize::MAX) };
    3
};

fn fill<T>(at: &mut T, count: usize) {
    unsafe { ptr::write_bytes(at, 0, count) };
}

fn main() {
    let all: [u8; LEN] = [MOVED; LEN];
    fill(&mut (), std::hint::black_box(usize::MAX));
    println!("{FILLED:?} {COPIED:?} {all:?}");
}
