//! A variable has lifetimes of its own, also if the call that gives its first
//! value names one: `Vec::<&'a str>::new()` can become a vector of shorter
//! borrows, as long as nothing needs it to be a `Vec<&'a str>` later.

use std::cell::Cell;

fn words<'a>(known: &'a str, text: &str) -> usize {
    let mut all = Vec::<&'a str>::new();
    all.push(known);
    all.extend(text.split(' '));
    all.len()
}

fn kept<'a>(cell: &Cell<&'a str>) -> Vec<&'a str> {
    vec![cell.get()]
}

fn with_local(cell: &Cell<&'static str>) -> String {
    let local = String::from("local");
    let mut all = kept(cell);
    all.push(&local);
    all.join(" ")
}

fn assigned_later(cell: &Cell<&'static str>) -> String {
    let local = String::from("later");
    let mut all;
    all = kept(cell);
    all.push(&local);
    all.join(" ")
}

fn either<'a>(long: &Cell<&'static str>, short: &Cell<&'a str>, first: bool) -> Vec<&'a str> {
    let all;
    if first {
        all = kept(long);
    } else {
        all = kept(short);
    }
    all
}

#[cfg(returned)]
fn collected<'a>(known: &'a str, text: &str) -> Vec<&'a str> {
    let mut all = Vec::<&'a str>::new();
    all.push(known);
    all.push(text);
    all
}

#[cfg(invariant)]
fn replaced<'a>(known: &'a str, text: &str) -> usize {
    let cell = Cell::<&'a str>::new(known);
    cell.set(text);
    cell.get().len()
}

fn main() {
    let text = String::from("two three");
    println!("{} words", words("one", &text));

    let cell = Cell::new("static");
    println!("{}, {}", with_local(&cell), assigned_later(&cell));

    let short = Cell::new(text.as_str());
    println!("{:?}", either(&cell, &short, true));
    println!("{:?}", either(&cell, &short, false));

    #[cfg(returned)]
    println!("{:?}", collected("one", &text));
    #[cfg(invariant)]
    println!("{}", replaced("one", &text));
}
