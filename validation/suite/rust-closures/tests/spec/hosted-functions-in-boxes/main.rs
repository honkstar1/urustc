//! `f(x)` calls the function item, function pointer or constructor that a `Box`
//! or a reference leads to. The type that is expected of a closure's result
//! says nothing of its argument: `&(|b| b)(r)` borrows or dereferences what
//! the closure returned.

fn same<T>(value: T) -> T {
    value
}

fn next(n: u8) -> u8 {
    n + 1
}

fn double(n: u8) -> u8 {
    n * 2
}

/// The result borrows from one of the arguments.
fn first<'a>(a: &'a str, _b: &str) -> &'a str {
    a
}

struct Pair(u8, char);

fn chosen(twice: bool) -> Box<fn(u8) -> u8> {
    if twice {
        Box::new(double)
    } else {
        Box::new(next)
    }
}

fn in_boxes() {
    let item = Box::new(next);
    println!("{} {}", item(7), item(8));
    // The call decides the type argument.
    let generic = Box::new(same);
    println!("{}", generic("one type"));
    println!("{} {}", chosen(false)(9), chosen(true)(9));
    let nested = &Box::new(Box::new(Pair));
    let Pair(n, c) = nested(1, 'a');
    println!("{n} {c}");
    let borrowing = Box::new(first);
    let long = String::from("long");
    let result = {
        let short = String::from("short");
        borrowing(&long, &short)
    };
    println!("{result}");
}

struct Card(u8);

fn value(card: &Card) -> u8 {
    card.0
}

/// `r` stays a `&Card` in the closure. Its result, behind one more `&`, is
/// dereferenced for the call of `value`.
fn through_closures(r: &Card) {
    println!("{}", value(&(|b| b)(r)));
    println!("{}", value(&(|b, _n| b)(r, 1)));
    let card: &Card = &(|b| b)((|b| b)(r));
    println!("{}", card.0);
}

#[cfg(shorter)]
fn shorter() -> &'static str {
    let borrowing = Box::new(first);
    let local = String::from("local");
    borrowing(&local, "")
}

#[cfg(unsafe_item)]
fn unsafe_item() -> u8 {
    unsafe fn read(n: u8) -> u8 {
        n
    }
    let boxed = Box::new(read);
    boxed(1)
}

fn main() {
    in_boxes();
    through_closures(&Card(3));
}
