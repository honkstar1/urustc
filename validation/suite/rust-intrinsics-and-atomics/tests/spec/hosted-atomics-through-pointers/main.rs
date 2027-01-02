use std::hint::black_box;
use std::mem::MaybeUninit;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering::*, fence};

/// Gives the address away and back.
#[inline(never)]
fn same(pointer: *mut i64) -> *mut i64 {
    black_box(pointer)
}

#[inline(never)]
fn added(value: i64, seen: &mut i64) -> i64 {
    let mut local = MaybeUninit::<i64>::uninit();
    let pointer = same(local.as_mut_ptr());
    local = MaybeUninit::new(value);
    unsafe {
        *seen = AtomicI64::from_ptr(pointer).fetch_add(5, SeqCst);
        if value == 7 { local.assume_init() } else { 0 }
    }
}

#[inline(never)]
fn stored(value: i64, seen: &mut i64) -> i64 {
    let mut local = 1;
    let pointer = same(&raw mut local);
    local = value;
    unsafe { AtomicI64::from_ptr(pointer).store(5, Release) };
    *seen += 1;
    if value == 7 { local } else { 0 }
}

#[inline(never)]
fn swapped(value: i64, seen: &mut i64) -> i64 {
    let mut local = 1;
    let pointer = same(&raw mut local);
    local = value;
    unsafe {
        *seen = AtomicI64::from_ptr(pointer)
            .compare_exchange(value, 9, AcqRel, Acquire)
            .unwrap_or(-1);
    }
    if value == 7 { local } else { 0 }
}

#[inline(never)]
fn loaded(value: i64, seen: &mut i64) -> i64 {
    let mut local = 1;
    let pointer = same(&raw mut local);
    local = value;
    fence(SeqCst);
    *seen = unsafe { AtomicI64::from_ptr(pointer).load(Relaxed) };
    if value == 7 { local } else { 0 }
}

/// The last owner leaves in every third round.
#[inline(never)]
fn owners(rounds: u64) -> (u64, usize, usize) {
    let (mut shared, mut alone) = (Arc::new(0), Rc::new(0));
    let mut sum = 0;
    for round in 1..=rounds {
        let (one, other) = (black_box(Arc::clone(&shared)), black_box(Rc::clone(&alone)));
        sum += *one + *other;
        if round % 3 == 0 {
            (shared, alone) = (Arc::new(round), Rc::new(2 * round));
        }
        drop(one);
        drop(other);
    }
    (sum, Arc::strong_count(&shared), Rc::strong_count(&alone))
}

fn main() {
    let all: [(&str, fn(i64, &mut i64) -> i64); 4] = [
        ("added", added),
        ("stored", stored),
        ("swapped", swapped),
        ("loaded", loaded),
    ];
    for value in [7, 8] {
        for (name, function) in all {
            let mut seen = 0;
            let result = function(value, &mut seen);
            println!("{name} {value}: {result} {seen}");
        }
    }
    println!("{:?}", owners(10));
}
