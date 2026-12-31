//! In `closure as _`, a later use decides the type. The closure then has to
//! have that type's signature, and no captures.

/// The bound on `F` says what it takes. That it is a function pointer is
/// known where the value is used.
struct Mapped<T, F>(T, F);

trait Source: Sized {
    type Item;
    fn map<U, F: FnOnce(Self::Item) -> U>(self, f: F) -> Mapped<Self, F> {
        Mapped(self, f)
    }
}

struct One(u16);

impl Source for One {
    type Item = Result<u16, u8>;
}

type Checked = fn(Result<u16, u8>) -> Option<u32>;

fn finish(mapped: Mapped<One, Checked>) -> Option<u32> {
    let Mapped(One(number), f) = mapped;
    f(Ok(number))
}

fn apply(f: fn(u16) -> u32) -> u32 {
    f(4)
}

#[cfg(not(any(other_input, captures)))]
fn main() {
    let mapped = One(20).map(|item: Result<_, _>| -> Option<u32> { item.ok().map(u32::from) } as _);
    println!("{:?}", finish(mapped));

    let next = (|number| u32::from(number) + 1) as _;
    println!("{}", apply(next));

    let steps: Vec<fn(u8) -> u8> = vec![(|n: u8| n * 2) as _, (|n: u8| n + 1) as _];
    println!("{:?}", steps.iter().map(|step| step(3)).collect::<Vec<_>>());
}

// Called with a `u16`, this would take the number for an address.
#[cfg(other_input)]
fn main() {
    let length = (|text: &String| text.len() as u32) as _;
    println!("{}", apply(length));
}

// A function pointer has no room for the captured number.
#[cfg(captures)]
fn main() {
    let extra = std::env::args().count() as u32;
    let add = (|number: u16| u32::from(number) + extra) as _;
    println!("{}", apply(add));
}
