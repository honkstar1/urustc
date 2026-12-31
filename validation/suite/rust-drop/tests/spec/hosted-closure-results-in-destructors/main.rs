//! What a closure returned can be part of a value, as in `Peekable<Map<I, F>>`.
//! If that has a destructor, the value's end reads what it borrows, although
//! the value's type names no lifetime.

/// Reads its text when it is destroyed.
struct Loud<'a>(&'a str);

impl Drop for Loud<'_> {
    fn drop(&mut self) {
        println!("end of {}", self.0);
    }
}

fn peeked(numbers: std::vec::IntoIter<u8>) {
    #[cfg(ends_first)]
    let mut louds = numbers.map(|_| Loud("first")).peekable();
    let text = String::from("second");
    #[cfg(not(ends_first))]
    let mut louds = numbers.map(|_| Loud("first")).peekable();
    if let Some(loud) = louds.peek_mut() {
        *loud = Loud(&text);
    }
}

fn generic<I: Iterator<Item = u8>>(numbers: I) -> usize {
    let mut louds = numbers.map(|_| Loud("one")).peekable();
    let text = String::from("other");
    #[cfg(ends_first_generic)]
    if let Some(loud) = louds.peek_mut() {
        *loud = Loud(&text);
    }
    louds.by_ref().take(1).count() + text.len()
}

/// A result without a destructor is not read again.
fn silent<I: Iterator<Item = u8>>(numbers: I) -> usize {
    let mut words = numbers.map(|_| "first").peekable();
    let text = String::from("longer than first");
    if let Some(word) = words.peek_mut() {
        *word = &text;
    }
    words.next().map_or(0, str::len)
}

fn main() {
    peeked(vec![1].into_iter());
    println!("{}", generic([1, 2].into_iter()));
    println!("{}", silent([1, 2].into_iter()));
}
