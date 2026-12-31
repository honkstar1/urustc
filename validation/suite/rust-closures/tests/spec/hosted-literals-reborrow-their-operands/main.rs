//! `|| Entry { key, value }` for two references returns new references to what
//! they refer to. The closure captures `*key` and `*value`, not the two
//! variables, so it may outlive the function whose parameters they are.

struct Entry<K, V> {
    key: K,
    value: V,
}

enum Found<T> {
    At { place: T },
    Nowhere,
}

type Later<'a, T> = Box<dyn Fn() -> T + 'a>;

fn entry<'a>(key: &'a str, value: &'a u32) -> Later<'a, Entry<&'a str, &'a u32>> {
    Box::new(|| Entry { key, value })
}

fn found<'a>(place: &'a u32, hidden: bool) -> Later<'a, Option<Found<&'a u32>>> {
    Box::new(move || {
        // Within a `move` closure, this one borrows what the outer one owns.
        let at = || Some(Found::At { place });
        if hidden { Some(Found::Nowhere) } else { at() }
    })
}

fn nested<'a>(list: &'a [u32]) -> Later<'a, Entry<[&'a [u32]; 2], u8>> {
    Box::new(|| {
        if list.is_empty() {
            Entry {
                key: [&[], &[]],
                value: 0,
            }
        } else {
            Entry {
                key: [list, list],
                value: 1,
            }
        }
    })
}

/// The elements after the first one are coerced to its type.
fn sum<'a>(first: &'a &'a u32, second: &'a u32) -> Later<'a, u32> {
    Box::new(|| {
        let both = [*first, second];
        both.iter().copied().sum()
    })
}

/// The expected types are those of the variables, lifetimes included. Nothing
/// is coerced then: the closure copies `key` itself and borrows the variable.
#[cfg(tuple)]
fn wrong<'a>(key: &'a str, value: &'a u32) -> Later<'a, (&'a str, &'a u32)> {
    Box::new(|| (key, value))
}

#[cfg(written)]
fn wrong<'a>(key: &'a str) -> Later<'a, Entry<&'a str, u8>> {
    Box::new(|| Entry::<&'a str, u8> { key, value: 1 })
}

#[cfg(first_element)]
fn wrong<'a>(first: &'a u32, second: &'a &'a u32) -> Later<'a, u32> {
    Box::new(|| [first, *second].len() as u32)
}

fn main() {
    let (text, number, list) = ("key".to_string(), 7, vec![1, 2, 3]);
    let entry = entry(&text, &number);
    println!("{} {}", entry().key, entry().value);
    for hidden in [false, true] {
        match found(&number, hidden)() {
            Some(Found::At { place }) => println!("at {place}"),
            Some(Found::Nowhere) => println!("nowhere"),
            None => println!("none"),
        }
    }
    let nested = nested(&list)();
    println!("{:?} {}", nested.key, nested.value);
    println!("{}", sum(&&number, &list[1])());
}
