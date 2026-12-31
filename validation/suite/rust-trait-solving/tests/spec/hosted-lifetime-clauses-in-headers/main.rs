//! An implementation for `T: Sink<Error = E>` asks `T::Error: 'static`. That is
//! `E: 'static`, which the definitions in the implementation may use.

use std::fmt::Debug;

trait Sink {
    type Error;
    fn put(&mut self, n: u8) -> Result<(), Self::Error>;
}

struct Full;

impl Sink for Vec<u8> {
    type Error = String;
    fn put(&mut self, n: u8) -> Result<(), String> {
        self.push(n);
        match self.len() > 2 {
            true => Err(format!("{n} is too many")),
            false => Ok(()),
        }
    }
}

impl Sink for Full {
    type Error = u8;
    fn put(&mut self, n: u8) -> Result<(), u8> {
        Err(n)
    }
}

trait Channel {
    type Failure: Debug + 'static;
    fn send(&mut self, items: &[u8]) -> Result<(), Self::Failure>;
}

/// `type Failure` needs `E: 'static`.
impl<T, E> Channel for T
where
    T: Sink<Error = E>,
    T::Error: Debug + 'static,
{
    type Failure = E;
    fn send(&mut self, items: &[u8]) -> Result<(), E> {
        items.iter().try_for_each(|&n| self.put(n))
    }
}

/// A lifetime of the implementation does as well, here by way of a tuple.
trait Lend<'a> {
    type Lent: 'a;
    fn lend(&'a self) -> Option<Self::Lent>;
}

struct Last<K>(K, Vec<u8>);

impl<'a, K, E> Lend<'a> for Last<K>
where
    K: Sink<Error = E>,
    K::Error: 'a,
{
    type Lent = (&'a u8, Option<E>);
    fn lend(&'a self) -> Option<Self::Lent> {
        Some((self.1.last()?, None))
    }
}

/// Of `E` nothing is said.
#[cfg(no_clause)]
impl<T, U, E> Channel for (T, U)
where
    T: Sink,
    U: Sink<Error = E>,
    T::Error: 'static,
    U::Error: Debug,
{
    type Failure = E;
    fn send(&mut self, items: &[u8]) -> Result<(), E> {
        items.iter().try_for_each(|&n| self.1.put(n))
    }
}

/// The failure outlives the channel.
fn failure<C: Channel>(mut channel: C, items: &[u8]) -> Option<Box<dyn Debug>> {
    let failure = channel.send(items).err()?;
    Some(Box::new(failure))
}

fn main() {
    println!("{:?}", failure(Vec::new(), &[1, 2]));
    println!("{:?}", failure(Vec::new(), &[1, 2, 3, 4]));
    println!("{:?}", failure(Full, &[9]));
    println!("{:?}", Last(Full, vec![5, 6]).lend());
}
