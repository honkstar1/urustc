//! A family may ask something of another type of its trait: `type Copies<'a>
//! where Self::Item: Clone`. In an impl with `type Item = T`, this is
//! `T: Clone`, in either spelling.

use std::iter::Cloned;
use std::slice::Iter;

trait Shelf {
    type Item;

    type Copies<'a>: Iterator<Item = Self::Item>
    where
        Self::Item: Clone,
        Self: 'a;

    type Kept: AsRef<[Self::Item]> + 'static
    where
        Self::Item: 'static;

    type Near<'a>
    where
        Self::Item: 'a;

    fn copies(&self) -> Self::Copies<'_>
    where
        Self::Item: Clone;

    fn keep(self) -> Self::Kept
    where
        Self::Item: 'static;

    fn near<'a>(item: &'a Self::Item) -> Self::Near<'a>;
}

impl<T> Shelf for Vec<T> {
    type Item = T;

    type Copies<'a>
        = Cloned<Iter<'a, T>>
    where
        T: Clone,
        Self: 'a;

    type Kept
        = &'static [T]
    where
        Self::Item: 'static;

    /// The reference needs `T: 'a`.
    type Near<'a>
        = &'a T
    where
        Self::Item: 'a;

    fn copies(&self) -> Cloned<Iter<'_, T>>
    where
        T: Clone,
    {
        self.iter().cloned()
    }

    fn keep(self) -> &'static [T]
    where
        T: 'static,
    {
        self.leak()
    }

    fn near<'a>(item: &'a T) -> &'a T {
        item
    }
}

/// The trait promises `Copies` to whoever has a `Clone` item.
#[cfg(stronger)]
mod stronger {
    trait Shelf {
        type Item;
        type Copies
        where
            Self::Item: Clone;
    }

    impl<T> Shelf for Option<T> {
        type Item = T;
        type Copies
            = Option<T>
        where
            T: Copy;
    }
}

/// The definition needs the clause that it leaves out.
#[cfg(omitted)]
mod omitted {
    trait Shelf {
        type Item;
        type Copies: Clone
        where
            Self::Item: Clone;
    }

    impl<T> Shelf for Option<T> {
        type Item = T;
        type Copies = Option<T>;
    }
}

fn twice<S: Shelf<Item: Clone>>(shelf: &S) -> Vec<S::Item> {
    shelf.copies().chain(shelf.copies()).collect()
}

fn main() {
    let shelf = vec!["cup".to_string(), "jug".to_string()];
    println!("{:?}", twice(&shelf));
    println!("{}", Vec::near(&shelf[1]));
    println!("{:?}", shelf.keep().as_ref());
}
