//! `impl Editor<W>` of another crate is called with `W = &mut Vec<..>`. The
//! signature is that of `Editor`'s supertrait `Fn(W) -> W`: what the call
//! returns holds the borrow that it was given, and none of the editor's.

use editors::{append, counted};
use std::cell::Cell;

fn edit(items: &mut Vec<String>) {
    let suffix = String::from("!");
    let edited = append(&suffix)(&mut *items);
    // `edited` keeps `items` borrowed and not `suffix`.
    drop(suffix);
    edited.push("end".to_string());
    items.push(items.len().to_string());
}

fn same<'t>(text: &'t str) -> &'t str {
    let calls = Cell::new(0);
    let same = counted(&calls)(text);
    println!("{} call", calls.get());
    same
}

#[cfg(still_borrowed)]
fn swap(items: &mut Vec<String>) -> usize {
    let suffix = String::from("?");
    let edited = append(&suffix)(&mut *items);
    items.clear();
    edited.len()
}

/// A caller could read the text after it was freed.
#[cfg(longer)]
fn forever(text: &str) -> &'static str {
    let calls = Cell::new(0);
    let same = counted(&calls)(text);
    same
}

fn main() {
    let mut items = vec!["a".to_string(), "b".to_string()];
    edit(&mut items);
    println!("{items:?}");

    let text = String::from("a few words");
    println!("{}", same(&text));
}
