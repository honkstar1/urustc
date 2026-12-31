//! The attribute changes the calls that the exported macro writes. Those in
//! the output of a procedural macro that it calls stay as they are.

// `inner_macros` has no `assert!`, so `$crate::assert!` would name nothing.
inner_macros::checked! {
    pub fn given(value: u8) -> u8 {
        debug_assert!(value > 0);
        value
    }
}

fn main() {
    assert_eq!(checked(given(3)), "3");
    assert_eq!(inner(), "inner");
}
