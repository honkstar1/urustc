//! A constant may end the life of a value only if that runs no destructor. A
//! `Cell<*mut T>` holds a `<*mut T as Stored>::As`, which is a pointer for
//! every `T`.

use std::sync::atomic::{AtomicPtr, Ordering};

trait Stored {
    type As;
}

impl<T> Stored for *mut T {
    type As = Option<*const T>;
}

impl<T> Stored for [T; 1] {
    type As = T;
}

struct Cell<S: Stored> {
    value: S::As,
    uses: u8,
}

/// An `AtomicPtr<T>` of the library is such a type too.
struct Owner<T> {
    cell: Cell<*mut T>,
    shared: AtomicPtr<T>,
}

impl<T> Owner<T> {
    const fn new(uses: u8) -> (Self, u8) {
        let cell = Cell { value: None, uses };
        let shared = AtomicPtr::new(std::ptr::null_mut());
        (Owner { cell, shared }, uses + 1)
    }

    /// The owner ends here, and with it the cell.
    const fn uses(self) -> u8 {
        self.cell.uses
    }

    /// Temporaries, variables and parts of them end as well.
    const NEXT: u8 = Self::new(1).1;
    const SUM: u8 = {
        let (owner, next) = Self::new(3);
        let _unused = Owner::<T>::new(0);
        owner.cell.uses + next
    };
}

const fn two<T>(pointer: *const T) -> [Cell<*mut T>; 2] {
    let value = Some(pointer);
    let _third = Cell::<*mut T> { value, uses: 3 };
    let first = Cell { value, uses: 1 };
    let second = Cell {
        value: None,
        uses: 2,
    };
    [first, second]
}

/// What is `Copy` has no destructor, whatever it is.
trait Kept {
    type As: Copy;
}

impl Kept for String {
    type As = char;
}

struct Small<K: Kept> {
    value: K::As,
    count: u8,
}

const fn parts<K: Kept>(small: Small<K>) -> (K::As, u8) {
    (small.value, small.count)
}

// This cell holds a `T`.
#[cfg(holds_parameter)]
const fn denied<T>(value: T) -> u8 {
    let cell = Cell::<[T; 1]> { value, uses: 1 };
    cell.uses
}

// This one may hold anything.
#[cfg(open)]
const fn denied<S: Stored>(cell: Cell<S>) -> u8 {
    cell.uses
}

fn main() {
    println!("{} {}", Owner::<String>::NEXT, Owner::<u8>::SUM);
    let (owner, _) = Owner::<String>::new(5);
    println!("{}", owner.shared.load(Ordering::Relaxed).is_null());
    println!("{}", owner.uses());
    let [first, second] = two(&7);
    println!("{} {}", first.value.is_some(), second.value.is_some());
    println!("{}", first.uses + second.uses);
    let held = Cell::<[char; 1]> {
        value: 'h',
        uses: 0,
    };
    println!("{}", held.value);
    let small = Small::<String> {
        value: 's',
        count: 8,
    };
    println!("{:?}", parts(small));
}
