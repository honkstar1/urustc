//! Another crate's hidden type can hold a function pointer that names a lifetime
//! of the method. The type that the crate publishes must say so: here the
//! iterator is used in place and returned for as long as its words are borrowed.

use library::{Word, Words, measure};

fn long(words: &Words, least: usize) -> impl Iterator<Item = &Word<'_>> {
    let length = measure();
    words
        .all()
        .map(|(_, word)| word)
        .filter(move |word| length(word.0) >= least)
}

fn first(words: &Words) -> Option<&str> {
    words.all().next().map(|(_, word)| word.0)
}

fn main() {
    let words = Words::new(&["one", "three", "seven"]);
    for (number, word) in words.all() {
        println!("{number} {}", word.0);
    }
    println!("{}", long(&words, 4).count());
    println!("{:?}", first(&words));

    #[cfg(words_dropped)]
    {
        let all = words.all();
        drop(words);
        println!("{}", all.count());
    }
}
