//! A closure that passes a mutable reference on borrows what it refers to, also
//! while the type of that is still open: `take(slot)` leaves the closure its
//! `slot`, so that it can be called again.

use std::mem::take;

fn last_run(values: &[i32]) -> (usize, Option<i32>) {
    let mut sum = None;
    let slot = &mut sum;
    let kept = values.iter().filter(|value| {
        if **value < 0 {
            take(slot);
            return false;
        }
        *slot = Some(take(slot).map_or(**value, |sum: i32| sum + **value));
        true
    });
    (kept.count(), sum)
}

fn push<T>(list: &mut Vec<T>, item: T) -> usize {
    list.push(item);
    list.len()
}

fn call_twice(mut f: impl FnMut() -> usize) -> usize {
    f() + f()
}

fn main() {
    println!("{:?}", last_run(&[1, 2, -1, 3, 4]));

    let mut list = Vec::new();
    let items = &mut list;
    let lengths = call_twice(|| push(items, Default::default()));
    push(items, 7u8);
    println!("{lengths} {list:?}");

    // Moving the reference out of its variable is another matter.
    #[cfg(moved)]
    {
        let mut list = Vec::new();
        let items = &mut list;
        call_twice(|| {
            let mine = items;
            push(mine, 1u8)
        });
    }
}
