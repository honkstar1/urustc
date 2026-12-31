//! `impl<T: Feed<Source = T>> Feed for &mut T` leaves room for one for
//! `&mut &mut Shelf<T>`, because `&mut Shelf<T>` is no source itself. To see
//! that, the same condition has to be asked about `Shelf<T>` first.

use std::vec::{Drain, IntoIter};

trait Feed {
    type Source;

    fn open(self) -> Self::Source;
}

/// A source that is running can be lent.
impl<T: Feed<Source = T>> Feed for &mut T {
    type Source = Self;

    fn open(self) -> Self {
        self
    }
}

struct Countdown(u32);

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        self.0 = self.0.checked_sub(1)?;
        Some(self.0)
    }
}

impl Feed for Countdown {
    type Source = Self;

    fn open(self) -> Self {
        self
    }
}

struct Shelf<T>(Vec<T>);

impl<T> Feed for Shelf<T> {
    type Source = IntoIter<T>;

    fn open(self) -> IntoIter<T> {
        self.0.into_iter()
    }
}

impl<'a, T> Feed for &'a mut Shelf<T> {
    type Source = Drain<'a, T>;

    fn open(self) -> Drain<'a, T> {
        self.0.drain(..1)
    }
}

impl<'a, T> Feed for &'a mut &mut Shelf<T> {
    type Source = Drain<'a, T>;

    fn open(self) -> Drain<'a, T> {
        self.0.drain(..2)
    }
}

#[cfg(runs_itself)]
impl Feed for &mut &mut Countdown {
    type Source = Countdown;

    fn open(self) -> Countdown {
        Countdown(self.0)
    }
}

fn total(feed: impl Feed<Source: Iterator<Item = u32>>) -> u32 {
    feed.open().sum()
}

fn main() {
    let mut count = Countdown(5);
    println!("first {:?}", (&mut count).open().next());
    println!("others {}", total(&mut &mut count));

    let mut shelf = Shelf(vec![1, 20, 300, 4000]);
    println!("one {}", total(&mut shelf));
    println!("two {}", total(&mut &mut shelf));
    println!("rest {}", total(shelf));
}
