//! `Self::Error::Empty` names a variant of the enum that the associated type
//! `Error` is, as a value and as a pattern. An alias of its own parameter,
//! `type Same<T> = T`, names the struct that its argument is.

trait Parse {
    type Error;
    type Token;
    fn parse(text: &str) -> Result<Self::Token, Self::Error>;
    fn show(token: &Self::Token) -> String;
}

#[derive(Debug)]
enum Problem<T> {
    Empty,
    Letter(T),
    Long { length: usize, allowed: usize },
}

enum Token {
    Number(u32),
    Range { from: u32, to: u32 },
    Star,
}

struct Ranges;

impl Parse for Ranges {
    type Error = Problem<char>;
    type Token = Token;

    fn parse(text: &str) -> Result<Self::Token, Self::Error> {
        if text.is_empty() {
            return Err(Self::Error::Empty);
        }
        if text.len() > 4 {
            return Err(Self::Error::Long {
                length: text.len(),
                allowed: 4,
            });
        }
        if text == "*" {
            return Ok(Self::Token::Star);
        }
        let mut parts = [0, 0];
        let mut at = 0;
        for letter in text.chars() {
            match letter.to_digit(10) {
                Some(digit) => parts[at] = parts[at] * 10 + digit,
                None if letter == '-' && at == 0 => at = 1,
                None => return Err(Self::Error::Letter(letter)),
            }
        }
        let [from, to] = parts;
        if at == 0 {
            Ok(Self::Token::Number(from))
        } else {
            Ok(Self::Token::Range { from, to })
        }
    }

    fn show(token: &Self::Token) -> String {
        match token {
            Self::Token::Number(number) => number.to_string(),
            Self::Token::Range { from, to } => format!("{from} to {to}"),
            Self::Token::Star => "all".to_string(),
        }
    }
}

/// The caller's bound says what the type is.
fn code<P: Parse<Error = Problem<char>>>(text: &str) -> u32 {
    match P::parse(text) {
        Ok(_) => 0,
        Err(P::Error::Empty) => 1,
        Err(P::Error::Letter(letter)) => letter.into(),
        Err(P::Error::Long { length, allowed }) => (length - allowed) as u32,
    }
}

#[cfg(no_such_variant)]
fn wrong<P: Parse<Error = Problem<char>>>() -> P::Error {
    P::Error::Short
}

#[cfg(abstract_type)]
fn wrong<P: Parse>(error: P::Error) -> bool {
    matches!(error, P::Error::Empty)
}

#[cfg(argument_on_variant)]
fn wrong<P: Parse<Error = Problem<char>>>(error: P::Error) -> bool {
    matches!(error, P::Error::Letter::<char>(_))
}

type Same<T> = T;

struct Slice<'a, T> {
    items: &'a [T],
}

impl<'a, T> Slice<'a, T> {
    fn rest(self) -> Self {
        let Same::<Slice<'a, T>> { items } = self;
        Same::<Slice<'a, T>> { items: &items[1..] }
    }
}

fn main() {
    for text in ["7", "3-12", "*", "", "1x", "1-200"] {
        match Ranges::parse(text) {
            Ok(token) => println!("{}", Ranges::show(&token)),
            Err(error) => println!("{error:?} {}", code::<Ranges>(text)),
        }
    }
    println!("{:?}", Slice { items: &[1, 2, 3] }.rest().items);
}
