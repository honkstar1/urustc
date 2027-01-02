//! Uses a library that was compiled in another folder.

use shelf::{Shelf, count, each, short};

struct Book {
    pages: u32,
}

fn main() {
    let mut shelf = Shelf::new(3);
    let book = Book { pages: 31 };
    let sheets = count(book.pages);
    let quick = short(book.pages);
    let left = shelf.put(book);
    let mut total = 0;
    each(&[1u64, 2], |&item| {
        total += item; // [item]
    });
    println!("{sheets} {quick} {left:?} {total}"); // [end]
}
