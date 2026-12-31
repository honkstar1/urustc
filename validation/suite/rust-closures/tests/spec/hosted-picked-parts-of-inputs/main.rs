//! A closure that gives back a part of its input needs that part for the
//! time of the call, and nothing of the input's other lifetimes.

/// `&mut` keeps `T` as it is, with all its lifetimes.
fn sort_by<T>(items: &mut [T], key: impl Fn(&T) -> &str) {
    for end in (1..items.len()).rev() {
        for at in 0..end {
            if key(&items[at]) > key(&items[at + 1]) {
                items.swap(at, at + 1);
            }
        }
    }
}

/// The names live here, the numbers in the caller.
fn first_by_name<'v>(numbers: &'v [u32]) -> &'v u32 {
    let names: Vec<String> = numbers.iter().map(|n| format!("{n:b}")).collect();
    let mut pairs: Vec<(&str, &'v u32)> = names.iter().map(|n| n.as_str()).zip(numbers).collect();
    sort_by(&mut pairs, |(name, _)| name);
    // Through a closure inside of the closure as well.
    sort_by(&mut pairs, |pair| {
        let name = |text| text;
        name(pair.0)
    });
    #[cfg(other_part)]
    return number(pairs[0].0);
    pairs[0].1
}

#[cfg(other_part)]
fn number(text: &str) -> &u32 {
    if text.is_empty() { &0 } else { &1 }
}

fn main() {
    println!("{}", first_by_name(&[7, 4, 2]));

    let mut name = String::from("b");
    let mut entries = [(name.as_str(), 1), ("a", 2)];
    sort_by(&mut entries, |entry| entry.0);
    println!("{entries:?}");
    #[cfg(changed_while_used)]
    {
        name.clear();
        println!("{entries:?}");
    }
    name.push('c');
    println!("{name}");
}
