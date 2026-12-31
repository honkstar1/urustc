//! A crate of edition 2018, where `&Shape` is the type `&dyn Shape`.
#![allow(bare_trait_objects)]

pub trait Shape {
    fn corners(&self) -> u32;
}

/// The type starts at `$object`, which is this macro's.
#[macro_export]
macro_rules! corners_of_path {
    ($object:path, $value:expr) => {{
        let object: &$object = $value;
        object.corners()
    }};
}

#[macro_export]
macro_rules! corners_of_name {
    ($object:ident, $value:expr) => {{
        let objects: Vec<Box<$object>> = vec![Box::new($value)];
        objects.iter().map(|object| object.corners()).sum::<u32>()
    }};
}

/// A type is whole in the source that writes it.
#[macro_export]
macro_rules! corners_of_type {
    ($object:ty, $value:expr) => {{
        let object: &$object = $value;
        object.corners()
    }};
}

/// So is a token, whatever the macro makes of it.
#[macro_export]
macro_rules! corners_of_token {
    ($object:tt, $value:expr) => {{
        let object: &$object = $value;
        object.corners()
    }};
}

/// The boxes of this crate have bare objects as arguments.
pub fn total(shapes: &[Box<Shape>]) -> u32 {
    shapes.iter().map(|shape| shape.corners()).sum()
}
