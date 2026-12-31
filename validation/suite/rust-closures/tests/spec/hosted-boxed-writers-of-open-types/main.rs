//! `writer()` gives a `Box<dyn Fn(&mut W)>` for an unknown `W`. Passing it on
//! for `D: Fn(&mut String)` decides `W`, whatever lifetime the `&mut` has.

use std::fmt::{self, Debug, Display, Formatter, Write};

/// Writes the element at an index into anything that takes text.
fn writer<'a, T: Display, W: Write>(
    items: &'a [T],
) -> Box<dyn Fn(&mut W, usize) -> fmt::Result + 'a> {
    Box::new(|out, at| write!(out, "<{}>", items[at]))
}

fn list<W: Write, D: Fn(&mut W, usize) -> fmt::Result>(
    out: &mut W,
    write: D,
    len: usize,
) -> fmt::Result {
    out.write_char('[')?;
    (0..len).try_for_each(|at| write(out, at))?;
    out.write_char(']')
}

struct Array<T>(Vec<T>);

impl<T: Display> Debug for Array<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let write = writer(&self.0);
        list(f, &*write, self.0.len())
    }
}

/// A trait of this crate, which an object has through a supertrait.
trait Store<X> {
    fn store(&self, value: X) -> String;
}

trait Labelled<K>: for<'a> Store<(&'a str, K)> {}

struct Plain;

impl<K: Debug> Store<(&str, K)> for Plain {
    fn store(&self, (label, value): (&str, K)) -> String {
        format!("{label} = {value:?}")
    }
}

impl<K: Debug> Labelled<K> for Plain {}

fn labelled<K: Debug>() -> &'static dyn Labelled<K> {
    &Plain
}

fn store_all<S: ?Sized>(store: &S, label: &str) -> String
where
    S: for<'a> Store<(&'a str, Option<u8>)>,
{
    store.store((label, None)) + "; " + &store.store((label, Some(3)))
}

/// The object takes one type, and the two calls ask for two.
#[cfg(two_types)]
fn two_types(items: &[u8]) -> fmt::Result {
    let write = writer(items);
    list(&mut String::new(), &*write, 1)?;
    list(&mut Other, &*write, 1)
}

#[cfg(two_types)]
struct Other;

#[cfg(two_types)]
impl Write for Other {
    fn write_str(&mut self, _: &str) -> fmt::Result {
        Ok(())
    }
}

/// The type is known, but it doesn't take text.
#[cfg(no_text)]
fn no_text(items: &[u8]) {
    fn run(write: impl Fn(&mut u8, usize) -> fmt::Result) {
        let _ = write(&mut 0, 0);
    }
    run(&*writer(items));
}

fn main() {
    println!("{:?}", Array(vec![1, 2, 3]));
    let mut text = String::new();
    let write = writer(&["x", "y"]);
    let done = list(&mut text, write, 2);
    println!("{done:?} {text}");
    println!("{}", store_all(labelled(), "level"));
}
