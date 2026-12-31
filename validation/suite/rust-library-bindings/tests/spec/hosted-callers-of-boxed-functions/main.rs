//! `f()` for a `Box` of a `#[track_caller]` function calls `Box`'s `Fn`, which
//! calls the function by its own `Fn`. So the caller is a line of the library.
//! `(*f)()` calls the function itself.

use std::panic::Location;
use std::rc::Rc;

#[track_caller]
fn place() -> String {
    let caller = Location::caller();
    match caller.file().ends_with("main.rs") {
        true => format!("line {}", caller.line()),
        false => "the library".to_string(),
    }
}

/// A tracked function passes its own caller on to `place`, but not by way of
/// `Box`.
#[track_caller]
fn relayed() -> [String; 2] {
    let boxed = Box::new(place);
    [boxed(), (*boxed)()]
}

fn main() {
    println!("{}", place());

    let boxed = Box::new(place);
    println!("{} or {}", boxed(), (*boxed)());
    let borrowed = &boxed;
    println!("{} or {}", borrowed(), (**borrowed)());

    // A reference and an `Rc` are only dereferenced.
    println!("{}", (&place)());
    println!("{}", Rc::new(place)());

    // A pointer's target sees the line where the pointer was made.
    let pointer: fn() -> String = place;
    println!("{}", Box::new(pointer)() == pointer());

    println!("{:?}", relayed());
}
