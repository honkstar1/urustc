//! `where Short: Format<Name<'static>>` names no parameter and no lifetime of
//! the function, so it says nothing that the impls do not say already. It hides
//! none of them: `Format<Name<'a>>` and the value of `Out` come from the impl.

use std::fmt::Display;

#[derive(Clone, Copy)]
struct Name<'a>(&'a str);

trait Format<T> {
    type Out;
    fn format(&self, value: T) -> Self::Out;
}

/// A subtrait whose own parameter keeps the clause from being closed.
trait FormatTo<T, W>: Format<T> {
    fn format_to(&self, value: T, out: &mut W) -> Self::Out;
}

struct Short;

impl<'a> Format<Name<'a>> for Short {
    type Out = Option<char>;
    fn format(&self, value: Name<'a>) -> Option<char> {
        value.0.chars().next()
    }
}

impl<'a> FormatTo<Name<'a>, String> for Short {
    fn format_to(&self, value: Name<'a>, out: &mut String) -> Option<char> {
        let first = self.format(value);
        out.extend(first);
        first
    }
}

fn format<T, F: Format<T>>(format: &F, value: T) -> F::Out {
    format.format(value)
}

/// The clause is for `'static`, and the call for `'a`.
fn initial<'a>(name: Name<'a>) -> Option<char>
where
    Short: Format<Name<'static>>,
{
    format(&Short, name)
}

/// `Out` is known to be `Option<char>`, although the clause does not say so.
fn initials<W: Default + Display>(names: &[Name<'static>]) -> (String, usize)
where
    Short: FormatTo<Name<'static>, W>,
{
    let mut out = W::default();
    let mut found = 0;
    for &name in names {
        if Short.format_to(name, &mut out).is_some() {
            found += 1;
        }
    }
    (out.to_string(), found)
}

/// This clause names a lifetime of the function. It hides the impl, and it does
/// not say what `Out` is.
#[cfg(own_lifetime)]
fn own_lifetime<'a>(name: Name<'a>) -> Option<char>
where
    Short: Format<Name<'a>>,
{
    Short.format(name)
}

/// `Long` has no `Format<u8>`. No `W` can change that, so the clause is an
/// error even if nothing calls the function.
#[cfg(unmet)]
fn unmet<W>(_out: W)
where
    Long: FormatTo<u8, W>,
{
}

#[cfg(unmet)]
struct Long;

fn main() {
    let text = String::from("local");
    println!("{:?}", initial(Name(&text)));
    println!(
        "{:?}",
        initials::<String>(&[Name("one"), Name(""), Name("two")])
    );
}
