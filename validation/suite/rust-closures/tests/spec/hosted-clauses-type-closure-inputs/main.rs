//! A bound on the receiver, `R: Register<Line>`, says what a closure passed to
//! its method takes. That is known before the body coerces the parameter.
use std::ops::Deref;

struct Text(String);
/// A line is a text with a number, and can be used wherever a text is.
struct Line(Text, u32);
impl Deref for Line {
    type Target = Text;
    fn deref(&self) -> &Text {
        &self.0
    }
}

struct Quoted<'a>(&'a Text);
fn length(text: &Text) -> usize {
    text.0.len()
}

/// Collects functions that describe a `T`.
trait Register<T> {
    fn add<A: Default, F>(&mut self, name: impl Into<String>, function: F)
    where
        F: Fn(&T, A) -> String + 'static;
}
struct Table<T>(Vec<(String, Box<dyn Fn(&T) -> String>)>);
impl<T> Register<T> for Table<T> {
    fn add<A: Default, F>(&mut self, name: impl Into<String>, function: F)
    where
        F: Fn(&T, A) -> String + 'static,
    {
        self.0.push((
            name.into(),
            Box::new(move |value| function(value, A::default())),
        ));
    }
}

/// Every `line` is a `&Line`. Where a `&Text` is needed, it is dereferenced.
fn describe<R: Register<Line>>(table: &mut R) {
    table.add("quoted", |line, ()| format!("'{}'", Quoted(line).0.0));
    table.add("length", |line, more: usize| {
        (length(line) + more).to_string()
    });
    table.add("number", |line: &_, ()| {
        let text: &Text = line;
        let texts = [&Text(String::from("none")), line];
        format!("{} {} {}", line.1, text.0, texts[1].0)
    });
}

/// The closure may not take the text instead, as its body alone would allow.
#[cfg(text)]
fn text<R: Register<Line>>(table: &mut R) {
    table.add("text", |text: &Text, ()| text.0.clone());
}
struct Both(Table<Line>, Table<Text>);
impl Register<Line> for Both {
    fn add<A: Default, F>(&mut self, name: impl Into<String>, function: F)
    where
        F: Fn(&Line, A) -> String + 'static,
    {
        self.0.add(name, function);
    }
}
impl Register<Text> for Both {
    fn add<A: Default, F>(&mut self, name: impl Into<String>, function: F)
    where
        F: Fn(&Text, A) -> String + 'static,
    {
        self.1.add(name, function);
    }
}
/// Two bounds leave the type open, and then the body decides.
fn two<R: Register<Line> + Register<Text>>(both: &mut R) {
    both.add("text", |text, ()| length(text).to_string());
}

fn main() {
    let mut table = Table(Vec::new());
    describe(&mut table);
    let line = Line(Text(String::from("a line")), 3);
    for (name, function) in &table.0 {
        println!("{name}: {}", function(&line));
    }
    let mut both = Both(Table(Vec::new()), Table(Vec::new()));
    two(&mut both);
    println!("{} {}", both.0.0.len(), both.1.0[0].1(&line));
}
