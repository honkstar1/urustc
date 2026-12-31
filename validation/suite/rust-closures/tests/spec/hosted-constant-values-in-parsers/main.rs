//! `value(Status::Dead)` is an `impl FnMut(&str) -> (&str, Status<'_>)`.
//! `Status::Dead` borrows nothing, so its lifetime is whatever the use of the
//! result needs.

#[derive(Clone, Debug, PartialEq)]
enum Status<'a> {
    Last(&'a str),
    Dead,
}

/// Gives `value`, whatever the input is.
fn value<I, O: Clone>(value: O) -> impl FnMut(I) -> (I, O) {
    move |input| (input, value.clone())
}

fn after<I, T, O: Clone>(
    value: O,
    mut first: impl FnMut(I) -> Option<(I, T)>,
) -> impl FnMut(I) -> Option<(I, O)> {
    move |input| first(input).map(|(rest, _)| (rest, value.clone()))
}

fn tag<'a>(tag: &str) -> impl Fn(&'a str) -> Option<(&'a str, &'a str)> {
    move |input| {
        input
            .strip_prefix(tag)
            .map(|rest| (rest, &input[..tag.len()]))
    }
}

fn dead<'a>(input: &'a str) -> (&'a str, Status<'a>) {
    value(Status::Dead)(input)
}

fn status<'a>(input: &'a str) -> Option<(&'a str, Status<'a>)> {
    if let Some(dead) = after(Status::Dead, tag("dead"))(input) {
        return Some(dead);
    }
    // Here the value does borrow, and may be used several times.
    let mut last = after(Status::Last(input), tag("last"));
    last(&input[1..]).or_else(|| last(input))
}

fn once<I, O>(value: O) -> impl FnOnce(I) -> (I, O) {
    move |input| (input, value)
}

/// The callable in a variable.
fn later<'a>(input: &'a str) -> (&'a str, Status<'a>) {
    let parser = once(Status::Dead);
    let length = input.len();
    parser(&input[length / 2..])
}

// The value borrows from `other`.
#[cfg(shorter)]
fn denied<'a>(input: &'a str, other: &str) -> (&'a str, Status<'a>) {
    value(Status::Last(other))(input)
}

// So does the input.
#[cfg(input)]
fn denied<'a>(input: &str) -> (&'a str, Status<'a>) {
    value(Status::Dead)(input)
}

fn main() {
    let text = String::from("dead 1");
    println!("{:?} {:?}", dead(&text), later(&text));
    println!("{:?} {:?}", status(&text), status("last 2"));
    assert_eq!(status("other"), None);
}
