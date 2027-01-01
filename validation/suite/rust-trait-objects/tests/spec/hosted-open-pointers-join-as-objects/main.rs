//! Branches that build one pointer type differently meet at the type that is
//! expected: `Arc::from(boxed)` is an `Arc<dyn Shape>` beside `Arc::new(x)`.

use std::rc::Rc;
use std::sync::Arc;

trait Shape {
    fn area(&self) -> u32;
}

struct Square(u32);

impl Shape for Square {
    fn area(&self) -> u32 {
        self.0 * self.0
    }
}

struct Row(Vec<u32>);

impl Shape for Row {
    fn area(&self) -> u32 {
        self.0.iter().sum()
    }
}

fn read(text: &str) -> Box<dyn Shape> {
    Box::new(Row(text.split(',').map(|n| n.parse().unwrap()).collect()))
}

fn shape(text: Option<&str>) -> Arc<dyn Shape> {
    match text {
        Some(text) => Arc::from(read(text)),
        None => Arc::new(Square(2)),
    }
}

/// The other order, and more than two.
fn shared(text: &str) -> Rc<dyn Shape> {
    if text.is_empty() {
        Rc::new(Square(3))
    } else if let Ok(side) = text.parse() {
        Rc::new(Square(side))
    } else {
        Rc::from(read(text))
    }
}

/// No `From` gives an `Arc<dyn Shape>` for a `String`.
#[cfg(no_source)]
fn wrong(text: Option<String>) -> Arc<dyn Shape> {
    match text {
        Some(text) => Arc::from(text),
        None => Arc::new(Square(2)),
    }
}

/// Nothing is expected here but what the first branch gives.
#[cfg(nothing_expected)]
fn wrong(text: Option<&str>) -> u32 {
    let shape = match text {
        None => Arc::new(Square(2)),
        Some(text) => Arc::from(read(text)),
    };
    shape.area()
}

fn main() {
    println!("{} {}", shape(None).area(), shape(Some("1,2,3")).area());
    println!(
        "{} {} {}",
        shared("").area(),
        shared("4").area(),
        shared("5,6").area()
    );
    let pair: [Arc<dyn Shape>; 2] = [Arc::new(Square(5)), Arc::from(read("7"))];
    let areas: Vec<_> = pair.iter().map(|shape| shape.area()).collect();
    println!("{areas:?}");
}
