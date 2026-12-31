//! Whether an opaque result is `Send` follows from the function's body, which
//! may stand below the use. Checked ahead of its turn, the body can have
//! loops and `?` like any other.

use std::fmt::Display;
use std::num::ParseIntError;

fn send<T: Send>(value: T) -> T {
    value
}

struct Lines(Vec<&'static str>);

impl Lines {
    fn print(self) {
        println!("{}", send(self.longest()));
        match send(self.total()) {
            Ok(total) => println!("{}", send(total)),
            Err(error) => println!("{error}"),
        }
    }

    fn longest(&self) -> impl Display + use<> {
        let mut longest = 0;
        for line in &self.0 {
            longest = longest.max(line.len());
        }
        longest
    }

    fn total(&self) -> Result<impl Display + use<>, ParseIntError> {
        let mut total = 0;
        for line in &self.0 {
            total += line.parse::<u32>()?;
        }
        Ok(total)
    }
}

#[cfg(shared)]
fn early() {
    send(counted());
}

#[cfg(shared)]
fn counted() -> impl Display {
    let mut count = std::rc::Rc::new(0);
    for step in 0..3 {
        count = std::rc::Rc::new(*count + step);
    }
    count
}

fn main() {
    Lines(vec!["1", "20", "300"]).print();
    Lines(vec!["1", "two"]).print();
}
