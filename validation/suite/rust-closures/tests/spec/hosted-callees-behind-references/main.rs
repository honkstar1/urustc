//! What `(shared.as_ref())` refers to is known only once the implementation
//! of `AsRef` is: `AsRef<T>` may have several. A call through the reference
//! asks for that first. Then it may find a closure, a function or an object.

use std::borrow::Borrow;
use std::rc::Rc;

struct Settings {
    make: Rc<dyn Fn(u8) -> Box<dyn Fn() -> u8>>,
    base: u8,
}

struct Counter {
    next: Box<dyn Fn() -> u8>,
    settings: Rc<Settings>,
}

fn counter(settings: Rc<Settings>) -> Counter {
    Counter {
        next: (settings.make.as_ref())(settings.base),
        settings,
    }
}

struct Wrapped<F>(F);

impl<F> AsRef<F> for Wrapped<F> {
    fn as_ref(&self) -> &F {
        &self.0
    }
}

impl<F> AsMut<F> for Wrapped<F> {
    fn as_mut(&mut self) -> &mut F {
        &mut self.0
    }
}

#[cfg(undecided)]
fn undecided(call: Box<dyn Fn(u8) -> u8>) -> u8 {
    // The object is a `Borrow<_>` of itself and of its box.
    let call = call.borrow();
    call(4)
}

#[cfg(not_callable)]
fn not_callable(number: Wrapped<u8>) -> u8 {
    (number.as_ref())(4)
}

fn main() {
    let settings = Settings {
        make: Rc::new(|base| Box::new(move || base + 1)),
        base: 3,
    };
    let counter = counter(Rc::new(settings));
    println!("{} {}", (counter.next)(), (counter.settings.make)(7)());

    println!("{}", (Wrapped(|x: u8| x + 1).as_ref())(1));
    let double: Rc<fn(u8) -> u8> = Rc::new(|x| x * 2);
    println!("{}", (double.as_ref())(4));

    let mut total = 0;
    (Wrapped(|x: u32| total += x).as_mut())(5);
    println!("{total}");

    let object: Box<dyn Fn(u8) -> u8> = Box::new(|x| x + 1);
    let call: &dyn Fn(u8) -> u8 = object.borrow();
    println!("{}", call(4));
}
