//! `trait Config: Same<Self::Call, Is: Describe>`, where `Same<T>` says `Is = T`,
//! asks for `Self::Call: Describe` in a roundabout way. Each user of `Config`
//! may then assume it, which a plain where clause doesn't allow.

trait Describe {
    fn describe(&self) -> String;
}

impl Describe for u8 {
    fn describe(&self) -> String {
        format!("call {self}")
    }
}

trait Same<T>: Inner<T, Is = T> {}
trait Inner<T> {
    type Is;
}

impl<T, U> Same<T> for U {}
impl<T, U> Inner<T> for U {
    type Is = T;
}

trait Config: Same<Self::Call, Is: Describe> {
    type Call;
    fn call(&self) -> Self::Call;
}

struct Runtime;

impl Config for Runtime {
    type Call = u8;
    fn call(&self) -> u8 {
        7
    }
}

fn run<C: Config>(config: &C) -> String {
    show(config.call())
}

fn show<D: Describe>(value: D) -> String {
    value.describe()
}

/// The two parts may come from two traits.
trait Named: Outer<Out = Self::Name> {
    type Name;
    fn name(&self) -> Self::Name;
}

trait Outer {
    type Out;
}

trait Printed: Named + Outer<Out: Describe> {}

impl Outer for Runtime {
    type Out = u8;
}

impl Named for Runtime {
    type Name = u8;
    fn name(&self) -> u8 {
        9
    }
}

impl Printed for Runtime {}

fn print<P: Printed>(value: &P) -> String {
    show(value.name())
}

/// An impl has to meet it.
#[cfg(unmet)]
impl Config for u8 {
    type Call = char;
    fn call(&self) -> char {
        'c'
    }
}

/// `Named` alone says what `Name` is and asks nothing of it.
#[cfg(unasked)]
fn unasked<N: Named>(value: &N) -> String {
    show(value.name())
}

fn main() {
    println!("{}", run(&Runtime));
    println!("{}", print(&Runtime));
}
