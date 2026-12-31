//! The header of an impl may name an associated type that a later impl
//! defines. Before that one is read, it is not known what the first is for.

use std::ops::Mul;

trait Curve {
    type Point;
    type Number;
}

trait Field {
    type Number: Mul<Offset>;
    fn reduce(&self, wide: <Self::Number as Mul<Offset>>::Output) -> u8;
}

struct Small;
struct Number(u8);
struct Offset(u8);

/// Needs to know what `Number * Offset` is.
impl Field for Small {
    type Number = Number;

    #[cfg(not(wrong))]
    fn reduce(&self, wide: u16) -> u8 {
        (wide % 251) as u8
    }

    #[cfg(wrong)]
    fn reduce(&self, wide: u32) -> u8 {
        (wide % 251) as u8
    }
}

/// This impl says so. It is for `Offset`, which is known from the next.
impl Mul<<Small as Curve>::Point> for Number {
    type Output = u16;
    fn mul(self, point: Offset) -> u16 {
        self.0 as u16 * point.0 as u16
    }
}

/// For another curve, it is another product, through two impls.
impl Mul<<<Large as Curve>::Number as Curve>::Point> for Number {
    type Output = String;
    fn mul(self, (x, y): (u8, u8)) -> String {
        format!("{} {}", self.0 * x, self.0 * y)
    }
}

impl Curve for Small {
    type Point = Offset;
    type Number = Number;
}

struct Large;

impl Curve for Large {
    type Point = char;
    type Number = Pair;
}

struct Pair;

impl Curve for Pair {
    type Point = (u8, u8);
    type Number = Number;
}

/// The type that the impl is for can be such a type too.
trait Shape: Sized {
    type Side: Mul<Self, Output = Self::Area>;
    type Area;
    fn area(self, side: Self::Side) -> <Self::Side as Mul<Self>>::Output {
        side * self
    }
}

struct Length(u32);

impl Shape for Length {
    type Side = Width;
    type Area = u32;
    fn area(self, side: Width) -> u32 {
        side * self
    }
}

impl Mul<Length> for <Length as Shape>::Side {
    type Output = u32;
    fn mul(self, length: Length) -> u32 {
        self.0 * length.0
    }
}

struct Width(u32);

fn main() {
    println!("{}", Small.reduce(Number(20) * Offset(30)));
    println!("{}", Number(2) * (3, 4));
    println!("{}", Length(5).area(Width(6)));
}
