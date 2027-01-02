//! An array of one byte all over can be filled at once: any element of one
//! byte, and a wider one whose bytes are all zero. The bytes of `-0.0` or of a
//! number such as 1 are not the same.
use std::hint::black_box;

const NONE: u32 = 0;
const ROW: [u8; 40] = [0; 40];

#[derive(Clone, Copy, Debug, PartialEq)]
struct Pair(u16, bool);
const EMPTY: Pair = Pair(0, false);
const SET: Pair = Pair(0, true);

#[inline(never)]
fn filled<const N: usize>(byte: u8) -> [u8; N] {
    [byte; N]
}

#[inline(never)]
fn zeros<T: Copy + Default, const N: usize>() -> [T; N] {
    [T::default(); N]
}

/// The elements that are `value`, of an array with others around it.
fn count<const N: usize>(byte: u8) -> usize {
    let around = [[9; 16], [9; 16]];
    let array = [around[0].as_slice(), &filled::<N>(byte), &around[1]].concat();
    assert!(array[..16] == [9; 16] && array[16 + N..] == [9; 16]);
    array[16..16 + N].iter().filter(|b| **b == byte).count()
}

fn main() {
    println!("{:?}", [count::<0>(7), count::<1>(7), count::<16>(7), count::<17>(7)]);
    println!("{:?}", [count::<79>(0), count::<200>(255), count::<1024>(1)]);
    println!("{}", zeros::<u64, 33>().iter().sum::<u64>());

    // Signed bytes, truth values and characters.
    println!("{}", [black_box(-1i8); 50].iter().map(|b| *b as i32).sum::<i32>());
    println!("{}", [black_box(true); 70].iter().filter(|b| **b).count());
    println!("{}", ['\0'; 33].iter().filter(|c| **c == '\0').count());

    // One zero has a bit, and a number has more than one byte.
    println!("{}", [0.0f64; 30].iter().filter(|x| x.is_sign_positive()).count());
    println!("{}", [-0.0f64; 30].iter().filter(|x| x.is_sign_negative()).count());
    println!("{}", [1u32; 40].iter().sum::<u32>());
    println!("{}", [0x0101_0101u32; 40].iter().filter(|x| **x == 0x0101_0101).count());

    // Constants, structs and arrays of arrays.
    println!("{}", [NONE; 90].iter().filter(|x| **x == NONE).count());
    println!("{}", [EMPTY; 33].iter().filter(|x| **x == EMPTY).count());
    println!("{}", [SET; 33].iter().filter(|x| x.1).count());
    println!("{}", [[0u16; 9]; 11].iter().flatten().filter(|x| **x == 0).count());
    println!("{}", [ROW; 5].iter().flatten().filter(|x| **x == 0).count());
    println!("{}", [None::<Box<u8>>, None].iter().flatten().count());
    println!("{}", [const { Vec::<u8>::new() }; 20].iter().map(Vec::len).sum::<usize>());

    // The element is evaluated once, before the array is there.
    let mut calls = 0;
    let array = [{ calls += 1; calls as u8 }; 99];
    println!("{calls} {}", array[98]);
    let mut buffer = [5u8; 64];
    buffer = [buffer[3] + 1; 64];
    println!("{} {}", buffer[0], buffer[63]);
}
