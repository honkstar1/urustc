//! A library whose name makes long names of an archive's members.
#![crate_type = "lib"]

#[unsafe(no_mangle)]
pub extern "C" fn far(from: u32) -> u32 {
    let there = from + 1;
    there
}
