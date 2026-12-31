//! Functions that return a closure behind a trait of this crate.

use std::cell::Cell;

pub trait Editor<W>: Fn(W) -> W {}

impl<W, F: Fn(W) -> W> Editor<W> for F {}

/// Adds `suffix` to each item.
pub fn append<'s, 'w: 's>(suffix: &'s str) -> impl Editor<&'w mut Vec<String>> + 's {
    move |items| {
        for item in items.iter_mut() {
            item.push_str(suffix);
        }
        items
    }
}

/// Gives back what it gets, and counts.
pub fn counted<'s, W: 's>(calls: &'s Cell<u32>) -> impl Editor<W> + 's {
    move |value| {
        calls.set(calls.get() + 1);
        value
    }
}
