//! `'rows: for row in <source>` labels the loop and not its source, also if the
//! source is an `if`, a block or a loop that could have a label. A `break
//! 'rows` within the body leaves the loop.

fn sum_until(limit: u32, wide: bool) -> u32 {
    let mut sum = 0;
    'rows: for row in if wide { [10, 20, 30] } else { [1, 2, 3] } {
        for column in 0..3 {
            if sum > limit {
                break 'rows;
            }
            if column == row {
                continue 'rows;
            }
            sum += row + column;
        }
    }
    sum
}

fn count(first: u32) -> u32 {
    let mut count = 0;
    'outer: for step in {
        let last = first + 4;
        first..last
    } {
        loop {
            count += 1;
            if count > 6 {
                break 'outer;
            }
            if count % step == 0 {
                continue 'outer;
            }
        }
    }
    count
}

/// A source that is a loop has its own label.
fn nested() -> u32 {
    let mut tries = 0;
    let mut seen = 0;
    'each: for value in 'search: loop {
        loop {
            tries += 1;
            if tries == 3 {
                break 'search [tries, tries + 1];
            }
        }
    } {
        seen += value;
        while seen > 0 {
            break 'each;
        }
    }
    seen
}

/// A source stands outside the loop, so the label is not in scope there.
#[cfg(in_source)]
fn in_source() {
    'rows: for _ in if true { break 'rows } else { 0..3 } {}
}

fn main() {
    println!("{} {}", sum_until(25, true), sum_until(100, false));
    println!("{} {}", count(1), count(4));
    println!("{}", nested());
}
