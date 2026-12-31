//! A function that tracks its caller takes a location beside its arguments. A
//! pointer in a constant says nothing of it, so it points to a function that
//! adds the location.

use std::panic::Location;

#[track_caller]
fn caller<T: Copy>(value: T) -> (T, bool) {
    (value, Location::caller().file().ends_with("main.rs"))
}

trait Named {
    #[track_caller]
    fn named(&self, name: &str) -> String {
        format!("{name} {}", Location::caller().file().ends_with("main.rs"))
    }
}

struct Plain;

impl Named for Plain {}

struct Table {
    method: fn(&Plain, &str) -> String,
    function: Option<fn(char) -> (char, bool)>,
}

static TABLE: Table = Table {
    method: Named::named,
    function: Some(caller),
};

static CALLER: fn(u32) -> (u32, bool) = caller;
static BORROWED: &fn(u8) -> (u8, bool) = &(caller as fn(u8) -> (u8, bool));
const MANY: [fn(u64) -> (u64, bool); 2] = [caller, pick(false)];

const fn pick(tracked: bool) -> fn(u64) -> (u64, bool) {
    if tracked { caller } else { plain }
}

fn plain(value: u64) -> (u64, bool) {
    (value, false)
}

fn main() {
    println!("{:?} {:?}", CALLER(1), BORROWED(2));
    println!("{:?} {:?} {:?}", MANY[0](3), MANY[1](4), pick(true)(5));
    let block = const { caller as fn(char) -> (char, bool) };
    println!("{:?}", block('b'));
    println!("{}", (TABLE.method)(&Plain, "plain"));
    println!("{:?}", TABLE.function.map(|function| function('t')));
}
