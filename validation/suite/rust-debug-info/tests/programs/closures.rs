//! Closures: what they captured can be seen in them by its own name.

struct Pair {
    left: u32,
    right: String,
}

fn adder(by: u32) -> impl Fn(u32) -> u32 {
    move |to| {
        let sum = to + by;
        sum.max(1) // [returned]
    }
}

fn apply(f: impl FnOnce(u32) -> u32) -> u32 {
    f(5)
}

fn main() {
    let mut count = 0;
    let scale = 3;
    let pair = Pair {
        left: 4,
        right: String::from("r"),
    };
    let mut bump = |by: u32| {
        count += by * scale;
        count // [borrowed]
    };
    bump(1);
    bump(2);
    let part = apply(|x| {
        let more = x + pair.left;
        more.max(1) // [field]
    });
    let moved = apply(move |x| {
        let inner = |y: u32| {
            y + x + scale // [nested]
        };
        inner(1) + pair.right.len() as u32
    });
    println!("{count} {part} {moved} {}", adder(2)(7)); // [end]
}
