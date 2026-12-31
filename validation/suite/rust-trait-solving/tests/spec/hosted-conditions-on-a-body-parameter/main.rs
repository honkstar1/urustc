//! A generic function's `T` is one fixed type that nothing is known of. So
//! `Tray<T>`, whose `Repr` is `Option<T>`, doesn't meet `Erase<Repr = Handle>`,
//! and the function's calls find the one implementation that is left.

struct Handle;

trait Erase {
    type Repr;
}

trait Pass: Sized {
    type Abi;
    fn pass(self) -> Self::Abi;
}

impl<U: Erase<Repr = Handle>> Pass for U {
    type Abi = &'static str;
    fn pass(self) -> &'static str {
        "by handle"
    }
}

impl Erase for u8 {
    type Repr = Handle;
}

struct Tray<T>(Vec<T>);

impl<T> Erase for Tray<T> {
    type Repr = Option<T>;
}

impl<T> Pass for Tray<T> {
    type Abi = Vec<T>;
    fn pass(self) -> Vec<T> {
        self.0
    }
}

/// The element type is known as little as `T` is.
fn emptied<T>(tray: Tray<T>) -> usize {
    let items: Vec<T> = tray.pass();
    items.len()
}

/// A trait with an argument: the equality is one of `Load<X>`.
trait Load<X> {
    type Unit;
}

trait Ship<X> {
    fn ship(&self) -> &'static str;
}

impl<X, U: Load<X, Unit = Handle>> Ship<X> for U {
    fn ship(&self) -> &'static str {
        "one handle"
    }
}

impl<T, X> Load<X> for Tray<T> {
    type Unit = X;
}

impl<T> Ship<Vec<T>> for Tray<T> {
    fn ship(&self) -> &'static str {
        "all items"
    }
}

fn shipped<T>(tray: &Tray<T>) -> [&'static str; 2] {
    [
        <Tray<T> as Ship<Handle>>::ship(tray),
        <Tray<T> as Ship<Vec<T>>>::ship(tray),
    ]
}

/// Between two implementations `T` is no fixed type: `Case<Handle>` has both.
#[cfg(any_type)]
mod any_type {
    use super::{Erase, Pass};

    struct Case<T>(T);

    impl<T> Erase for Case<T> {
        type Repr = T;
    }

    impl<T> Pass for Case<T> {
        type Abi = T;
        fn pass(self) -> T {
            self.0
        }
    }
}

fn main() {
    println!("{}", 7u8.pass());
    println!("{:?}", shipped(&Tray(vec!['a'])));
    println!("{}", emptied(Tray(vec!["cup", "jug"])));
}
