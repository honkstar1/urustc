//! `Self::Empty` is a `Slot<&'a str>`, which another lifetime's is not.

enum Slot<T> {
    Empty,
    Full(T),
}

impl<'a> Slot<&'a str> {
    fn clear<'b>(slot: &mut Slot<&'b str>) {
        std::mem::swap(slot, &mut Self::Empty);
    }
}

fn main() {
    let mut slot = Slot::Full("text");
    Slot::clear(&mut slot);
}
