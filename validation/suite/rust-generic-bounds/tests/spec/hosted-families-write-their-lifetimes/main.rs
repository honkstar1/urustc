//! A type `Self::Words<'a>` writes the lifetime of its family, if only as `'_`.
//! Nothing stands in for it if it is missing, unlike that of a struct. Only the
//! path of a value, `Self::Words::new(..)`, leaves all of its arguments out.

trait Words<'a>: Iterator<Item = &'a str> {
    fn new(text: &'a str) -> Self;
}

trait Text {
    type Words<'a>: Words<'a>
    where
        Self: 'a;
    type Pair<'a, T: 'a>: From<(&'a str, T)> + Into<(&'a str, T)>
    where
        Self: 'a;

    fn text(&self) -> &str;

    fn words(&self) -> Self::Words<'_> {
        Self::Words::new(self.text())
    }

    fn with<T>(&self, value: T) -> Self::Pair<'_, T> {
        Self::Pair::from((self.text(), value))
    }
}

struct Split<'a>(&'a str);

impl<'a> Iterator for Split<'a> {
    type Item = &'a str;
    fn next(&mut self) -> Option<&'a str> {
        let text = self.0.trim_start();
        let end = text.find(' ').unwrap_or(text.len());
        let (word, rest) = text.split_at(end);
        self.0 = rest;
        if word.is_empty() { None } else { Some(word) }
    }
}

impl<'a> Words<'a> for Split<'a> {
    fn new(text: &'a str) -> Self {
        Split(text)
    }
}

impl Text for String {
    type Words<'a> = Split<'a>;
    type Pair<'a, T: 'a> = (&'a str, T);

    fn text(&self) -> &str {
        self
    }
}

fn longest<T: Text>(text: &T) -> &str {
    let words: T::Words<'_> = text.words();
    let mut longest = "";
    for word in words {
        if word.len() > longest.len() {
            longest = word;
        }
    }
    longest
}

/// The lifetime of a struct may be left out here. That of a family may not.
#[cfg(signature)]
fn signature<T: Text>(text: &T) -> T::Words {
    text.words()
}

#[cfg(local)]
fn local<T: Text>(text: &T) -> usize {
    let words: Vec<T::Words> = vec![text.words(), text.words()];
    words.len()
}

/// This path writes some of its arguments, so it has to write all.
#[cfg(path)]
fn path<T: Text>(text: &T) -> u8 {
    let pair = T::Pair::<u8>::from((text.text(), 1));
    pair.into().1
}

fn main() {
    let text = String::from("a family of types");
    println!("{:?}", longest(&text));
    println!("{}", text.words().count());
    println!("{:?}", text.with(7));
    println!("{:?}", <String as Text>::Pair::<'_, u8>::from(("one", 1)));
}
