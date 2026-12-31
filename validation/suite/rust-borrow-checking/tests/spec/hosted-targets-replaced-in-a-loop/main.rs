//! `current = &mut second` in one branch of a loop, while another branch
//! uses `current`: the next round comes back with the old reference replaced,
//! so its loan has ended and `second` can be borrowed again.

/// Puts the words after a heading below it.
fn sections<'a>(words: &[&'a str]) -> [Vec<&'a str>; 3] {
    let (mut before, mut fruits, mut colors) = (vec![], vec![], vec![]);
    let mut current = &mut before;
    for &word in words {
        match word {
            "fruits:" => current = &mut fruits,
            "colors:" => current = &mut colors,
            _ => current.push(word),
        }
    }
    [before, fruits, colors]
}

/// The first reference is written later, and a place behind it is borrowed.
fn fill(limit: usize) -> (Vec<usize>, [usize; 2]) {
    let mut list = vec![];
    let mut pair = [0; 2];
    let slots = &mut list;
    let mut total = &mut pair[0];
    loop {
        if slots.len() == limit {
            total = &mut pair[1];
            slots.clear();
        } else {
            let slots = &mut *slots;
            slots.push(*total);
            *total += 1;
        }
        if *total > limit {
            break;
        }
    }
    (list, pair)
}

/// Every round adds a reference that stays in use.
#[cfg(kept_in_a_list)]
fn wrong() {
    let mut count = 0;
    let mut all = Vec::new();
    for round in 0..3 {
        if round > 0 {
            all.push(&mut count);
        }
    }
}

/// The old reference can move to another variable that is used.
#[cfg(swapped)]
fn wrong() {
    let (mut count, mut one, mut two) = (0, 1, 2);
    let (mut current, mut other) = (&mut one, &mut two);
    for round in 0..3 {
        if round > 0 {
            current = &mut count;
        } else {
            std::mem::swap(&mut current, &mut other);
        }
        *current += 1;
    }
}

fn main() {
    let words = ["a", "fruits:", "pear", "colors:", "red", "fruits:", "fig"];
    println!("{:?}", sections(&words));
    println!("{:?}", fill(2));
}
