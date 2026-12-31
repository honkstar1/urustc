//! An `async fn` may leave out lifetimes inside an `impl Trait` input. Each is
//! a lifetime of its own that the caller chooses, and takes no part in the
//! elision of the output's.

use std::pin::pin;
use std::task::{Context, Poll, Waker};

fn ready<T>(future: impl Future<Output = T>) -> T {
    match pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("pending"),
    }
}

async fn bump(numbers: impl Iterator<Item = &mut u32>) -> u32 {
    let mut sum = 0;
    for number in numbers {
        *number += 1;
        sum += *number;
    }
    sum
}

trait Name<'a> {
    fn name(self) -> &'a str;
}

impl<'a> Name<'a> for &'a str {
    fn name(self) -> &'a str {
        self
    }
}

async fn length(of: impl Name<'_>) -> usize {
    of.name().len()
}

struct Total(u32);

impl Total {
    async fn add(&mut self, rows: impl IntoIterator<Item = (&str, &u32)>) -> usize {
        let mut names = 0;
        for (name, count) in rows {
            names += name.len();
            self.0 += count;
        }
        names
    }

    /// The output borrows from `self` alone.
    async fn pick(&self, shown: impl IntoIterator<Item = &u32>) -> &u32 {
        for number in shown {
            print!("{number} ");
        }
        &self.0
    }
}

/// The input to a callable has a lifetime in each call, as in any function.
async fn twice(number: &u32, change: impl Fn(&u32) -> u32) -> u32 {
    change(&change(number))
}

#[cfg(not_async)]
fn sum(numbers: impl Iterator<Item = &u32>) -> u32 {
    numbers.sum()
}

#[cfg(no_source)]
async fn first(mut numbers: impl Iterator<Item = &u32>) -> &u32 {
    numbers.next().unwrap()
}

fn main() {
    let mut numbers = [1, 2, 3];
    println!("{} {numbers:?}", ready(bump(numbers.iter_mut())));
    println!("{}", ready(length("four")));

    let mut total = Total(1);
    {
        let (name, count) = (String::from("ab"), 5);
        println!("{}", ready(total.add([(&*name, &count), ("c", &6)])));
    }
    let kept = {
        let shown = vec![7, 8];
        ready(total.pick(&shown))
    };
    println!("{kept}");
    println!("{}", ready(twice(&3, |n| n * n)));

    #[cfg(dropped)]
    {
        let shown = vec![7, 8];
        let future = total.pick(&shown);
        drop(shown);
        println!("{}", ready(future));
    }
}
