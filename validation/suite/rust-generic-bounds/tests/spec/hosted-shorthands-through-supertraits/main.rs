//! `T::Item` can name a member that a supertrait of the bound declares. The
//! bound's arguments decide which application of the supertrait that is. A
//! bound for every lifetime is fine if the supertrait does not name it.

use std::fmt::Debug;
use std::ops::Deref;

trait CompareError<Left: ?Sized> {
    type Error: Debug + Default;
}

trait Compare<Left: ?Sized>: CompareError<Left> {
    fn same(&self, left: &Left) -> bool;
}

struct Name;

impl CompareError<str> for Name {
    type Error = u8;
}

impl CompareError<String> for Name {
    type Error = char;
}

impl Compare<str> for Name {
    fn same(&self, left: &str) -> bool {
        left == "name"
    }
}

/// `C::Error` is the one for `str`, which two projections give.
fn check<L, C>(left: L, right: C) -> Result<(), C::Error>
where
    L: Deref<Target: Deref>,
    C: Compare<<L::Target as Deref>::Target>,
{
    let error: C::Error = Default::default();
    if right.same(&**left) {
        Ok(())
    } else {
        Err(error)
    }
}

trait Adapter<Of> {
    type Links: Default + Debug;
}

trait Keyed<'a, Of>: Adapter<Of> {
    type Key: PartialEq;
    fn key(&self, of: &'a Of) -> Self::Key;
}

struct ByName;

impl Adapter<String> for ByName {
    type Links = [u8; 2];
}

impl Adapter<u8> for ByName {
    type Links = u8;
}

impl<'a> Keyed<'a, String> for ByName {
    type Key = &'a str;

    fn key(&self, of: &'a String) -> &'a str {
        of.as_str()
    }
}

struct Tree<A, Of>(A, Vec<Of>);

impl<A, Of> Tree<A, Of>
where
    A: for<'a> Keyed<'a, Of>,
{
    /// The links are the same for every `'a`, unlike the key.
    fn insert(&mut self, of: Of, links: A::Links) -> Option<A::Links> {
        let unused: Option<A::Links> = Some(links);
        for old in &self.1 {
            if self.0.key(old) == self.0.key(&of) {
                return unused;
            }
        }
        self.1.push(of);
        None
    }

    #[cfg(own_member)]
    fn key(&self, _: A::Key) {}
}

#[cfg(varied_supertrait)]
mod varied {
    trait Reads<'a> {
        type Text;
    }

    trait Lends<'a>: Reads<'a> {}

    fn read<T: for<'a> Lends<'a>>(_: T::Text) {}
}

#[cfg(two_applications)]
fn links<A: Adapter<u8> + for<'a> Keyed<'a, String>>(_: A::Links) {}

fn main() {
    println!("{:?} {:?}", check(&"name", Name), check(&"other", Name));
    println!("{:?}", <Name as CompareError<String>>::Error::default());

    let mut tree = Tree(ByName, Vec::new());
    for name in ["a", "b", "a"] {
        println!("{:?}", tree.insert(name.to_string(), [1, 2]));
    }
    println!("{:?}", <ByName as Adapter<u8>>::Links::default());
}
