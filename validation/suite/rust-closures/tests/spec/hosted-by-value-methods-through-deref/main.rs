//! In a closure, a method that takes `self` by value may be reached through
//! a `Deref` impl: the dereferences that follow start at the impl's target.

use std::ops::{Deref, DerefMut};

/// A target that is copied.
struct Meters(f64);

impl Deref for Meters {
    type Target = f64;
    fn deref(&self) -> &f64 {
        &self.0
    }
}

/// A target that is a reference.
struct Name<'a>(&'a str);

impl<'a> Deref for Name<'a> {
    type Target = &'a str;
    fn deref(&self) -> &&'a str {
        &self.0
    }
}

struct Log<'a>(&'a mut Vec<u32>);

impl<'a> Deref for Log<'a> {
    type Target = &'a mut Vec<u32>;
    fn deref(&self) -> &&'a mut Vec<u32> {
        &self.0
    }
}

impl DerefMut for Log<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

trait Consume {
    fn consume(self) -> usize;
}

impl Consume for &str {
    fn consume(self) -> usize {
        self.len()
    }
}

impl Consume for &mut Vec<u32> {
    fn consume(self) -> usize {
        self.push(1);
        self.len()
    }
}

fn main() {
    let side = Meters(16.0);
    let wide = Meters(f64::NAN);
    println!("{:?}", Some(&side).map(|side| side.sqrt()));
    println!("{:?}", Some(&&side).map(|side| side.max(20.0)));
    println!("{}", [&side, &wide].iter().any(|side| side.is_nan()));

    let name = Name("river");
    let length = || name.consume();
    println!("{} {}", length(), length());
    println!("{:?}", Some(&name).map(|name| name.consume()));

    let mut entries = vec![7];
    #[cfg(not(immutable))]
    let mut log = Log(&mut entries);
    #[cfg(immutable)]
    let log = Log(&mut entries);
    let mut add = || log.consume();
    println!("{} {}", add(), add());
    println!("{:?}", Some(&mut log).map(|log| log.consume()));
    println!("{entries:?}");
}
