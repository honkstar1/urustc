//! What a trait bound of an impl implies holds for its associated types, too:
//! `T: Element` gives them `T: 'static` where `trait Element: 'static`.

trait Element: Copy + 'static {
    fn text(self) -> String;
}

impl Element for u8 {
    fn text(self) -> String {
        format!("{self}")
    }
}

impl Element for &'static str {
    fn text(self) -> String {
        format!("'{self}'")
    }
}

/// How a column reads its elements.
trait Form {
    type Item;
    fn read(item: &Self::Item) -> String;
}

struct Owned<T>(T);

impl<T: Element + 'static> Form for Owned<T> {
    type Item = T;
    fn read(item: &T) -> String {
        item.text()
    }
}

/// A part of a column, which names its form.
struct View<'a, F: Form>(&'a [F::Item]);

impl<F: Form> View<'_, F> {
    fn show(&self) -> String {
        self.0.iter().map(F::read).collect::<Vec<_>>().join(" ")
    }
}

trait Column {
    type View<'a>
    where
        Self: 'a;
    fn rest(&self) -> Self::View<'_>;
}

struct Cells<T>(Vec<T>);

impl<T: Element> Column for Cells<T> {
    type View<'a>
        = View<'a, Owned<T>>
    where
        Self: 'a;
    fn rest(&self) -> View<'_, Owned<T>> {
        View(&self.0[1..])
    }
}

/// Without the supertrait, `Owned<T>` may have no form.
#[cfg(unbounded)]
mod unbounded {
    use super::{Column, Form, View};

    trait Loose: Copy {}

    struct Held<T>(T);

    impl<T: Loose + 'static> Form for Held<T> {
        type Item = T;
        fn read(_: &T) -> String {
            String::new()
        }
    }

    struct Loosely<T>(Vec<T>);

    impl<T: Loose> Column for Loosely<T> {
        type View<'a>
            = View<'a, Held<T>>
        where
            Self: 'a;
        fn rest(&self) -> View<'_, Held<T>> {
            View(&self.0)
        }
    }
}

fn main() {
    println!("{}", Cells(vec![1u8, 2, 3]).rest().show());
    println!("{}", Cells(vec!["a", "b"]).rest().show());
}
