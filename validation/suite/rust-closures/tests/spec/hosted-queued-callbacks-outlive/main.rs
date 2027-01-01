//! `F: 'static` of `fn queue<F: FnOnce() -> u32 + 'static>(job: F) ->
//! Handle<F::Output>` is asked of what the closure at the call captures, also
//! when the result names `F::Output` only.

use std::cell::{Cell, RefCell};
use std::marker::PhantomData;
use std::rc::Rc;

/// The place of a job's result in the queue.
struct Handle<T>(usize, PhantomData<T>);

#[derive(Default)]
struct Queue(RefCell<Vec<Box<dyn FnOnce() -> u32>>>);

impl Queue {
    fn push<F: FnOnce() -> u32 + 'static>(&self, job: F) -> Handle<F::Output> {
        let mut jobs = self.0.borrow_mut();
        jobs.push(Box::new(job));
        Handle(jobs.len() - 1, PhantomData)
    }

    fn run(self) -> Vec<u32> {
        self.0.into_inner().into_iter().map(|job| job()).collect()
    }
}

struct Repeat<F>(F);

impl<F: FnMut() -> Option<u32>> Iterator for Repeat<F> {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        (self.0)()
    }
}

fn boxed<I: Iterator + 'static>(items: I) -> Box<dyn Iterator<Item = I::Item>> {
    Box::new(items)
}

fn main() {
    let queue = Queue::default();
    let count = Rc::new(Cell::new(1));
    let shared = count.clone();
    let first = queue.push(move || shared.get() * 10);
    let second = {
        let text = String::from("question");
        #[cfg(borrowed)]
        queue.push(|| text.len() as u32);
        #[cfg(moved_reference)]
        {
            let text = &text;
            queue.push(move || text.len() as u32);
        }
        queue.push(move || text.len() as u32)
    };
    count.set(7);
    let results = queue.run();
    println!("{} {}", results[first.0], results[second.0]);

    let mut items = {
        let start = Cell::new(0);
        #[cfg(within_an_adapter)]
        boxed(Repeat(|| Some(start.get())));
        boxed(Repeat(move || {
            start.set(start.get() + 2);
            (start.get() < 7).then(|| start.get())
        }))
    };
    println!("{:?} {}", items.next(), items.sum::<u32>());
}
