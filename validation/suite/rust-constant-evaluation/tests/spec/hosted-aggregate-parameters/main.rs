//! A const parameter whose value is a struct, an enum, a tuple or an array.

#![feature(adt_const_params)]
#![allow(incomplete_features, const_item_mutation)]

use std::any::type_name_of_val;
use std::marker::ConstParamTy;

#[derive(Clone, Copy, Debug, PartialEq, Eq, ConstParamTy)]
enum Rounding {
    Down,
    To(u8, bool),
    Near { offset: i32 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, ConstParamTy)]
struct Options {
    strict: bool,
    rounding: Rounding,
    range: (u8, i64),
    steps: [u16; 2],
}

const COARSE: Options = Options {
    strict: true,
    rounding: Rounding::To(3, true),
    range: (4, -5),
    steps: [6, 7],
};

// The value, a place in it, and an address that lasts.
fn value<const O: Options>() -> Options {
    O
}

fn part<const O: Options>() -> i64 {
    O.range.1 + i64::from(O.steps[1])
}

fn address<const O: Options>() -> &'static Options {
    &O
}

// Each use has a copy of its own, which a program can change.
fn changed<const O: Options>() -> (u16, u16) {
    O.steps[0] = 1;
    let first = &mut { O };
    first.steps[0] += 100;
    (first.steps[0], O.steps[0])
}

// Values select an implementation, and a body of its own.
struct Rounded<const R: Rounding>;

trait Describe {
    fn describe(&self) -> &'static str;
}

impl Describe for Rounded<{ Rounding::Down }> {
    fn describe(&self) -> &'static str {
        "down"
    }
}

impl Describe for Rounded<{ Rounding::To(1, true) }> {
    fn describe(&self) -> &'static str {
        "to 1, yes"
    }
}

impl Describe for Rounded<{ Rounding::To(1, false) }> {
    fn describe(&self) -> &'static str {
        "to 1, no"
    }
}

impl<const R: Rounding> Rounded<R> {
    const WIDTH: usize = match R {
        Rounding::To(places, _) => places as usize,
        _ => 1,
    };

    fn arm(&self) -> u32 {
        match R {
            Rounding::Down => 0,
            Rounding::To(places, true) => places as u32,
            Rounding::To(..) => 100,
            Rounding::Near { offset: 1..=5 } => 200,
            Rounding::Near { offset } => offset.unsigned_abs(),
        }
    }
}

impl<const R: Rounding> Drop for Rounded<R> {
    fn drop(&mut self) {
        println!("drop {R:?}");
    }
}

// In a closure, a constant block, and through another function.
fn later<const O: Options>() -> impl Fn(u16) -> u16 {
    move |x| x + O.steps[0]
}

fn checked<const O: Options>() -> usize {
    const { assert!(O.strict) };
    passed_on::<{ [1, 2, 3] }, O>()
}

fn passed_on<const A: [u8; 3], const O: Options>() -> usize {
    A.len() + usize::from(value::<O>() == COARSE)
}

fn pair<const P: (char, [bool; 2])>() -> (char, bool) {
    (P.0, P.1[1])
}

fn main() {
    println!("{:?} {}", value::<COARSE>(), part::<COARSE>());
    println!("{:?} {:?}", address::<COARSE>(), changed::<COARSE>());
    println!("{} {}", later::<COARSE>()(1), checked::<COARSE>());
    println!("{:?}", pair::<{ ('x', [false, true]) }>());

    println!("{}", Rounded::<{ Rounding::Down }>.describe());
    println!("{}", Rounded::<{ Rounding::To(1, true) }>.describe());
    println!("{}", Rounded::<{ Rounding::To(1, false) }>.describe());
    println!("{}", Rounded::<{ Rounding::To(9, true) }>.arm());
    println!("{}", Rounded::<{ Rounding::Near { offset: 4 } }>.arm());
    let near = Rounded::<{ Rounding::Near { offset: -60 } }>;
    let name = type_name_of_val(&near).replace(concat!(module_path!(), "::"), "");
    println!("{} {}", near.arm(), name);
    println!("{}", Rounded::<{ Rounding::To(8, false) }>::WIDTH);
}
