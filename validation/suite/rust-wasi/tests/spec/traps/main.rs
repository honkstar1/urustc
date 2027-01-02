//! A clone that would overflow the count of an `Arc` traps. The check has nothing
//! behind it but the trap, which WebAssembly calls `unreachable`.

use std::hint::black_box;
use std::sync::Arc;

/// Clones an owner of a value that has `count` owners.
fn owners(count: usize) -> usize {
    let owner = Arc::new(7u64);
    // Two counts lie in front of the value, and the first one counts the owners.
    let strong = Arc::as_ptr(&owner)
        .cast::<usize>()
        .wrapping_sub(2)
        .cast_mut();
    unsafe { strong.write(count) };
    let other = owner.clone();
    let count = Arc::strong_count(&other);
    std::mem::forget((owner, other));
    count
}

fn main() {
    println!("{:x}", owners(black_box(isize::MAX as usize)));
    println!("never {:x}", owners(black_box(isize::MAX as usize + 1)));
}
