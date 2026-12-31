//! `report(&error)` takes a `&str`. What `error` is, a `String`, follows from
//! the `collect()` before it. The borrow alone would make it a `str`.

use std::num::ParseIntError;
use std::ops::Deref;

fn report(line: usize, message: &str) -> usize {
    println!("line {line}: {message}");
    message.len()
}

fn number<T: TryFrom<u64>>(word: &str) -> Result<T, String> {
    let wide: u64 = word.parse().map_err(|e: ParseIntError| e.to_string())?;
    wide.try_into().map_err(|_| format!("{word} is too large"))
}

/// The arm's result says nothing of the error, as `report` is done with it.
fn numbers<T: TryFrom<u64>>(line: usize, text: &str) -> Result<Vec<T>, usize> {
    match text.split(' ').map(|word| number(word)).collect() {
        Ok(numbers) => Ok(numbers),
        Err(error) => Err(report(line, &error)),
    }
}

struct Problem {
    text: String,
}

impl Deref for Problem {
    type Target = str;
    fn deref(&self) -> &str {
        &self.text
    }
}

/// A type of this crate that derefs, and a `let` in place of a call.
fn longest(words: Vec<&str>) -> usize {
    let checked = words.into_iter().map(|word| match word.len() {
        0..=5 => Ok(word.len()),
        _ => Err(Problem {
            text: word.to_uppercase(),
        }),
    });
    let lengths = checked.collect();
    if let Err::<Vec<usize>, _>(problem) = lengths {
        let text: &str = &problem;
        return text.len() * 100;
    }
    lengths.map_or(0, |lengths| lengths.into_iter().max().unwrap_or(0))
}

/// The assignment comes after the borrow, which has chosen `str` by then.
#[cfg(later)]
fn later() -> usize {
    let mut message = Default::default();
    let length = report(0, &message);
    message = String::from("too late");
    length + message.len()
}

/// An error that is no text stays one.
#[cfg(no_text)]
fn no_text(words: Vec<Result<u8, usize>>) -> Result<Vec<u8>, usize> {
    match words.into_iter().collect() {
        Ok(numbers) => Ok(numbers),
        Err(error) => Err(report(0, &error)),
    }
}

fn main() {
    println!("{:?}", numbers::<u8>(1, "1 20 200"));
    println!("{:?}", numbers::<u8>(2, "1 20 300"));
    println!("{:?}", numbers::<u32>(3, "1 x"));
    println!("{}", longest(vec!["one", "three"]));
    println!("{}", longest(vec!["one", "seventeen"]));
}
