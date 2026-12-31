//! `trait Show<'a, T: 'a>` asks each use for `T: 'a`. A bound for every
//! lifetime, `type Way: for<'a> Show<'a, Self>`, asks for nothing where it is
//! declared, since `'a` is its own. An implementation has to meet it, and a
//! lifetime from outside the binder keeps its requirement.

use std::fmt::{self, Debug, Display};
use std::marker::PhantomData;

trait Show<'a, T: 'a> {
    type Ref: Display + From<&'a T>;
}

struct Plain<'a, T>(&'a T);

impl<T: Debug> Display for Plain<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "<{:?}>", self.0)
    }
}

impl<'a, T> From<&'a T> for Plain<'a, T> {
    fn from(value: &'a T) -> Self {
        Plain(value)
    }
}

struct Plainly;

impl<'a, T: Debug + 'a> Show<'a, T> for Plainly {
    type Ref = Plain<'a, T>;
}

/// The bound of an associated type names `Self`.
trait Shown: Sized {
    type Way: for<'a> Show<'a, Self>;
}

impl Shown for u8 {
    type Way = Plainly;
}

#[cfg(borrowed_self)]
impl<'text> Shown for &'text str {
    type Way = Plainly;
}

fn show<T: Shown>(value: &T) -> String {
    format!("{}", <T::Way as Show<'_, T>>::Ref::from(value))
}

/// It names a parameter of the trait and one of its own.
trait ShowsPairs<U> {
    type Way<V: Debug + 'static>: for<'a> Show<'a, (U, V)>;
}

impl<U: Debug + 'static> ShowsPairs<U> for Plainly {
    type Way<V: Debug + 'static> = Plainly;
}

fn show_pair<P: ShowsPairs<U>, U, V: Debug + 'static>(pair: (U, V)) -> String {
    format!("{}", <P::Way<V> as Show<'_, (U, V)>>::Ref::from(&pair))
}

/// The argument can name the binder's lifetime itself.
struct Log<W, T>(Vec<String>, PhantomData<(W, T)>);

impl<W, T> Log<W, T>
where
    W: for<'a> Show<'a, &'a T>,
{
    fn add(mut self, value: &T) -> Self {
        let shown = <W as Show<'_, &T>>::Ref::from(&value);
        self.0.push(format!("{shown}"));
        self
    }
}

trait Within<'a, 'b, T: 'a + 'b>: Show<'a, T> {}

impl<'a, 'b, T: Debug + 'a + 'b> Within<'a, 'b, T> for Plainly {}

trait ShownWithin<'b, T: 'b> {
    type Way: for<'a> Within<'a, 'b, T>;
}

impl<'b, T: Debug + 'static> ShownWithin<'b, T> for u8 {
    type Way = Plainly;
}

fn within<'b, T: 'b, W: ShownWithin<'b, T>>(value: T, _: &'b str) -> String {
    format!("{}", <W::Way as Show<'_, T>>::Ref::from(&value))
}

#[cfg(outer_lifetime)]
trait Unproved<'b, T> {
    type Way: for<'a> Within<'a, 'b, T>;
}

#[cfg(no_binder)]
trait Unproved<'b, T> {
    type Way: Show<'b, T>;
}

fn main() {
    println!("{} {}", show(&5), show_pair::<Plainly, _, _>((1, 'a')));
    let log = Log::<Plainly, u8>(Vec::new(), PhantomData);
    println!("{}", log.add(&1).add(&2).0.join(" "));
    println!("{}", within::<_, u8>([true], "text"));
}
