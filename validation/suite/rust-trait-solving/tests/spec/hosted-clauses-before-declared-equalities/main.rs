//! A clause such as `P::IntoIter: Iterator<Item = Token>` comes before what
//! the trait declares of `P::IntoIter`, whose items are `P::Item`. The
//! function may then not know that the two are the same.

#[derive(Debug, PartialEq)]
struct Token(u8);

fn collect<P>(parts: P) -> Vec<Token>
where
    P: IntoIterator,
    P::IntoIter: ExactSizeIterator + Iterator<Item = Token>,
{
    let mut parts = parts.into_iter();
    let count = parts.len();
    let first: Option<Token> = parts.next();
    let rest: Vec<_> = parts.collect();
    let mut all = rest;
    all.extend(first);
    assert_eq!(all.len(), count);
    all
}

fn sum<'a, P: IntoIterator>(parts: P) -> u32
where
    P::IntoIter: Iterator<Item = &'a Token>,
{
    let mut sum = 0;
    for part in parts {
        sum += u32::from(part.0);
    }
    sum
}

trait Field {
    type Code: Coding<Out = Self::Raw>;
    type Raw;
    fn code(self) -> Self::Code;
}

trait Coding {
    type Out;
    fn out(&self) -> Self::Out;
}

impl Coding for u8 {
    type Out = Token;
    fn out(&self) -> Token {
        Token(*self)
    }
}

impl Field for bool {
    type Code = u8;
    type Raw = Token;
    fn code(self) -> u8 {
        self.into()
    }
}

fn coded<F: Field>(field: F) -> Token
where
    F::Code: Coding<Out = Token>,
{
    field.code().out()
}

#[cfg(declared)]
fn wrong<P: IntoIterator>(parts: P) -> Option<P::Item>
where
    P::IntoIter: Iterator<Item = Token>,
{
    parts.into_iter().next()
}

#[cfg(two_clauses)]
fn wrong<P: IntoIterator>(parts: P)
where
    P::IntoIter: Iterator<Item = Token>,
    P::IntoIter: Iterator<Item = u8>,
{
    parts.into_iter().next();
}

fn main() {
    println!("{:?}", collect([Token(1), Token(2), Token(3)]));
    println!("{}", sum(&[Token(4), Token(5)]));
    println!("{:?}", coded(true));
}
