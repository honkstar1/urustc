//! A trait method's `impl Iterator<Item = &'shelf str>` borrows the receiver
//! and nothing else, although `K: 'keys` puts another lifetime first.

trait Shelf {
    fn texts<'shelf, 'keys, K>(&'shelf self, keys: &'keys [K]) -> impl Iterator<Item = &'shelf str>
    where
        K: AsRef<str> + 'keys;
}

struct Texts(Vec<(&'static str, String)>);

impl Shelf for Texts {
    fn texts<'shelf, 'keys, K>(&'shelf self, keys: &'keys [K]) -> impl Iterator<Item = &'shelf str>
    where
        K: AsRef<str> + 'keys,
    {
        let found = |key: &K| self.0.iter().find(|entry| entry.0 == key.as_ref());
        let found: Vec<_> = keys.iter().filter_map(found).collect();
        found.into_iter().map(|entry| &entry.1[..])
    }
}

fn shelf() -> Texts {
    Texts(vec![("a", "one".repeat(9)), ("b", "two".repeat(9))])
}

/// The shelf ends before the text is read.
#[cfg(returned)]
fn wrong<'keys>(keys: &'keys [&'keys str]) -> &'keys str {
    let shelf = shelf();
    shelf.texts(keys).next().unwrap()
}

#[cfg(dropped)]
fn wrong<'keys>(keys: &'keys [&'keys str]) -> usize {
    let shelf = shelf();
    let text = shelf.texts(keys).next().unwrap();
    drop(shelf);
    text.len()
}

fn main() {
    let shelf = shelf();
    println!("{}", shelf.texts(&["b", "c", "a"]).collect::<String>());
}
