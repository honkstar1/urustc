//! An upcast relates two objects under their binders: what the source is at
//! every lifetime has to be the target's principal at each of its own, behind
//! a box as behind a reference.

use std::rc::Rc;

trait Take<T> {
    fn take(&self, value: T) -> usize;
}

struct Count;

impl<'a, T: 'static> Take<&'a T> for Count {
    fn take(&self, _: &'a T) -> usize {
        size_of::<T>()
    }
}

fn counter<T: 'static>() -> Box<dyn for<'a> Take<&'a T> + Send> {
    Box::new(Count)
}

// The binder stays, and so may one lifetime of it.
fn for_any() -> Box<dyn for<'a> Take<&'a u16>> {
    counter()
}

fn for_one<'s>() -> Box<dyn Take<&'s u32>> {
    counter()
}

// `counter` gives takers of references to one `&'static str` only.
#[cfg(inferred)]
fn for_short() -> Box<dyn for<'a> Take<&'a &'a str>> {
    counter()
}

#[cfg(written)]
fn for_short() -> Box<dyn for<'a> Take<&'a &'a str>> {
    counter::<&str>()
}

trait Reader<'t> {
    type Out;
    fn read(&self, text: &'t str) -> Self::Out;
}

trait AnyReader: for<'t> Reader<'t, Out = &'t str> {}

struct FirstWord;

impl<'t> Reader<'t> for FirstWord {
    type Out = &'t str;
    fn read(&self, text: &'t str) -> &'t str {
        text.split(' ').next().unwrap_or(text)
    }
}

impl AnyReader for FirstWord {}

fn reader(reader: Box<dyn AnyReader>) -> Box<dyn for<'t> Reader<'t, Out = &'t str>> {
    reader
}

fn reader_of<'s>(reader: Rc<dyn AnyReader>) -> Rc<dyn Reader<'s, Out = &'s str>> {
    reader
}

#[cfg(longer)]
fn reader_for_ever<'s>(reader: Rc<dyn AnyReader>) -> Rc<dyn Reader<'s, Out = &'static str>> {
    reader
}

fn main() {
    println!("{} {}", for_any().take(&1), for_one().take(&2));
    let text = String::from("some words");
    println!("{}", reader(Box::new(FirstWord)).read(&text));
    println!("{}", reader_of(Rc::new(FirstWord)).read(&text));
}
