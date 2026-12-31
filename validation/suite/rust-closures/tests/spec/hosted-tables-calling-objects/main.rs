//! A table of function pointers whose entries call a boxed object. Its trait
//! `Update<'a, V>` says for which `'a` the results live, and the entry's type
//! asks for the same one.

type Results<'a, V> = Box<dyn Iterator<Item = Result<V, Failure<'a, V>>> + 'a>;

#[derive(Debug)]
struct Failure<'a, V> {
    reason: &'a str,
    value: V,
}

trait Update<'a, V>: Fn(V) -> Results<'a, V> {}
impl<'a, V, F: Fn(V) -> Results<'a, V>> Update<'a, V> for F {}

type Entry<V> = for<'a> fn(&'a str, V, Box<dyn Update<'a, V> + 'a>) -> Results<'a, V>;

fn table<V: Clone + 'static>() -> [(&'static str, Entry<V>); 3] {
    [
        ("once", |_, value, update| update(value)),
        ("twice", |_, value, update| {
            Box::new(update(value.clone()).chain(update(value)))
        }),
        ("never", |reason, value, _| {
            Box::new(std::iter::once(Err(Failure { reason, value })))
        }),
    ]
}

/// The object's results live for its own `'b`, which is none of the entry's.
#[cfg(unrelated)]
fn unrelated<V>() -> for<'a, 'b> fn(V, Box<dyn Update<'b, V> + 'a>) -> Results<'a, V> {
    |value, update| update(value)
}

fn main() {
    let reason = String::from("too large");
    for (name, entry) in table::<u8>() {
        for start in [20u8, 200] {
            let update = |value: u8| -> Results<u8> {
                let sum = value.checked_add(100);
                let reason = reason.as_str();
                Box::new(std::iter::once(sum.ok_or(Failure { reason, value })))
            };
            for result in entry(&reason, start, Box::new(update)) {
                match result {
                    Ok(sum) => println!("{name} {sum}"),
                    Err(Failure { reason, value }) => println!("{name} {value} is {reason}"),
                }
            }
        }
    }
}
