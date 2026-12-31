//! A struct literal or pattern can name its struct by `Self::Entry`, where
//! `type Entry<T> = Pair<T>`, and leave out the arguments. They are then
//! inferred from the fields, as those of `Pair { .. }` are.

trait Key {
    fn key(&self) -> String;
}

impl Key for u8 {
    fn key(&self) -> String {
        format!("u{self}")
    }
}

impl Key for &str {
    fn key(&self) -> String {
        self.to_string()
    }
}

struct Pair<K, V> {
    key: K,
    value: V,
}

struct Shown<'a, T> {
    text: &'a T,
}

struct Single<T>(T);

enum Slot<T> {
    Full { value: T },
    Empty,
}

trait Store {
    type Entry<K: Key>;
    type View<'a, T: 'a>;
    type One<T>;
    type Slot<T>;
    fn entry<K: Key>(&self, key: K) -> Self::Entry<K>;
    fn name<K: Key>(entry: Self::Entry<K>) -> String;
    fn view<'a>(text: &'a String) -> Self::View<'a, String>;
    fn one() -> Self::One<u16>;
    fn slot(full: bool) -> Self::Slot<char>;
}

struct Sizes(usize);

impl Store for Sizes {
    type Entry<K: Key> = Pair<K, usize>;
    type View<'a, T: 'a> = Shown<'a, T>;
    type One<T> = Single<T>;
    type Slot<T> = Slot<T>;

    fn entry<K: Key>(&self, key: K) -> Self::Entry<K> {
        Self::Entry { key, value: self.0 }
    }

    fn name<K: Key>(entry: Self::Entry<K>) -> String {
        let Self::Entry { key, value } = entry;
        format!("{}={value}", key.key())
    }

    fn view<'a>(text: &'a String) -> Self::View<'a, String> {
        Self::View { text }
    }

    fn one() -> Self::One<u16> {
        // Nothing but the field decides the argument of this one.
        let first = Self::One { 0: 'c' };
        #[cfg(bound)]
        let _ = Self::Entry { key: 'c', value: 1 };
        Self::One { 0: first.0 as u16 }
    }

    fn slot(full: bool) -> Self::Slot<char> {
        match full {
            true => Self::Slot::Full { value: 'x' },
            false => Self::Slot::Empty,
        }
    }
}

#[cfg(undecided)]
impl Sizes {
    fn wrong() {
        let Slot::Empty = <Self as Store>::Slot::Empty;
    }
}

fn main() {
    let sizes = Sizes(4);
    println!(
        "{} {}",
        Sizes::name(sizes.entry(7u8)),
        Sizes::name(sizes.entry("k"))
    );
    println!(
        "{} {}",
        Sizes::view(&"text".to_string()).text,
        Sizes::one().0
    );
    for full in [true, false] {
        match Sizes::slot(full) {
            Slot::Full { value } => println!("{value}"),
            Slot::Empty => println!("empty"),
        }
    }
}
