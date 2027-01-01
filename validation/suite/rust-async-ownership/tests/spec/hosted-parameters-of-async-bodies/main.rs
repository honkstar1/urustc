//! The body of an `async` function moves each argument to a variable of its
//! own, whose lifetimes are not those of the signature. A `mut` parameter may
//! then hold a borrow of a local, which a plain function's may not.

use std::pin::pin;
use std::task::{Context, Poll, Waker};

fn finish<F: Future>(future: F) -> F::Output {
    let mut context = Context::from_waker(Waker::noop());
    match pin!(future).poll(&mut context) {
        Poll::Ready(output) => output,
        Poll::Pending => unreachable!("nothing here waits"),
    }
}

struct Request<'a> {
    name: &'a str,
    allowed: &'a dyn Fn(u32) -> bool,
}

async fn count(request: Request<'_>) -> String {
    let allowed = (0..10).filter(|&n| (request.allowed)(n)).count();
    format!("{}: {allowed}", request.name)
}

/// Narrows the request that it was given, for the call it waits for.
async fn count_even(mut request: Request<'_>, least: u32) -> String {
    let outer = request.allowed;
    let allowed = |n| n % 2 == 0 && n >= least && outer(n);
    request.allowed = &allowed;
    let name = format!("even {}", request.name);
    request.name = &name;
    count(request).await
}

/// A list takes a borrow of a local too.
async fn longest(mut words: Vec<&str>, suffix: &str) -> usize {
    let word = format!("{}{suffix}", words[0]);
    words.push(&word);
    words.iter().map(|word| word.len()).max().unwrap_or(0)
}

struct Cursor<'a>(&'a [u8]);

impl Cursor<'_> {
    async fn sum_reversed(mut self) -> Vec<u8> {
        let mut bytes = self.0.to_vec();
        bytes.reverse();
        self.0 = &bytes;
        let mut sums = Vec::new();
        while let [first, rest @ ..] = self.0 {
            sums.push(first + sums.last().unwrap_or(&0));
            self.0 = rest;
        }
        sums
    }
}

#[cfg(plain)]
fn plain(mut words: Vec<&str>) -> usize {
    let word = words.concat();
    words.push(&word);
    words.len()
}

/// The result still has the signature's lifetime.
#[cfg(returned)]
async fn returned<'a>(mut word: &'a str) -> &'a str {
    let longer = format!("{word}!");
    word = &longer;
    word
}

fn main() {
    let request = Request {
        name: "small",
        allowed: &|n| n < 7,
    };
    println!("{}", finish(count_even(request, 2)));
    println!("{}", finish(longest(vec!["one", "three"], "-two-three")));
    println!("{:?}", finish(Cursor(&[1, 2, 3]).sum_reversed()));
    // So does the body of an `async` closure.
    let shorten = async |mut word: &str| {
        let local = word.replace('-', "");
        word = &local;
        word.len()
    };
    println!("{}", finish(shorten("a-b-c")));
}
