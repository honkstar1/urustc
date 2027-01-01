//! An argument of a boxed closure's call panics: unwinding destroys the
//! closure, which the call has taken out of its box but not yet consumed.

use std::panic::{AssertUnwindSafe, catch_unwind, set_hook};

struct Loud(&'static str);

impl Loud {
    fn say(&self, what: &str) {
        println!("  {what} {}", self.0);
    }
}

impl Drop for Loud {
    fn drop(&mut self) {
        self.say("drop");
    }
}

type Call = Box<dyn FnOnce(u32, Loud) -> u32>;

fn call(name: &'static str) -> Call {
    let held = Loud(name);
    Box::new(move |n, _argument| {
        held.say("call");
        n + 1
    })
}

fn checked(n: u32) -> u32 {
    if n > 5 {
        panic!("{n} is too large");
    }
    n
}

fn run(call: Call, n: u32) -> u32 {
    let _local = Loud("local");
    call(checked(n), Loud("argument"))
}

/// The closure itself panics: it is not destroyed twice.
fn failing() -> Call {
    let held = Loud("failing");
    Box::new(move |n, _argument| {
        held.say("call");
        checked(n + 5)
    })
}

fn main() {
    set_hook(Box::new(|_| {}));
    for n in [1, 7] {
        let result = catch_unwind(|| run(call("given"), n));
        println!("{:?}", result.ok());
    }
    let result = catch_unwind(|| call("temporary")(checked(8), Loud("argument")));
    println!("{:?}", result.ok());
    let held = call("captured");
    let result = catch_unwind(AssertUnwindSafe(move || held(checked(9), Loud("argument"))));
    println!("{:?}", result.ok());
    println!("{:?}", catch_unwind(|| run(failing(), 1)).ok());
}
