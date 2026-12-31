//! `R` in `impl<F: Fn(&str) -> R, R> Check for F` is one type for every
//! lifetime of the input. A `fn(&str) -> &str` has a result for each, so it is
//! no such `F` and can have an implementation of its own.

trait Check {
    fn check(&self, text: &str) -> String;
}

impl<F, E> Check for F
where
    F: Fn(&str) -> Result<(), E>,
    E: ToString,
{
    fn check(&self, text: &str) -> String {
        match self(text) {
            Ok(()) => "fine".to_string(),
            Err(error) => error.to_string(),
        }
    }
}

impl Check for fn(&str) -> Result<(), &str> {
    fn check(&self, text: &str) -> String {
        match self(text) {
            Ok(()) => "all read".to_string(),
            Err(rest) => format!("left {rest:?}"),
        }
    }
}

#[cfg(one_result)]
impl Check for fn(&str) -> Result<(), &'static str> {
    fn check(&self, _: &str) -> String {
        String::new()
    }
}

fn word(text: &str) -> Result<(), &str> {
    match text.split_once(' ') {
        Some((_, rest)) => Err(rest),
        None => Ok(()),
    }
}

fn short(text: &str) -> Result<(), usize> {
    match text.len() {
        0..5 => Ok(()),
        more => Err(more),
    }
}

/// The implementation is chosen for each `C`, when lifetimes are erased.
fn run<C: Check>(check: C) -> String {
    format!("{}, {}", check.check("text"), check.check("more text"))
}

/// The same for objects. The lifetime is that of one input of two.
trait Kind {
    fn kind(&self) -> String;
}

impl<F: ?Sized + Fn(&str, u8) -> R, R: ToString> Kind for Box<F> {
    fn kind(&self) -> String {
        format!("value {}", self("one", 1).to_string())
    }
}

impl Kind for Box<dyn Fn(&str, u8) -> &str> {
    fn kind(&self) -> String {
        format!("part {}", self("one", 1))
    }
}

fn main() {
    println!("{}", run(word as fn(&str) -> Result<(), &str>));
    println!("{}", run(short));
    println!("{}", run(short as fn(&str) -> Result<(), usize>));
    println!("{}", run(|text: &str| text.parse::<bool>().map(drop)));

    let part: Box<dyn Fn(&str, u8) -> &str> = Box::new(|text, at| &text[at.into()..]);
    let value: Box<dyn Fn(&str, u8) -> usize> = Box::new(|text, at| text.len() * usize::from(at));
    println!("{}, {}", part.kind(), value.kind());

    #[cfg(no_impl)]
    println!("{}", run(word));
}
