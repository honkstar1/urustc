use std::ffi::CStr;

pub const GREETING: &CStr = c"hello";

/// The bytes of `GREETING`, whose storage is a slice of `c_char`.
pub const HELLO: &[u8] = GREETING.to_bytes();

#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct Weight(pub u32);

pub const WEIGHTS: &[Weight] = &[Weight(4), Weight(9), Weight(0x1_0001)];

pub const fn numbers(weights: &[Weight]) -> &[u32] {
    unsafe { &*(weights as *const [Weight] as *const [u32]) }
}
