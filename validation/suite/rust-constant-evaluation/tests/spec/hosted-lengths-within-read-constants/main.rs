//! `SHARED` gets the bytes of a text through a pointer, which the evaluator with
//! allocations has to read. The lengths in its types are constants of their
//! own, known by then.

/// A text that has its length in front of it.
#[repr(C)]
struct Shared<T: ?Sized> {
    length: usize,
    counted: bool,
    data: T,
}

impl<T> Shared<T> {
    const COUNTED: bool = false;

    const fn length(length: usize) -> Option<usize> {
        if length < 1 << 20 {
            Some(length << 1)
        } else {
            None
        }
    }
}

macro_rules! shared {
    ($text:expr) => {{
        const TEXT: &str = $text;
        const SHARED: &Shared<[u8; TEXT.len()]> = &Shared {
            length: match Shared::<[u8; TEXT.len()]>::length(TEXT.len()) {
                Some(length) => length,
                None => panic!("too long"),
            },
            counted: Shared::<[u8; TEXT.len()]>::COUNTED,
            // SAFETY: the text has as many bytes as the array.
            data: unsafe { *TEXT.as_ptr().cast::<[u8; TEXT.len()]>() },
        };
        const UNSIZED: &Shared<[u8]> = SHARED;
        UNSIZED
    }};
}

const fn without_first(text: &str) -> &str {
    text.split_at(1).1
}

/// A length in a type may call only what a constant may.
fn run_time() -> usize {
    3
}

#[cfg(run_time)]
const LENGTH: usize = Shared::<[u8; run_time()]>::COUNTED as usize;

fn show(shared: &Shared<[u8]>) {
    let text = String::from_utf8_lossy(&shared.data);
    println!("{} {} {text}", shared.length >> 1, shared.counted);
}

fn main() {
    show(shared!("Missing"));
    show(shared!(without_first("Missing")));
    println!("{}", run_time());
}
