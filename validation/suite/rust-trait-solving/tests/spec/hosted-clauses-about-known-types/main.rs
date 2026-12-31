//! A clause without parameters, such as `u64: From<bool>`, is a fact that holds
//! with or without it. It does not tell the type of `x` in `u64::from(x)`, and
//! the other implementations of `From` for `u64` remain.

use std::fmt::Debug;

/// A unit that counts in several number types.
struct Meter;

trait Scale<N> {
    fn scale(number: N) -> String;
}

impl Scale<u8> for Meter {
    fn scale(number: u8) -> String {
        format!("{number} small")
    }
}

impl Scale<u32> for Meter {
    fn scale(number: u32) -> String {
        format!("{number} large")
    }
}

/// Flags and numbers can both become the number that is summed.
fn sum(flag: bool, small: u8, half: u16) -> u64
where
    u64: From<bool>,
{
    u64::from(flag) + u64::from(small) + u64::from(half)
}

fn both() -> [String; 2]
where
    Meter: Scale<u32>,
{
    [Meter::scale(7u8), Meter::scale(7u32)]
}

/// The clause comes from the declaration of `Number`, which `u64` is here.
trait Counts {
    type Number: Debug + From<bool>;
}

struct Plain;

impl Counts for Plain {
    type Number = u64;
}

fn counted<C: Counts<Number = u64>>(half: u16) -> (C::Number, u64) {
    (C::Number::from(half), u64::from(true))
}

/// A clause about a parameter is different: nothing else is known of `T`.
fn given<T: From<u8> + Debug>(small: u8) -> T {
    T::from(small.into())
}

#[cfg(source)]
fn wrong(small: u8) -> u64
where
    u64: From<u32>,
{
    u64::from(small.into())
}

#[cfg(argument)]
fn wrong(small: u8) -> String
where
    Meter: Scale<u32>,
{
    Meter::scale(small.into())
}

#[cfg(operand)]
fn wrong(small: u8) -> u64
where
    u64: std::ops::Add<u64, Output = u64>,
{
    1u64 + small.into()
}

fn main() {
    println!("{}", sum(true, 2, 300));
    println!("{:?}", both());
    println!("{:?}", counted::<Plain>(9));
    println!("{:?}", given::<u32>(3));
}
