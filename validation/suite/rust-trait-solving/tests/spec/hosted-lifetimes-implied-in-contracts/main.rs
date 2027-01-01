//! `N: Label` with `trait Label: 'static` says that `N: 'static`. A method of
//! the impl may need that for the types in its own signature.
use std::marker::PhantomData;

trait Label: 'static {
    const TEXT: &'static str;
}
trait Query {
    type State;
    fn start(number: u8) -> Self::State;
    fn show(state: &Self::State, times: usize) -> String;
}

/// A reference asks for what it refers to, which has to last.
impl<T: 'static> Query for &T {
    type State = [u8; 2];
    fn start(number: u8) -> Self::State {
        [number, number + 1]
    }
    fn show(state: &Self::State, times: usize) -> String {
        format!("{state:?}").repeat(times)
    }
}

/// This type's state is that of a reference to it. `&'static Tagged<N>` is a
/// type since `N: 'static`, and both methods name it in their signatures.
struct Tagged<N>(PhantomData<N>);
impl<N: Label> Query for Tagged<N> {
    type State = <&'static Tagged<N> as Query>::State;
    fn start(number: u8) -> Self::State {
        <&Tagged<N> as Query>::start(number)
    }
    fn show(state: &Self::State, times: usize) -> String {
        N::TEXT.to_string() + &<&Tagged<N> as Query>::show(state, times)
    }
}

#[cfg(unlabelled)]
struct Loose<N>(PhantomData<N>);
#[cfg(unlabelled)]
impl<N> Query for Loose<N> {
    type State = <&'static Loose<N> as Query>::State;
    fn start(number: u8) -> Self::State {
        [number; 2]
    }
    fn show(_: &Self::State, _: usize) -> String {
        String::new()
    }
}

struct Left;
impl Label for Left {
    const TEXT: &'static str = "left ";
}

/// The trait's method doesn't say `T: 'static`, so an impl may not ask for it.
#[cfg(unpromised)]
trait Keep {
    fn keep<T>(value: T) -> Box<T>;
}
#[cfg(unpromised)]
impl Keep for Left {
    fn keep<T: 'static>(value: T) -> Box<T> {
        Box::new(value)
    }
}

fn describe<Q: Query>(number: u8) -> String {
    Q::show(&Q::start(number), 2)
}

fn main() {
    println!("{}", describe::<Tagged<Left>>(4));
    println!("{}", describe::<&Tagged<Left>>(6));
}
