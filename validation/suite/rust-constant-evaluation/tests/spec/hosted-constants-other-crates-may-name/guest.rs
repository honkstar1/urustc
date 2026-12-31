//! Classes that another crate describes.

use std::ffi::CStr;

pub trait Class {
    const TEXT: &'static CStr;
    const DOC: &'static str;
}

/// The signature in front of a class's text.
pub const fn pieces<C: Class>() -> [&'static [u8]; 3] {
    [b"class ", C::TEXT.to_bytes(), b"."]
}

pub const fn total(pieces: &[&[u8]]) -> usize {
    let mut total = 0;
    let mut i = 0;
    while i < pieces.len() {
        total += pieces[i].len();
        i += 1;
    }
    total
}

pub const fn join<const N: usize>(pieces: &[&[u8]]) -> [u8; N] {
    let mut out = [0; N];
    let mut at = 0;
    let mut i = 0;
    while i < pieces.len() {
        let mut j = 0;
        while j < pieces[i].len() {
            out[at] = pieces[i][j];
            at += 1;
            j += 1;
        }
        i += 1;
    }
    out
}

pub const fn text(bytes: &'static [u8]) -> &'static str {
    match std::str::from_utf8(bytes) {
        Ok(text) => text,
        Err(_) => panic!("no text"),
    }
}

/// How long the documentation is.
pub const fn documented<C: Class>() -> usize {
    C::DOC.len()
}
