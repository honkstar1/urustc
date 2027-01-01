//! An argument with a `'static` type decides the type of `T`, not its
//! lifetime: the closure may give a shorter one.

trait Cause {
    fn name(&self) -> String;
    fn cause(&self) -> Option<&dyn Cause> {
        None
    }
}

struct Full;
struct Failed(&'static str, Box<dyn Cause>);

impl Cause for Full {
    fn name(&self) -> String {
        "disk full".to_string()
    }
}
impl Cause for Failed {
    fn name(&self) -> String {
        format!("{} failed", self.0)
    }
    fn cause(&self) -> Option<&dyn Cause> {
        Some(&*self.1)
    }
}

impl Failed {
    fn as_cause(&self) -> &(dyn Cause + 'static) {
        self
    }
}

fn step<T>(first: T, next: impl Fn(&T) -> T) -> T {
    next(&first)
}

fn longest<'text>(text: &'text str) -> &'text str {
    step("", |longest| {
        let words = text.split(' ');
        words.fold(*longest, |a, b| if b.len() > a.len() { b } else { a })
    })
}

#[cfg(wrong_result)]
fn forever(text: &str) -> &'static str {
    step("", |_| text)
}

#[cfg(wrong_bound)]
fn named(text: &str) -> usize {
    fn name(of: impl Fn(&u8) -> &'static str) -> usize {
        of(&1).len()
    }
    name(|_| text)
}

fn main() {
    let error = Failed("save", Box::new(Failed("write", Box::new(Full))));
    for cause in std::iter::successors(Some(error.as_cause()), |error| error.cause()) {
        println!("{}", cause.name());
    }
    let text = String::from("a few of the words");
    println!("{}", longest(&text));
    #[cfg(wrong_loan)]
    {
        let text = String::from("gone");
        let last = step("", |_| text.as_str());
        drop(text);
        println!("{last}");
    }
}
