//! An impl's header can name a type that a later impl defines, as the alias
//! `Block` does. It counts as an impl for the array that `Block` is once that
//! impl is known, also while the array's other arguments are still open.

use std::marker::PhantomData;

trait Sizes {
    type Size;
}

struct Two;
struct Four;

/// An array whose length is a type.
struct Array<T, Size>(Vec<T>, PhantomData<Size>);

struct Hash;

type Block = Array<u8, <Hash as Sizes>::Size>;

struct Field(u8);

trait Make<From> {
    fn make(from: From) -> Self;
}

trait Turn<To> {
    fn turn(self) -> To;
}

impl<From, To: Make<From>> Turn<To> for From {
    fn turn(self) -> To {
        To::make(self)
    }
}

/// Every type is made of itself, so `Make<_>` alone decides nothing.
impl<T> Make<T> for T {
    fn make(from: T) -> T {
        from
    }
}

impl Make<Field> for Block {
    fn make(from: Field) -> Self {
        Array(vec![from.0; 4], PhantomData)
    }
}

impl<T> Make<u8> for Array<T, <u8 as Sizes>::Size>
where
    T: Clone + From<u8>,
{
    fn make(from: u8) -> Self {
        Array(vec![from.into(); 2], PhantomData)
    }
}

impl Sizes for Hash {
    type Size = Four;
}

impl Sizes for u8 {
    type Size = Two;
}

fn finish(field: Field) -> Block {
    field.turn()
}

fn main() {
    println!("{:?}", finish(Field(3)).0);
    let pair: Array<u32, Two> = 5.turn();
    println!("{:?}", pair.0);

    #[cfg(other_size)]
    let _: Array<u8, Two> = Field(3).turn();
}
