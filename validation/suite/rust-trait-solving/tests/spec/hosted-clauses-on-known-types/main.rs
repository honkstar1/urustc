//! A clause that names no parameter is checked where it is written, and with it
//! what it says of an associated type. No caller is asked for it.

use std::ops::Range;

fn first(range: Range<u8>) -> Option<u8>
where
    Range<u8>: Iterator<Item = u8>,
{
    let mut range = range;
    range.next()
}

trait Steps {
    type Count
    where
        Range<u16>: ExactSizeIterator<Item = u16>;

    fn count(&self) -> usize;
}

impl Steps for Range<u16> {
    type Count
        = usize
    where
        Range<u16>: ExactSizeIterator<Item = u16>;

    fn count(&self) -> usize {
        self.len()
    }
}

/// A range of `u8` gives `u8`.
#[cfg(function)]
fn wrong()
where
    Range<u8>: Iterator<Item = u16>,
{
}

#[cfg(family)]
trait Wrong {
    type Count
    where
        *const u8: Send;
}

/// For `String` the trait's clause `Self: Copy` has no parameter left.
#[cfg(implementation)]
mod implementation {
    trait Wrong {
        type Count
        where
            Self: Copy;
    }

    impl Wrong for String {
        type Count
            = usize
        where
            Self: Copy;
    }
}

fn main() {
    println!("{:?}", first(3..5));
    let count: <Range<u16> as Steps>::Count = Steps::count(&(2..9));
    println!("{count}");
}
