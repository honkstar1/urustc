//! An async block or closure gives a value whose type has lifetimes, also where
//! the expression names none, as `Word { text }` does. Each of them is the
//! lifetime of the borrow that the value holds.

use std::any::Any;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

struct Word<'a> {
    text: &'a str,
}

fn finish<F: Future>(future: F) -> F::Output {
    match pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("nothing here waits"),
    }
}

/// An object beside the word: its `'static` is no lifetime of the word.
fn beside_an_object<'a>(text: &'a str) -> (Word<'a>, Box<dyn Any>) {
    finish(async { (Word { text }, Box::new(7u8) as Box<dyn Any>) })
}

fn or_an_object<'a>(text: &'a str) -> Result<Vec<Word<'a>>, Box<dyn Any>> {
    finish(async {
        let words = text.split(' ').map(|text| Word { text });
        Ok(words.collect())
    })
}

/// Two borrows, and each keeps its own lifetime.
fn both<'a, 'b>(first: &'a str, second: &'b str) -> (&'a str, &'b str) {
    let pair = async || (Word { text: first }, second);
    let (word, rest) = finish(pair());
    (word.text, rest)
}

fn in_order<'a, 'b>(first: &'a str, second: &'b str) -> (&'a str, &'b str) {
    let pair = || async { (Word { text: first }, Word { text: second }) };
    let (one, two) = finish(pair());
    (one.text, two.text)
}

#[cfg(block)]
fn longer<'a>(_: &'a str, short: &str) -> &'a str {
    let (word, _) = finish(async { (Word { text: short }, 1) });
    word.text
}

#[cfg(closure)]
fn longer<'a>(_: &'a str, short: &str) -> &'a str {
    let word = async || Word { text: short };
    finish(word()).text
}

#[cfg(beside)]
fn longer<'a>(long: &'a str, short: &str) -> &'a str {
    let pair = || async { (Word { text: long }, short) };
    finish(pair()).1
}

fn main() {
    let long = String::from("long text");
    {
        let short = String::from("short");
        let (word, object) = beside_an_object(&short);
        println!("{} {:?}", word.text, object.downcast_ref::<u8>());
        println!("{:?}", both(&long, &short));
        println!("{:?}", in_order(&long, &short));
    }
    let words = or_an_object(&long).unwrap_or_default();
    println!("{} {}", words.len(), words[1].text);

    // With any of these functions, `kept` is a string that was freed.
    #[cfg(any(block, closure, beside))]
    {
        let kept = {
            let short = String::from("short");
            longer(&long, &short)
        };
        println!("{kept}");
    }
}
