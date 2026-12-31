//! From edition 2021 a trait object needs `dyn`, also as a generic argument.
//! The edition is the one of the token where the type starts. For `$x:path`
//! or `$x:ident` that is the macro's, for `$x:ty` and `$x:tt` the caller's.

#![allow(bare_trait_objects)]

use shapes::{Shape, corners_of_name, corners_of_path, corners_of_token, corners_of_type};

struct Square;

impl Shape for Square {
    fn corners(&self) -> u32 {
        4
    }
}

/// A macro of this crate has its edition.
macro_rules! own {
    ($object:path) => {
        fn own(shape: Box<dyn $object>) -> u32 {
            shape.corners()
        }

        #[cfg(own_macro)]
        fn wrong(_: Box<$object>) {}
    };
}

own!(Shape);

#[cfg(argument)]
fn wrong(_: Box<Shape>) {}

#[cfg(argument_of_a_path)]
fn wrong() -> usize {
    Vec::<Box<Shape>>::new().len()
}

fn main() {
    println!("{}", corners_of_path!(Shape, &Square));
    println!("{}", corners_of_path!(shapes::Shape, &Square));
    println!("{}", corners_of_name!(Shape, Square));
    println!("{}", corners_of_type!(dyn Shape, &Square));
    println!("{}", corners_of_token!(Square, &Square));
    println!(
        "{} {}",
        shapes::total(&[Box::new(Square)]),
        own(Box::new(Square))
    );

    #[cfg(type_fragment)]
    println!("{}", corners_of_type!(Shape, &Square));
    #[cfg(token)]
    println!("{}", corners_of_token!(Shape, &Square));
}
