//! Nine functions await each other. There are almost a million ways through them,
//! but only nine futures. Find what makes each of them `Send` once, not per way.
use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Waker};

struct Scope<'a> {
    names: &'a [&'a str],
    depth: u32,
}

/// Each function holds the others' futures, with borrows of its own locals.
macro_rules! rules {
    ($($name:ident $step:literal),*) => {
        rules!(@each [$($name $step)*] $($name)*);
    };
    (@each $all:tt $($name:ident)*) => {
        $(rules!(@one $all $name);)*
    };
    (@one [$($other:ident $step:literal)*] $name:ident) => {
        async fn $name<'s>(scope: &'s Scope<'s>, word: &str) -> usize {
            let mut sum = scope.names.len() + pause(word).await;
            $(if scope.depth % $step == 1 {
                let own = word.to_uppercase();
                let inner = Scope { names: scope.names, depth: scope.depth - 1 };
                sum += Box::pin($other(&inner, &own)).await;
            })*
            sum
        }
    };
}
rules!(sum 2, product 3, call 4, index 5, field 6, block 7, branch 8, closure 9, literal 10);

/// All of them hold this one, so what it holds decides for all.
async fn pause(word: &str) -> usize {
    #[cfg(not(any(counted, lasting)))]
    let held = Arc::new(word);
    #[cfg(counted)]
    let held = std::rc::Rc::new(word);
    #[cfg(lasting)]
    let held = Lasting(word, std::ptr::null());
    std::future::ready(()).await;
    held.len()
}

#[cfg(lasting)]
struct Lasting<'a>(&'a str, *const u8);
#[cfg(lasting)]
unsafe impl Send for Lasting<'static> {}
#[cfg(lasting)]
impl Lasting<'_> {
    fn len(&self) -> usize {
        self.0.len() + self.1.is_null() as usize
    }
}

fn run<T>(future: impl Future<Output = T> + Send) -> T {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut context) {
            return value;
        }
    }
}

fn main() {
    let names = ["a", "b"];
    for depth in [1, 7, 21] {
        let scope = Scope {
            names: &names,
            depth,
        };
        println!("{}", run(sum(&scope, "start")));
    }
}
