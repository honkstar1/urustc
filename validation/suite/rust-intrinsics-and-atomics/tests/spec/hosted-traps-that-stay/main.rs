//! A branch to nothing but `crash` is a check, and not a promise that no
//! execution goes there. `Arc` and `Rc` end the process this way before their
//! counts could overflow.
#![feature(abort_immediate)]

use std::os::unix::process::ExitStatusExt;
use std::process::{Command, crash};
use std::rc::{Rc, Weak};
use std::sync::Arc;
use std::{env, mem, ptr};

/// Sets the first of the two counts in front of the value at `value`.
unsafe fn set_strong(value: *const u64, count: usize) {
    unsafe { ptr::write(value.cast_mut().cast::<usize>().sub(2), count) }
}

#[inline(never)]
fn checked(n: usize) -> usize {
    if n > 5 {
        crash();
    }
    n + 1
}

#[inline(never)]
fn shared(count: usize) -> usize {
    let owner = Arc::new(7);
    unsafe { set_strong(Arc::as_ptr(&owner), count) };
    let other = owner.clone();
    let count = Arc::strong_count(&other);
    mem::forget((owner, other));
    count
}

#[inline(never)]
fn counted(count: usize) -> usize {
    let owner = Rc::new(7);
    unsafe { set_strong(Rc::as_ptr(&owner), count) };
    let other = owner.clone();
    let count = Rc::strong_count(&other);
    mem::forget((owner, other));
    count
}

#[inline(never)]
fn upgraded(count: usize) -> usize {
    let owner = Rc::new(7);
    let weak: Weak<u64> = Rc::downgrade(&owner);
    unsafe { set_strong(Rc::as_ptr(&owner), count) };
    let other = weak.upgrade();
    let count = Weak::strong_count(&weak);
    mem::forget((owner, other, weak));
    count
}

const CASES: [(&str, fn(usize) -> usize, [usize; 2]); 4] = [
    ("checked", checked, [5, 6]),
    (
        "shared",
        shared,
        [isize::MAX as usize, isize::MAX as usize + 1],
    ),
    ("counted", counted, [usize::MAX - 1, usize::MAX]),
    ("upgraded", upgraded, [1, usize::MAX]),
];

fn main() {
    let mut words = env::args().skip(1);
    if let (Some(case), Some(at)) = (words.next(), words.next()) {
        let (_, run, counts) = CASES[case.parse::<usize>().unwrap()];
        println!("{:x}", run(counts[at.parse::<usize>().unwrap()]));
        return;
    }
    let program = env::current_exe().unwrap();
    for (case, (name, ..)) in CASES.iter().enumerate() {
        for at in ["0", "1"] {
            let child = Command::new(&program)
                .args([&case.to_string(), at])
                .output()
                .unwrap();
            let text = String::from_utf8(child.stdout).unwrap();
            println!(
                "{name} {at}: {:?} {:?} {:?}",
                child.status.code(),
                child.status.signal(),
                text.trim_end()
            );
        }
    }
}
