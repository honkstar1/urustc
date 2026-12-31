//! `LEN` is a constant argument within `DOC`, which another crate's generic
//! code may name. To evaluate `LEN`, `DOC` is not needed.

extern crate guest;

use guest::{Class, documented, join, pieces, text, total};
use std::ffi::CStr;

struct Point;

impl Class for Point {
    const TEXT: &'static CStr = c"Point";
    const DOC: &'static str = {
        const PIECES: &[&[u8]] = &pieces::<Point>();
        const LEN: usize = total(PIECES);
        const BYTES: &[u8] = &join::<LEN>(PIECES);
        text(BYTES)
    };
}

/// Two of them, each of which the other crate may name.
struct Line;

impl Class for Line {
    const TEXT: &'static CStr = Point::TEXT;
    const DOC: &'static str = {
        const PIECES: &[&[u8]] = &[b"from ", Point::TEXT.to_bytes(), b" to ", b"itself"];
        const LEN: usize = total(PIECES);
        const BYTES: &[u8] = &join::<LEN>(PIECES);
        text(BYTES)
    };
}

// This one does need itself.
#[cfg(cycle)]
struct Loop;

#[cfg(cycle)]
impl Class for Loop {
    const TEXT: &'static CStr = c"Loop";
    const DOC: &'static str = {
        const BYTES: &[u8] = &[b'x'; documented::<Loop>()];
        text(BYTES)
    };
}

fn main() {
    println!("{}\n{}", Point::DOC, Line::DOC);
    let lengths = [0u8; documented::<Point>() + documented::<Line>()];
    println!("{}", lengths.len());
}
