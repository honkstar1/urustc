//! `where [T]: FromIterator<T>` assumes that `[T]` is sized, because the
//! `Self` of `FromIterator` is. A macro can write one generic impl for `Vec<T>`
//! and for `[T]` this way. The one for `[T]` is valid, but never holds.

// rustc notes that nobody can call the methods for `[T]`.
#![allow(dead_code)]

trait Create: Sized {
    fn create(count: usize) -> Self;

    fn pair(count: usize) -> (Self, Self) {
        (Self::create(count), Self::create(count + 1))
    }
}

impl Create for u8 {
    fn create(count: usize) -> u8 {
        count as u8 * 10
    }
}

struct Kept<T>(T);

macro_rules! create_list {
    ($($list:ty),*) => {$(
        impl<T: Create> Create for $list
        where
            Self: FromIterator<T>,
        {
            fn create(count: usize) -> Self {
                let list: $list = (0..count).map(T::create).collect();
                list
            }
        }

        impl<T: Create> Create for Kept<$list>
        where
            $list: FromIterator<T>,
        {
            fn create(count: usize) -> Self {
                Kept(FromIterator::from_iter((0..count).map(T::create)))
            }
        }
    )*};
}

create_list!(Vec<T>, Box<[T]>, [T]);

/// The last part of a type gives its size: here the clause sizes `(u8, [T])`.
impl<T: Create> Create for (u8, [T])
where
    [T]: Sized + Default,
{
    fn create(count: usize) -> Self {
        (count as u8, Default::default())
    }
}

trait Listed {
    type List;
}

impl<T> Listed for [T]
where
    [T]: FromIterator<T>,
{
    type List = [T];
}

impl<T> Listed for Vec<T> {
    type List = Option<T>;
}

/// The `Self` of `AsRef` may be unsized.
#[cfg(unsized_self)]
impl<T> Create for (u16, [T])
where
    [T]: AsRef<[T]>,
{
    fn create(_: usize) -> Self {
        loop {}
    }
}

#[cfg(other_slice)]
impl<T> Create for (u16, [T])
where
    [u8]: FromIterator<T>,
{
    fn create(_: usize) -> Self {
        loop {}
    }
}

#[cfg(never_holds)]
fn wrong() {
    <[u8]>::create(1);
}

fn main() {
    let (two, three) = <Vec<u8>>::pair(2);
    println!("{two:?} {three:?}");
    println!("{:?}", <Box<[u8]>>::create(3));
    println!("{:?}", Kept::<Vec<Vec<u8>>>::create(3).0);
    println!("{:?}", Kept::<Box<[u8]>>::create(1).0);
    let list: <Vec<u8> as Listed>::List = None;
    println!("{list:?}");
}
