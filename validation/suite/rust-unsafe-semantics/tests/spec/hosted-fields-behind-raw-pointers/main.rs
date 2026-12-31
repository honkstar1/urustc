//! A reference to a field behind a raw pointer may live as long as the code
//! says. Only the type of that field has to outlive it. Nothing is asked of the
//! other fields, although the reference came from one to the whole struct.

struct Entry<K, V> {
    key: K,
    value: V,
}

enum Insert<'g, K, V> {
    Placed(&'g V),
    Exists {
        old: &'g V,
        rejected: *mut Entry<K, V>,
    },
}

/// Nobody says that `K` outlives `'g`. That `V` does follows from the result.
///
/// # Safety
/// The entries must live for `'g`.
unsafe fn insert<'g, K: PartialEq, V>(
    table: &mut Vec<*mut Entry<K, V>>,
    new: *mut Entry<K, V>,
    _guard: &'g u8,
) -> Insert<'g, K, V> {
    let entry = unsafe { &*new };
    for &old in table.iter() {
        let old = unsafe { &*old };
        if old.key == entry.key {
            return Insert::Exists {
                old: &old.value,
                rejected: new,
            };
        }
    }
    table.push(new);
    Insert::Placed(&entry.value)
}

#[cfg(whole)]
unsafe fn whole<'g, K, V>(entry: *mut Entry<K, V>, _guard: &'g u8) -> &'g V {
    let entry: &'g Entry<K, V> = unsafe { &*entry };
    &entry.value
}

#[cfg(own_part)]
unsafe fn key<'g, 'k>(entry: *mut Entry<&'k u8, u8>, _guard: &'g u8) -> &'g u8 {
    let entry = unsafe { &*entry };
    entry.key
}

fn main() {
    let guard = 0;
    let mut table = Vec::new();
    for (key, value) in [("a", 1), ("b", 2), ("a", 3)] {
        let new = Box::into_raw(Box::new(Entry { key, value }));
        match unsafe { insert(&mut table, new, &guard) } {
            Insert::Placed(value) => println!("placed {value}"),
            Insert::Exists { old, rejected } => {
                let Entry { key, value } = *unsafe { Box::from_raw(rejected) };
                println!("{key}: {old}, not {value}");
            }
        }
    }
    for entry in table {
        drop(unsafe { Box::from_raw(entry) });
    }
}
