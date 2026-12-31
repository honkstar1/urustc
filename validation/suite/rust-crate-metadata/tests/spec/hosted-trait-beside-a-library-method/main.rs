//! `Vec` has an unstable method `recycle`. A bound of it names a constant
//! with fields, `Assume::SAFETY`, which the library's metadata must hold:
//! every lookup of `.recycle()` reads it, also if a trait's method is meant.
#![allow(unstable_name_collisions)]

trait Recycle {
    fn recycle(self) -> Self;
}

impl<T> Recycle for Vec<T> {
    /// Keeps the storage and drops the elements.
    fn recycle(mut self) -> Self {
        self.clear();
        self
    }
}

impl Recycle for String {
    fn recycle(mut self) -> Self {
        self.clear();
        self
    }
}

fn refill<T: Recycle + Extend<char>>(used: T, text: &str) -> T {
    let mut next = used.recycle();
    next.extend(text.chars());
    next
}

fn main() {
    let lines = vec!["one", "two", "three"];
    let room = lines.capacity();
    let mut lines = lines.recycle();
    println!("{} {}", lines.len(), lines.capacity() == room);
    lines.push("four");
    println!("{lines:?}");
    println!("{}", refill(String::from("first"), "second"));
    println!("{:?}", refill(vec!['a', 'b', 'c'], "xy"));
}
