//! A clause `(A, B): Range` decides what `<(A, B) as Range>::Size` is, though
//! an impl applies too. A definition's declared bounds are about this type.

trait Length {
    type Out;
    fn length(&self) -> Self::Out;
}

struct Short(u8);
struct Long(u64);

impl Length for Short {
    type Out = u8;
    fn length(&self) -> u8 {
        self.0
    }
}

impl Length for Long {
    type Out = u64;
    fn length(&self) -> u64 {
        self.0
    }
}

trait Range {
    type Size;
    fn size(&self) -> Self::Size;
}

/// This impl gives `A::Out`, and no clause below names `A::Out`.
impl<A: Length, B> Range for (A, B) {
    type Size = A::Out;
    fn size(&self) -> A::Out {
        self.0.length()
    }
}

trait Small: Copy + Into<u64> {}
impl Small for u8 {}
impl Small for u64 {}

trait Signature {
    type Key: Copy;
    type Keys: Clone;
    type Number: Small;
    fn keys(&self) -> (Self::Key, Self::Keys, Self::Number);
}

struct Scheme<A, B>((A, B));

impl<A: Length, B> Signature for Scheme<A, B>
where
    (A, B): Range,
    <(A, B) as Range>::Size: Small,
{
    type Key = <(A, B) as Range>::Size;
    type Keys = Vec<<(A, B) as Range>::Size>;
    type Number = <(A, B) as Range>::Size;
    fn keys(&self) -> (Self::Key, Self::Keys, Self::Number) {
        let size = self.0.size();
        (size, vec![size, size], size)
    }
}

// Nothing says that it can be copied.
#[cfg(no_bound)]
impl<A: Length, B> Signature for (A, B)
where
    (A, B): Range,
{
    type Key = <(A, B) as Range>::Size;
    type Keys = ();
    type Number = u8;
    fn keys(&self) -> (Self::Key, (), u8) {
        (self.size(), (), 0)
    }
}

fn total<S: Signature>(scheme: &S) -> (S::Keys, u64) {
    let (key, keys, number) = scheme.keys();
    let same = key;
    let _ = (key, same);
    (keys, number.into())
}

fn main() {
    println!("{:?}", total(&Scheme((Short(3), ()))));
    println!("{:?}", total(&Scheme((Long(1 << 40), 'b'))));
}
