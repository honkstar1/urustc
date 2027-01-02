//! A library for other crates, and a module whose functions any host can call.

use std::fmt::Write;

#[unsafe(no_mangle)]
pub extern "C" fn area(width: f64, height: f64) -> f64 {
    width * height
}

/// The digits of the squares below `count`, added up.
#[unsafe(no_mangle)]
pub extern "C" fn digits(count: u32) -> u32 {
    let squares: Vec<u64> = (0..u64::from(count)).map(|n| n * n).collect();
    let mut text = String::new();
    for square in &squares {
        write!(text, "{square} ").unwrap();
    }
    text.chars().filter_map(|digit| digit.to_digit(10)).sum()
}
