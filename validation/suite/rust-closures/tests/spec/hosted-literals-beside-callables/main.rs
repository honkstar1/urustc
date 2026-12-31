//! A trait has an impl for each callable and one for `u8`. The literal in
//! `0.parse(..)` has no type yet, but a number is never callable, so it is a
//! `u8`.

trait Parser<I, O> {
    fn parse(&mut self, input: &mut I) -> Option<O>;
}

impl<I, O, F: FnMut(&mut I) -> Option<O>> Parser<I, O> for F {
    fn parse(&mut self, input: &mut I) -> Option<O> {
        self(input)
    }
}

/// The next byte, if it is this one.
impl<I: Iterator<Item = u8> + Clone> Parser<I, u8> for u8 {
    fn parse(&mut self, input: &mut I) -> Option<u8> {
        let mut ahead = input.clone();
        let next = ahead.next().filter(|next| next == self);
        if next.is_some() {
            *input = ahead;
        }
        next
    }
}

/// One after the other.
impl<I, A, B, P: Parser<I, A>, Q: Parser<I, B>> Parser<I, (A, B)> for (P, Q) {
    fn parse(&mut self, input: &mut I) -> Option<(A, B)> {
        let first = self.0.parse(input);
        first.and_then(|first| self.1.parse(input).map(|second| (first, second)))
    }
}

fn any<I: Iterator<Item = u8>>(input: &mut I) -> Option<u8> {
    input.next()
}

fn terminated<I, O, E>(
    mut parser: impl Parser<I, O>,
    mut end: impl Parser<I, E>,
) -> impl Parser<I, O> {
    move |input: &mut I| {
        let value = parser.parse(input);
        value.filter(|_| end.parse(input).is_some())
    }
}

/// The same for a float and a callable without inputs.
trait Setting {
    fn level(&self) -> u32;
}

impl Setting for f32 {
    fn level(&self) -> u32 {
        (*self * 10.0) as u32
    }
}

impl<F: Fn() -> u32> Setting for F {
    fn level(&self) -> u32 {
        self() * 100
    }
}

// With a second type of numbers, the literal is an `i32`, which has no impl.
#[cfg(two_numbers)]
impl Setting for u8 {
    fn level(&self) -> u32 {
        1
    }
}

#[cfg(two_numbers)]
impl Setting for u16 {
    fn level(&self) -> u32 {
        2
    }
}

#[cfg(two_numbers)]
fn denied() -> u32 {
    3.level()
}

#[cfg(called)]
fn denied() -> u32 {
    let level = 3;
    level()
}

fn main() {
    let mut input = [0, 7, 0, 9, 5, 5].into_iter();
    println!("{:?}", 0.parse(&mut input));
    println!("{:?}", terminated(any, 0).parse(&mut input));
    println!("{:?}", (9, (any, 5)).parse(&mut input));
    println!("{:?} {:?}", 1.parse(&mut input), input.next());
    println!("{} {}", 2.5.level(), (|| 3).level());
}
