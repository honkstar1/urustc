//! A pattern that names a type with `'static` matches only such a value.

enum Slot<T> {
    Empty,
    Full(T),
}

trait Holds {
    type Slot;
}

impl Holds for u8 {
    type Slot = Slot<&'static str>;
}

fn is_empty(slot: Slot<&str>) -> bool {
    matches!(slot, <u8 as Holds>::Slot::Empty)
}

fn main() {
    is_empty(Slot::Full("text"));
}
