//! `Deref::Target` may be unsized. A bound within another bound, as in
//! `type Guard<'a>: Deref<Target: Sized>`, says that it is not.
use std::cell::{Cell, Ref, RefCell};
use std::ops::Deref;

trait Record {
    fn size(&self) -> usize;
}
impl Record for [u16; 3] {
    fn size(&self) -> usize {
        self.len()
    }
}
impl Record for str {
    fn size(&self) -> usize {
        self.len()
    }
}

/// Stores a record, and lends it through a pointer of its own choice.
trait Store {
    type Guard<'a>: Deref<Target: Record + Sized>
    where
        Self: 'a;
    fn open(&self) -> Self::Guard<'_>;
}
impl Store for RefCell<[u16; 3]> {
    type Guard<'a> = Ref<'a, [u16; 3]>;
    fn open(&self) -> Ref<'_, [u16; 3]> {
        self.borrow()
    }
}
struct Counted([u16; 3], Cell<u32>);
impl Store for Counted {
    type Guard<'a> = &'a [u16; 3];
    fn open(&self) -> &[u16; 3] {
        self.1.update(|count| count + 1);
        &self.0
    }
}

/// `R` is `Sized`, as every parameter without `?Sized`.
fn describe<R: Record>(record: &R) -> (usize, usize) {
    (size_of::<R>(), record.size())
}

fn opened<S: Store>(store: &S) -> (usize, usize) {
    describe(&*store.open())
}
/// The same bound on an opaque type, as a parameter and as a result.
fn passed(record: impl Deref<Target: Record + Sized>) -> (usize, usize) {
    describe(&*record)
}
fn boxed(number: u16) -> impl Deref<Target: Record + Copy> {
    Box::new([number; 3])
}

/// Without the bound, the target may be a `str`.
#[cfg(unsized_target)]
fn unsized_target(record: impl Deref<Target: Record>) -> (usize, usize) {
    describe(&*record)
}

fn main() {
    let counted = Counted([4, 5, 6], Cell::new(0));
    println!(
        "{:?} {:?}",
        opened(&RefCell::new([1, 2, 3])),
        opened(&counted)
    );
    println!("{} {:?}", counted.1.get(), passed(counted.open()));
    let copy = *boxed(8);
    println!(
        "{:?} {:?} {}",
        describe(&*boxed(7)),
        passed(&copy),
        "text".size()
    );
    #[cfg(text)]
    println!("{:?}", passed("text"));
}
