//! The root may name other crates `core` and `std`. The prelude, the
//! library's macros and the derived implementations still use the real ones.

extern crate facade as std;
extern crate serial as core;

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PartialOrd, Ord)]
struct Port {
    rate: u32,
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Default)]
enum Parity {
    #[default]
    None,
    Even(u8),
}

impl fmt::Display for Port {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(out, "<{}>", self.rate)
    }
}

fn main() {
    let port = Port {
        rate: core::baud(96),
    };
    println!("{port} {port:?} {:?}", Port::default());
    assert!(Parity::None < Parity::Even(2), "{}", 1);
    let rates: Vec<u32> = vec![port.rate; 2];
    println!("{:?} {}", rates, std::prelude::replaced());
    println!("{:?}", std::convert::identity(Some(Parity::default())));
    #[cfg(real_core)]
    println!("{}", core::cmp::max(1, 2));
}
