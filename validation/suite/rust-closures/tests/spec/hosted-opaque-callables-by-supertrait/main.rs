//! A value of type `impl Stage<W>` is called with the signature that `Stage`
//! has from its supertrait `Fn(W) -> W`, so the result keeps only what `W`
//! borrows. If the argument decides `W`, a `&mut` argument moves.

use std::io::Write;

struct Counted<W> {
    out: W,
    count: usize,
}

trait Stage<W>: Fn(Counted<W>) -> Counted<W> {}
impl<W, F: Fn(Counted<W>) -> Counted<W>> Stage<W> for F {}

/// The stage borrows `text`, and what it returns does not.
fn write<'a, W: Write + 'a>(text: &'a String) -> impl Stage<W> + 'a {
    move |mut to| {
        to.count += to.out.write(text.as_bytes()).unwrap_or(0);
        to
    }
}

struct Log {
    bytes: Vec<u8>,
    limit: usize,
}

impl Log {
    fn add(&mut self, text: String) -> Option<usize> {
        let out = &mut self.bytes;
        let done = write(&text)(Counted { out, count: 0 });
        drop(text);
        #[cfg(still_borrowed)]
        self.bytes.clear();
        done.out.push(b';');
        let count = done.count;
        if count > self.limit {
            self.bytes.clear();
            return None;
        }
        Some(count)
    }
}

fn push<W: Write>() -> fn(W) -> bool {
    |mut out| out.write(b"!").is_ok()
}

fn pushed(bytes: &mut Vec<u8>) -> usize {
    // A written type is no open parameter: this call borrows again.
    let first = push::<&mut Vec<u8>>()(bytes);
    let length = bytes.len() * usize::from(first);
    push()(bytes);
    #[cfg(moved)]
    bytes.clear();
    length
}

fn main() {
    let mut log = Log {
        bytes: Vec::new(),
        limit: 4,
    };
    println!("{:?}", log.add("four".to_string()));
    println!("{}", pushed(&mut log.bytes));
    println!("{}", String::from_utf8_lossy(&log.bytes));
    println!("{:?}", log.add("longer".to_string()));
    println!("{}", log.bytes.len());
}
