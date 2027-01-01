//! What `impl Walk<Item: Debug + Copy>` says of its associated types, its
//! callers may use, as they may use what `Walk` itself declares of them.

use std::fmt::Debug;
use std::ops::Add;

trait Walk {
    type Item;
    type Rest;
    fn step(&mut self) -> Option<Self::Item>;
    fn rest(&self) -> Self::Rest;
}

/// Its items are of an associated type of its supertrait.
trait Named: Walk {
    fn name(&self) -> &'static str;
}

struct List<T>(Vec<T>);

impl<T> Walk for List<T> {
    type Item = T;
    type Rest = usize;
    fn step(&mut self) -> Option<T> {
        self.0.pop()
    }
    fn rest(&self) -> usize {
        self.0.len()
    }
}

impl<T> Named for List<T> {
    fn name(&self) -> &'static str {
        "list"
    }
}

fn show<T: Debug>(value: T) -> String {
    format!("<{value:?}>")
}

fn plain() -> impl Walk<Item: Debug> {
    List(vec![1, 2])
}

fn lent<'t>(text: &'t str) -> impl Walk<Item: AsRef<str> + 't, Rest = usize> {
    List(text.split(' ').collect())
}

fn named() -> impl Named<Item: Debug, Rest: Debug> {
    List(vec!['a', 'b'])
}

/// The bound of an item has one of its own.
fn nested() -> impl Walk<Item: Walk<Item: Debug>> {
    List(vec![List(vec![1, 2]), List(vec![3])])
}

fn copied() -> impl Walk<Item: Add<Output: Debug> + Copy> {
    List(vec![20, 21])
}

fn cloned() -> impl Walk<Item: Clone + Debug, Rest: Clone> {
    List(vec![String::from("c")])
}

trait Shelf {
    fn books(&self) -> impl Walk<Item: Debug + Copy>;
}

impl Shelf for u8 {
    fn books(&self) -> impl Walk<Item: Debug + Copy> {
        List(vec![*self, self + 1])
    }
}

fn twice<S: Shelf>(shelf: &S) -> String {
    let book = shelf.books().step().unwrap();
    show(book) + &show((book, book))
}

fn main() {
    let mut walk = plain();
    while let Some(item) = walk.step() {
        print!("{}", show(&item));
        #[cfg(not_said)]
        print!("{}", item.clone());
    }
    let text = String::from("to be");
    println!(
        " {} {}",
        lent(&text).step().unwrap().as_ref(),
        lent(&text).rest()
    );

    let mut walk = named();
    println!("{}{} {:?}", walk.name(), show(walk.step()), walk.rest());
    let mut outer = nested();
    while let Some(mut inner) = outer.step() {
        println!("{}", show(inner.step()));
    }

    let item = copied().step().unwrap();
    println!("{}", show(item + item));
    let (item, rest) = (cloned().step().unwrap(), cloned().rest());
    println!("{}{}", show(item.clone()), show(item));
    let _both = (rest.clone(), rest);
    println!("{}", twice(&7));
    #[cfg(not_copy)]
    {
        let item = cloned().step().unwrap();
        show((item, item));
    }
}
