//! What a condition borrows for itself ends with it, before the branch, the
//! loop's body or its next test suspends: the future does not hold it.

use std::cell::Cell;
use std::future::{Future, poll_fn};
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

/// A row that only one thread may look at.
struct Row(Cell<u32>);

struct Rows {
    at: u32,
    row: Row,
}

// SAFETY: a shared `Rows` gives nobody its row.
unsafe impl Sync for Rows {}

async fn pause() {
    let mut paused = false;
    poll_fn(|context| {
        if paused {
            return Poll::Ready(());
        }
        paused = true;
        context.waker().wake_by_ref();
        Poll::Pending
    })
    .await
}

impl Rows {
    fn new() -> Self {
        Rows {
            at: 0,
            row: Row(Cell::new(0)),
        }
    }

    /// The next of three rows, which cannot be sent to another thread.
    async fn next(&mut self) -> Option<&Row> {
        pause().await;
        self.at += 1;
        self.row.0.set(self.at * 10);
        (self.at <= 3).then_some(&self.row)
    }
}

fn run<T>(mut future: Pin<Box<dyn Future<Output = T> + Send + '_>>) -> (T, u32) {
    let mut polls = 1;
    loop {
        if let Poll::Ready(value) = future
            .as_mut()
            .poll(&mut Context::from_waker(Waker::noop()))
        {
            return (value, polls);
        }
        polls += 1;
    }
}

async fn skip_all(rows: &mut Rows) -> u32 {
    while rows.next().await.is_some() {}
    pause().await;
    rows.at
}

async fn count(rows: &mut Rows) -> u32 {
    let mut count = 0;
    while rows.next().await.is_some_and(|row| row.0.get() < 30) {
        pause().await;
        count += 1;
    }
    count
}

async fn first(rows: &mut Rows, wanted: bool) -> u32 {
    if rows.next().await.is_none() {
        return 0;
    }
    match wanted {
        true if rows.next().await.is_some() => {
            pause().await;
            rows.at
        }
        _ => rows.at * 100,
    }
}

/// The row is used after the suspension here.
#[cfg(held)]
async fn sum(rows: &mut Rows) -> u32 {
    let mut sum = 0;
    while let Some(row) = rows.next().await {
        pause().await;
        sum += row.0.get();
    }
    sum
}

fn main() {
    println!("{:?}", run(Box::pin(skip_all(&mut Rows::new()))));
    println!("{:?}", run(Box::pin(count(&mut Rows::new()))));
    println!("{:?}", run(Box::pin(first(&mut Rows::new(), true))));
    println!("{:?}", run(Box::pin(first(&mut Rows::new(), false))));
    #[cfg(held)]
    println!("{:?}", run(Box::pin(sum(&mut Rows::new()))));
}
