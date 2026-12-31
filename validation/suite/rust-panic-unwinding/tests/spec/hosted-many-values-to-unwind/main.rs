//! Each of these 3,000 calls can panic, and then drops what the calls before it
//! gave. Visit the blocks of that cleanup after all the calls that lead there:
//! if each call goes through it anew, this function takes millions of visits.

use std::cell::Cell;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};

struct Token<'a>(&'a Cell<u32>);

impl Drop for Token<'_> {
    fn drop(&mut self) {
        self.0.set(self.0.get() - 1);
    }
}

fn take(count: &Cell<u32>, limit: u32) -> Token<'_> {
    if count.get() == limit {
        resume_unwind(Box::new(limit));
    }
    count.set(count.get() + 1);
    Token(count)
}

macro_rules! ten {
    ($step:ident($($arg:expr),*)) => {
        $step!($($arg),*);
        $step!($($arg),*);
        $step!($($arg),*);
        $step!($($arg),*);
        $step!($($arg),*);
        $step!($($arg),*);
        $step!($($arg),*);
        $step!($($arg),*);
        $step!($($arg),*);
        $step!($($arg),*);
    };
}

macro_rules! one {
    ($count:expr, $limit:expr) => {
        let (_a, _b, _c, _d) = (1, 2, 3, 4);
        let _token = take($count, $limit);
    };
}

macro_rules! tens {
    ($count:expr, $limit:expr) => {
        ten!(one($count, $limit));
    };
}

macro_rules! hundreds {
    ($count:expr, $limit:expr) => {
        ten!(tens($count, $limit));
    };
}

macro_rules! thousands {
    ($count:expr, $limit:expr) => {
        ten!(hundreds($count, $limit));
    };
}

fn take_all(count: &Cell<u32>, limit: u32) -> u32 {
    thousands!(count, limit);
    thousands!(count, limit);
    thousands!(count, limit);
    count.get()
}

fn main() {
    let count = Cell::new(0);
    println!("{} {}", take_all(&count, 4000), count.get());

    let failed = catch_unwind(AssertUnwindSafe(|| take_all(&count, 2500)));
    let limit = failed.unwrap_err().downcast::<u32>().unwrap();
    println!("{limit} {}", count.get());
}
