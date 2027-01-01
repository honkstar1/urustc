//! Many derives wait at the same time, and some find what earlier ones left
//! behind. Each makes what it would make if all ran one after another.
use ledger::{Chained, Measured, Numbered};

macro_rules! types {
    ($derive:ident $constant:ident: $($name:ident)*) => {
        $(#[derive($derive)] struct $name;)*
        fn all() -> String {
            [$($name::$constant),*].join(" ")
        }
    };
}

/// These leave nothing, so a compiler may run several at the same time.
mod measured {
    use super::*;
    types! { Measured LENGTH:
        A Be Cat Deer Eagle A1 Be1 Cat1 Deer1 Eagle1 A2 Be2 Cat2 Deer2 Eagle2 A3 Be3 Cat3 Deer3 Eagle3
        A4 Be4 Cat4 Deer4 Eagle4 A5 Be5 Cat5 Deer5 Eagle5 A6 Be6 Cat6 Deer6 Eagle6 }
    pub fn print() {
        println!("{}", all());
    }
}

/// The first one alone would look as if it did not count.
mod numbered {
    use super::*;
    types! { Numbered NUMBER:
        A Be Cat Deer Eagle A1 Be1 Cat1 Deer1 Eagle1 A2 Be2 Cat2 Deer2 Eagle2 A3 Be3 Cat3 Deer3 Eagle3
        A4 Be4 Cat4 Deer4 Eagle4 A5 Be5 Cat5 Deer5 Eagle5 A6 Be6 Cat6 Deer6 Eagle6 }
    pub fn print() {
        println!("{}", all());
    }
}

mod chained {
    use super::*;
    types! { Chained BEFORE:
        A Be Cat Deer Eagle A1 Be1 Cat1 Deer1 Eagle1 A2 Be2 Cat2 Deer2 Eagle2 A3 Be3 Cat3 Deer3 Eagle3
        A4 Be4 Cat4 Deer4 Eagle4 A5 Be5 Cat5 Deer5 Eagle5 A6 Be6 Cat6 Deer6 Eagle6 }
    pub fn print() {
        println!("{}", all());
    }
}

// Derives of the same item, after all the others.
#[derive(Numbered, Measured, Chained)]
struct Last;

fn main() {
    measured::print();
    numbered::print();
    chained::print();
    println!("{} {} {}", Last::NUMBER, Last::LENGTH, Last::BEFORE);
}
