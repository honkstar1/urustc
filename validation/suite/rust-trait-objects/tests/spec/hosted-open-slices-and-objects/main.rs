//! `[_]` and `dyn Query<_>` are unsized whatever `_` becomes. An implementation
//! for sized types is none for them, and a path through an open object type
//! finds the object's own members.

use std::rc::Rc;

trait Query<T> {
    fn run(&self, input: u8) -> T;
}

type Shared<T> = dyn Query<T> + Send;

impl<T> dyn Query<T> + Send {
    const LIMIT: u8 = 9;

    fn rc(query: impl Query<T> + Send + 'static) -> Rc<Self> {
        Rc::new(query)
    }

    fn limited(&self) -> T {
        self.run(Self::LIMIT)
    }
}

impl<T, F: Fn(u8) -> T> Query<T> for F {
    fn run(&self, input: u8) -> T {
        self(input)
    }
}

struct Cached<T> {
    query: Rc<Shared<T>>,
}

fn bytes(filled: bool) -> Result<Box<[u8]>, String> {
    match filled {
        true => Ok([1, 2][..].into()),
        false => Ok([][..].into()),
    }
}

trait Turn<T> {
    fn turn(self) -> T;
}

trait Make<T> {
    fn make(from: T) -> Self;
}

/// `T` is sized, so this is no `Turn` for `[_]`, and `turn` borrows the slice.
impl<T, U: Make<T>> Turn<U> for T {
    fn turn(self) -> U {
        U::make(self)
    }
}

impl<'a, T: Clone> Make<&'a [T]> for Vec<T> {
    fn make(from: &'a [T]) -> Vec<T> {
        let mut all = from.to_vec();
        all.reverse();
        all
    }
}

fn show(word: &str) {
    print!("{word} ");
}

fn main() {
    let cached = Cached {
        query: Shared::rc(|input| u32::from(input) * 100),
    };
    println!("{} {}", cached.query.run(3), cached.query.limited());
    println!("{}", Shared::<u8>::LIMIT);

    println!("{:?} {:?}", bytes(true), bytes(false));
    let words: Rc<[String]> = [][..].into();
    let turned: Vec<u16> = [1, 2, 3][..].turn();
    println!("{words:?} {turned:?}");

    // What a loop goes over decides its elements before the body, and a
    // `String` behind a reference is a `str`.
    for word in ["a", "b"].map(String::from).into_iter().collect::<Vec<_>>() {
        show(&word);
    }
    println!();

    #[cfg(by_value)]
    println!("{:?}", Turn::<Vec<u16>>::turn([1, 2, 3][..]));
    #[cfg(other_object)]
    println!("{}", <dyn Query<_>>::rc(|input| input).run(1));
}
