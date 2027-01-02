//! Async bodies: variables live in the future between one poll and the next.

use std::future::Future;
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

/// Is ready at the second poll.
struct Later(bool);

impl Future for Later {
    type Output = u32;

    fn poll(mut self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<u32> {
        if std::mem::replace(&mut self.0, true) {
            Poll::Ready(40)
        } else {
            Poll::Pending
        }
    }
}

async fn work(start: u32, name: &str) -> u32 { // [called]
    let kept = start + 1; // [started]
    let got = Later(false).await;
    let sum = kept + got;
    sum + name.len() as u32 // [resumed]
}

fn run<T>(future: impl Future<Output = T>) -> T {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut context) {
            return value;
        }
    }
}

fn paused() -> bool {
    let mut work = pin!(work(9, "abc"));
    let mut context = Context::from_waker(Waker::noop());
    let first = work.as_mut().poll(&mut context); // [unresumed]
    let second = work.as_mut().poll(&mut context); // [suspended]
    first.is_pending() && second.is_ready()
}

fn main() {
    let outside = 7;
    let total = run(async {
        let first = work(outside, "ab").await;
        let second = Later(true)
            .await; // [alone]
        first + second + outside // [block]
    });
    println!("{total} {}", paused());
}
