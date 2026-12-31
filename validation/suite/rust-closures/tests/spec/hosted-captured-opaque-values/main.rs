//! `post` returns an opaque type that names the lifetime of `&self` and a
//! closure. Its bound `'static` says that the value borrows nothing, and that
//! still holds where another closure captures the value.

use std::cell::Cell;

struct Queue {
    posted: Cell<u32>,
}

impl Queue {
    fn post(&self, job: impl FnOnce() -> u32 + 'static) -> impl FnOnce() -> u32 + 'static {
        let number = self.posted.get() + 1;
        self.posted.set(number);
        move || number * 100 + job()
    }

    /// The same without the bound: the value may hold the borrow.
    #[cfg(no_bound)]
    fn post_here(&self, job: impl FnOnce() -> u32 + 'static) -> impl FnOnce() -> u32 {
        move || self.posted.get() + job()
    }

    fn call(&self, left: u32, right: u32) -> Box<dyn FnOnce() -> u32> {
        let posted = self.post(move || left * right);
        Box::new(move || posted() + 1)
    }

    fn forward(&self, job: impl FnOnce() -> u32 + 'static) -> impl FnOnce() -> String + 'static {
        let first = self.post(move || job() + 1);
        let second = self.post(|| 2);
        move || format!("{} {}", first(), second())
    }

    #[cfg(no_bound)]
    fn call_here(&self, left: u32) -> Box<dyn FnOnce() -> u32> {
        let posted = self.post_here(move || left);
        Box::new(move || posted() + 1)
    }
}

/// `'text` is the bound, and no more.
fn beside<'text>(_: &Queue, job: impl FnOnce() -> usize + 'text) -> impl FnOnce() -> usize + 'text {
    job
}

fn count<'text>(queue: &Queue, text: &'text str) -> impl FnOnce() -> usize + 'text {
    let counted = beside(queue, move || text.len());
    move || counted() * 2
}

#[cfg(shorter_bound)]
fn count_later<'text>(queue: &Queue, text: &'text str) -> impl FnOnce() -> usize + 'static {
    let counted = beside(queue, move || text.len());
    move || counted() * 2
}

fn main() {
    let text = String::from("four");
    let (call, forward, count) = {
        let queue = Queue {
            posted: Cell::new(0),
        };
        (queue.call(6, 7), queue.forward(|| 4), count(&queue, &text))
    };
    println!("{} / {} / {}", call(), forward(), count());
}
