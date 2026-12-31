//! `Entry` has no type parameter, but it has a clause, `&'a str:
//! Constant`. Whoever names or builds an `Entry` has to prove it. Its
//! destructor relies on that.

use std::cell::RefCell;

/// A text that is never freed.
trait Constant {
    fn constant(self) -> &'static str;
}

impl Constant for &'static str {
    fn constant(self) -> &'static str {
        self
    }
}

type Log = RefCell<Vec<&'static str>>;

struct Entry<'a, 'log>(&'a str, &'log Log)
where
    &'a str: Constant;

/// Writes the text to the log at the end.
impl<'a> Drop for Entry<'a, '_>
where
    &'a str: Constant,
{
    fn drop(&mut self) {
        self.1.borrow_mut().push(self.0.constant());
    }
}

trait Level<'a> {
    const LEVEL: u8;
}

impl Level<'static> for u8 {
    const LEVEL: u8 = 1;
}

enum Event<'a>
where
    u8: Level<'a>,
{
    Start(&'a str),
    End,
}

impl<'a> Event<'a>
where
    u8: Level<'a>,
{
    fn show(&self) -> String {
        match self {
            Event::Start(name) => format!("{name} at level {}", <u8 as Level<'a>>::LEVEL),
            Event::End => String::from("end"),
        }
    }
}

/// The log would hold a freed string.
#[cfg(freed)]
fn freed(log: &Log) {
    let text = String::from("freed at the end of this function");
    Entry(&text, log);
}

#[cfg(variant)]
fn variant() {
    let name = String::from("local");
    Event::Start(&name);
}

/// Nothing states the clause for this `'a`.
#[cfg(named)]
fn named<'a>(_: Option<Event<'a>>) {}

fn main() {
    let log = Log::default();
    {
        let _first = Entry("first", &log);
        let _second = Entry("second", &log);
    }
    #[cfg(freed)]
    freed(&log);
    let other = String::from("another string with some text");
    println!("{:?} {}", log.borrow(), other.len());
    println!("{}, {}", Event::Start("main").show(), Event::End.show());
}
