//! A closure `move |n| twice(n)` returns the future of `async fn twice`. It
//! is the `R` of `F: Fn(u32) -> R`, by either name, when `R: Send` is asked.

use std::future::{Future, ready};
use std::marker::PhantomData;
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

fn run<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    loop {
        if let Poll::Ready(value) = future
            .as_mut()
            .poll(&mut Context::from_waker(Waker::noop()))
        {
            return value;
        }
    }
}

/// What makes a future for a request.
trait Handler<R> {
    fn call(&self, request: u32) -> R;
}

impl<F, R> Handler<R> for F
where
    F: Fn(u32) -> R,
    R: Future,
{
    fn call(&self, request: u32) -> R {
        self(request)
    }
}

trait Service {
    fn serve(&self, request: u32) -> impl Future<Output = String> + Send;
}

struct ByHandler<H, R>(H, PhantomData<fn() -> R>);

impl<H, R> Service for ByHandler<H, R>
where
    H: Handler<R>,
    R: Future<Output = String> + Send,
{
    fn serve(&self, request: u32) -> impl Future<Output = String> + Send {
        self.0.call(request)
    }
}

fn service<H: Handler<R>, R: Future>(handler: H) -> ByHandler<H, R> {
    ByHandler(handler, PhantomData)
}

/// A service of any type.
trait AnyService {
    fn boxed(&self, request: u32) -> Pin<Box<dyn Future<Output = String> + Send + '_>>;
}

impl<S: Service> AnyService for S {
    fn boxed(&self, request: u32) -> Pin<Box<dyn Future<Output = String> + Send + '_>> {
        Box::pin(self.serve(request))
    }
}

async fn twice(n: u32) -> String {
    ready(()).await;
    (2 * n).to_string()
}

async fn joined(prefix: String, n: u32) -> String {
    let twice = twice(n).await;
    prefix + &twice
}

/// An `Rc` is held while this is suspended, so it is not `Send`.
#[cfg(not_send)]
async fn counted(n: u32) -> String {
    let count = std::rc::Rc::new(n);
    ready(()).await;
    count.to_string()
}

fn services(prefix: &str) -> Vec<Box<dyn AnyService>> {
    let prefix = prefix.to_string();
    let direct = service(twice);
    let next = service(|n| twice(n + 1));
    let joined = service(move |n| joined(prefix.clone(), n));
    #[cfg(not_send)]
    let joined = service(|n| counted(n));
    vec![Box::new(direct), Box::new(next), Box::new(joined)]
}

fn main() {
    for service in services("n") {
        println!("{} {}", run(service.boxed(1)), run(service.boxed(2)));
    }
}
