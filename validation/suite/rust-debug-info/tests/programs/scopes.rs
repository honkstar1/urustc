//! Variables: where each can be seen, and what hides it.

fn sum(values: &[u32], start: u32) -> u32 {
    let mut total = start; // [enter]
    for &value in values {
        let doubled = value * 2;
        total += doubled; // [loop]
    }
    total // [sum]
}

fn report(total: u32) -> usize {
    let label = "total";
    println!("{label}"); // [printed]
    eprint!("{label} {}", total + 1); // [second]
    let text = format!("{label} {total}"); // [formatted]
    if total > 1 {
        let half = total / 2;
        println!("{half}");
        assert!(half > 0, "{label} {half}"); // [asserted]
        println!("{text} {}", half + 1); // [again]
    }
    text.len() // [length]
}

struct Twice {
    items: [u8; 2],
    at: usize,
}

fn twice(value: u8) -> Twice {
    Twice { items: [value, value], at: 0 } // [twice]
}

fn main() {
    let x = 1; // [begin]
    let y = x + 1; // [before]
    let x = y * 10; // [shadowed]
    {
        let x = "inner";
        let z = x.len(); // [inner]
        assert_eq!(z, 5);
    }
    let total = sum(&[x, y], x); // [after]
    if let Some(last) = total.checked_sub(4) {
        assert_eq!(last, 60); // [pattern]
    }
    match (total, y) {
        (left, 2) if left > 50 => assert!(left > y), // [arm]
        (_, right) => unreachable!("{right}"),
    }
    let Some((first, rest)) = [x, y, total].split_first().map(|(a, b)| (*a, b.len())) else {
        return;
    };
    println!("{first} {rest}"); // [end]
    report(total);
    assert_eq!(twice(7).items[twice(7).at], 7);
}
