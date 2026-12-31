//! A function that tracks its caller, called through `Fn`, `FnMut` or
//! `FnOnce`, is called by the trait's method in `core`. This is the location
//! it gets, not that of the call in this file.

use std::panic::Location;

type Place = &'static Location<'static>;

#[track_caller]
fn here(_: u8) -> Place {
    Location::caller()
}

struct Point;

trait Track {
    #[track_caller]
    fn place(&self) -> Place {
        Location::caller()
    }
}

impl Track for Point {}

fn by_ref<T, R>(call: impl Fn(T) -> R, value: T) -> R {
    call(value)
}

fn by_mut<T, R>(mut call: impl FnMut(T) -> R, value: T) -> R {
    call(value)
}

fn by_value<T, R>(call: impl FnOnce(T) -> R, value: T) -> R {
    call(value)
}

/// Whether the place is in the file of the callable traits.
fn in_core(place: Place) -> bool {
    place.file().ends_with("function.rs")
}

fn main() {
    let direct = here(0);
    println!("{}:{}", direct.file().ends_with("main.rs"), direct.line());

    let places = [by_ref(here, 1), by_mut(here, 1), by_value(here, 1)];
    println!("{:?}", places.map(in_core));
    println!("{}", places[0] != places[1] && places[1] != places[2]);

    // A reference forwards each call to the trait that it stands for.
    let forwarded = [by_value(&here, 1), by_value(&mut here, 1)];
    println!(
        "{} {}",
        forwarded[0] == places[0],
        forwarded[1] == places[1]
    );

    // Callable objects call the same methods.
    let objects: [&dyn Fn(u8) -> Place; 2] = [&here, &&here];
    println!("{:?}", objects.map(|object| object(1) == places[0]));
    let once: Box<dyn FnOnce(u8) -> Place> = Box::new(here);
    println!("{}", once(1) == places[2]);

    // So do methods, and those of objects.
    println!("{}", by_ref(Track::place, &Point) == places[0]);
    let object: &dyn Track = &Point;
    println!("{}", in_core(by_value(Track::place, object)));
    let method: Box<dyn Fn(&(dyn Track + 'static)) -> Place> = Box::new(Track::place);
    println!("{}", method(object) == places[0]);

    // A pointer to the function has no trait's method around it. The
    // function itself is its caller.
    let pointer: fn(u8) -> Place = here;
    let (place, called) = (pointer(1), by_ref(pointer, 1));
    println!("{}:{} {}", in_core(place), place.line(), place == called);
}
