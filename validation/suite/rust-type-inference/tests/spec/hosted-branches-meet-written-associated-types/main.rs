//! `let rule: <u8 as Table>::Rule = if .. { .. } else { .. };` expects of both
//! branches the type that `Rule` stands for. Each of them coerces to it, and
//! what one branch leaves open is known before the other one is checked.

use std::marker::PhantomData;

trait Table {
    type Rule;
    type Keys;
    type Stage;
}

impl Table for u8 {
    type Rule = Box<dyn Fn(&str) -> usize>;
    type Keys = &'static [u8];
    type Stage = Stage<Start>;
}

struct Start;

struct Stage<T>(u32, PhantomData<T>);

/// The stage that follows the one of type `Self`.
trait Then {
    type Next: Count;
    fn then(from: PhantomData<Self>) -> Self::Next;
}

trait Count {
    fn count(&self) -> u32;
}

impl<T> Count for Stage<T> {
    fn count(&self) -> u32 {
        self.0
    }
}

impl Then for Stage<Start> {
    type Next = Stage<u8>;
    fn then(_: PhantomData<Self>) -> Stage<u8> {
        Stage(20, PhantomData)
    }
}

fn first<T: From<Stage<u16>>>(_: PhantomData<T>) -> T {
    T::from(Stage(1, PhantomData))
}

impl From<Stage<u16>> for Stage<Start> {
    fn from(stage: Stage<u16>) -> Self {
        Stage(stage.0, PhantomData)
    }
}

fn next<T: Then>(of: PhantomData<T>) -> T::Next {
    T::then(of)
}

fn rule(long: bool) -> usize {
    let rule: <u8 as Table>::Rule = if long {
        Box::new(|s| s.len())
    } else {
        Box::new(|_| 1)
    };
    rule("text")
}

fn keys(which: u32) -> <u8 as Table>::Keys {
    let keys: <u8 as Table>::Keys = match which {
        0 => &[],
        1 => b"ab",
        _ => &[1, 2, 3],
    };
    keys
}

fn looked_up(text: &str) -> usize {
    let rule: <u8 as Table>::Rule = loop {
        if text.is_empty() {
            break Box::new(|_| 0);
        }
        break Box::new(|s| s.trim().len());
    };
    rule(text)
}

fn stage(begin: bool) -> u32 {
    let stage: <u8 as Table>::Stage = {
        let of = PhantomData;
        if begin {
            first(of)
        } else {
            // `of` is a `PhantomData<Stage<Start>>` by the branch above.
            Stage(next(of).count() + 2, PhantomData)
        }
    };
    stage.count()
}

#[cfg(other_branch)]
fn wrong(long: bool) {
    let _: <u8 as Table>::Rule = if long { Box::new(|s| s.len()) } else { |_| 1 };
}

#[cfg(own_type)]
fn wrong(long: bool) {
    let _: <u8 as Table>::Keys = if long { &[1, 2] } else { &["a"] };
}

fn main() {
    println!("{} {}", rule(true), rule(false));
    println!("{:?} {:?} {:?}", keys(0), keys(1), keys(2));
    println!("{} {}", looked_up(" a "), looked_up(""));
    println!("{} {}", stage(true), stage(false));
}
