//! Lends its memory, in which no byte of the data is zero.

const SIZE: usize = 300_000;

static FULL: [u8; SIZE] = [0xff; SIZE];

#[unsafe(no_mangle)]
pub extern "C" fn full(at: usize) -> u8 {
    FULL[at]
}
