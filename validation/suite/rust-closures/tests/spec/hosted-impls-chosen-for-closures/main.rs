//! An implementation's conditions meet a closure that is not fully known. One
//! unknown input type can't be `&'a char` for every `'a`, and whether the
//! closure is `Clone` depends on captures that are found later.

trait Pattern<Input> {
    fn matches(&mut self, text: &str) -> bool;
}

impl Pattern<()> for char {
    fn matches(&mut self, text: &str) -> bool {
        text.starts_with(*self)
    }
}

impl<F: FnMut(char) -> bool> Pattern<char> for F {
    fn matches(&mut self, text: &str) -> bool {
        text.chars().next().is_some_and(self)
    }
}

impl<F: FnMut(&char) -> bool> Pattern<&char> for F {
    fn matches(&mut self, text: &str) -> bool {
        !text.is_empty() && text.chars().all(|c| self(&c))
    }
}

/// The length of what `pattern` takes from the start of `text`.
fn take<Input>(text: &str, mut pattern: impl Pattern<Input>) -> usize {
    let mut at = 0;
    while pattern.matches(&text[at..]) {
        at += 1;
    }
    at
}

fn patterns() {
    // A closure whose input has no type takes a `char`.
    let mut left = 2;
    let dashes = take("---x", |c| {
        let found = c == '-' && left > 0;
        left -= u32::from(found);
        found
    });
    println!("{dashes} {left}");
    println!("{} {}", take("ab", |_| true), take("--", '-'));
    // These two say what they take.
    println!("{}", take("ab1", |c: char| c.is_alphabetic()));
    println!("{}", take("ab1", |c: &char| c.is_ascii()));

    #[cfg(no_type)]
    println!("{}", take("--", |c| *c == '-'));
}

struct Lines<I> {
    words: I,
}

impl<I: Iterator<Item = u32> + Clone> Lines<I> {
    fn new(words: I) -> Self {
        Lines { words }
    }

    /// Looks ahead with a copy.
    fn rest(&self) -> u32 {
        self.words.clone().sum()
    }
}

fn sums<T: IntoIterator<Item = u32, IntoIter: Clone>>(numbers: T, scale: u32) -> u32 {
    let mut lines = Lines::new(numbers.into_iter().map(|n| n * scale));
    let all = lines.rest();
    all * 100 + lines.words.next().map_or(0, |first| first + lines.rest())
}

struct Twice<F>(F);

impl<F: Copy + Fn(u32) -> u32> Twice<F> {
    fn call(self, n: u32) -> u32 {
        let (first, second) = (self.0, self.0);
        second(first(n))
    }
}

fn main() {
    patterns();
    println!("{}", sums([1, 2, 3], 2));
    let step = 5;
    println!("{}", Twice(|n| n + step).call(1));

    let mut calls = 0;
    #[cfg(unique_capture)]
    Lines::new([1].into_iter().map(|n| {
        calls += 1;
        n
    }));
    let name = String::from("ab");
    #[cfg(owned_capture)]
    Twice(move |n| n + name.len() as u32).call(1);
    calls += name.len();
    println!("{calls}");
}
