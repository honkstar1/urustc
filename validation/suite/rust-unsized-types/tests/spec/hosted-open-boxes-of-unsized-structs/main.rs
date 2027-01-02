//! A box that holds a struct with an unsized tail, and is taken apart: a field moves out of it, on
//! some ways only. What is left is destroyed in order, the tail last. Its place and the number of
//! its elements, or its destructor, come from the box's metadata.

use std::cell::RefCell;
use std::panic::{AssertUnwindSafe, catch_unwind};

thread_local! {
    static DROPPED: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) };
}

struct Loud(u32);

impl Drop for Loud {
    fn drop(&mut self) {
        DROPPED.with_borrow_mut(|dropped| dropped.push(self.0));
        if self.0 == 13 {
            panic!("unlucky");
        }
    }
}

struct Row<H, T: ?Sized> {
    head: H,
    second: Option<Loud>,
    tail: T,
}

/// A tail with an alignment that only its table tells.
#[repr(align(64))]
struct Wide(Loud);

trait Number {
    fn add(&mut self, more: u32);
}

impl Number for Wide {
    fn add(&mut self, more: u32) {
        self.0.0 += more;
    }
}

impl Number for u8 {
    fn add(&mut self, more: u32) {
        *self += more as u8;
    }
}

fn slice(first: u32) -> Box<Row<Loud, [Loud]>> {
    let (second, tail) = (Some(Loud(2)), [Loud(first), Loud(4)]);
    Box::new(Row {
        head: Loud(1),
        second,
        tail,
    })
}

fn object(tail: impl Number + 'static) -> Box<Row<Loud, dyn Number>> {
    Box::new(Row {
        head: Loud(1),
        second: None,
        tail,
    })
}

fn nested() -> Box<Row<Loud, Row<u8, [Loud]>>> {
    let tail = Row {
        head: 0,
        second: Some(Loud(3)),
        tail: [Loud(4), Loud(5)],
    };
    Box::new(Row {
        head: Loud(1),
        second: Some(Loud(2)),
        tail,
    })
}

fn one_field(taken: bool) {
    let row = slice(3);
    if taken {
        drop(row.head);
    }
}

fn two_fields(taken: bool) {
    let row = slice(3);
    drop(row.second);
    if taken {
        drop(row.head);
    }
}

fn of_an_object(taken: bool) {
    let mut row = object(Wide(Loud(3)));
    row.tail.add(20);
    if taken {
        drop(row.head);
    }
}

/// The tail needs no destruction, and its box still an end.
fn quiet_tail(taken: bool) {
    let mut row = object(3u8);
    row.tail.add(1);
    if taken {
        drop(row.head);
    }
}

fn within_the_tail(taken: bool) {
    let row = nested();
    if taken {
        drop(row.tail.second);
    }
}

/// Nothing moves out of this one. A write gives its fields a state of their own.
fn only_written(taken: bool) {
    let mut row = slice(3);
    row.tail[1].0 = 8;
    row.second = Some(Loud(7));
    if taken {
        drop(row);
    }
}

fn filled_again(taken: bool) {
    let mut row = slice(3);
    if taken {
        drop(row.head);
        row.head = Loud(9);
    }
}

fn generic<H, T: ?Sized>(row: Box<Row<H, T>>, taken: bool) {
    if taken {
        drop(row.head);
    }
}

fn of_any_type(taken: bool) {
    generic(slice(3), taken);
    generic(object(Wide(Loud(6))), taken);
}

/// The tail's first destructor unwinds, and the second one still runs.
fn unlucky(taken: bool) {
    let row = slice(13);
    if taken {
        drop(row.head);
    }
}

fn show(name: &str, run: fn(bool)) {
    print!("{name}:");
    for taken in [true, false] {
        let ended = catch_unwind(AssertUnwindSafe(|| run(taken))).is_ok();
        print!(
            " {:?}{}",
            DROPPED.take(),
            if ended { "" } else { " unwound" }
        );
    }
    println!();
}

fn main() {
    std::panic::set_hook(Box::new(|_| ()));
    show("one field", one_field);
    show("two fields", two_fields);
    show("of an object", of_an_object);
    show("quiet tail", quiet_tail);
    show("within the tail", within_the_tail);
    show("only written", only_written);
    show("filled again", filled_again);
    show("of any type", of_any_type);
    show("unlucky", unlucky);
}
