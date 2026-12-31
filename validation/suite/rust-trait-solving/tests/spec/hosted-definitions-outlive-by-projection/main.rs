//! The declared bound of an associated type may hold by an impl that wants
//! `B::Data: 'static`. The definition's impl has to prove it of what the
//! projection is.

use std::fmt::Debug;

trait Body {
    type Data;
    fn data(self) -> Option<Self::Data>;
}

impl<T> Body for Vec<T> {
    type Data = T;
    fn data(mut self) -> Option<T> {
        self.pop()
    }
}

trait Handler {
    fn handle(self) -> Box<dyn Debug>;
}

struct Boxed<B>(B);

impl<B: Body> Handler for Boxed<B>
where
    B::Data: Debug + 'static,
{
    fn handle(self) -> Box<dyn Debug> {
        Box::new(self.0.data())
    }
}

trait Layer {
    type Service: Handler;
    fn layer(self) -> Self::Service;
}

struct Items<T>(Vec<T>);

/// `<Vec<T> as Body>::Data: 'static` is `T: 'static`.
impl<T: Debug + 'static> Layer for Items<T> {
    type Service = Boxed<Vec<T>>;
    fn layer(self) -> Self::Service {
        Boxed(self.0)
    }
}

struct Chunks<B>(B);

/// Here it is `B::Data: 'static`, which the clause says.
impl<B: Body> Layer for Chunks<B>
where
    B::Data: Debug + 'static,
{
    type Service = Boxed<Vec<Option<B::Data>>>;
    fn layer(self) -> Self::Service {
        Boxed(vec![None, self.0.data()])
    }
}

#[cfg(parameter)]
impl<T: Debug> Layer for (T,) {
    type Service = Boxed<Vec<T>>;
    fn layer(self) -> Self::Service {
        Boxed(vec![self.0])
    }
}

#[cfg(projection)]
impl<B: Body<Data: Debug>> Layer for (B, B) {
    type Service = Boxed<Vec<B::Data>>;
    fn layer(self) -> Self::Service {
        Boxed(self.0.data().into_iter().collect())
    }
}

fn run<L: Layer>(layer: L) -> Box<dyn Debug> {
    layer.layer().handle()
}

fn main() {
    println!("{:?}", run(Items(vec![1, 2])));
    println!("{:?}", run(Chunks(vec!['a', 'b'])));
}
