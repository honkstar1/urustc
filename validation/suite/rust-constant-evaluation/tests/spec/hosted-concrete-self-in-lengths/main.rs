//! An anonymous constant may name a `Self` that the impl is not generic over:
//! `Text<'static>`, or a function pointer that binds its own lifetimes.

struct Text<'a>(&'a str);
struct Pair<'a, T>(&'a T, T);
struct Ring<const SIZE: usize, const LARGE: bool>;

impl<const SIZE: usize, const LARGE: bool> Ring<SIZE, LARGE> {
    fn describe() -> String {
        format!("{SIZE} {LARGE}")
    }
}

const fn padded(len: usize) -> usize {
    len.next_multiple_of(4)
}

trait Stored {
    const LEN: usize;
    type Ring;
    fn describe() -> String;
}

impl Stored for Text<'static> {
    const LEN: usize = 5;
    type Ring = Ring<{ padded(<Self as Stored>::LEN) }, { <Self as Stored>::LEN > 4 }>;
    fn describe() -> String {
        Self::Ring::describe()
    }
}

impl Stored for Pair<'static, u8> {
    const LEN: usize = 2;
    type Ring = Ring<{ padded(Self::LEN) }, false>;
    fn describe() -> String {
        Self::Ring::describe()
    }
}

impl Stored for fn(&u8) -> &u8 {
    const LEN: usize = 1;
    type Ring = Ring<{ Self::LEN }, false>;
    fn describe() -> String {
        Self::Ring::describe()
    }
}

impl Text<'static> {
    const TAG: &'static str = "text";
    fn tag(&self) -> [u8; Self::TAG.len() + 1] {
        let mut tag = [b'.'; Self::TAG.len() + 1];
        tag[..Self::TAG.len()].copy_from_slice(Self::TAG.as_bytes());
        tag[Self::TAG.len()] = self.0.as_bytes()[0];
        tag
    }
}

#[cfg(named)]
impl<'a> Stored for &'a Text<'a> {
    const LEN: usize = 1;
    type Ring = Ring<{ <Self as Stored>::LEN }, false>;
    fn describe() -> String {
        String::new()
    }
}

#[cfg(elided)]
impl Text<'_> {
    const SIZE: usize = 3;
    fn zeros() -> [u8; Self::SIZE] {
        [0; 3]
    }
}

fn main() {
    println!("{}", Text::describe());
    println!("{}", <Pair<u8>>::describe());
    println!("{}", <fn(&u8) -> &u8>::describe());
    println!("{:?}", Text("static").tag());
    let pair = Pair(&1, 2);
    println!("{}", pair.0 + pair.1);
}
