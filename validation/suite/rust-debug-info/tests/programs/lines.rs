//! Code that is not where its expression begins: macros, chains and braces.

macro_rules! checked {
    ($left:expr, $right:expr) => {{
        let sum = $left + $right; // [inside]
        if sum > 100 {
            report(sum); // [reported]
        }
        sum
    }};
}

/// Its code is at its calls for a debugger.
#[collapse_debuginfo(yes)]
macro_rules! quiet {
    ($value:expr) => {{
        let seen = $value;
        report(seen);
        seen
    }};
}

#[inline(never)]
fn report(sum: u32) {
    println!("{sum}"); // [report]
}

struct Guard;

impl Drop for Guard {
    fn drop(&mut self) {
        println!("dropped"); // [dropped]
    }
}

fn guarded(n: u32) -> u32 {
    let guard = Guard;
    let more = n + 1;
    more
} // [brace]

fn chained(values: &[u32]) -> u32 {
    values
        .iter()
        .map(|n| {
            n + 1 // [mapped]
        })
        .sum() // [sum]
}

fn main() {
    let start = std::env::args().count() as u32 + 59;
    let big = checked!(start, 50); // [macro]
    let same = quiet!(big); // [quiet]
    let more = guarded(same); // [call]
    let sum = chained(&[more]); // [chain]
    println!("{sum}"); // [end]
}
