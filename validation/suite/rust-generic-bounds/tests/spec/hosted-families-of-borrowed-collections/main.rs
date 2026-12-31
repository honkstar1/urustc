//! An impl for `&'a C` defines its iterator by the one of `C`: `type
//! Iter<'b> = C::Iter<'a>`. The method may return it in either spelling.

trait Collection {
    type Item;

    type Iter<'a>: Iterator<Item = Self::Item>
    where
        Self: 'a;

    fn iter(&self) -> Self::Iter<'_>;

    fn total(&self) -> usize {
        self.iter().count()
    }
}

struct Count(u8);

impl Collection for Count {
    type Item = u8;
    type Iter<'a> = std::ops::Range<u8>;

    fn iter(&self) -> std::ops::Range<u8> {
        0..self.0
    }
}

impl Collection for String {
    type Item = char;
    type Iter<'a> = std::str::Chars<'a>;

    fn iter(&self) -> Self::Iter<'_> {
        self.chars()
    }
}

/// `Self::Iter<'_>` and `C::Iter<'a>` are applications of one associated type.
impl<'a, C: Collection> Collection for &'a C {
    type Item = C::Item;
    type Iter<'b>
        = C::Iter<'a>
    where
        Self: 'b;

    fn iter(&self) -> Self::Iter<'_> {
        (**self).iter()
    }
}

struct Both<'a, A, B>(&'a A, &'a B);

impl<'a, A: Collection, B: Collection<Item = A::Item>> Collection for Both<'a, A, B> {
    type Item = A::Item;
    type Iter<'b>
        = std::iter::Chain<A::Iter<'a>, B::Iter<'a>>
    where
        Self: 'b;

    fn iter(&self) -> Self::Iter<'_> {
        self.0.iter().chain(self.1.iter())
    }
}

/// The iterator lives for `'a`; the trait asks for more than this borrow.
#[cfg(shorter)]
struct Inner<'a, C>(&'a C);

#[cfg(shorter)]
impl<'a, C: Collection> Collection for Inner<'a, C> {
    type Item = C::Item;
    type Iter<'b>
        = C::Iter<'a>
    where
        Self: 'b;

    fn iter(&self) -> C::Iter<'_> {
        self.0.iter()
    }
}

fn longest<'a>(words: &[&'a String]) -> Option<<&'a String as Collection>::Iter<'a>> {
    let word = words.iter().max_by_key(|word| word.total())?;
    Some(word.iter())
}

fn main() {
    println!(
        "{} {}",
        (&Count(4)).total(),
        (&&Count(3)).iter().sum::<u8>()
    );
    let words = ["fig".to_string(), "melon".to_string()];
    let rest = longest(&[&words[0], &words[1]]).map(|mut word| {
        word.next();
        word.as_str()
    });
    println!("{rest:?}");
    println!("{}", Both(&words[0], &words[1]).iter().collect::<String>());
}
