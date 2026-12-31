//! `None` in a pattern is written like a new variable, but it names a variant
//! and binds nothing. A closure that only compares a captured value with it
//! borrows the value and can be called again.

#[derive(Debug, PartialEq)]
enum Pace {
    Slow,
    Fast,
    Exact(String),
}
use Pace::{Exact, Fast, Slow};

#[derive(PartialEq)]
struct Label(&'static str);
const PLAIN: Label = Label("plain");

/// Two arms of a `match`, one of them `None`.
fn linked(link: Option<(u8, String)>) -> usize {
    let length = |extra: usize| match link {
        None => extra,
        Some((_, ref name)) => name.len() + extra,
    };
    length(1) + length(2)
}

/// Unit variants brought in by `use`.
fn steps(pace: Pace, count: u32) -> Vec<usize> {
    (0..count)
        .map(|_| match pace {
            Slow => 1,
            Fast => 2,
            Exact(ref text) => text.len(),
        })
        .collect()
}

/// A constant.
fn labels(label: Label) -> usize {
    let plain = || matches!(label, PLAIN);
    usize::from(plain()) + usize::from(plain())
}

/// An iterator needs a closure that can be called again.
fn ended(items: &[u8], last: Option<String>) -> impl Iterator<Item = usize> + '_ {
    let mut items = items.iter();
    let mut open = true;
    std::iter::from_fn(move || match items.next() {
        Some(item) => Some(usize::from(*item)),
        None if open => {
            open = false;
            match last {
                None => Some(0),
                Some(ref text) => Some(text.len()),
            }
        }
        None => None,
    })
    .chain([7])
}

/// A name that is no variant or constant is a variable, and takes the value.
#[cfg(again)]
fn taken(pace: Pace) -> bool {
    let take = || match pace {
        other => other == Slow,
    };
    take() && take()
}

#[cfg(not(again))]
fn taken(pace: Pace) -> bool {
    let take = || match pace {
        other => other == Slow,
    };
    take()
}

fn main() {
    println!("{} {}", linked(None), linked(Some((1, "abc".into()))));
    println!("{:?} {:?}", steps(Fast, 2), steps(Exact("four".into()), 1));
    println!("{} {}", labels(PLAIN), labels(Label("other")));
    println!("{:?}", ended(&[4, 5], None).collect::<Vec<_>>());
    println!("{:?}", ended(&[6], Some("xy".into())).collect::<Vec<_>>());
    println!("{}", taken(Slow));
}
