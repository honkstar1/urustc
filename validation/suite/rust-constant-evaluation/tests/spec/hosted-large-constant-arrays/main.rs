//! A constant may be computed in arrays of several megabytes: a sieve that
//! needs five million flags, and a table that a static keeps.

const LIMIT: usize = 5_000_000;

const fn multiples(factor: usize) -> [bool; LIMIT] {
    let mut flags = [false; LIMIT];
    let mut at = factor;
    while at < LIMIT {
        flags[at] = true;
        at += factor;
    }
    flags
}

const fn common(first: usize, second: usize) -> usize {
    let flags = multiples(first);
    let mut found = 0;
    let mut at = second;
    while at < LIMIT {
        found += flags[at] as usize;
        at += second;
    }
    found
}

const COMMON: usize = common(30_000, 70_000);

static MULTIPLES: [bool; LIMIT] = multiples(1_000_000);

fn main() {
    println!("{COMMON}");
    let found: Vec<usize> = (0..LIMIT).filter(|&at| MULTIPLES[at]).collect();
    println!("{} {found:?}", MULTIPLES.len());
}
