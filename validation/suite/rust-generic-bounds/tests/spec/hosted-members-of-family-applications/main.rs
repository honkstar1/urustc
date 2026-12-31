//! A family states of each application what its member is: `type
//! Reader<'a>: Reader<'a, Codec = Self>`. A clause on one application brings
//! supertraits that name this member, and the family's bound gives its value.

trait Codec: Sized {
    type Reader<'a>: Reader<'a, Codec = Self>;
    type Input: 'static;
}

trait Reader<'a>: From<&'a <Self::Codec as Codec>::Input> {
    type Codec: Codec;
    fn next(&mut self) -> Option<u32>;
}

trait Skip<'a>: Reader<'a> {
    fn skip(&mut self, count: usize);
}

/// `C::Reader<'a>: Skip<'a>` is all that the clauses say. That it can be made
/// from a `&'a C::Input` follows.
fn after<'a, C: Codec>(input: &'a C::Input, count: usize) -> Option<u32>
where
    C::Reader<'a>: Skip<'a>,
{
    let mut reader = <C as Codec>::Reader::<'a>::from(input);
    reader.skip(count);
    reader.next()
}

trait Format {
    type Codec: Codec;
}

fn first<'a, F: Format>(input: &'a <F::Codec as Codec>::Input) -> Option<u32>
where
    <F::Codec as Codec>::Reader<'a>: Skip<'a>,
{
    open::<<F::Codec as Codec>::Reader<'a>, _>(input).next()
}

fn open<'a, R: Reader<'a> + From<&'a I>, I>(input: &'a I) -> R {
    R::from(input)
}

#[cfg(other_input)]
fn wrong<'a, C: Codec, D: Codec>(input: &'a D::Input) -> Option<u32>
where
    C::Reader<'a>: Skip<'a>,
{
    <C as Codec>::Reader::<'a>::from(input).next()
}

struct Bytes;

struct ByteReader<'a>(std::slice::Iter<'a, u8>);

impl<'a> From<&'a Vec<u8>> for ByteReader<'a> {
    fn from(input: &'a Vec<u8>) -> Self {
        ByteReader(input.iter())
    }
}

impl<'a> Reader<'a> for ByteReader<'a> {
    type Codec = Bytes;
    fn next(&mut self) -> Option<u32> {
        self.0.next().map(|&byte| u32::from(byte))
    }
}

impl<'a> Skip<'a> for ByteReader<'a> {
    fn skip(&mut self, count: usize) {
        self.0 = self.0.as_slice()[count..].iter();
    }
}

impl Codec for Bytes {
    type Reader<'a> = ByteReader<'a>;
    type Input = Vec<u8>;
}

impl Format for Bytes {
    type Codec = Bytes;
}

fn main() {
    let input = vec![4, 5, 6];
    println!(
        "{:?} {:?}",
        first::<Bytes>(&input),
        after::<Bytes>(&input, 2)
    );
}
