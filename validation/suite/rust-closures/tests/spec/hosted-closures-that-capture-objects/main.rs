//! `&dyn Print<&'text str>` names two lifetimes, the object's bound and the
//! one of its argument. A closure that another closure returns captures the
//! object and keeps each of them in its place.

trait Print<T> {
    fn print(&self, value: T) -> String;
}

struct Numbered(u8);

impl<'text> Print<&'text str> for Numbered {
    fn print(&self, value: &'text str) -> String {
        format!("{}:{value}", self.0)
    }
}

/// Keeps what it prints for `'text`.
struct Kept<'log, 'text>(&'log std::cell::RefCell<Vec<&'text str>>);

impl<'text> Print<&'text str> for Kept<'_, 'text> {
    fn print(&self, value: &'text str) -> String {
        self.0.borrow_mut().push(value);
        self.0.borrow().len().to_string()
    }
}

fn print_all<'text>(printer: &dyn Print<&'text str>, words: &'text [String]) -> Vec<String> {
    let later = words.iter().map(|word| move || printer.print(word));
    later.map(|print| print()).collect()
}

/// The printer asks for words that live for `'text`.
#[cfg(shorter)]
fn print_shorter<'text>(printer: &dyn Print<&'text str>, words: &[String]) -> Vec<String> {
    let later = words.iter().map(|word| move || printer.print(word));
    later.map(|print| print()).collect()
}

fn main() {
    let words = [String::from("one"), String::from("two")];
    println!("{:?}", print_all(&Numbered(1), &words));
    let log = Default::default();
    println!("{:?}", print_all(&Kept(&log), &words));
    println!("{:?}", log.into_inner());
}
