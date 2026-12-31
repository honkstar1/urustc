//! `F: Fn(&I::Item) -> K` may be a condition of an impl for a reference, also
//! where the items are references themselves. Choosing that impl for a `for` loop
//! asks of their lifetimes only what its conditions say.

use std::cell::RefCell;

struct Keyed<K, I: Iterator, F> {
    items: RefCell<I>,
    key: F,
    seen: RefCell<Vec<K>>,
}

fn keyed<K, I: Iterator, F: Fn(&I::Item) -> K>(items: I, key: F) -> Keyed<K, I, F> {
    Keyed {
        items: RefCell::new(items),
        key,
        seen: RefCell::new(Vec::new()),
    }
}

/// Each key that is not the one before it.
impl<K, I, F> IntoIterator for &Keyed<K, I, F>
where
    I: Iterator,
    F: Fn(&I::Item) -> K,
    K: PartialEq + Copy,
{
    type Item = (usize, K);
    type IntoIter = std::iter::Enumerate<std::vec::IntoIter<K>>;

    fn into_iter(self) -> Self::IntoIter {
        let mut seen = self.seen.borrow_mut();
        for item in self.items.borrow_mut().by_ref() {
            let key = (self.key)(&item);
            if seen.last() != Some(&key) {
                seen.push(key);
            }
        }
        seen.clone().into_iter().enumerate()
    }
}

fn colors(row: &[(String, u16)]) -> usize {
    let keys = keyed(row.iter().map(|(name, at)| (name, at)), |(name, _)| *name);
    let mut count = 0;
    for (at, name) in &keys {
        println!("{at} {name}");
        count += name.len();
    }
    count
}

#[cfg(short)]
fn short(row: &[u16]) -> Vec<&'static u16> {
    let keys = keyed(row.iter(), |item| *item);
    (&keys).into_iter().map(|(_, key)| key).collect()
}

fn main() {
    let row = ["red", "red", "blue", "red"].map(|name| (name.to_string(), 1));
    println!("{}", colors(&row));
    println!("{}", (&keyed(1..10, |n| n / 4)).into_iter().count());
}
