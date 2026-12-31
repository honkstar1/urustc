//! The patterns of all arms are checked before any guard or body. A literal in
//! the last pattern gives the scrutinee its type, and the first guard can call
//! a method of it.

/// Counts the words of `text`. A space after a backslash ends none.
fn words(text: &str) -> usize {
    let (mut count, mut inside, mut escaped) = (0, false, false);
    for byte in text.bytes() {
        escaped = match byte.into() {
            c if c.is_whitespace() && !escaped => {
                inside = false;
                continue;
            }
            '\\' => !escaped,
            _ => false,
        };
        count += usize::from(!inside);
        inside = true;
    }
    count
}

fn kind(byte: u8) -> String {
    match byte.into() {
        found if found.is_alphabetic() => format!("letter {}", found.to_ascii_uppercase()),
        digit @ '0'..='9' => format!("digit {digit}"),
        other => format!("sign {other}"),
    }
}

fn main() {
    println!("{} {}", words("one  two"), words("one\\ two three"));
    println!("{}, {}, {}", kind(b'x'), kind(b'7'), kind(b'-'));

    // The same for a body, and for a part of the scrutinee.
    let text = match (Default::default(), 3) {
        (word, 4) => word.len().to_string(),
        ("", n) => format!("empty {n}"),
        _ => String::new(),
    };
    println!("{text}");

    #[cfg(later_body)]
    match Default::default() {
        c if c.is_whitespace() => println!("space"),
        c => println!("{}", char::to_ascii_uppercase(&c)),
    }
    #[cfg(later_guard)]
    match Default::default() {
        c if c.is_whitespace() => println!("space"),
        c if c == 'x' => println!("x"),
        _ => {}
    }
}
