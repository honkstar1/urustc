//! Hides iterators that hold a function pointer: `fn((usize, &'s Word<'s>))`
//! names the lifetime of the borrow, which the pointer's type does not bind.

use std::iter::{Enumerate, Map};
use std::slice::Iter;

type Entries<'s, T> = Map<Enumerate<Iter<'s, T>>, fn((usize, &'s T)) -> (usize, &'s T)>;

struct Column<T>(Vec<T>);

impl<T> Column<T> {
    fn entries(&self) -> Entries<'_, T> {
        self.0.iter().enumerate().map(|(at, item)| (at + 1, item))
    }
}

pub struct Word<'text>(pub &'text str);

pub struct Words(Column<Word<'static>>);

impl Words {
    pub fn new(words: &[&'static str]) -> Words {
        Words(Column(words.iter().map(|word| Word(word)).collect()))
    }

    fn column(&self) -> &Column<Word<'_>> {
        &self.0
    }

    pub fn all(&self) -> impl Iterator<Item = (usize, &Word<'_>)> {
        self.column().entries()
    }
}

/// This pointer type has a lifetime of its own, which each call chooses.
pub fn measure() -> impl Fn(&str) -> usize {
    let length: fn(&str) -> usize = |text| text.len();
    length
}
