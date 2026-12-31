//! `fn(&str)` and `fn(&'static str)` are two types, also as the items of a
//! hidden iterator. A generic function that is compiled for the iterator
//! chooses implementations by that item, so the hidden type keeps the
//! lifetimes that the pointer's own binder declares.
#![allow(coherence_leak_check)]

use std::iter::once;

type Measure = fn(&str) -> usize;
type Named = fn(&'static str) -> usize;

trait Check {
    fn run(self, text: &str) -> String;
}

impl Check for Measure {
    fn run(self, text: &str) -> String {
        format!("{text}: {}", self(text))
    }
}

/// It takes names only, not `text`.
impl Check for Named {
    fn run(self, _: &str) -> String {
        format!("name: {}", self("name"))
    }
}

impl<C: Check> Check for (u8, C) {
    fn run(self, text: &str) -> String {
        format!("{}. {}", self.0, self.1.run(text))
    }
}

fn run_all<I: Iterator<Item: Check>>(checks: I, text: &str) {
    for check in checks {
        println!("{}", check.run(text));
    }
}

fn words(text: &str) -> usize {
    text.split(' ').count()
}

fn measures() -> impl Iterator<Item = Measure> {
    once(str::len as Measure).chain(once(words as Measure))
}

fn named() -> impl Iterator<Item = Named> {
    once(str::len as Named)
}

trait Suite {
    fn numbered(&self) -> impl Iterator<Item = (u8, Measure)>;
}

impl Suite for u8 {
    fn numbered(&self) -> impl Iterator<Item = (u8, Measure)> {
        (*self..).zip(measures())
    }
}

fn run_suite<S: Suite>(suite: S, text: &str) {
    run_all(suite.numbered(), text);
}

fn main() {
    run_all(measures(), "one two three");
    run_all(named(), "one two three");
    run_suite(1, "four five");
}
