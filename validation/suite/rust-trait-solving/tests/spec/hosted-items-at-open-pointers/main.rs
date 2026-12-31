//! A function that meets a pointer type with open parts, like `fn(_) -> _`,
//! fills them with lifetimes of this use, not with its own parameters. An
//! associated type of the pointer can then be found.

use std::borrow::Cow;

trait Apply<A> {
    type Out;
    fn apply(self, value: A) -> Self::Out;
}

impl<A, R> Apply<A> for fn(A) -> R {
    type Out = R;
    fn apply(self, value: A) -> R {
        self(value)
    }
}

trait Stage {
    type Value;
    fn run(self) -> Self::Value;
}

impl Stage for u8 {
    type Value = u8;
    fn run(self) -> u8 {
        self
    }
}

impl<'a> Stage for &'a str {
    type Value = &'a str;
    fn run(self) -> &'a str {
        self
    }
}

struct Map<S, F>(S, F);

impl<S: Stage, F: Apply<S::Value>> Stage for Map<S, F> {
    type Value = F::Out;
    fn run(self) -> F::Out {
        self.1.apply(self.0.run())
    }
}

fn map<S: Stage, R>(stage: S, f: fn(S::Value) -> R) -> Map<S, fn(S::Value) -> R> {
    Map(stage, f)
}

struct Label<'a>(&'a str, u8);

fn label<'a>(number: u8) -> Label<'a> {
    Label("number", number)
}

fn first_word(text: &str) -> &str {
    text.split(' ').next().unwrap_or(text)
}

fn labelled(number: u8) -> Label<'static> {
    Map(number, label as fn(u8) -> _).run()
}

fn owned(number: u8) -> Cow<'static, u8> {
    map(number, Cow::Owned).run()
}

fn word(text: &str) -> &str {
    Map(text, first_word as fn(_) -> _).run()
}

fn lengths(text: &str) -> usize {
    let first: fn(_) -> _ = first_word;
    #[cfg(one_lifetime)]
    {
        let inner = text.to_string();
        first(&inner);
    }
    first(text).len()
}

fn main() {
    let Label(name, number) = labelled(3);
    println!("{name} {number} {}", owned(4));
    println!("{} {}", word("two words"), lengths("three short words"));
}
