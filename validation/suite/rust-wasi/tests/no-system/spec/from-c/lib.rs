//! A static library for a module without a C library. It brings `memcpy` and its own allocator.

use std::collections::BTreeMap;

unsafe extern "C" {
    fn twice(number: u32) -> u32;
}

#[unsafe(no_mangle)]
pub extern "C" fn digits(count: u32) -> u32 {
    let words: BTreeMap<u32, String> = (0..count).map(|n| (n, n.to_string())).collect();
    words.values().map(|word| word.len() as u32).sum()
}

#[unsafe(no_mangle)]
pub extern "C" fn four_times(number: u32) -> u32 {
    unsafe { twice(twice(number)) }
}
