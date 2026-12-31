//! A field of type `Option<I::Item>` holds what a closure returns. Its
//! lifetimes are those of the closure's result for this value: a shorter
//! borrow can be stored there, and then limits the value.

/// An iterator and one item that was put back.
struct Pushback<I: Iterator> {
    rest: I,
    back: Option<I::Item>,
}

impl<I: Iterator> Iterator for Pushback<I> {
    type Item = I::Item;
    fn next(&mut self) -> Option<I::Item> {
        self.back.take().or_else(|| self.rest.next())
    }
}

/// The items live longer than `comment`.
fn with_comment<'a>(lines: impl Iterator<Item = &'a str>) -> usize {
    let trimmed = lines.map(|line| line.trim());
    let comment = format!("# {}", 1);
    let mut lines = Pushback {
        rest: trimmed,
        back: None,
    };
    let first = lines.next().unwrap_or("");
    lines.back = Some(&comment);
    lines.map(str::len).sum::<usize>() * 10 + first.len()
}

trait Source {
    type Out;
    fn get(&self) -> Self::Out;
}

struct Map<T, F>(T, F);

impl<T: Copy, R, F: Fn(T) -> R> Source for Map<T, F> {
    type Out = R;
    fn get(&self) -> R {
        (self.1)(self.0)
    }
}

fn map<T: Copy, R, F: Fn(T) -> R>(value: T, f: F) -> Map<T, F> {
    Map(value, f)
}

struct Cached<S: Source>(S, Option<S::Out>);

fn replaced(text: &str) -> String {
    let other = text.to_uppercase();
    let mut cached = Cached(map(text, |text| &text[1..]), None);
    let first = cached.0.get();
    cached.1 = Some(&other);
    #[cfg(ends)]
    drop(other);
    format!("{first}{}", cached.1.unwrap_or(""))
}

#[cfg(escapes)]
fn wrong<'a>(text: &'a str) -> Option<&'a str> {
    let other = text.to_uppercase();
    let mut cached = Cached(map(text, |text| &text[1..]), None);
    cached.1 = Some(&other);
    cached.1
}

fn main() {
    println!("{}", with_comment(" one \n two".lines()));
    println!("{}", replaced("text"));
}
