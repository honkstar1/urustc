//! In `|line: &B::Line<'_>|` the elided lifetime of the projection is inferred:
//! here it is that of a borrow inside the function, not one of the function's
//! own. A lifetime that the annotation names is required of the argument.

trait Book {
    type Line<'a>
    where
        Self: 'a;
    fn first(&self) -> Self::Line<'_>;
    fn count(line: &Self::Line<'_>, word: &str) -> usize;
}

struct Text(String);

impl Book for Text {
    type Line<'a> = &'a str;

    fn first(&self) -> &str {
        self.0.lines().next().unwrap_or("")
    }

    fn count(line: &&str, word: &str) -> usize {
        line.split(' ').filter(|found| *found == word).count()
    }
}

/// The books are dropped here, and `word` belongs to the caller.
fn most<B: Book>(books: Vec<B>, word: &str) -> Option<usize> {
    books
        .iter()
        .map(|book| book.first())
        .map(|line: B::Line<'_>| {
            let count = B::count(&line, word);
            (line, count)
        })
        .filter(|(_, count): &(B::Line<'_>, usize)| *count > 0)
        .map(|(_, count)| count)
        .max()
}

fn measure<T, F: Fn(&T, &T) -> usize>(items: [T; 2], measure: F) -> usize {
    measure(&items[0], &items[1])
}

fn twice<B: Book>(book: B, word: &str) -> usize {
    let lines = [book.first(), book.first()];
    measure(lines, |one: &B::Line<'_>, other: &B::Line<'_>| {
        B::count(one, word) + B::count(other, word)
    })
}

#[cfg(static_input)]
fn static_line(text: &Text) -> usize {
    let lines = [text.first(), text.first()];
    measure(lines, |one: &<Text as Book>::Line<'static>, _| one.len())
}

#[cfg(outlives_the_book)]
fn first<'a, B: Book>(book: B, other: &'a B) -> B::Line<'a> {
    let lines = [book.first(), other.first()];
    lines
        .into_iter()
        .map(|line: B::Line<'_>| line)
        .next()
        .unwrap()
}

fn main() {
    let texts = ["a b a\nb b b", "", "b a a a"];
    let books = || texts.map(|text| Text(text.to_string())).into();
    println!(
        "{:?} {:?}",
        most::<Text>(books(), "a"),
        most::<Text>(books(), "c")
    );
    println!("{}", twice(Text(texts[0].to_string()), "a"));
}
