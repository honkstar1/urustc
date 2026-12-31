//! What a `Peekable<Words<'a>>` drops is an item, `Result<&'a str, Box<dyn
//! Error>>`. Its destructor runs for the error alone, which is `'static`, so
//! the text may change while the iterator waits to be dropped.

use std::error::Error;
use std::rc::Rc;

type AnyError = Box<dyn Error + Send + Sync>;

/// Yields words, and an error for one that is no word.
struct Words<'a>(std::str::Split<'a, char>);

fn words(text: &str) -> Words<'_> {
    Words(text.split(' '))
}

impl<'a> Iterator for Words<'a> {
    type Item = Result<&'a str, AnyError>;
    fn next(&mut self) -> Option<Self::Item> {
        let word = self.0.next()?;
        if word.chars().all(char::is_alphabetic) {
            Some(Ok(word))
        } else {
            Some(Err(format!("no word: {word}").into()))
        }
    }
}

/// An error whose type names no lifetime either.
struct Failure(Rc<dyn Error>);

struct Checked<'a>(Words<'a>);

impl<'a> Iterator for Checked<'a> {
    type Item = Result<&'a str, Failure>;
    fn next(&mut self) -> Option<Self::Item> {
        Some(
            self.0
                .next()?
                .map_err(|error| Failure(Rc::from(error as Box<dyn Error>))),
        )
    }
}

/// Prints its text when it is dropped.
struct Guard<'a>(&'a str);

impl Drop for Guard<'_> {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn own_error(text: &mut String) {
    let mut words = words(text).peekable();
    println!("{:?}", words.next());
    println!("{:?}", words.peek().map(|word| word.is_err()));
    text.push('!');
}

fn named_error(text: &mut String) {
    let mut words = Checked(words(text)).peekable();
    while let Some(Ok(word)) = words.peek() {
        println!("{word}");
        words.next();
    }
    if let Some(Err(Failure(error))) = words.peek() {
        println!("{error}");
    }
    text.push('?');
}

/// The closure's result names `limit`, but no destructor reads it.
fn from_closure(limit: &mut u32) {
    let shared = &*limit;
    let mut pairs = (0..3)
        .map(|n| {
            let error: AnyError = format!("above {n}").into();
            (error, shared)
        })
        .peekable();
    if let Some((error, limit)) = pairs.peek() {
        println!("{error} {limit}");
    }
    *limit += 1;
}

/// Only the first text is read by the guards.
fn one_of_two(first: &mut String, second: &mut String) {
    let mut both = first
        .split(' ')
        .zip(second.split(' '))
        .map(|(a, b)| (Guard(a), b))
        .peekable();
    println!("{:?}", both.peek().map(|pair| pair.1));
    second.clear();
    #[cfg(guarded)]
    first.clear();
}

#[cfg(borrowing_object)]
fn wrong<'a>(text: &'a mut String, calls: impl Fn(&'a str) -> Box<dyn Fn() + 'a>) {
    let mut waiting = text.split(' ').map(calls).peekable();
    waiting.peek();
    text.clear();
}

#[cfg(guard_item)]
fn wrong(text: &mut String) {
    let mut guards = words(text).map(|word| word.map(Guard)).peekable();
    guards.peek();
    text.clear();
}

fn main() {
    let mut text = "one two 3 four".to_string();
    own_error(&mut text);
    named_error(&mut text);
    let mut limit = 7;
    from_closure(&mut limit);
    let mut second = "x y".to_string();
    one_of_two(&mut text, &mut second);
    println!("{text} {limit} {second:?}");
}
