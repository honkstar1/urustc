//! In `one_of(end.map(Some), any.map(|_| None))` the input of `any` is known
//! only when `one_of` is called. To ask before that whether `|_| None` takes
//! the tokens of an unknown input must not decide what those tokens are.

use std::marker::PhantomData;

trait Input: Copy {
    type Token;
    fn next(&mut self) -> Option<Self::Token>;
}

impl Input for &str {
    type Token = char;
    fn next(&mut self) -> Option<char> {
        let mut chars = self.chars();
        let next = chars.next();
        *self = chars.as_str();
        next
    }
}

impl Input for &[u8] {
    type Token = u8;
    fn next(&mut self) -> Option<u8> {
        let (first, rest) = self.split_first()?;
        *self = rest;
        Some(*first)
    }
}

trait Parser<I, O> {
    fn parse(&mut self, input: &mut I) -> Option<O>;

    fn map<G: FnMut(O) -> P, P>(self, with: G) -> Map<Self, G, I, O>
    where
        Self: Sized,
    {
        Map(self, with, PhantomData)
    }
}

struct Map<F, G, I, O>(F, G, PhantomData<(I, O)>);

impl<F: Parser<I, O>, G: FnMut(O) -> P, I, O, P> Parser<I, P> for Map<F, G, I, O> {
    fn parse(&mut self, input: &mut I) -> Option<P> {
        self.0.parse(input).map(&mut self.1)
    }
}

impl<I: Input, O, F: FnMut(&mut I) -> Option<O>> Parser<I, O> for F {
    fn parse(&mut self, input: &mut I) -> Option<O> {
        self(input)
    }
}

/// Tries one parser and then the other one from the same place.
fn one_of<I: Input, O>(
    mut first: impl Parser<I, O>,
    mut second: impl Parser<I, O>,
) -> impl Parser<I, O> {
    move |input: &mut I| {
        let start = *input;
        first.parse(input).or_else(|| {
            *input = start;
            second.parse(input)
        })
    }
}

/// Parses any one token.
fn any<I: Input>(input: &mut I) -> Option<I::Token> {
    input.next()
}

/// Skips tokens until `end` applies, and counts them.
fn until<'a, O>(end: impl Parser<&'a str, O>) -> impl Parser<&'a str, (usize, O)> {
    let mut next = one_of(end.map(Some), any.map(|_| None));
    move |input: &mut &'a str| {
        let mut skipped = 0;
        loop {
            match next.parse(input)? {
                Some(found) => return Some((skipped, found)),
                None => skipped += 1,
            }
        }
    }
}

fn digit(input: &mut &str) -> Option<u32> {
    input.next()?.to_digit(10)
}

fn larger(input: &mut &[u8]) -> Option<u8> {
    one_of(any.map(|byte| byte + 1), any.map(|_| 0)).parse(input)
}

#[cfg(wrong_token)]
fn wrong(input: &mut &str) -> Option<u8> {
    one_of(any.map(|byte: u8| byte), any.map(|_| 0)).parse(input)
}

fn main() {
    let mut text = "ab7c5";
    let mut number = until(digit);
    println!("{:?} {text}", number.parse(&mut text));
    println!("{:?} {text}", number.parse(&mut text));
    println!("{:?} {text:?}", number.parse(&mut text));
    let mut bytes: &[u8] = b"xy";
    println!(
        "{:?} {:?} {:?}",
        larger(&mut bytes),
        larger(&mut bytes),
        larger(&mut bytes)
    );
}
