//! `f(x.await)` with `f: Box<dyn FnOnce(..)>` holds the closure across the
//! suspension. A future that is dropped there destroys what it captured.

use std::future::{Future, poll_fn};
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

struct Loud(&'static str);

impl Loud {
    fn say(&self, what: &str) {
        println!("  {what} {}", self.0);
    }
}

impl Drop for Loud {
    fn drop(&mut self) {
        self.say("drop");
    }
}

async fn later(n: u32) -> u32 {
    let mut polled = false;
    poll_fn(|context| {
        if polled {
            return Poll::Ready(n);
        }
        polled = true;
        context.waker().wake_by_ref();
        Poll::Pending
    })
    .await
}

type Answer<'a> = Pin<Box<dyn Future<Output = u32> + 'a>>;
type Handler<'a> = Box<dyn FnOnce(u32) -> Answer<'a> + 'a>;

/// A handler that holds a `Loud` of this name, as does its future.
fn handler<'a>(name: &'static str, factor: u32) -> Handler<'a> {
    let held = Loud(name);
    Box::new(move |n| {
        held.say("call");
        Box::pin(async move {
            let n = later(n).await;
            held.say("end");
            n * factor
        })
    })
}

struct Request<'a> {
    handler: Handler<'a>,
    n: u32,
}

/// The callee is a field of a box.
async fn answer(request: Box<Request<'_>>) -> u32 {
    let request = *request;
    (request.handler)(later(request.n).await).await
}

/// Two callees wait at once.
async fn twice(first: Handler<'_>, second: Handler<'_>) -> u32 {
    first(second(later(1).await).await).await + 1
}

/// Polls `future` at most `polls` times, then drops it.
fn poll<T>(future: impl Future<Output = T>, polls: usize) -> Option<T> {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    for _ in 0..polls {
        if let Poll::Ready(value) = future.as_mut().poll(&mut context) {
            return Some(value);
        }
    }
    println!("  cancel");
    None
}

fn main() {
    for polls in 0..4 {
        let request = Request {
            handler: handler("h", 10),
            n: 4,
        };
        println!("{:?}", poll(answer(Box::new(request)), polls));
    }
    for polls in 1..5 {
        let future = twice(handler("a", 3), handler("b", 5));
        println!("{:?}", poll(future, polls));
    }
}
