//! A box that only some ways move, after a part of what it holds was written. The write needs the
//! place behind the box. The end of the other ways frees the allocation, and destroys behind it
//! what has a destructor: nothing of a `[bool; 4]`.

use std::cell::RefCell;
use std::panic::{AssertUnwindSafe, catch_unwind};

thread_local! {
    static DROPPED: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) };
}

#[derive(Debug)]
struct Loud(u32);

impl Drop for Loud {
    fn drop(&mut self) {
        DROPPED.with_borrow_mut(|dropped| dropped.push(self.0));
    }
}

#[derive(Debug)]
struct Plain {
    count: u32,
    bytes: [u8; 3],
}

#[derive(Debug)]
enum Choice {
    One(u32),
    Two([u16; 2]),
}

#[derive(Clone, Copy, Debug)]
enum End {
    Moved,
    Kept,
    Unwound,
}

/// `value` in a box that `write` changes and `end` may take.
macro_rules! written {
    ($name:ident: $type:ty = $value:expr, |$held:ident| $write:expr) => {
        fn $name(end: End) -> Option<Box<$type>> {
            let mut $held: Box<$type> = Box::new($value);
            $write;
            match end {
                End::Moved => Some($held),
                End::Kept => None,
                End::Unwound => panic!("{end:?}"),
            }
        }
    };
}

written!(array: [bool; 4] = [false; 4], |held| held[1] = true);
written!(words: [u64; 300] = [7; 300], |held| held[299] = 1);
written!(nested: [[u8; 2]; 3] = [[1, 2]; 3], |held| held[2][1] = 9);
written!(empty: [u32; 0] = [0; 0], |held| *held = []);
written!(pair: ([u32; 2], bool) = ([1, 2], false), |held| held.0[1] = 5);
written!(plain: Plain = Plain { count: 1, bytes: [1; 3] }, |held| {
    held.bytes[2] = 4;
    held.count += 1;
});
written!(choice: Choice = Choice::Two([1, 2]), |held| match &mut *held {
    Choice::Two(two) => two[0] = 8,
    Choice::One(one) => *one = 8,
});
written!(chosen: Choice = Choice::One(1), |held| *held = Choice::Two([3, 4]));
written!(boxed: Box<[bool; 2]> = Box::new([false; 2]), |held| held[0] = true);
written!(boxes: [Box<[u8; 2]>; 2] = [Box::new([1, 2]), Box::new([3, 4])], |held| held[1][0] = 7);
written!(beside: (Loud, [u8; 2]) = (Loud(1), [1, 2]), |held| held.1[0] = 7);
written!(loud: [Loud; 2] = [Loud(1), Loud(2)], |held| held[0].0 = 3);
written!(replaced: (Loud, Loud) = (Loud(1), Loud(2)), |held| held.0 = Loud(3));

fn generic<T, const N: usize>(value: [T; N], first: T, moved: bool) -> Option<Box<[T; N]>> {
    let mut held = Box::new(value);
    held[0] = first;
    if moved { Some(held) } else { None }
}

/// What is behind the box may be gone, too, and its allocation not.
fn taken_apart(moved: bool) -> Option<Box<([u8; 2], Loud)>> {
    let mut held = Box::new(([1, 2], Loud(1)));
    held.0[1] = 3;
    if moved {
        drop(held.1);
        return None;
    }
    Some(held)
}

/// A closure borrows the box before one way takes it.
fn missing(count: u32) -> Option<Box<[bool; 256]>> {
    let mut seen = Box::new([false; 256]);
    for byte in 0..9u8 {
        seen[byte as usize] = true;
    }
    match count {
        0 => return None,
        1 => seen[0x80..].fill(true),
        _ => seen[9..].fill(true),
    }
    let mut left = (0..=255u8).filter(|&byte| !seen[usize::from(byte)]);
    match (left.next(), left.next()) {
        (None, _) => Some(seen),
        _ => None,
    }
}

fn show<T: std::fmt::Debug>(name: &str, make: fn(End) -> Option<Box<T>>) {
    print!("{name}:");
    for end in [End::Moved, End::Kept, End::Unwound] {
        let made = catch_unwind(AssertUnwindSafe(|| make(end)));
        let before = DROPPED.take();
        if let Ok(Some(value)) = made {
            let text = format!("{value:?}");
            let text = match text.len() {
                ..60 => text,
                long => format!("{long} bytes"),
            };
            print!(" {text}");
        }
        print!(" {before:?}{:?}", DROPPED.take());
    }
    println!();
}

fn main() {
    std::panic::set_hook(Box::new(|_| ()));
    show("array", array);
    show("words", words);
    show("nested", nested);
    show("empty", empty);
    show("pair", pair);
    show("plain", plain);
    show("choice", choice);
    show("chosen", chosen);
    show("boxed", boxed);
    show("boxes", boxes);
    show("beside", beside);
    show("loud", loud);
    show("replaced", replaced);
    println!(
        "{:?} {:?}",
        generic([1, 2], 3, true),
        generic(['a'], 'b', false)
    );
    println!(
        "{:?}",
        generic([Loud(1), Loud(2)], Loud(3), false).is_none()
    );
    println!("{:?}", DROPPED.take());
    println!("{:?} {:?}", taken_apart(true), taken_apart(false));
    println!("{:?}", DROPPED.take());
    println!("{:?}", [0, 1, 2].map(|count| missing(count).is_some()));
}
