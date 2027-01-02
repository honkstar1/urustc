//! Two values of an aggregate const parameter make two types.

#![feature(adt_const_params)]
#![allow(incomplete_features)]

use std::marker::ConstParamTy;

#[derive(Clone, Copy, PartialEq, Eq, ConstParamTy)]
enum Rounding {
    Down,
    To(u8, bool),
}

struct Rounded<const R: Rounding>;

fn take(_: Rounded<{ Rounding::To(1, true) }>) {}

fn main() {
    take(Rounded::<{ Rounding::To(1, true) }>);
    take(Rounded::<{ Rounding::To(1, false) }>);
    let _ = Rounded::<{ Rounding::Down }>;
}
