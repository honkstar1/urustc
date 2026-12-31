//! A closure that passes on a reference `key` coerces it to the type of the
//! parameter. If something else decides that type, with a lifetime of the
//! call's own, this is a reborrow: the closure captures `*key` and not the
//! variable, and may be used after the variable has ended.

use std::collections::HashMap;
use std::ops::Add;

/// Only one implementation of `Index` is for a `HashMap`.
fn ranks(groups: &[Vec<u8>], ranks: &HashMap<u8, u32>) -> Vec<u32> {
    let keys = groups.iter().flatten();
    keys.flat_map(|key| (1..3).map(|step| ranks[key] * step))
        .collect()
}

#[derive(Clone, Copy)]
struct Offset(u8);

impl<'a> Add<&'a u8> for Offset {
    type Output = u8;
    fn add(self, value: &'a u8) -> u8 {
        self.0 + value
    }
}

/// So is this `Add`.
fn shift(values: &[u8], offset: Offset) -> Vec<u8> {
    let shifted: Vec<_> = values.iter().map(|value| || offset + value).collect();
    shifted.into_iter().map(|add| add()).collect()
}

fn pair((value, times): (&u8, u8)) -> u8 {
    value * times
}

/// An element of a tuple is coerced by itself.
fn twice(values: &[u8]) -> Vec<u8> {
    let doubled: Vec<_> = values.iter().map(|value| || pair((value, 2))).collect();
    doubled.into_iter().map(|double| double()).collect()
}

trait Show<T> {
    fn show(&self, value: T) -> String;
}

/// The object's type gives the parameter.
fn show<'a>(values: &'a [u8], show: &'a dyn Show<&'a u8>) -> Vec<String> {
    let shown: Vec<_> = values.iter().map(|value| || show.show(value)).collect();
    shown.into_iter().map(|show| show()).collect()
}

struct Level(u8);

impl Show<&u8> for Level {
    fn show(&self, value: &u8) -> String {
        format!("{}/{value}", self.0)
    }
}

/// With a second implementation, `value` itself decides the parameter. It is
/// no reborrow then, and the closure borrows the variable.
#[cfg(two_implementations)]
fn undecided(values: &[u8], level: &Level) -> usize {
    impl Show<&u16> for Level {
        fn show(&self, value: &u16) -> String {
            value.to_string()
        }
    }
    let shown: Vec<_> = values.iter().map(|value| || level.show(value)).collect();
    shown.len()
}

/// A `let` without a type reborrows nothing.
#[cfg(no_target)]
fn no_target(values: &[u8]) -> usize {
    let kept: Vec<_> = values
        .iter()
        .map(|value| {
            || {
                let kept = value;
                *kept
            }
        })
        .collect();
    kept.len()
}

fn main() {
    let map = HashMap::from([(1, 10), (2, 20)]);
    println!("{:?}", ranks(&[vec![2], vec![1, 2]], &map));
    println!("{:?} {:?}", shift(&[1, 2], Offset(5)), twice(&[3, 4]));
    println!("{:?}", show(&[8, 9], &Level(1)));
}
