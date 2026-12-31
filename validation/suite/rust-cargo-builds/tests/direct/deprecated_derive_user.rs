//! A derive may name a deprecated item. The lint is quiet where the name has
//! a span of the derive, wherever that one is located.
#![deny(warnings)]

use deprecated_derive::{NameLocatedAtInput, NameOfCall, NameResolvedAtCall};

pub trait Name {
    fn name() -> &'static str;
}

#[derive(NameOfCall)]
#[deprecated]
pub struct Called;

#[derive(Clone, NameResolvedAtCall)]
#[deprecated]
pub struct Resolved;

#[derive(NameLocatedAtInput, Debug)]
#[deprecated]
pub struct Located;

// The name is the one in the source, so this is a use like any other.
#[cfg(of_input)]
#[derive(deprecated_derive::NameOfInput)]
#[deprecated]
pub struct Input;

#[cfg(written)]
pub fn written() -> &'static str {
    Called::name()
}

#[allow(deprecated)]
fn main() {
    let names = [Called::name(), Resolved::name(), Located::name()];
    assert_eq!(names, ["Called", "Resolved", "Located"]);
}
