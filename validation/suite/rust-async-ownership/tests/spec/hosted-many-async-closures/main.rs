//! An async closure captures by its own expression, not as the future that
//! it returns, also where a crate has enough functions for several threads.

use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

fn block_on<F: Future>(future: F) -> F::Output {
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

async fn with_one<F: AsyncFnOnce(usize) -> usize>(call: F) -> usize {
    call(1).await
}

/// Six modules with the same items, and a function that adds what the
/// function `total` of each returns.
macro_rules! sixfold {
    ($($item:item)*) => {
        mod a { $($item)* }
        mod b { $($item)* }
        mod c { $($item)* }
        mod d { $($item)* }
        mod e { $($item)* }
        mod f { $($item)* }
        pub fn total(text: &str) -> usize {
            a::total(text) + b::total(text) + c::total(text)
                + d::total(text) + e::total(text) + f::total(text)
        }
    };
}

/// 216 async closures, each of which borrows a parameter.
mod lengths {
    sixfold! { sixfold! { sixfold! {
        async fn length(text: &str) -> usize {
            crate::with_one(async |n| text.len() + n).await
        }

        pub fn total(text: &str) -> usize {
            crate::block_on(length(text))
        }
    } } }
}

/// These change a variable that is read later.
mod counters {
    sixfold! { sixfold! { sixfold! {
        async fn count(text: &str) -> usize {
            let mut count = text.len();
            let last = crate::with_one(async |n| {
                count += n;
                count
            });
            last.await * 10 + count
        }

        pub fn total(text: &str) -> usize {
            crate::block_on(count(text))
        }
    } } }
}

/// The closure is called after the end of what it borrows.
#[cfg(ended)]
mod ended {
    sixfold! { sixfold! { sixfold! {
        async fn length(text: &str) -> usize {
            let call = {
                let length = text.len();
                async |n| length + n
            };
            crate::with_one(call).await
        }

        pub fn total(text: &str) -> usize {
            crate::block_on(length(text))
        }
    } } }
}

/// The variable changes while the closure borrows it.
#[cfg(changed)]
mod changed {
    sixfold! { sixfold! { sixfold! {
        async fn length(text: &str) -> usize {
            let mut length = text.len();
            let call = crate::with_one(async |n| length + n);
            length += 1;
            call.await
        }

        pub fn total(text: &str) -> usize {
            crate::block_on(length(text))
        }
    } } }
}

fn main() {
    println!("{}", lengths::total("abcd"));
    println!("{}", counters::total("abcd"));
    #[cfg(ended)]
    println!("{}", ended::total("abcd"));
    #[cfg(changed)]
    println!("{}", changed::total("abcd"));
}
