//! `impl<K: Key, S: Store<Keys = Keys<K>>> Index<K::Short> for Table<S>`: the
//! equality says what `K` is, and only then can `K::Short` be compared with the
//! index. The result's type does not name `K`.

use std::ops::{Index, Neg};

trait Key {
    type Short;
    fn place(short: Self::Short) -> usize;
}

impl Key for String {
    type Short = char;
    fn place(short: char) -> usize {
        short as usize - 'a' as usize
    }
}

impl Key for u32 {
    type Short = Option<u8>;
    fn place(short: Option<u8>) -> usize {
        short.map_or(0, usize::from)
    }
}

struct Keys<K>(Vec<K>);

trait Store {
    type Keys;
    fn lengths(&self) -> &[u32];
}

struct Words([u32; 3]);

impl Store for Words {
    type Keys = Keys<String>;
    fn lengths(&self) -> &[u32] {
        &self.0
    }
}

struct Numbers<K>([u32; 3], Keys<K>);

impl<K> Store for Numbers<K> {
    type Keys = Keys<K>;
    fn lengths(&self) -> &[u32] {
        &self.0[self.1.0.len()..]
    }
}

struct Table<S>(S);

impl<K: Key, S: Store<Keys = Keys<K>>> Index<K::Short> for Table<S> {
    type Output = u32;
    fn index(&self, short: K::Short) -> &u32 {
        &self.0.lengths()[K::place(short)]
    }
}

trait Find<Q> {
    type Found;
    fn find(&self, query: Q) -> Self::Found;
}

impl<K: Key, S: Store<Keys = Keys<K>>> Find<(bool, K::Short)> for Table<S> {
    type Found = Option<u32>;
    fn find(&self, (wanted, short): (bool, K::Short)) -> Option<u32> {
        wanted.then(|| self[short])
    }
}

/// Here the result names `K`.
impl<K: Key, S: Store<Keys = Keys<K>>> Neg for &Table<S> {
    type Output = Option<K>;
    fn neg(self) -> Option<K> {
        None
    }
}

fn find<Q, T: Find<Q>>(table: &T, query: Q) -> T::Found {
    table.find(query)
}

fn main() {
    let words = Table(Words([3, 5, 7]));
    println!("{} {}", words['a'], words['c']);
    println!(
        "{:?} {:?}",
        words.find((true, 'b')),
        find(&words, (false, 'b'))
    );
    println!("{}", (-&words).map_or(0, |word| word.len()));

    let numbers = Table(Numbers([2, 4, 6], Keys(vec![1u32])));
    println!("{} {}", numbers[None], numbers[Some(1)]);
    println!("{:?}", find(&numbers, (true, None)));

    #[cfg(other_key)]
    println!("{}", words[Some(1)]);
}
