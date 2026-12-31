//! `impl<B: PartialEq<Name>> PartialEq<B> for NameView<'_>` covers each `B`
//! with a size. A struct that ends in a `str` has none, so this is no impl
//! for `Name`, and the view isn't `PartialEq<Name>` by it.

#[repr(transparent)]
struct Name(str);

impl Name {
    /// A letter case of its own decides nothing.
    fn same(&self, other: &str) -> bool {
        self.0.eq_ignore_ascii_case(other)
    }
}

impl PartialEq for Name {
    fn eq(&self, other: &Name) -> bool {
        self.same(&other.0)
    }
}

impl PartialEq<Name> for String {
    fn eq(&self, name: &Name) -> bool {
        name.same(self)
    }
}

struct NameView<'n>(&'n Name);

/// Were `NameView: PartialEq<Name>`, both would compare two views.
impl<'n> PartialEq<NameView<'n>> for NameView<'_> {
    fn eq(&self, other: &NameView<'n>) -> bool {
        println!("two views");
        self.0 == other.0
    }
}

impl<B: PartialEq<Name>> PartialEq<B> for NameView<'_> {
    fn eq(&self, other: &B) -> bool {
        println!("a view and another");
        other == self.0
    }
}

/// Of this struct, the argument decides whether it has a size.
struct Record<D: ?Sized> {
    id: u8,
    data: D,
}

trait Describe {
    fn describe(&self) -> String;
}

impl<T: AsRef<[u8]>> Describe for Box<T> {
    fn describe(&self) -> String {
        format!("{} bytes", (**self).as_ref().len())
    }
}

impl AsRef<[u8]> for Record<[u8]> {
    fn as_ref(&self) -> &[u8] {
        &self.data
    }
}

impl Describe for Box<Record<[u8]>> {
    fn describe(&self) -> String {
        format!("record {} of {} bytes", self.id, self.data.len())
    }
}

/// A parameter that needs no size may be `Name`.
#[cfg(any_size)]
impl<B: PartialEq<Name> + ?Sized> PartialEq<&B> for NameView<'_> {
    fn eq(&self, other: &&B) -> bool {
        *other == self.0
    }
}

#[cfg(any_size)]
impl PartialEq<&Name> for NameView<'_> {
    fn eq(&self, other: &&Name) -> bool {
        *other == self.0
    }
}

/// And this struct has a size.
#[cfg(sized)]
mod sized {
    struct Name([u8; 4]);
    struct NameView<'n>(&'n Name);

    impl PartialEq for Name {
        fn eq(&self, other: &Name) -> bool {
            self.0 == other.0
        }
    }

    impl<'n> PartialEq<NameView<'n>> for NameView<'_> {
        fn eq(&self, other: &NameView<'n>) -> bool {
            self.0 == other.0
        }
    }

    impl<B: PartialEq<Name>> PartialEq<B> for NameView<'_> {
        fn eq(&self, other: &B) -> bool {
            other == self.0
        }
    }
}

fn main() {
    let text: Box<str> = "Fig".into();
    let name: &Name = unsafe { &*(&raw const *text as *const Name) };
    println!("{}", NameView(name) == NameView(name));
    println!("{}", NameView(name) == "FIG".to_string());
    println!("{}", Box::new(vec![1, 2]).describe());
    let record: Box<Record<[u8]>> = Box::new(Record {
        id: 7,
        data: [1, 2, 3],
    });
    println!("{}", record.describe());
}
