//! A replacement for `std`: all of it, and a function of its own.
#![no_std]

extern crate std;
pub use std::*;

pub mod prelude {
    pub mod v1 {
        pub use std::prelude::v1::*;
    }

    pub fn replaced() -> &'static str {
        "facade"
    }
}
