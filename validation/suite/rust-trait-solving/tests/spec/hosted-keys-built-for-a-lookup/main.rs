//! Before a borrow's operand is checked, pending goals may say what it must be.
//! If a set's `Key<Word>` can only be borrowed as itself, `contains` takes a
//! `&Key<Word>`, and the argument of `Key::of` coerces to `&Word`.

use std::collections::{HashMap, HashSet};

#[derive(PartialEq, Eq, Hash)]
struct Word(u8);

#[derive(PartialEq, Eq, Hash)]
struct Key<'a, T: ?Sized>(&'a T);

impl<'a, T: ?Sized> Key<'a, T> {
    fn of(value: &'a T) -> Self {
        Key(value)
    }
}

fn is_known(known: &HashSet<Key<'_, Word>>, word: &Box<Word>) -> bool {
    #[cfg(named_first)]
    {
        let key = Key::of(word);
        known.contains(&key);
    }
    known.contains(&Key::of(word))
}

fn count(counts: &HashMap<Key<'_, [u8]>, usize>, bytes: &Vec<u8>) -> usize {
    counts.get(&{ Key(bytes) }).copied().unwrap_or(0)
}

fn all_known(known: &HashSet<Key<'_, Word>>, words: &[Box<Word>]) -> bool {
    words.iter().all(|word| known.contains(&Key::of(word)))
}

#[cfg(two_ways_to_borrow)]
fn is_listed(names: &HashSet<String>, name: &Box<String>) -> bool {
    names.contains(name)
}

fn main() {
    let (first, second) = (Word(3), Word(5));
    let known = HashSet::from([Key::of(&first), Key::of(&second)]);
    let words = [Box::new(Word(5)), Box::new(Word(4))];
    println!(
        "{} {}",
        is_known(&known, &words[0]),
        is_known(&known, &words[1])
    );
    println!(
        "{} {}",
        all_known(&known, &words),
        all_known(&known, &words[..1])
    );
    #[cfg(two_ways_to_borrow)]
    println!("{}", is_listed(&HashSet::new(), &Box::new(String::new())));

    let word = [1, 2];
    let counts = HashMap::from([(Key(&word[..]), 7)]);
    println!(
        "{} {}",
        count(&counts, &vec![1, 2]),
        count(&counts, &vec![1])
    );
}
