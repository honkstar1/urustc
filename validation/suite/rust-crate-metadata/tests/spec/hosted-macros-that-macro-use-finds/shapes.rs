//! Exports macros with names of the standard library's, and imports some of
//! `units` for itself.

pub use units::double;
use units::{square, square as matches};

pub fn area(side: u32) -> u32 {
    square!(side)
}

pub fn volume(side: u32) -> u32 {
    side * matches!(side)
}

#[macro_export]
macro_rules! println {
    ($($text:tt)*) => {
        std::println!("shapes: {}", std::format!($($text)*))
    };
}

#[macro_export]
macro_rules! vec {
    ($($side:expr),*) => {
        [$($crate::area($side)),*]
    };
}
