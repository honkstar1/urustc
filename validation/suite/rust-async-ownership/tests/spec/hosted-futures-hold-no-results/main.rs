//! The future of an async closure's call holds the closure and the
//! arguments. What it will give is no part of it, so a `'static` future may
//! have a result that borrows, or come of a function that returns any future.

use std::future::Future;
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

fn run<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut context) {
            return value;
        }
    }
}

/// Stores the future, which therefore has to be `'static`.
struct Later<T>(Pin<Box<dyn Future<Output = T>>>);

fn later<I, A, T>(input: I, make: impl FnOnce(I) -> A) -> Later<T>
where
    A: Future<Output = T> + 'static,
{
    Later(Box::pin(make(input)))
}

/// Nothing is said about how long `Fut` lives. The future holds `job` only,
/// until it is polled.
fn job_later<F, Fut>(job: F) -> Later<()>
where
    F: FnOnce(usize) -> Fut + 'static,
    Fut: Future<Output = ()>,
{
    later(3, async move |times| {
        for _ in 1..times {
            println!("not yet");
        }
        job(times).await
    })
}

/// A captured value of an associated type, which has a clause.
trait Shelf {
    type Book: Copy + std::fmt::Debug;
}

impl Shelf for &u8 {
    type Book = char;
}

fn book_later<S: Shelf>(_: S, book: S::Book) -> Later<String>
where
    S::Book: 'static,
{
    later((), async move |()| format!("{book:?}"))
}

/// The result may be a borrow of `words`, but the future holds no such thing.
fn none_of<'a>(words: &'a [String]) -> Later<Option<&'a String>> {
    let count = words.len();
    later(1, async move |more: usize| -> Option<&'a String> {
        println!("none of {}", count + more);
        None
    })
}

// Here the future holds the borrow.
#[cfg(captured)]
fn denied<'a>(words: &'a [String]) -> Later<Option<&'a String>> {
    later((), async move |()| -> Option<&'a String> { words.first() })
}

#[cfg(argument)]
fn denied<'a>(words: &'a [String]) -> Later<Option<&'a String>> {
    later(
        words,
        async move |words: &'a [String]| -> Option<&'a String> { words.first() },
    )
}

fn main() {
    run(job_later(async |times| println!("done after {times}")).0);
    println!("{}", run(book_later(&1, 'b').0));
    let words = [String::from("one"), String::from("two")];
    println!("{:?}", run(none_of(&words).0).or(words.last()));
}
