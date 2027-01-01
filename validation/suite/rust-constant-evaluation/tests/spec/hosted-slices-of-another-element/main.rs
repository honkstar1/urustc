//! A constant whose slice was made by a cast, such as `*const [i8] as *const
//! [u8]`, has elements of the new type: as many as the pointer's length says.

use words::{GREETING, HELLO, WEIGHTS, Weight, numbers};

const fn bytes(signed: &[i8]) -> &[u8] {
    unsafe { &*(signed as *const [i8] as *const [u8]) }
}

/// As many halves as there are words, which is half of the storage.
const fn halves(words: &[u32]) -> &[u16] {
    unsafe { &*(words as *const [u32] as *const [u16]) }
}

const SIGNED: &[u8] = bytes(&[-1, 2]);
const WITH_NUL: &[u8] = GREETING.to_bytes_with_nul();
const SUMS: &[u32] = numbers(WEIGHTS);
const HALVES: &[u16] = halves(SUMS);

#[derive(PartialEq, Eq)]
struct Key {
    bytes: &'static [u8],
    sums: &'static [u32],
}

const KEY: Key = Key {
    bytes: HELLO,
    sums: numbers(&[Weight(7)]),
};

fn name(bytes: &[u8]) -> &'static str {
    match bytes {
        SIGNED => "signed",
        HELLO => "hello",
        WITH_NUL => "with nul",
        #[cfg(other_element)]
        SUMS => "sums",
        _ => "none",
    }
}

fn main() {
    println!("{} {}", name(&[255, 2]), name(&[255, 2, 0]));
    println!("{} {}", name(b"hello"), name(b"hello\0"));
    for sums in [[4, 9, 0x1_0001], [4, 9, 1]] {
        print!("{} ", matches!(&sums[..], SUMS));
    }
    println!("{}", matches!([4, 0, 9].as_slice(), HALVES));
    for bytes in [&b"hello"[..], b"hell"] {
        let key = Key { bytes, sums: &[7] };
        print!("{} ", matches!(key, KEY));
    }
    println!(
        "{} {}",
        HALVES.len(),
        [0; SIGNED[1] as usize + HALVES.len()].len() + SIGNED.len()
    );
}
