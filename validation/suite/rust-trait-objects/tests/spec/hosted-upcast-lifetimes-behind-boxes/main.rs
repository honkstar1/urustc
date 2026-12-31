//! Dropping `Send` from an object behind a `Box` or an `Rc` is an upcast and
//! may not change a lifetime: what takes `&'a &'static str` cannot be given
//! a `&'a &'a str`, which it could keep.

use std::rc::Rc;
use std::sync::Mutex;

trait Take<T> {
    fn take(&self, value: T);
}

struct Kept(Mutex<Vec<&'static str>>);

impl<'a> Take<&'a &'static str> for &Kept {
    fn take(&self, value: &'a &'static str) {
        self.0.lock().unwrap().push(value);
    }
}

struct Length(Mutex<usize>);

impl<'a, 'b> Take<&'a &'b str> for &Length {
    fn take(&self, value: &'a &'b str) {
        *self.0.lock().unwrap() += value.len();
    }
}

type Statics<'k> = Box<dyn for<'a> Take<&'a &'static str> + Send + 'k>;

fn boxed<'k>(taker: Statics<'k>) -> Box<dyn for<'a> Take<&'a &'static str> + 'k> {
    taker
}

/// The object is for any two lifetimes, so for two equal ones too.
fn for_any<'k>(
    taker: Rc<dyn for<'a, 'b> Take<&'a &'b str> + Send + 'k>,
) -> Rc<dyn for<'a> Take<&'a &'a str> + 'k> {
    taker
}

/// `'t` is the caller's: every call takes that one text lifetime.
fn for_one<'k, 't>(
    taker: Box<dyn for<'a> Take<&'a &'t str> + Send + 'k>,
) -> Box<dyn for<'a> Take<&'a &'t str> + 'k> {
    taker
}

/// A caller could free the text that `Kept` holds.
#[cfg(shorter)]
fn wrong<'k>(taker: Statics<'k>) -> Box<dyn for<'a> Take<&'a &'a str> + 'k> {
    taker
}

#[cfg(longer)]
fn wrong<'k>(
    taker: Rc<dyn for<'a> Take<&'a &'a str> + Send + 'k>,
) -> Rc<dyn for<'a> Take<&'a &'static str> + 'k> {
    taker
}

#[cfg(decided_by_a_call)]
fn wrong(text: &str) {
    fn made<T>(_: T) -> Box<dyn for<'a> Take<&'a T> + Send> {
        unimplemented!()
    }
    let _: Box<dyn for<'a> Take<&'a &'a str>> = made(text);
}

fn main() {
    let kept = Kept(Mutex::new(Vec::new()));
    boxed(Box::new(&kept)).take(&"static");
    println!("{:?}", kept.0.lock().unwrap());

    let text = String::from("short");
    let length = Length(Mutex::new(0));
    for_any(Rc::new(&length)).take(&text.as_str());
    for_one(Box::new(&length)).take(&text.as_str());
    println!("{}", length.0.lock().unwrap());
}
