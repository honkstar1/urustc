//! Every Arm64 processor counts the bits of a word and the zeros on either side of
//! them, and answers 32 or 64 for a zero. So these methods need no feature, and no
//! test for a zero.

use std::hint::black_box;

#[unsafe(no_mangle)]
#[inline(never)]
fn counted(x: u64) -> [u32; 3] {
    [x.count_ones(), x.leading_zeros(), x.trailing_zeros()]
}

#[unsafe(no_mangle)]
#[inline(never)]
fn counted_in_bytes(x: u8) -> [u32; 3] {
    [x.count_ones(), x.leading_zeros(), x.trailing_zeros()]
}

#[inline(never)]
fn counted_in_both_halves(x: i128) -> [u32; 4] {
    [
        x.count_ones(),
        x.leading_zeros(),
        x.trailing_zeros(),
        x.leading_ones(),
    ]
}

fn main() {
    for x in [0, 1, 0x80, 1 << 63, u64::MAX] {
        println!("{:?} {:?}", counted(x), counted_in_bytes(x as u8));
    }
    for x in [0, 1 << 64, 1 << 63, -1, i128::MIN] {
        println!("{:?}", counted_in_both_halves(black_box(x)));
    }
}
