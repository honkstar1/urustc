//! With `popcnt`, `lzcnt` and `bmi1` a count of bits is one instruction, also for zero. The
//! results are those of the library's methods.
use std::arch::x86_64::_popcnt64;
use std::hint::black_box;

/// Each count of `x`, in a function without features and in one with them.
macro_rules! all {
    ($($name:ident: $type:ty),*) => {$(
        mod $name {
            pub fn plain(x: $type) -> [u32; 6] {
                [
                    x.count_ones(),
                    x.count_zeros(),
                    x.leading_zeros(),
                    x.leading_ones(),
                    x.trailing_zeros(),
                    x.trailing_ones(),
                ]
            }

            #[target_feature(enable = "popcnt,lzcnt,bmi1")]
            pub fn with(x: $type) -> [u32; 6] {
                [
                    x.count_ones(),
                    x.count_zeros(),
                    x.leading_zeros(),
                    x.leading_ones(),
                    x.trailing_zeros(),
                    x.trailing_ones(),
                ]
            }
        }
    )*};
}
all!(byte: u8, short: i16, word: u32, signed: i32, long: u64, wide: u128);

macro_rules! check {
    ($bits:expr, $($name:ident: $type:ty),*) => {$({
        let x = black_box($bits as $type);
        // SAFETY: `main` found the processor to have the features.
        let with = unsafe { $name::with(x) };
        assert_eq!(with, $name::plain(x), "{x:#x}");
        println!("{} {with:?}", stringify!($type));
    })*};
}

#[unsafe(no_mangle)]
#[target_feature(enable = "popcnt,lzcnt,bmi1")]
fn with_all(x: u64) -> [u32; 3] {
    [x.count_ones(), x.leading_zeros(), x.trailing_zeros()]
}

/// The processor may not know the three instructions.
#[unsafe(no_mangle)]
fn with_none(x: u64) -> [u32; 3] {
    [x.count_ones(), x.leading_zeros(), x.trailing_zeros()]
}

/// A program may ask for the feature in the loop. The count doesn't change there, but
/// it must not be made before the answer is known.
#[inline(never)]
fn asked(words: &[u64], mask: i64, has: bool) -> u64 {
    let mut sum = 0;
    for word in words {
        sum += word;
        // SAFETY: the processor has the feature if `has` is true.
        sum += if has { unsafe { _popcnt64(mask) as u64 } } else { 100 };
    }
    sum
}

/// A loop over the bits that are set.
#[target_feature(enable = "bmi1")]
fn places(mut bits: u64) -> Vec<u32> {
    let mut places = Vec::new();
    while bits != 0 {
        places.push(bits.trailing_zeros());
        bits &= bits - 1;
    }
    places
}

fn main() {
    assert!(is_x86_feature_detected!("popcnt"));
    assert!(is_x86_feature_detected!("lzcnt"));
    assert!(is_x86_feature_detected!("bmi1"));
    for bits in [0, 1, 0x80, 0x0ff0_0000_8000, 1 << 127, u128::MAX, u128::MAX - 1] {
        check!(bits, byte: u8, short: i16, word: u32, signed: i32, long: u64, wide: u128);
    }
    println!("{} {}", asked(&[1, 2, 3], black_box(0xff), true), asked(&[1, 2, 3], 0xff, false));
    // SAFETY: as above.
    println!("{:?}", unsafe { places(0x8000_0100_0000_1001) });
    let x = black_box(0xf00);
    // SAFETY: as above.
    println!("{:?} {:?}", unsafe { with_all(x) }, with_none(x));
}
