//! The value of a static can be a text of some megabytes, as the files that
//! `include_bytes!` reads are. An evaluation that records a write for each
//! byte meets its limit there.

/// Sixteen times the text, four times over: 65536 copies.
macro_rules! long {
    ($text:literal) => { long!(@ [1 1 1 1] $text) };
    (@ [] $text:literal) => { $text };
    (@ [1 $($rest:tt)*] $text:literal) => {
        concat!(
            long!(@ [$($rest)*] $text), long!(@ [$($rest)*] $text),
            long!(@ [$($rest)*] $text), long!(@ [$($rest)*] $text),
            long!(@ [$($rest)*] $text), long!(@ [$($rest)*] $text),
            long!(@ [$($rest)*] $text), long!(@ [$($rest)*] $text),
            long!(@ [$($rest)*] $text), long!(@ [$($rest)*] $text),
            long!(@ [$($rest)*] $text), long!(@ [$($rest)*] $text),
            long!(@ [$($rest)*] $text), long!(@ [$($rest)*] $text),
            long!(@ [$($rest)*] $text), long!(@ [$($rest)*] $text),
        )
    };
}

const LINE: &str =
    "0123456789 abcdefghijklmnopqrstuvwxyz ABCDEFGHIJKLMNOPQRSTUVWXYZ.,;:!?+-*/ 0123";
const TEXT: &str =
    long!("0123456789 abcdefghijklmnopqrstuvwxyz ABCDEFGHIJKLMNOPQRSTUVWXYZ.,;:!?+-*/ 0123");
const LEN: usize = TEXT.len();

#[repr(C, align(16))]
struct Aligned<T: ?Sized>(T);

static ALIGNED: &Aligned<[u8]> = &Aligned::<[u8; LEN]>(*TEXT.as_bytes().first_chunk().unwrap());

/// The text need not start at a multiple of eight or end at one.
static BESIDE: (u8, [u8; LEN - 3], u16) = (7, *TEXT.as_bytes().first_chunk().unwrap(), 9);

/// Constants can read single bytes of it.
const SOME: [u8; 3] = {
    let bytes = TEXT.as_bytes();
    [bytes[11], bytes[LEN / 2 + 1], bytes[LEN - 2]]
};

fn main() {
    println!("{} {}", LEN / LINE.len(), LEN % LINE.len());
    println!(
        "{}",
        ALIGNED
            .0
            .chunks(LINE.len())
            .all(|line| line == LINE.as_bytes())
    );
    println!("{}", TEXT.as_bytes().starts_with(&BESIDE.1));
    println!("{} {} {:?}", BESIDE.0, BESIDE.2, SOME.map(char::from));
}
