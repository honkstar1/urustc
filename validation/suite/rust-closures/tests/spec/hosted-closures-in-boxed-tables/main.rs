//! `Box::new([|word| word.len()])` for a `Box<[fn(Word) -> usize]>`: the box
//! can't hold a slice, yet the slice tells each closure what it is given.

use std::fmt::Debug;
use std::rc::Rc;

#[derive(Clone, Copy)]
struct Word<'a> {
    text: &'a str,
    line: usize,
}

impl Word<'_> {
    fn length(self) -> usize {
        self.text.len()
    }
}

fn next_line(word: Word) -> usize {
    word.line + 1
}

type Rule = for<'a> fn(Word<'a>) -> usize;

fn rules() -> Box<[Rule]> {
    Box::new([|word| word.length(), |word| word.line, next_line])
}

/// A row of the table may hold more than the closure.
fn named() -> Box<[(&'static str, Rule)]> {
    Box::new([
        ("length", |word| word.length()),
        ("line", |word| word.line * 10),
    ])
}

/// Blocks, branches and arms pass on what they are expected to give.
fn chosen(long: bool) -> Rc<[Rule]> {
    Rc::new(if long {
        [|word| word.length() * 100, |word| word.line * 100]
    } else {
        let _ = "short";
        [|word| word.length(), |word| word.line]
    })
}

fn object(limit: Option<usize>) -> Box<dyn Fn(Word) -> bool> {
    match limit {
        Some(limit) => Box::new({
            let limit = limit + 1;
            move |word| word.length() < limit
        }),
        None => Box::new(|word| word.line > 0),
    }
}

/// An element may unsize to what the slice holds.
fn values() -> Box<[&'static dyn Debug]> {
    Box::new([&1, &"two", &[3.0]])
}

/// Here the closure is typed before anything is expected of it.
#[cfg(early)]
fn early() -> Box<[Rule]> {
    let rules = [|word| word.length()];
    Box::new(rules)
}

/// The expected element is one type, and this is another.
#[cfg(other_input)]
fn other_input() -> Box<[Rule]> {
    Box::new([|word| word.length(), |text: &str| text.len()])
}

fn main() {
    let word = Word {
        text: "melon",
        line: 3,
    };
    let all: Vec<usize> = rules().iter().map(|rule| rule(word)).collect();
    println!("{all:?}");
    for (name, rule) in named() {
        println!("{name} {}", rule(word));
    }
    for long in [true, false] {
        println!("{:?}", chosen(long).iter().map(|rule| rule(word)).max());
    }
    println!("{} {}", object(Some(4))(word), object(None)(word));
    println!("{:?}", values());
}
