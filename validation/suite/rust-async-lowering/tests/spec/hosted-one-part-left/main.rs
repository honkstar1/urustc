//! Once a test has shown that one field holds nothing, only the other one is left to destroy. The
//! frame of a future moves the fields behind it, so the plan needs new offsets once the frame is
//! known. Each remaining part has to keep its own.

#![allow(dead_code)]

use std::cell::RefCell;
use std::future::{Future, ready};
use std::pin::pin;
use std::task::{Context, Poll, Waker};

thread_local! {
    static DROPPED: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) };
}

struct Loud(u32);

impl Drop for Loud {
    fn drop(&mut self) {
        DROPPED.with_borrow_mut(|dropped| dropped.push(self.0));
    }
}

async fn later(number: u32) -> u32 {
    let held = Loud(number);
    ready(()).await;
    held.0
}

/// No future is in this one. It shares the unit with one.
struct Plain {
    first: Option<Loud>,
    between: [u64; 3],
    last: Loud,
}

enum Choice {
    Both(Option<Loud>, u64, Loud),
    Neither,
}

struct Waiting<F> {
    first: Option<Loud>,
    future: F,
    last: Loud,
}

fn plain(value: Plain) -> u64 {
    if let None = value.first {
        return value.between[0];
    }
    value.between[1]
}

fn choice(value: Choice) -> bool {
    if let Choice::Both(None, ..) = value {
        return true;
    }
    false
}

fn waiting<F: Future>(value: Waiting<F>) -> bool {
    if let None = value.first {
        return true;
    }
    false
}

fn taken<F: Future>(value: Waiting<F>, take: bool) {
    if take {
        drop(value.first);
    }
}

/// Drops the last field early, and the future with the first one at the end.
fn without_last<F: Future>(value: Waiting<F>) {
    drop(value.last);
}

fn show(name: &str, result: impl std::fmt::Debug) {
    println!("{name}: {result:?} {:?}", DROPPED.take());
}

fn main() {
    let mut future = pin!(later(5));
    let polled = future
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()));
    show("later", matches!(polled, Poll::Ready(5)));
    for some in [false, true] {
        let first = || some.then(|| Loud(1));
        let last = Loud(2);
        show(
            "plain",
            plain(Plain {
                first: first(),
                between: [7, 8, 9],
                last,
            }),
        );
        show("choice", choice(Choice::Both(first(), 3, Loud(2))));
        let held = || Waiting {
            first: first(),
            future: later(4),
            last: Loud(2),
        };
        show("waiting", waiting(held()));
        show("taken", taken(held(), true));
        show("not taken", taken(held(), false));
        show("without last", without_last(held()));
    }
    show("neither", choice(Choice::Neither));
}
