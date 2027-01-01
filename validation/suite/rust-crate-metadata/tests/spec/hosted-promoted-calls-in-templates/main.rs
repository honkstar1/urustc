//! A library's `&ptr::null_mut()` borrows a constant, in every client that
//! compiles the generic function around it, and at every level of optimization.

use slots::{Slot, empty, width};

/// Writes over the stack that the functions before it used.
fn overwrite(n: u32) -> u32 {
    let numbers = [n; 200];
    numbers.iter().sum()
}

fn main() {
    let mut number = 3u32;
    let full = Slot::new(Some(&mut number));
    println!("{} {}", full.is_empty(), Slot::<u32>::new(None).is_empty());
    println!("{} {}", full.fits(None), full.fits(Some(&(5..=6))));

    let (address, width) = (empty::<[u8; 3]>(), width::<[u8; 3]>());
    println!("{}", overwrite(number));
    println!("{} {width}", address.is_null());
}
