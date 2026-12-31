//! `numbers::Whole::is_whole(&n)` names a function of the trait
//! `numbers::Whole`, however long the path is. Nothing before the last `::`
//! is a type, so the argument alone decides `Self` and its lifetimes.

mod numbers {
    pub trait Whole {
        fn is_whole(&self) -> bool;
        fn of(value: i64) -> Self;
    }

    pub mod text {
        pub trait Shown {
            fn shown(&self) -> String;
        }
    }
}

use numbers::{Whole, text::Shown};

trait Json: Sized {
    type Node<'a>: Node<'a, Self>;
}

trait Node<'a, J: Json>: Clone {
    type Number: Whole + Shown;
    fn number(&self) -> Option<Self::Number>;
}

fn describe<J: Json>(node: &J::Node<'_>) -> String {
    match node.number() {
        Some(n) if crate::numbers::Whole::is_whole(&n) => numbers::text::Shown::shown(&n),
        Some(n) => format!("about {}", self::numbers::text::Shown::shown(&n)),
        None => "no number".to_string(),
    }
}

/// A number that keeps the text it was read from.
struct Parsed<'a>(&'a str);

impl numbers::Whole for Parsed<'_> {
    fn is_whole(&self) -> bool {
        self.0.parse::<i64>().is_ok()
    }
    fn of(value: i64) -> Self {
        Parsed(if value == 0 { "0" } else { "1" })
    }
}

impl numbers::text::Shown for Parsed<'_> {
    fn shown(&self) -> String {
        self.0.to_string()
    }
}

struct Text;

impl Json for Text {
    type Node<'a> = &'a str;
}

impl<'a> Node<'a, Text> for &'a str {
    type Number = Parsed<'a>;
    fn number(&self) -> Option<Parsed<'a>> {
        self.starts_with(|c: char| c.is_ascii_digit())
            .then_some(Parsed(self))
    }
}

fn zero<'a>() -> Parsed<'a> {
    numbers::Whole::of(0)
}

#[cfg(no_self)]
fn wrong() {
    numbers::Whole::of(0);
}

fn main() {
    for text in ["12", "1.5", "x"] {
        println!("{}", describe::<Text>(&text));
    }
    println!("{}", zero().0);
}
