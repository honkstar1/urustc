//! A hidden type may be an associated type of a parameter. Whether the opaque
//! type is `Send` is asked of what the caller knows that associated type to be.

use std::fmt::Debug;

trait Source {
    type Item;
    fn take(self) -> Self::Item;
}

#[derive(Clone)]
struct Once<T>(T);

impl<T> Source for Once<T> {
    type Item = T;

    fn take(self) -> T {
        self.0
    }
}

fn first<S: Source<Item: Debug>>(source: S) -> impl Debug {
    source.take()
}

fn numbered<S: Source<Item: Debug>>(source: S, number: u8) -> impl Debug {
    (number, source.take())
}

fn sent<T: Send + Debug>(value: T) -> String {
    format!("{value:?}")
}

fn send_both<S: Source<Item = T> + Clone, T: Debug + Send>(source: S) -> [String; 2] {
    [sent(first(source.clone())), sent(Some(numbered(source, 2)))]
}

#[cfg(unknown_item)]
fn send_any<S: Source<Item = T> + Send, T: Debug>(source: S) -> String {
    sent(first(source))
}

fn main() {
    println!("{:?}", send_both(Once("item")));
    println!("{}", sent(first(Once(3))));

    #[cfg(shared_item)]
    println!("{}", sent(first(Once(std::rc::Rc::new(4)))));
}
