//! `Forward<S, K, S::Ok>` meets an implementation for `Forward<S, K, I>` whose
//! clause says `S: Source<Item = Result<I, E>>`: before the clause is compared,
//! `S::Ok` is what it stands for.

use std::marker::PhantomData;

trait Source {
    type Item;
    fn next(&mut self) -> Option<Self::Item>;
}

trait TrySource: Source {
    type Ok;
    type Error;
}

impl<S: Source<Item = Result<T, E>>, T, E> TrySource for S {
    type Ok = T;
    type Error = E;
}

trait Sink<I> {
    type Error;
    fn put(&mut self, item: I) -> Result<(), Self::Error>;
}

trait Job {
    type Output;
    fn run(self) -> Self::Output;
}

struct Forward<S, K, I>(S, K, PhantomData<I>);

impl<S, K, I, E> Job for Forward<S, K, I>
where
    K: Sink<I, Error = E>,
    S: Source<Item = Result<I, E>>,
{
    type Output = Result<(S, K), E>;
    fn run(mut self) -> Self::Output {
        while let Some(item) = self.0.next() {
            self.1.put(item?)?;
        }
        Ok((self.0, self.1))
    }
}

struct Outer<S: TrySource, K>(Forward<S, K, S::Ok>);

impl<S: TrySource, K> Job for Outer<S, K>
where
    Forward<S, K, S::Ok>: Job,
{
    type Output = <Forward<S, K, S::Ok> as Job>::Output;
    fn run(self) -> Self::Output {
        self.0.run()
    }
}

fn forward<S: TrySource, K: Sink<S::Ok, Error = S::Error>>(source: S, sink: K) -> Outer<S, K> {
    Outer(Forward(source, sink, PhantomData))
}

struct Fine<S>(S);

impl<S: Source> Source for Fine<S> {
    type Item = Result<S::Item, String>;
    fn next(&mut self) -> Option<Self::Item> {
        self.0.next().map(Ok)
    }
}

struct Count(u8);

impl Source for Count {
    type Item = u8;
    fn next(&mut self) -> Option<u8> {
        self.0 = self.0.checked_sub(1)?;
        Some(self.0)
    }
}

struct Kept<T>(Vec<T>);

impl<T> Sink<T> for Kept<T> {
    type Error = String;
    fn put(&mut self, item: T) -> Result<(), String> {
        self.0.push(item);
        match self.0.len() > 3 {
            true => Err(format!("{} are too many", self.0.len())),
            false => Ok(()),
        }
    }
}

fn kept<Q: Source<Item = u8>>(source: Q) -> Result<Vec<u8>, String> {
    let job = forward(Fine(source), Kept(Vec::new()));
    job.run().map(|(_, kept)| kept.0)
}

fn main() {
    println!("{:?}", kept(Count(3)));
    println!("{:?}", kept(Count(9)));
}
