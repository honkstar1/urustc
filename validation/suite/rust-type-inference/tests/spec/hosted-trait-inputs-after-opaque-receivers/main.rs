//! Calling a trait method on an opaque `impl Trait` receiver, or assuming the
//! trait on an unrelated type parameter, must not stop a later call on a
//! concrete receiver from deciding its open input parameter before coercing
//! arguments. Likewise, a single blanket impl whose `where`-clauses bind that
//! input parameter still decides it before coercing a borrowed argument.

trait ParseError<I> {}

struct ErrAt<I>(I);

impl<I> ParseError<I> for ErrAt<I> {}

enum Failure<E> {
    Error(E),
}

type ParseResult<I, O, E = ErrAt<I>> = Result<(I, O), Failure<E>>;
type TextError<'a> = ErrAt<&'a str>;
type TextResult<'a, O> = ParseResult<&'a str, O, TextError<'a>>;

trait Parser<Input> {
    type Output;
    type Error: ParseError<Input>;

    fn parse(&mut self, input: Input) -> ParseResult<Input, Self::Output, Self::Error>;
}

impl<I, O, E: ParseError<I>, F> Parser<I> for F
where
    F: FnMut(I) -> ParseResult<I, O, E>,
{
    type Output = O;
    type Error = E;

    fn parse(&mut self, input: I) -> ParseResult<I, Self::Output, Self::Error> {
        self(input)
    }
}

fn prefix_opaque<I, E: ParseError<I>>() -> impl Parser<I, Output = (), Error = E> {
    move |input: I| Ok((input, ()))
}

fn on_lower<'a, T, F>(text: &'a str, lower: &str, mut parser: F) -> Option<(T, &'a str)>
where
    F: FnMut(&str) -> TextResult<'_, T>,
{
    let (rest, value) = parser(lower).ok()?;
    let consumed = lower.len() - rest.len();
    Some((value, &text[consumed..]))
}

fn parse_braced(input: &str) -> TextResult<'_, usize> {
    match input.strip_prefix('{') {
        Some(rest) => Ok((rest, rest.len())),
        None => Err(Failure::Error(ErrAt(input))),
    }
}

fn run_parser<P: Parser<I>, I>(mut parser: P, input: I) -> ParseResult<I, P::Output, P::Error> {
    parser.parse(input)
}

fn after_closure_opaque(text: &str) -> usize {
    let lower = text.to_lowercase();
    if let Some(((), rest)) = on_lower(text, &lower, |i| prefix_opaque().parse(i))
        && rest.is_empty()
    {
        return 0;
    }
    let upper = text.to_ascii_uppercase();
    if let Ok((rest, n)) = parse_braced.parse(&upper) {
        return n + rest.len();
    }
    0
}

fn after_direct_opaque(text: &str) -> usize {
    let _: TextResult<'_, ()> = prefix_opaque().parse(text);
    let upper = text.to_ascii_uppercase();
    let method = match parse_braced.parse(&upper) {
        Ok((_, n)) => n,
        Err(_) => 0,
    };
    let path = match Parser::parse(&mut parse_braced, &upper) {
        Ok((_, n)) => n,
        Err(_) => 0,
    };
    method + path
}

fn under_unrelated_bound<P: Parser<&'static str>>(_other: P, text: &str) -> usize {
    let upper = text.to_ascii_uppercase();
    match parse_braced.parse(&upper) {
        Ok((_, n)) => n,
        Err(_) => 0,
    }
}

fn via_generic_call(text: &str) -> usize {
    let upper = text.to_ascii_uppercase();
    match run_parser(parse_braced, &upper) {
        Ok((_, n)) => n,
        Err(_) => 0,
    }
}

fn main() {
    println!("{}", after_closure_opaque("{ab}"));
    println!("{}", after_direct_opaque("{abc}"));
    println!("{}", under_unrelated_bound(parse_braced, "{abcd}"));
    println!("{}", via_generic_call("{abcde}"));

    #[cfg(wrong)]
    {
        let n = 42u32;
        let _ = parse_braced.parse(&n);
    }
}
