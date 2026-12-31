//! A generic function of a library calls `length`, which returns an opaque type.
//! This crate compiles the function for `Plank` and never names `length`. The
//! result has the type that `Plank`'s own `length` hides.

use library::{Plank, Track, label};

fn main() {
    println!("{}", label(&Track(400)));
    println!("{}", label(&Plank(8)));
}
