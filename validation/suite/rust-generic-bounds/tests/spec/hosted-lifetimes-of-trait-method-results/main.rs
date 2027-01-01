//! A call of a trait method gives its lifetimes to the result type of the
//! implementation by their places in the lists, whether a bound such as
//! `K: 'keys` makes one early or not.

use std::fmt::Debug;

trait Shelf {
    /// The keys that are there, each with its text.
    fn find<'shelf, 'keys, K>(
        &'shelf self,
        keys: &'keys [K],
    ) -> impl Iterator<Item = (&'keys K, &'shelf str)>
    where
        K: AsRef<str> + 'keys;

    /// A bound that only the trait's list has to name.
    fn last<'shelf, 'keys, K: Debug + 'keys>(&'shelf self, keys: &'keys [K]) -> impl Debug;
}

struct Texts(Vec<(String, String)>);

impl Shelf for Texts {
    fn find<'texts, 'k, K>(
        &'texts self,
        keys: &'k [K],
    ) -> impl Iterator<Item = (&'k K, &'texts str)>
    where
        K: AsRef<str> + 'k,
    {
        keys.iter().filter_map(|key| {
            let found = self.0.iter().find(|entry| entry.0 == key.as_ref())?;
            Some((key, &found.1[..]))
        })
    }

    #[expect(refining_impl_trait)]
    fn last<'texts, 'k, K: Debug + 'k>(&'texts self, keys: &'k [K]) -> &'k K {
        &keys[keys.len() - 1]
    }
}

fn texts() -> Texts {
    let text = |key: &str| (key.to_string(), key.repeat(2));
    Texts(vec![text("a"), text("b")])
}

/// The keys live on after the shelf.
fn known<'k>(keys: &'k [&'k str]) -> Vec<&'k str> {
    let local = texts();
    local.find(keys).map(|(key, _)| *key).collect()
}

/// The texts live on after the keys.
fn first(shelf: &Texts) -> &str {
    let keys = [String::from("x"), String::from("b")];
    let found = shelf.find(&keys).next();
    found.map_or("", |(_, text)| text)
}

fn last<'k>(keys: &'k [u8]) -> &'k u8 {
    let local = texts();
    local.last(keys)
}

/// Returns a key that ends here.
#[cfg(ended_keys)]
fn wrong(shelf: &Texts) -> usize {
    let found = {
        let keys = [String::from("x"), String::from("b")];
        shelf.find(&keys).next()
    };
    found.map_or(0, |(key, _)| key.len())
}

/// A lifetime without a name comes before an early one.
trait Columns {
    type Cell;
    fn cells<'row>(&'row self, row: &'row [Self::Cell]) -> impl Iterator<Item = &'row Self::Cell>
    where
        Self::Cell: 'row;
}

struct Even<T>(std::marker::PhantomData<T>);

impl<T> Columns for Even<T> {
    type Cell = T;
    fn cells<'row>(&self, row: &'row [T]) -> impl Iterator<Item = &'row T>
    where
        T: 'row,
    {
        row.iter().step_by(2)
    }
}

fn main() {
    println!("{:?} {}", known(&["b", "c", "a"]), first(&texts()));
    println!("{}", last(&[1, 2, 3]));
    let even = Even(std::marker::PhantomData);
    println!("{:?}", even.cells(&['a', 'b', 'c']).collect::<Vec<_>>());
}
