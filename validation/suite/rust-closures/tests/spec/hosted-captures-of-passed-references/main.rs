//! A closure that only passes a reference on, `|| store.put(key)`, borrows
//! `*key` and not the variable `key`. The result can then leave the function
//! that has `key` as a parameter.

trait Store {
    fn put<'s>(&'s self, key: &'s str) -> Entry<'s>;
}

#[derive(Debug)]
struct Entry<'s> {
    key: &'s str,
    at: usize,
}

struct Names(Vec<String>);

impl Store for Names {
    fn put<'s>(&'s self, key: &'s str) -> Entry<'s> {
        Entry {
            key,
            at: self.0.iter().take_while(|name| *name != key).count(),
        }
    }
}

type Later<'s, T> = Box<dyn FnOnce() -> T + 's>;

/// Each call chooses the lifetimes of a method's or a function's signature.
fn by_method<'s>(store: &'s dyn Store, key: &'s str) -> Later<'s, Entry<'s>> {
    Box::new(|| store.put(key))
}

/// So does each struct expression for those of the struct.
fn by_field<'s>(key: &'s str) -> Later<'s, Entry<'s>> {
    Box::new(|| Entry { key, at: 0 })
}

/// And each call of an `impl Fn(&str)`.
fn by_callback<'s>(length: &'s impl Fn(&str) -> usize, key: &'s str) -> Later<'s, usize> {
    Box::new(|| length(key))
}

/// The receiver says what `T` is, for which a shorter lifetime will do.
fn by_receiver<'s>(first: &'s Option<&'s str>, second: &'s str) -> Later<'s, &'s str> {
    Box::new(|| first.unwrap_or(second))
}

/// This pointer takes a `&'s str`, which `key` is: it is copied.
#[cfg(pointer_lifetime)]
fn wrong<'s>(length: &'s fn(&'s str) -> usize, key: &'s str) -> Later<'s, usize> {
    Box::new(|| length(key))
}

/// What is behind a `&mut T` keeps its lifetime, so `T` is the type of `key`.
#[cfg(through_mutable)]
fn wrong<'s>(last: &'s mut &'s str, key: &'s str) -> Later<'s, ()> {
    fn set<T>(place: &mut T, value: T) {
        *place = value;
    }
    Box::new(|| set(last, key))
}

/// Here the closure has more to do with `key` than to pass it on.
#[cfg(written)]
fn wrong<'s>(mut key: &'s str) -> Later<'s, usize> {
    Box::new(|| {
        key = &key[1..];
        key.len()
    })
}

fn main() {
    let names = Names(vec!["a".to_string(), "b".to_string()]);
    let key = String::from("b");
    let entry = by_method(&names, &key);
    println!("{:?}", entry());
    let Entry { key: same, at } = by_field(&key)();
    println!("{same} {at}");
    println!("{}", by_callback(&|text: &str| text.len() + 1, &key)());

    // The variable itself is free while the closure lives.
    let mut name = key.as_str();
    let later = || names.put(name);
    name = "a";
    println!("{:?} {:?}", names.put(name), later());

    println!(
        "{} {}",
        by_receiver(&Some("first"), &key)(),
        by_receiver(&None, &key)()
    );
}
