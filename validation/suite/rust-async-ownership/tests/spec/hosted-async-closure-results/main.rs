//! An `async` function's body coerces to the declared result. That of an
//! `async` closure does not, also if the closure or a bound states the result:
//! the future's output has the body's own type.

use std::pin::pin;
use std::task::{Context, Poll, Waker};

fn finish<F: Future>(future: F) -> F::Output {
    let mut context = Context::from_waker(Waker::noop());
    match pin!(future).poll(&mut context) {
        Poll::Ready(output) => output,
        Poll::Pending => unreachable!("nothing here waits"),
    }
}

type Job = Box<dyn Fn(u32) -> u32>;

async fn doubled() -> Job {
    Box::new(|n| n * 2)
}

fn run(job: impl AsyncFnOnce() -> Job) -> u32 {
    finish(job())(20)
}

#[cfg(stated)]
fn stated() -> u32 {
    run(async || -> Job { Box::new(|n| n + 1) })
}

#[cfg(expected)]
fn expected() -> u32 {
    run(async || Box::new(|n| n + 1))
}

#[cfg(slice)]
fn slice() -> usize {
    let constants = async || -> &'static [u8] { &[1, 2] };
    finish(constants()).len()
}

fn main() {
    println!("{}", finish(doubled())(4));
    // A `let` and a cast are coercion sites of their own.
    println!("{}", run(async || Box::new(|n: u32| n + 1) as Job));
    println!(
        "{}",
        run(async || -> Job {
            let job: Job = Box::new(|n| n + 2);
            job
        })
    );
    let constants = async || -> &'static [u8] {
        let constants: &[u8] = &[1, 2];
        constants
    };
    println!("{}", finish(constants()).len());
    // So is the operand of `?`, whose error is converted.
    let parse = async |text: &str| -> Result<u8, Box<dyn std::error::Error>> {
        let value: u8 = text.parse()?;
        Ok(value + 1)
    };
    println!(
        "{:?} {}",
        finish(parse("41")).unwrap(),
        finish(parse("x")).is_err()
    );
}
