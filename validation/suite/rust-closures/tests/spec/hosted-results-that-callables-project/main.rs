//! Calling an opaque callable gives what its bound projects, with the
//! lifetimes of the type that the projection is on: `impl Fn() -> D::Key` of
//! an index over borrowed text gives keys that borrow the text.

trait Document {
    type Key;
    fn key(&self) -> Self::Key;
    fn matches(&self, key: Self::Key) -> bool;
}

struct Index<'t>(&'t str);

impl<'t> Document for Index<'t> {
    type Key = &'t str;
    fn key(&self) -> &'t str {
        self.0
    }
    fn matches(&self, key: &'t str) -> bool {
        self.0 == key
    }
}

fn finder<D: Document>(document: D) -> impl Fn() -> D::Key {
    move || document.key()
}

fn taker<D: Document>(document: D) -> impl FnOnce() -> Option<D::Key> {
    move || Some(document.key())
}

fn matcher<D: Document>(document: D) -> impl Fn(D::Key) -> bool {
    move |key| document.matches(key)
}

fn longest(text: &str) -> &str {
    let words = text.split(' ').max_by_key(|word| word.len());
    words.unwrap_or(text)
}

fn main() {
    let text = String::from("keys borrow their text");
    let found = finder(Index(&text))();
    println!("{found}");
    println!("{:?}", taker(Index(longest(found)))());

    let copy = text.clone();
    let matches = matcher(Index(&text));
    println!("{} {}", matches(&copy), matches(longest(&copy)));

    #[cfg(returned)]
    {
        let kept;
        {
            let short = String::from("short");
            kept = finder(Index(&short))();
        }
        println!("{kept}");
    }

    #[cfg(taken)]
    {
        let kept;
        {
            let short = String::from("short");
            kept = taker(Index(&short))();
        }
        println!("{kept:?}");
    }
}
