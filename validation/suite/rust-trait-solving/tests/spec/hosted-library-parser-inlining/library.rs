// An optimized library crate (`-C opt-level=3`) whose published functions build
// deeply nested combinator parsers over an opaque `impl Parser` leaf beside a
// blanket `impl<F: FnMut(..)> Parser for F` must expand its small calls in
// linear time during metadata inlining (`settled_member` / `select_projection`
// / `bind_equalities_at`).

pub trait Parser<I> {
    type Output;
    type Error;
    fn parse(&mut self, i: I) -> Result<(I, Self::Output), Self::Error>;
}

impl<I, O, E, F> Parser<I> for F
where
    F: FnMut(I) -> Result<(I, O), E>,
{
    type Output = O;
    type Error = E;
    #[inline]
    fn parse(&mut self, i: I) -> Result<(I, O), E> {
        (self)(i)
    }
}

pub struct Choice<T>(T);

#[inline]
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
    #[inline]
    fn parse(&mut self, i: I) -> Result<(I, O), E> {
        self.0.0.parse(i)
    }
}

pub struct Preceded<F, G>(F, G);

#[inline]
pub fn preceded<F, G>(f: F, g: G) -> Preceded<F, G> {
    Preceded(f, g)
}

impl<I, O1, O2, E, F, G> Parser<I> for Preceded<F, G>
where
    F: Parser<I, Output = O1, Error = E>,
    G: Parser<I, Output = O2, Error = E>,
{
    type Output = O2;
    type Error = E;
    #[inline]
    fn parse(&mut self, i: I) -> Result<(I, O2), E> {
        let (i, _) = self.0.parse(i)?;
        self.1.parse(i)
    }
}

pub struct Map<F, G>(F, G);

#[inline]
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
    #[inline]
    fn parse(&mut self, i: I) -> Result<(I, O2), Self::Error> {
        let (i, o) = self.0.parse(i)?;
        Ok((i, (self.1)(o)))
    }
}

pub struct Leaf;

impl<'a> Parser<&'a str> for Leaf {
    type Output = &'a str;
    type Error = &'a str;
    #[inline]
    fn parse(&mut self, i: &'a str) -> Result<(&'a str, &'a str), &'a str> {
        Ok((i, i))
    }
}

pub fn ws_tag<'a>() -> impl Parser<&'a str, Output = &'a str, Error = &'a str> {
    Leaf
}

macro_rules! nest_choice {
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

pub fn parse_opaque_nested<'a>(s: &'a str) -> Result<(&'a str, usize), &'a str> {
    let mut p = map(
        preceded(nest_choice!(ws_tag()), nest_choice!(ws_tag())),
        |x: &str| x.len(),
    );
    p.parse(s)
}

pub fn parse_generic_nested<'a, P>(s: &'a str, tail: P) -> Result<(&'a str, usize), &'a str>
where
    P: Parser<&'a str, Output = &'a str, Error = &'a str>,
{
    let mut p = map(preceded(nest_choice!(ws_tag()), tail), |x: &str| x.len());
    p.parse(s)
}

pub fn parse_closure<'a>(s: &'a str) -> Result<(&'a str, usize), &'a str> {
    let mut p = map(
        |i: &'a str| Ok::<(&'a str, &'a str), &'a str>((i, i)),
        |x: &str| x.len(),
    );
    p.parse(s)
}
