//! Large objects that are passed and returned by value. A function keeps no
//! pointer to an argument or a result of its own, so their places in the caller's
//! frame are free once they are not read any more.
use std::hint::black_box;

const WORDS: usize = 512;

#[derive(Clone, Copy)]
#[repr(C, align(64))]
struct Page {
    words: [u64; WORDS],
}

#[unsafe(no_mangle)]
#[inline(never)]
fn page(seed: u64) -> Page {
    let mut words = [0; WORDS];
    for (at, word) in words.iter_mut().enumerate() {
        *word = seed + at as u64;
    }
    Page { words }
}

/// Writes its result while it still reads the arguments.
#[inline(never)]
fn mixed(one: Page, other: Page) -> Page {
    let mut to = Page { words: [0; WORDS] };
    for (at, word) in to.words.iter_mut().enumerate() {
        *word = one.words[WORDS - 1 - at] * 2 + other.words[at];
    }
    to
}

/// The argument is the callee's, which may write to it.
#[unsafe(no_mangle)]
#[inline(never)]
fn used_up(mut page: Page) -> u64 {
    let sum = page.words.iter().sum::<u64>();
    page.words = [0; WORDS];
    black_box(&mut page);
    sum
}

#[inline(never)]
fn one_after_another(seed: u64) -> u64 {
    let mut sum = used_up(page(seed));
    sum += used_up(page(seed + 1));
    sum += used_up(mixed(page(seed + 2), page(seed + 3)));
    let again = page(seed + 4);
    sum += used_up(again) * 3;
    // It was copied, so it is still what it was.
    sum += used_up(again);
    sum
}

fn main() {
    println!("{}", one_after_another(black_box(10)));
}
