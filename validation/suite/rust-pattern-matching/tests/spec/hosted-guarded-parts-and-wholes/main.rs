//! One alternative binds `rest` to a part of the slice, by a borrow, and the
//! other to the slice's own reference, by a copy or a move. The guard sees
//! either one, and the arm gets the one whose alternative and guard succeeded.

/// `-x` or `x`, at least `least` letters long.
fn option(text: &[u8], least: usize) -> Option<&[u8]> {
    match text {
        [b'-', rest @ ..] | rest if rest.len() >= least => Some(rest),
        _ => None,
    }
}

/// Every alternative that matches asks the guard, in order.
fn asked(text: &[u8], accepted: usize) -> (Vec<usize>, usize) {
    let mut lengths = Vec::new();
    let found = match text {
        whole @ [_, _] | [b'(', whole @ ..] | [whole @ .., b')'] | whole
            if {
                lengths.push(whole.len());
                lengths.len() == accepted
            } =>
        {
            whole.len()
        }
        _ => 0,
    };
    (lengths, found)
}

/// A `&mut` is moved into the arm after the guard, which may only look.
fn clear(digits: &mut [u8], least: usize) -> usize {
    match digits {
        [0, rest @ ..] | rest if rest.len() > least => {
            rest.fill(0);
            rest.len()
        }
        unchanged => {
            unchanged[0] = 7;
            0
        }
    }
}

fn first_of(stored: &Option<u8>, given: Option<&u8>, least: u8) -> u8 {
    match (given, stored) {
        (Some(n), None) | (_, Some(n)) if *n > least => *n,
        _ => 0,
    }
}

const fn length(text: &[u8]) -> usize {
    match text {
        [b'-', rest @ ..] | rest if !rest.is_empty() => rest.len(),
        _ => 0,
    }
}

const LENGTHS: [usize; 2] = [length(b"-ab"), length(b"abc")];

#[cfg(guard_moves)]
fn moved(digits: &mut [u8]) -> usize {
    match digits {
        [0, rest @ ..] | rest if std::mem::take(&mut { rest }).is_empty() => 0,
        rest => rest.len(),
    }
}

#[cfg(both_live)]
fn both(digits: &mut [u8]) -> usize {
    let found = match digits {
        [0, rest @ ..] | rest if rest.len() > 1 => rest,
        _ => return 0,
    };
    digits[0] = 1;
    found.len()
}

fn main() {
    for least in 1..4 {
        let found = option(b"-ab", least).map(|text| text.escape_ascii().to_string());
        println!("{found:?}");
    }
    for accepted in 1..5 {
        println!(
            "{:?} {:?}",
            asked(b"()", accepted),
            asked(b"(ab)", accepted)
        );
    }
    let mut digits = [0, 1, 2];
    println!("{} {digits:?}", clear(&mut digits, 2));
    println!("{} {digits:?}", clear(&mut digits, 9));
    println!("{} {digits:?}", clear(&mut digits, 1));
    println!("{}", first_of(&None, Some(&3), 1));
    println!("{}", first_of(&Some(4), None, 1));
    println!("{}", first_of(&Some(4), Some(&9), 5));
    println!("{LENGTHS:?}");
}
