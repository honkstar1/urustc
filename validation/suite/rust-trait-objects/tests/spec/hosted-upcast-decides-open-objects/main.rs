//! An object whose type still has open arguments can be upcast to a known
//! one. The known object decides them, through the supertrait if need be.

use std::rc::Rc;

trait Source<T> {
    fn next(&mut self) -> T;
}

trait Named<T>: Source<T> {
    type Name;
    fn name(&self) -> Self::Name;
}

struct Counter(u8);

impl<T: From<u8>> Source<T> for Counter {
    fn next(&mut self) -> T {
        self.0 += 1;
        T::from(self.0)
    }
}

impl<T: From<u8>> Named<T> for Counter {
    type Name = String;
    fn name(&self) -> String {
        format!("counter {}", self.0)
    }
}

fn counter<'a, T: From<u8> + 'a>(from: u8) -> Box<dyn Source<T> + Send + 'a> {
    Box::new(Counter(from))
}

fn named<T: From<u8>>(from: u8) -> Box<dyn Named<T, Name = String>> {
    Box::new(Counter(from))
}

/// Nothing but the result says that `T` is `u32`.
fn without_send() -> Box<dyn Source<u32>> {
    counter(1)
}

fn supertrait() -> Box<dyn Source<u64>> {
    let named = named(5);
    println!("{}", named.name());
    named
}

fn either(first: bool, other: Box<dyn Source<u32>>) -> Box<dyn Source<u32>> {
    if first { other } else { counter(200) }
}

trait Show<T> {
    fn show(&self, value: T) -> String;
}

impl<T: ToString> Show<T> for u8 {
    fn show(&self, value: T) -> String {
        format!("{self}{}", value.to_string())
    }
}

fn show<T: ToString>() -> Rc<dyn Show<T> + Sync> {
    Rc::new(7)
}

#[cfg(adds_send)]
fn wrong() -> Box<dyn Source<u32> + Sync> {
    counter(1)
}

#[cfg(other_argument)]
fn wrong() -> Box<dyn Source<u32>> {
    let mut counter = counter(1);
    let _: u16 = counter.next();
    counter
}

fn main() {
    let mut all = [without_send(), either(false, without_send())];
    println!("{} {}", all[0].next(), all[1].next());
    println!("{}", supertrait().next());
    let shown: Rc<dyn Show<char>> = show();
    println!("{}", shown.show('x'));
}
