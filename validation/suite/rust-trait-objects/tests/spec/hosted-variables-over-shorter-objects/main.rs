//! `&'a (dyn Shape + 'static)` is also a `&'a (dyn Shape + 'a)`. So a variable
//! of inferred type can hold both, and a method called on it needs no more than
//! the shorter object lifetime.

trait Shape {
    fn area(&self) -> u32;
    fn base(&self) -> Option<&dyn Scaled> {
        None
    }
}

trait Scaled: Shape {
    /// The object in the box is `'static`.
    fn inner(&self) -> &Box<dyn Shape>;
}

struct Square(u32);

impl Shape for Square {
    fn area(&self) -> u32 {
        self.0 * self.0
    }
}

struct Twice(Box<dyn Shape>);

impl Shape for Twice {
    fn area(&self) -> u32 {
        self.0.area() * 4
    }
    fn base(&self) -> Option<&dyn Scaled> {
        Some(self)
    }
}

impl Scaled for Twice {
    fn inner(&self) -> &Box<dyn Shape> {
        &self.0
    }
}

/// Borrows its number, so the object is not `'static`.
struct View<'a>(&'a u32);

impl Shape for View<'_> {
    fn area(&self) -> u32 {
        *self.0
    }
}

trait Describe {
    fn describe(&self) -> String;
}

impl Describe for dyn Shape + '_ {
    fn describe(&self) -> String {
        format!("area {}", self.area())
    }
}

fn unscaled(shape: &dyn Shape) -> String {
    let base = shape.base();
    let shape = base.map(|scaled| scaled.inner().as_ref()).unwrap_or(shape);
    format!("{}, {}", shape.describe(), base.is_some())
}

fn larger<'a>(fixed: &'a (dyn Shape + 'static), other: &'a dyn Shape) -> u32 {
    let mut best = fixed;
    if other.area() > best.area() {
        best = other;
    }
    best.area()
}

#[cfg(mutable)]
fn last<'a>(fixed: &'a mut (dyn Shape + 'static), other: &'a mut dyn Shape) -> u32 {
    let mut last = fixed;
    last = other;
    last.area()
}

#[cfg(longer)]
fn longer<'a>(fixed: &'a (dyn Shape + 'static), other: &'a dyn Shape) -> u32 {
    let mut best = fixed;
    best = other;
    <dyn Shape + 'static as Shape>::area(best)
}

fn main() {
    let number = 7;
    println!("{}", unscaled(&Twice(Box::new(Square(3)))));
    println!("{}", unscaled(&View(&number)));
    println!("{}", larger(&Square(2), &View(&number)));
}
