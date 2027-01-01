// Deeply nested parser combinators with multiple associated types (`Output`
// and `Error`) and shared equality bounds must normalize and check in linear
// time without exponential recursion in `bind_impl_equalities` or
// `conditions_hold`.

use std::marker::PhantomData;

pub trait Parser<I> {
    type Output;
    type Error;
    fn parse(&mut self, i: I) -> Result<(I, Self::Output), Self::Error>;
}

pub struct Tag<E>(PhantomData<E>);

pub fn tag<E>() -> Tag<E> {
    Tag(PhantomData)
}

impl<I: Copy, E> Parser<I> for Tag<E> {
    type Output = I;
    type Error = E;
    fn parse(&mut self, i: I) -> Result<(I, I), E> {
        Ok((i, i))
    }
}

pub struct Choice<T>(T);

pub fn alt<T>(t: T) -> Choice<T> {
    Choice(t)
}

impl<I, O, E, A, B> Parser<I> for Choice<(A, B)>
where
    A: Parser<I, Output = O, Error = E>,
    B: Parser<I, Output = O, Error = E>,
{
    type Output = O;
    type Error = E;
    fn parse(&mut self, i: I) -> Result<(I, O), E> {
        self.0.0.parse(i)
    }
}

pub struct Preceded<F, G>(F, G);

pub fn preceded<F, G>(f: F, g: G) -> Preceded<F, G> {
    Preceded(f, g)
}

impl<I, E, F, G> Parser<I> for Preceded<F, G>
where
    F: Parser<I, Error = E>,
    G: Parser<I, Error = E>,
{
    type Output = G::Output;
    type Error = E;
    fn parse(&mut self, i: I) -> Result<(I, Self::Output), E> {
        let (i, _) = self.0.parse(i)?;
        self.1.parse(i)
    }
}

pub struct Map<F, G>(F, G);

pub fn map<F, G>(f: F, g: G) -> Map<F, G> {
    Map(f, g)
}

impl<I, O2, F, G> Parser<I> for Map<F, G>
where
    F: Parser<I>,
    G: FnMut(F::Output) -> O2,
{
    type Output = O2;
    type Error = F::Error;
    fn parse(&mut self, i: I) -> Result<(I, O2), Self::Error> {
        let (i, o) = self.0.parse(i)?;
        Ok((i, (self.1)(o)))
    }
}

macro_rules! nest_alt {
    ($leaf:expr) => {{
        let p = alt(($leaf, $leaf));
        let p = alt((p, alt(($leaf, $leaf))));
        let p = alt((p, alt(($leaf, $leaf))));
        let p = alt((p, alt(($leaf, $leaf))));
        let p = alt((p, alt(($leaf, $leaf))));
        let p = alt((p, alt(($leaf, $leaf))));
        let p = alt((p, alt(($leaf, $leaf))));
        let p = alt((p, alt(($leaf, $leaf))));
        let p = alt((p, alt(($leaf, $leaf))));
        let p = alt((p, alt(($leaf, $leaf))));
        let p = alt((p, alt(($leaf, $leaf))));
        let p = alt((p, alt(($leaf, $leaf))));
        let p = alt((p, alt(($leaf, $leaf))));
        let p = alt((p, alt(($leaf, $leaf))));
        p
    }};
}

fn parse_borrowed_inferred<'a>(s: &'a str) -> Result<(&'a str, &'a str), &'a str> {
    let mut p = nest_alt!(tag());
    p.parse(s)
}

fn parse_borrowed_concrete<'a>(s: &'a str) -> Result<(&'a str, &'a str), &'a str> {
    let mut p = nest_alt!(tag::<&'a str>());
    p.parse(s)
}

fn parse_scalar_concrete(s: u32) -> Result<(u32, u32), u32> {
    let mut p = nest_alt!(tag::<u32>());
    p.parse(s)
}

fn parse_mapped<'a>(s: &'a str) -> Result<(&'a str, usize), &'a str> {
    let mut p = map(preceded(nest_alt!(tag()), nest_alt!(tag())), |x: &str| {
        x.len()
    });
    p.parse(s)
}

#[cfg(mismatched_branch)]
fn bad(s: u32) -> Result<(u32, u32), u32> {
    let mut p = alt((tag::<u32>(), map(tag::<u32>(), |_| false)));
    p.parse(s)
}

fn main() {
    let (_, a) = parse_borrowed_inferred("alpha").unwrap();
    let (_, b) = parse_borrowed_concrete("beta").unwrap();
    let (_, c) = parse_scalar_concrete(42).unwrap();
    let (_, d) = parse_mapped("words").unwrap();
    println!("{a} {b} {c} {d}");
}
