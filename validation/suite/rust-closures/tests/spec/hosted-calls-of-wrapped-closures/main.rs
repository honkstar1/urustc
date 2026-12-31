//! `AssertUnwindSafe(f)` is a struct that can be called, as the library has an
//! impl of `FnOnce` for it. The result lives as long as that of `f`.

use std::panic::AssertUnwindSafe;

/// The function pointer says for how long.
fn by_pointer<'t>(read: AssertUnwindSafe<fn(Words<'t>) -> &'t str>, words: Words<'t>) -> &'t str {
    let text = (AssertUnwindSafe(|| (read.0)(words)))();
    text.trim()
}

#[derive(Clone, Copy)]
struct Words<'t>(&'t str, usize);

impl<'t> Words<'t> {
    fn nth(self) -> &'t str {
        self.0.split(',').nth(self.1).unwrap_or("none")
    }
}

/// The captured reference does, and not the local that the closure is in.
fn by_capture(names: &[String]) -> &str {
    let wrapped = AssertUnwindSafe(move || &names[names.len() - 1]);
    wrapped()
}

/// A box is called like what it holds.
fn boxed<'t>(read: Box<AssertUnwindSafe<Box<dyn FnOnce() -> &'t str + 't>>>) -> &'t str {
    read()
}

#[cfg(capture)]
fn freed(text: String) -> &'static str {
    let borrowed = &text;
    let wrapped = AssertUnwindSafe(move || &borrowed[..]);
    wrapped()
}

#[cfg(scope)]
fn freed(text: String) -> String {
    let kept;
    {
        let text = text.clone();
        let wrapped = AssertUnwindSafe(|| &text[..]);
        kept = wrapped();
    }
    kept.to_string()
}

#[cfg(inner_box)]
fn freed(text: String) -> &'static str {
    type Read<'t> = AssertUnwindSafe<Box<dyn FnOnce() -> &'t str + 't>>;
    fn keep() -> for<'t> fn(Read<'t>) -> &'static str {
        |read| read()
    }
    keep()(AssertUnwindSafe(Box::new(|| &text[..])))
}

fn main() {
    let text = String::from("fig, melon ,plum");
    println!(
        "{}",
        by_pointer(AssertUnwindSafe(Words::nth), Words(&text, 1))
    );
    let names = ["ada".to_string(), "bo".to_string()];
    println!("{}", by_capture(&names));
    let first = Box::new(|| &names[0][..]) as Box<dyn FnOnce() -> _>;
    println!("{}", boxed(Box::new(AssertUnwindSafe(first))));

    let mut count = 0;
    let add = AssertUnwindSafe(|| {
        count += text.len();
        count
    });
    #[cfg(any(capture, scope, inner_box))]
    println!("{:?}", freed("a text that is freed".to_string()));
    println!("{}", add());
}
