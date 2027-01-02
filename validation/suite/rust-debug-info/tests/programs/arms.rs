//! Which lines a `match`, its arms and a `return` are on, and where what a
//! pattern binds can be seen.

const LOW: u32 = 1;

fn size(of: u32) -> &'static str {
    let rest = of % 8; // [size]
    match rest { // [tests]
        0 => "none", // [none]
        LOW | 2 => "low",
        odd if odd % 2 == 1 => { // [guard]
            "odd" // [odd]
        }
        _ => "high", // [high]
    }
} // [sized]

fn early(limit: u32) -> u32 {
    let above = limit + 1;
    if above == 3 { // [early]
        return 0; // [zero]
    }
    let found = match above {
        4 => return 1, // [one]
        5 => 50,       // [fifty]
        other => other * 2,
    };
    found + above // [found]
}

fn parts(pair: (u32, [u16; 3])) -> u32 {
    let (left, [one, .., three]) = pair; // [apart]
    let both @ (low, high) = (left + 1, one + three); // [both]
    match both { // [two]
        (1, _) => low,
        (_, n @ 1..=100) => {
            low + high as u32 + n as u32 // [range]
        }
        (_, other) => other as u32,
    }
}

fn chained(at: u32) -> bool {
    let low = at < 9 && true && !(1..=5).contains(&at); // [chained]
    let high = at > 90 // [high bound]
        && true
        && at % 2 == 0;
    low || high // [bounds]
}

fn main() {
    let sizes = (size(0), size(7), size(6));
    let sum = early(2) + early(3) + early(4);
    let sum = sum + parts((3, [5, 6, 7]));
    let bounds = (chained(7), chained(4), chained(92));
    println!("{sizes:?} {sum} {bounds:?}"); // [end]
}
