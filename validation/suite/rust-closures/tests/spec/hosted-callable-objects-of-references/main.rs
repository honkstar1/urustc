//! `&closure` is callable, so it can become a `dyn Fn` and a `Box<dyn FnOnce>`.
//! A call by value of this one still is a call through the reference.

fn consume(call: Box<dyn FnOnce(u32) -> String + '_>) -> String {
    call(3)
}

fn repeat(call: &mut dyn FnMut(u32) -> String) -> String {
    call(1);
    call(2)
}

fn share(call: &dyn Fn(u32) -> String) -> String {
    call(4)
}

struct Logged(&'static str);

impl Drop for Logged {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn closures() {
    let name = Logged("name");
    let text = String::from("text");
    let shared = |n: u32| format!("{} {text} {n}", name.0);
    println!("{}", consume(Box::new(&shared)));
    println!("{}", consume(Box::new(&&shared)));
    println!("{}", repeat(&mut &shared));
    println!("{}", share(&&shared));
    let mut sum = 0;
    let mut count = |n: u32| {
        sum += n;
        format!("sum {sum}")
    };
    println!("{}", consume(Box::new(&mut count)));
    println!("{}", repeat(&mut &mut count));
    println!("{}", consume(Box::new(&mut &mut count)));
    // An object of an object.
    let object: &dyn Fn(u32) -> String = &shared;
    println!("{}", consume(Box::new(object)));
    println!("{}", consume(Box::new(&object)));
}

/// The reference is dropped after the first call, the closure after both.
fn generic(call: impl Fn(u32) -> String) {
    println!("{}", consume(Box::new(&call)));
    println!("{}", consume(Box::new(call)));
}

fn main() {
    closures();
    let owned = Logged("owned");
    generic(move |n| format!("{} {n}", owned.0));
}
