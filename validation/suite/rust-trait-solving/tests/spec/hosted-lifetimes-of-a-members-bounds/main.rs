//! `T: Shelf<'a, 'b>` says that `T::Book` is a `Read<'a, 'b>`. A path by way of
//! that type, like `T::Book::read` or `<T::Book>::READ`, means the trait at
//! these lifetimes, although the path doesn't write them.

/// Who implements this knows that `'a` outlives `'b`.
trait Read<'a, 'b> {
    const READ: fn(&'a str) -> &'b str;
    fn read(text: &'a str) -> &'b str {
        Self::READ(text)
    }
}

trait Shelf<'a, 'b> {
    type Book: Read<'a, 'b>;
}

struct FirstLine;

impl<'a: 'b, 'b> Read<'a, 'b> for FirstLine {
    const READ: fn(&'a str) -> &'b str = |text| text.lines().next().unwrap_or("");
}

impl<'a: 'b, 'b> Shelf<'a, 'b> for FirstLine {
    type Book = FirstLine;
}

fn read<'a, 'b, T: Shelf<'a, 'b>>(text: &'a str) -> [&'b str; 4] {
    [
        T::Book::read(text),
        <T::Book>::read(text),
        <T::Book as Read>::read(text),
        <T::Book>::READ(text),
    ]
}

#[cfg(by_path)]
fn forever<'a, 'b, T: Shelf<'a, 'b>>(text: &'a str) -> &'static str {
    T::Book::read(text)
}

#[cfg(by_type)]
fn forever<'a, 'b, T: Shelf<'a, 'b>>(text: &'a str) -> &'static str {
    <T::Book>::read(text)
}

#[cfg(by_trait)]
fn forever<'a, 'b, T: Shelf<'a, 'b>>(text: &'a str) -> &'static str {
    <T::Book as Read>::read(text)
}

#[cfg(by_constant)]
fn forever<'a, 'b, T: Shelf<'a, 'b>>(text: &'a str) -> &'static str {
    <T::Book>::READ(text)
}

fn main() {
    let source = String::from("one\ntwo");
    println!("{:?}", read::<FirstLine>(&source));

    // With any of these functions, `kept` is a string that was freed.
    #[cfg(any(by_path, by_type, by_trait, by_constant))]
    {
        let kept = {
            let source = String::from("gone");
            forever::<FirstLine>(&source)
        };
        println!("{kept}");
    }
}
