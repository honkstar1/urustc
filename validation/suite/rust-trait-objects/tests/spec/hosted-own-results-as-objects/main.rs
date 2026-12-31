//! In its own body, a function's `impl Display` is the type that the body
//! returns. A recursive call gives a value that is turned into a `dyn Display`
//! like any other: by the bounds that the signature promises.

use std::fmt::{self, Display};

enum Tree {
    Leaf(u32),
    Branch(Vec<Tree>),
}

struct Joined(Vec<String>);

impl Display for Joined {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}]", self.0.join(" "))
    }
}

fn write(text: &dyn Display, width: usize) -> String {
    format!("{text:>width$}")
}

fn show(tree: &Tree) -> impl Display {
    let parts = match tree {
        Tree::Leaf(number) => vec![write(number, 2)],
        Tree::Branch(trees) => trees.iter().map(|tree| write(&show(tree), 0)).collect(),
    };
    Joined(parts)
}

/// Any trait that the bounds imply will do.
trait Quote {
    fn quote(&self) -> String;
}

impl<T: Display> Quote for T {
    fn quote(&self) -> String {
        format!("'{self}'")
    }
}

fn nest(depth: u32) -> impl Display + Clone {
    if depth == 0 {
        return "-".to_string();
    }
    let inner = [nest(depth - 1), nest(depth / 2)];
    let both: &[&dyn Quote] = &[&inner[0], &inner[1]];
    both.iter().map(|inner| inner.quote()).collect::<String>()
}

#[cfg(hidden)]
fn hidden(depth: u32) -> impl Display {
    if depth == 0 {
        return String::new();
    }
    let inner: &dyn fmt::Debug = &hidden(depth - 1);
    format!("{inner:?}")
}

fn main() {
    let tree = Tree::Branch(vec![
        Tree::Leaf(1),
        Tree::Branch(vec![Tree::Leaf(20), Tree::Leaf(3)]),
    ]);
    println!("{}", show(&tree));
    println!("{}", nest(2).clone());
    #[cfg(hidden)]
    println!("{}", hidden(2));
}
