//! In `a && b`, `b` may not run. A borrow that `b` ends, or a variable that it
//! initializes, is so only where the condition went through `b`.

/// Writes to the list when it is destroyed.
struct Entry<'a> {
    list: &'a mut Vec<u8>,
    valid: bool,
}

impl Entry<'_> {
    fn finish(self) -> bool {
        self.valid
    }

    fn is_valid(&self) -> bool {
        self.valid
    }
}

impl Drop for Entry<'_> {
    fn drop(&mut self) {
        self.list.push(0);
    }
}

fn close(entry: Entry) -> bool {
    println!("close {}", entry.list.len());
    entry.valid
}

/// The entry is gone in both arms, if one is entered.
fn push(list: &mut Vec<u8>, value: u8) {
    let entry = Entry { list, valid: true };
    if value < 5 && entry.finish() {
        list.push(value);
    }
}

fn push_or_stop(list: &mut Vec<u8>, value: u8) {
    let entry = Entry { list, valid: true };
    if value > 5 || !close(entry) {
        return;
    }
    list.push(value);
}

/// An operand that only looks at the entry, and one that ends it.
fn push_in_guard(list: &mut Vec<u8>, value: u8) -> &'static str {
    let entry = Entry { list, valid: true };
    match value {
        1..3 if entry.is_valid() && (value == 1 && close(entry)) => list.push(value),
        _ => return "guarded",
    }
    "pushed"
}

// Here the entry lives until the end of the block.
#[cfg(looks)]
fn denied(list: &mut Vec<u8>, value: u8) {
    let entry = Entry { list, valid: true };
    if value < 5 && entry.is_valid() {
        list.push(value);
    }
}

/// `half` is set in the first arm alone.
fn half_of_even(value: u32) -> Option<u32> {
    let half;
    if value % 2 == 0 && {
        half = value / 2;
        half > 0
    } {
        Some(half)
    } else {
        None
    }
}

/// And here behind the `if`.
fn parse(text: &str) -> Result<char, usize> {
    let first;
    if text.len() != 1 || {
        first = text.as_bytes()[0] as char;
        !first.is_ascii_digit()
    } {
        return Err(text.len());
    }
    Ok(first)
}

// The second arm is also reached without the right operand.
#[cfg(other_arm)]
fn denied(value: u32) -> u32 {
    let half;
    if value % 2 == 0 && {
        half = value / 2;
        half > 0
    } {
        1
    } else {
        half
    }
}

struct Named(&'static str);

impl Drop for Named {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

/// What may be initialized is destroyed if it is.
fn named(first: bool, second: bool) -> bool {
    let late;
    if first && {
        late = Named("late");
        println!("operand");
        second
    } {
        println!("then {}", late.0);
        return true;
    }
    println!("else");
    false
}

fn main() {
    let mut list = Vec::new();
    push(&mut list, 4);
    push(&mut list, 6);
    push_or_stop(&mut list, 5);
    push_or_stop(&mut list, 7);
    println!("{list:?}");
    for value in 1..4 {
        println!("{}", push_in_guard(&mut list, value));
    }
    println!("{list:?}");
    println!(
        "{:?} {:?} {:?}",
        half_of_even(6),
        half_of_even(0),
        half_of_even(3)
    );
    println!("{:?} {:?} {:?}", parse("7"), parse("x"), parse("77"));
    println!(
        "{} {} {}",
        named(true, true),
        named(true, false),
        named(false, true)
    );
}
