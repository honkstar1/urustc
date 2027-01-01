//! `fn open(..) -> impl Load<Value = impl Reader + 'static>` implemented by an
//! `async fn`: its future borrows the arguments, and the value it gives may
//! be `'static` all the same.

use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

trait Reader {
    fn next(&mut self) -> Option<u8>;
}

struct Bytes(Vec<u8>);

impl Reader for Bytes {
    fn next(&mut self) -> Option<u8> {
        self.0.pop()
    }
}

impl Reader for &[u8] {
    fn next(&mut self) -> Option<u8> {
        let (first, rest) = self.split_first()?;
        *self = rest;
        Some(*first)
    }
}

mod memory {
    use super::*;

    /// Stands before the trait and the blanket implementation that it needs.
    pub struct Memory(pub u8);

    impl Store for Memory {
        async fn open(&self, path: &str) -> Result<impl Reader + 'static, String> {
            self.bytes(path)
        }
    }

    impl Memory {
        fn bytes(&self, path: &str) -> Result<Bytes, String> {
            match path.is_empty() {
                true => Err("no path".to_string()),
                false => Ok(Bytes(path.bytes().map(|b| b + self.0).collect())),
            }
        }
    }
}

trait Load: Future<Output = Result<Self::Value, String>> {
    type Value;
}

impl<F: Future<Output = Result<T, String>>, T> Load for F {
    type Value = T;
}

trait Store {
    fn open(&self, path: &str) -> impl Load<Value = impl Reader + 'static>;
}

struct Always<R>(R);

impl<R: Reader + Clone + 'static> Store for Always<R> {
    async fn open(&self, _: &str) -> Result<impl Reader + 'static, String> {
        Ok(self.0.clone())
    }
}

#[cfg(borrowed_value)]
struct Echo;

#[cfg(borrowed_value)]
impl Store for Echo {
    async fn open<'p>(&self, path: &'p str) -> Result<impl Reader + 'p, String> {
        Ok(path.as_bytes())
    }
}

fn finish<L: Load>(load: L) -> Result<L::Value, String> {
    match pin!(load).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(value) => value,
        Poll::Pending => Err("pending".to_string()),
    }
}

/// The reader outlives the path that the future borrowed.
fn first(store: &impl Store, path: &str) -> Result<u8, String> {
    let mut reader = {
        let path = path.to_uppercase();
        finish(store.open(&path))?
    };
    reader.next().ok_or("empty".to_string())
}

fn main() {
    println!("{:?}", first(&memory::Memory(1), "path"));
    println!("{:?}", first(&memory::Memory(1), ""));
    println!("{:?}", first(&Always(&b"xyz"[..]), "any"));
}
