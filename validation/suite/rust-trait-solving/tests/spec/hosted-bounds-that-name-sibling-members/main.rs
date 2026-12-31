//! The bounds of one associated type may name what the bounds of another one
//! imply: `<Self::Second as Group>::Scalar` needs `Second: Group`, which is a
//! supertrait of its declared `Curve`, in either order of the two.

use std::ops::Mul;

trait Group {
    type Scalar;
    fn scalar(&self) -> Self::Scalar;
}

trait Curve: Group {
    type Base;
    fn base(&self) -> Self::Base;
}

/// Two curves, each over the scalars of the other.
trait Cycle {
    type First: Curve<Base = <Self::Second as Group>::Scalar>;
    type Second: Curve<Base = <Self::First as Group>::Scalar>;
    type Factor: Mul<<Self::Second as Group>::Scalar, Output = u32>;
    fn curves(&self) -> (Self::First, Self::Second);
    fn factor(&self) -> Self::Factor;
}

struct Small(u8);

impl Group for Small {
    type Scalar = u8;
    fn scalar(&self) -> u8 {
        self.0
    }
}

impl Curve for Small {
    type Base = u32;
    fn base(&self) -> u32 {
        self.0.into()
    }
}

struct Large(u32);

impl Group for Large {
    type Scalar = u32;
    fn scalar(&self) -> u32 {
        self.0
    }
}

impl Curve for Large {
    type Base = u8;
    fn base(&self) -> u8 {
        self.0 as u8
    }
}

struct Both;

impl Cycle for Both {
    type First = Small;
    type Second = Large;
    type Factor = u32;
    fn curves(&self) -> (Small, Large) {
        (Small(3), Large(500))
    }
    fn factor(&self) -> u32 {
        10
    }
}

#[cfg(no_bound)]
trait Wrong {
    type First: Curve<Base = <Self::Second as Group>::Scalar>;
    type Second: Clone;
}

fn sums<C: Cycle>(cycle: C) -> (u32, u64)
where
    <C::First as Group>::Scalar: Into<u64>,
    <C::Second as Group>::Scalar: Into<u64> + Copy,
{
    let (first, second) = cycle.curves();
    let scalar = second.scalar();
    let sum = first.base().into() + second.base().into() + first.scalar().into();
    (cycle.factor() * scalar, sum)
}

fn main() {
    println!("{:?}", sums(Both));
}
