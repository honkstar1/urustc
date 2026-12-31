//! A large object that is passed by value is free after the call. What a landing
//! pad of the call reads is not, although the instruction behind the call does not
//! read it.
use std::hint::black_box;
use std::mem::forget;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::ptr::write;
use std::sync::atomic::{AtomicU64, Ordering};

const WORDS: usize = 512;

#[inline(never)]
fn counted(seed: u64) -> [u64; WORDS] {
    let mut words = [0; WORDS];
    for (at, word) in words.iter_mut().enumerate() {
        *word = seed + at as u64;
    }
    words
}

static DROPS: AtomicU64 = AtomicU64::new(0);

/// Its drop reads it where it lies.
struct Held {
    words: [u64; WORDS],
}

impl Drop for Held {
    fn drop(&mut self) {
        let seen = self.words[0] * 1000 + self.words[WORDS - 1];
        DROPS.fetch_add(seen, Ordering::Relaxed);
    }
}

#[inline(never)]
fn held(seed: u64) -> Held {
    let mut words = [seed; WORDS];
    words[WORDS - 1] = seed + 1;
    Held { words }
}

#[inline(never)]
fn checked(words: [u64; WORDS], limit: u64) -> u64 {
    assert!(words[0] < limit, "too large");
    words[WORDS - 1]
}

/// `kept` is overwritten without a drop. So its first value is only read by the
/// landing pad of the first call, while that call's argument is in the frame.
#[inline(never)]
fn left_behind(seed: u64, limit: u64) -> u64 {
    let mut kept = held(seed);
    let first = checked(counted(seed), limit);
    unsafe { write(&raw mut kept, held(seed + 1)) };
    let second = checked(counted(seed + 5), limit);
    forget(kept);
    first + second
}

fn main() {
    for limit in [100, 24, 10] {
        let result = catch_unwind(AssertUnwindSafe(|| left_behind(black_box(20), limit)));
        println!(
            "{limit}: {:?}, dropped {}",
            result.ok(),
            DROPS.swap(0, Ordering::Relaxed)
        );
    }
}
