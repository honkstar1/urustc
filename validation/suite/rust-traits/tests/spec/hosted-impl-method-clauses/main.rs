//! A clause on a method of a trait impl holds for the method's own signature,
//! with the supertraits it brings: `T: Element` makes `Row<T>` well formed.

struct Row<T: Clone>(Vec<T>);

struct Key<T: Copy>(T);

trait Element: Clone {
    fn show(&self) -> String;
}

trait Plain: Copy {}

trait Table<T> {
    fn row(self) -> Row<T>
    where
        T: Element;

    fn key<U>(&self, other: U) -> (Key<T>, U)
    where
        T: Plain;
}

impl<T> Table<T> for Vec<T> {
    fn row(self) -> Row<T>
    where
        T: Element,
    {
        let row: Row<T> = Row(self);
        row
    }

    fn key<U>(&self, other: U) -> (Key<T>, U)
    where
        T: Plain,
    {
        (Key(self[0]), other)
    }
}

/// The trait names an associated type, and the impl the type that it is.
trait Column {
    type Item;
    fn last(self) -> Row<Self::Item>
    where
        Self::Item: Element;
}

impl<T> Column for Option<T> {
    type Item = T;
    fn last(self) -> Row<T>
    where
        T: Element,
    {
        Row(Vec::from_iter(self))
    }
}

impl<T: Element> Row<T> {
    fn show(&self) -> String {
        let mut text = String::new();
        for element in self.0.clone() {
            text += &element.show();
        }
        text
    }
}

impl Element for String {
    fn show(&self) -> String {
        format!("<{self}>")
    }
}

impl Plain for u8 {}

#[cfg(no_clause)]
trait Loose<T> {
    fn row(self) -> Option<T>;
}

#[cfg(no_clause)]
impl<T> Loose<T> for Vec<T> {
    fn row(self) -> Option<T> {
        Row(self).0.pop()
    }
}

#[cfg(other_type)]
impl<T> Column for Vec<T> {
    type Item = T;
    fn last(self) -> Row<T>
    where
        Vec<T>: Element,
    {
        Row(self)
    }
}

fn main() {
    let words = vec!["a".to_string(), "b".to_string()];
    println!("{}", words.row().show());
    println!("{}", Some("c".to_string()).last().show());
    let (key, other) = vec![7u8, 8].key("z");
    println!("{} {other}", key.0);
}
