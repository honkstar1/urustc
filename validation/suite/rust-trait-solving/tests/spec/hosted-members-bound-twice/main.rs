//! A trait may bound its associated type twice by one trait, for `'a` and for
//! every lifetime. A use that both answer takes the bound that is written last,
//! unless the other one says what the type's own `Out` is.

trait Read<'x> {
    type Out;
    fn read(&self, text: &'x str) -> Self::Out;
}

struct Longest;

impl<'x> Read<'x> for Longest {
    type Out = &'x str;
    fn read(&self, text: &'x str) -> &'x str {
        text.split(' ').max_by_key(|w| w.len()).unwrap_or(text)
    }
}

trait Stock<'a> {
    type Reader: Read<'a> + for<'x> Read<'x>;
    fn reader(&self) -> Self::Reader;
}

impl<'a> Stock<'a> for u8 {
    type Reader = Longest;
    fn reader(&self) -> Longest {
        Longest
    }
}

/// `text` doesn't live for `'a`, so this is a use of `for<'x> Read<'x>`.
fn reads_a_local<'a, T: Stock<'a>>(stock: &T, whole: &'a str) -> usize {
    let text = whole.to_uppercase();
    stock.reader().read(&text);
    text.len()
}

fn reads_any<R: for<'x> Read<'x>>(reader: R) -> R {
    reader
}

fn passes_on<'a, T: Stock<'a>>(stock: &T, whole: &'a str) -> <T::Reader as Read<'a>>::Out {
    reads_any(stock.reader()).read(whole)
}

trait Named<'a> {
    type Reader: Read<'a, Out = &'a str> + for<'x> Read<'x>;
    fn reader(&self) -> Self::Reader;
}

impl<'a> Named<'a> for u8 {
    type Reader = Longest;
    fn reader(&self) -> Longest {
        Longest
    }
}

/// Only the bound for `'a` says that the result is a `&'a str`.
fn read<'a, T: Named<'a>>(named: &T, text: &'a str) -> &'a str {
    named.reader().read(text)
}

/// Written the other way around, the bound for `'a` is the last one.
#[cfg(last_is_one)]
mod last_is_one {
    use super::Read;

    trait Stock<'a> {
        type Reader: for<'x> Read<'x> + Read<'a>;
        fn reader(&self) -> Self::Reader;
    }

    fn reads_a_local<'a, T: Stock<'a>>(stock: &T, whole: &'a str) -> usize {
        let text = whole.to_uppercase();
        stock.reader().read(&text);
        text.len()
    }
}

/// Without a bound for every lifetime the two leave each other undecided.
#[cfg(two_lifetimes)]
trait Apart<'a>
where
    Self::Reader: Read<'static>,
{
    type Reader: Read<'a>;
}

fn main() {
    let text = String::from("two small words");
    println!("{}", reads_a_local(&1u8, &text));
    println!("{}", passes_on(&1u8, &text));
    println!("{}", read(&1u8, &text));
}
