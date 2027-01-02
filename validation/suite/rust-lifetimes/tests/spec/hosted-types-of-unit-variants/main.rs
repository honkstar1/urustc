//! `Self::Empty` and `<Self as Trait>::Slot::Empty` have the whole type that
//! they name, with the lifetimes of the implementation.

use std::mem;

#[derive(Debug)]
enum Slot<T> {
    Empty,
    Full(T),
}

impl<'a> Slot<&'a str> {
    fn take(&mut self) -> Option<&'a str> {
        match mem::replace(self, Self::Empty) {
            Self::Full(text) => Some(text),
            Self::Empty => None,
        }
    }

    fn shorter<'b: 'a>(text: &'b str) -> Self {
        let mut slot = Self::Empty;
        mem::swap(&mut slot, &mut Self::Full(text));
        slot
    }
}

trait Holds {
    type Slot;
}

struct Page<'a> {
    slot: Slot<&'a str>,
}

impl<'a> Holds for Page<'a> {
    type Slot = Slot<&'a str>;
}

impl<'a> Page<'a> {
    fn turn(&mut self) -> Slot<&'a str> {
        mem::replace(&mut self.slot, <Self as Holds>::Slot::Empty)
    }

    fn is_blank(&self) -> bool {
        matches!(&self.slot, <Self as Holds>::Slot::Empty)
    }
}

// An elided lifetime is inferred.
fn is_empty(slot: &Slot<&str>) -> bool {
    matches!(slot, <Slot<&str>>::Empty)
}

fn main() {
    let text = String::from("text");
    let mut slot = Slot::shorter(&text);
    println!("{} {:?} {:?}", is_empty(&slot), slot.take(), slot.take());
    let mut page = Page {
        slot: Slot::Full(&text),
    };
    println!("{} {:?} {}", page.is_blank(), page.turn(), page.is_blank());
}
