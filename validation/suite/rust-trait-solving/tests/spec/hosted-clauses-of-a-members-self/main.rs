//! A trait's method may ask `Self: Clone` for itself. Its own signature and body
//! then may use types that need it, like `Cow<Self>`, which asks for
//! `Self: ToOwned`.

use std::borrow::Cow;

trait Label {
    fn lent(&self) -> Cow<'_, Self>
    where
        Self: Clone,
    {
        Cow::Borrowed(self)
    }

    fn given(self) -> Cow<'static, Self>
    where
        Self: Clone + Sized,
    {
        let label: Cow<Self> = Cow::Owned(self);
        Cow::Owned(label.into_owned())
    }

    /// The type is the result of a callable object here.
    fn maker(&self) -> Box<dyn Fn() -> Cow<'static, Self>>
    where
        Self: Clone + Sized + 'static,
    {
        let label = self.clone();
        Box::new(move || Cow::Owned(label.clone()))
    }
}

impl Label for String {}
impl Label for u8 {}

/// A bound of this crate, which an impl gives to all that can be counted.
trait Counted {}
impl<T: Iterator> Counted for T {}

struct Counter<T: Counted>(T);

trait Source {
    fn counter(self) -> Counter<Self>
    where
        Self: Iterator + Sized;
}

impl<T> Source for T {
    fn counter(self) -> Counter<T>
    where
        T: Iterator,
    {
        Counter(self)
    }
}

/// One method's clause is none of the other's.
#[cfg(sibling)]
trait Sibling {
    fn asked(&self) -> Cow<'_, Self>
    where
        Self: Clone;
    fn unasked(&self) -> Cow<'_, Self>;
}

/// `Self: Read<'a>` holds in each member of the trait, so this clause leaves
/// the two undecided, like any two that differ in lifetimes alone.
#[cfg(of_itself)]
trait Read<'a> {
    fn read(self) -> usize
    where
        Self: Read<'static>;
}

fn main() {
    println!("{} {}", 7u8.lent(), String::from("given").given());
    let make = String::from("made").maker();
    println!("{} {}", make(), make());
    println!("{}", (1..4).counter().0.count());
}
