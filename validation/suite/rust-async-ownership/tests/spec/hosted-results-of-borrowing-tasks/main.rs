//! A future that builds its result out of borrows and the values that it awaits
//! meets a bound `Task<Page<'a, ..>>`. Its result type and the one in the bound
//! differ at most in lifetimes, which the region check compares.

use std::future::{Future, ready};
use std::pin::pin;
use std::task::{Context, Poll, Waker};

trait Task<T>: Future<Output = T> + Send {}

impl<T, F: Future<Output = T> + Send> Task<T> for F {}

trait Cursor: Send {
    fn next(&mut self) -> impl Future<Output = Option<u32>> + Send;
}

trait Source: Sync {
    type Cursor: Cursor;
    fn open(&self, start: u32) -> Self::Cursor;
}

struct Page<'a, C: Cursor + 'a> {
    title: &'a str,
    first: Option<u32>,
    rest: C,
}

fn page<'a, S: Source>(source: &'a S, title: &'a str) -> impl Task<Page<'a, S::Cursor>> {
    async move {
        let mut rest = source.open(7);
        let first = rest.next().await;
        #[cfg(borrows_a_local)]
        let local = String::from(title);
        #[cfg(borrows_a_local)]
        let title = &local;
        Page { title, first, rest }
    }
}

#[cfg(static_page)]
fn static_page<'a, S: Source + 'static>(
    source: &'a S,
    title: &'a str,
) -> impl Task<Page<'static, S::Cursor>> {
    async move {
        let rest = source.open(7);
        let first = None;
        Page { title, first, rest }
    }
}

struct Downwards(u32);

impl Cursor for Downwards {
    fn next(&mut self) -> impl Future<Output = Option<u32>> + Send {
        let next = self.0.checked_sub(1);
        self.0 = next.unwrap_or(0);
        ready(next)
    }
}

struct Counter;

impl Source for Counter {
    type Cursor = Downwards;

    fn open(&self, start: u32) -> Downwards {
        Downwards(start)
    }
}

fn finish<T>(task: impl Task<T>) -> T {
    let mut task = pin!(task);
    let mut context = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(result) = task.as_mut().poll(&mut context) {
            return result;
        }
    }
}

fn main() {
    let title = String::from("numbers");
    let mut page = finish(page(&Counter, &title));
    println!("{} {:?}", page.title, page.first);
    println!("{:?}", finish(page.rest.next()));
}
