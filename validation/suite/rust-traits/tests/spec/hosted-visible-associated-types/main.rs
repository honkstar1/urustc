//! An associated type is seen wherever the impl is: where its trait and the
//! types in its header are. It may name nothing that is seen in fewer places.

pub struct Countdown(u8);

impl Iterator for Countdown {
    type Item = u8;
    fn next(&mut self) -> Option<u8> {
        self.0 = self.0.checked_sub(1)?;
        Some(self.0)
    }
}

#[derive(Debug)]
struct Secret(u8);

/// Nobody else sees `Hidden`, so nobody else sees this impl.
struct Hidden(u8);

impl Iterator for Hidden {
    type Item = Secret;
    fn next(&mut self) -> Option<Secret> {
        self.0 = self.0.checked_sub(1)?;
        Some(Secret(self.0))
    }
}

/// So it is with a private trait, and with a private type as an argument.
trait Unwrap {
    type Inner;
    fn unwrap(self) -> Self::Inner;
}

impl Unwrap for Countdown {
    type Inner = Secret;
    fn unwrap(self) -> Secret {
        Secret(self.0)
    }
}

pub struct Shelf<T>(pub Vec<T>);

impl IntoIterator for Shelf<Secret> {
    type Item = Secret;
    type IntoIter = std::vec::IntoIter<Secret>;
    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

mod inner {
    pub(crate) struct Part(pub(crate) u8);
    pub(crate) struct Whole(pub(crate) u8);

    /// Both are seen in the whole crate.
    impl std::ops::Deref for Whole {
        type Target = Part;
        fn deref(&self) -> &Part {
            const { &Part(8) }
        }
    }
}

/// The bounds that a trait declares may be private.
trait Small {}
impl Small for u8 {}

pub trait Sized8 {
    #[allow(private_bounds)]
    type Byte: Small;
}

impl Sized8 for Countdown {
    type Byte = u8;
}

#[cfg(in_a_type)]
impl Sized8 for Vec<u8> {
    type Byte = (u8, Option<&'static Secret>);
}

#[cfg(in_a_type)]
impl Small for (u8, Option<&'static Secret>) {}

#[cfg(as_an_object)]
impl std::ops::Deref for Countdown {
    type Target = dyn Small;
    fn deref(&self) -> &(dyn Small + 'static) {
        &self.0
    }
}

#[cfg(in_a_module)]
impl std::ops::Deref for Countdown {
    type Target = inner::Part;
    fn deref(&self) -> &inner::Part {
        const { &inner::Part(8) }
    }
}

#[cfg(in_a_clause)]
pub trait Family {
    type Of<T: Small>;
}

fn main() {
    println!("{:?}", Countdown(3).collect::<Vec<_>>());
    println!("{:?}", Hidden(2).map(|s| s.0).collect::<Vec<_>>());
    println!("{:?}", Countdown(4).unwrap());
    println!("{:?}", Shelf(vec![Secret(5)]).into_iter().next());
    println!("{}", inner::Whole(1).0 + (*inner::Whole(1)).0);
    let byte: <Countdown as Sized8>::Byte = 7;
    println!("{byte}");
}
