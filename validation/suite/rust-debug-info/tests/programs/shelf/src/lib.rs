//! A library whose generic functions are compiled for its users.

pub struct Shelf<T> {
    books: Vec<T>,
    room: usize,
}

impl<T> Shelf<T> {
    pub fn new(room: usize) -> Self {
        Shelf {
            books: Vec::new(),
            room,
        }
    }

    pub fn put(&mut self, book: T) -> Option<usize> {
        let left = self.room.checked_sub(self.books.len() + 1)?;
        self.books.push(book);
        Some(left) // [put]
    }
}

pub fn count(pages: u32) -> u32 {
    let sheets = pages.div_ceil(2);
    sheets.max(1) // [count]
}

#[inline]
pub fn short(pages: u32) -> bool {
    let limit = 100;
    pages < limit // [short]
}

pub fn each<T, F: FnMut(&T)>(items: &[T], mut see: F) -> usize {
    let mut seen = 0;
    for item in items {
        see(item);
        seen += 1; // [each]
    }
    seen
}
