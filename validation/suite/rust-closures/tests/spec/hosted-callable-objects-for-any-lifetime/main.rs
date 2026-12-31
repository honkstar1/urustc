//! `dyn for<'k> Lookup<'k, 't>`, with `trait Lookup<'k, 't>: Fn(&'k str) ->
//! &'t str`, takes a key of any lifetime at each call. What it gives lives for
//! the one `'t`.

trait Lookup<'k, 't>: Fn(&'k str) -> &'t str {}
impl<'k, 't, F: Fn(&'k str) -> &'t str> Lookup<'k, 't> for F {}

/// The same with types in place of the lifetimes.
trait Map<K, V>: Fn(K) -> V {}
impl<K, V, F: Fn(K) -> V> Map<K, V> for F {}

/// Here the result comes from the input.
trait Cut<'k>: Fn(&'k str) -> &'k str {}
impl<'k, F: Fn(&'k str) -> &'k str> Cut<'k> for F {}

type Finder = for<'t> fn(&dyn for<'k> Lookup<'k, 't>, &str) -> &'t str;

/// The key is a local of the closure.
fn finder() -> Finder {
    |lookup, name| {
        let key = name.to_lowercase();
        lookup(&key)
    }
}

fn both<'t>(map: &dyn for<'k> Map<&'k str, &'t str>, keys: [String; 2]) -> [&'t str; 2] {
    [map(&keys[0]), map(&keys[1])]
}

fn cut<'k>(cut: &dyn for<'x> Cut<'x>, key: &'k str) -> &'k str {
    let copy = key.to_string();
    println!("of the copy: {}", cut(&copy));
    cut(key)
}

/// `'t` is the object's, and it may be short.
#[cfg(lifetime)]
fn freed(text: String) -> &'static str {
    fn keep() -> for<'t> fn(&dyn for<'k> Lookup<'k, 't>) -> &'static str {
        |lookup| lookup("key")
    }
    keep()(&|_| &text[..])
}

#[cfg(type_argument)]
fn freed(text: String) -> &'static str {
    fn keep() -> for<'t> fn(&dyn for<'k> Map<&'k str, &'t str>) -> &'static str {
        |map| map("key")
    }
    keep()(&|_| &text[..])
}

/// The result of a `Cut` may be the key.
#[cfg(local_key)]
fn freed(text: String) -> String {
    fn keep() -> for<'t> fn(&dyn for<'k> Cut<'k>, &'t str) -> &'t str {
        |cut, key| {
            let copy = key.to_string();
            cut(&copy)
        }
    }
    keep()(&|key: &str| -> &str { key }, &text).to_string()
}

fn main() {
    let text = String::from("fig=green melon=yellow");
    let lookup = |key: &str| {
        let mut pairs = text.split(' ').filter_map(|pair| pair.split_once('='));
        pairs
            .find(|pair| pair.0 == key)
            .map_or("none", |pair| pair.1)
    };
    println!(
        "{} {}",
        finder()(&lookup, "MELON"),
        finder()(&lookup, "plum")
    );
    println!(
        "{:?}",
        both(&lookup, ["fig".to_string(), "melon".to_string()])
    );
    println!("{}", cut(&|key: &str| -> &str { &key[1..] }, "plum"));
    #[cfg(any(lifetime, type_argument, local_key))]
    println!("{:?}", freed("a text that is freed".to_string()));
}
