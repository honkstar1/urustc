//! `trait Step: Next<To = Self::After>` gives a result a second name. What a
//! declaration requires of it by one name, as in `type Size: Next<To: Clone>`,
//! holds by the other one too.

use std::fmt::Debug;
use std::ops::Add;

trait Next {
    type To;
    fn next(&self) -> Self::To;
}

trait Step: Next<To = Self::After> {
    type After;
}

trait Shape {
    type Size: Next<To: Clone + Debug + IntoIterator<Item = u8>>;
    fn size(&self) -> Self::Size;
}

/// Its size is a `Step` as well.
trait Stepped: Shape<Size: Step> {}

fn describe<S: Stepped>(shape: &S) -> String {
    let after: <S::Size as Step>::After = shape.size().next();
    let copy = after.clone();
    let sum: u32 = copy.into_iter().map(u32::from).sum();
    format!("{after:?} {sum}")
}

struct Row(u8);

impl Next for Row {
    type To = Vec<u8>;
    fn next(&self) -> Vec<u8> {
        (0..=self.0).collect()
    }
}

impl Step for Row {
    type After = Vec<u8>;
}

impl Shape for Row {
    type Size = Row;
    fn size(&self) -> Row {
        Row(self.0 + 1)
    }
}

impl Stepped for Row {}

/// The result of `Size + One`, which is called `Larger`.
struct One;

trait Grows: Add<One, Output = Self::Larger> {
    type Larger;
}

trait Curve {
    type Size: Add<One, Output: Copy + Debug>;
    const SIZE: Self::Size;
}

trait Encode {
    type Bytes: Copy + Debug;
    fn encode(&self) -> Self::Bytes;
}

struct Point<C>(C);

impl<C: Curve<Size: Grows>> Encode for Point<C> {
    type Bytes = <C::Size as Grows>::Larger;
    fn encode(&self) -> Self::Bytes {
        C::SIZE + One
    }
}

struct Width(usize);

impl Add<One> for Width {
    type Output = usize;
    fn add(self, _: One) -> usize {
        self.0 + 1
    }
}

impl Grows for Width {
    type Larger = usize;
}

struct Small;

impl Curve for Small {
    type Size = Width;
    const SIZE: Width = Width(32);
}

fn twice<E: Encode>(value: &E) -> [E::Bytes; 2] {
    [value.encode(); 2]
}

#[cfg(not_declared)]
fn wrong<S: Stepped>(after: <S::Size as Step>::After) {
    let _ = [after, after];
}

#[cfg(one_way)]
fn wrong<S: Shape<Size: Next<To = T>>, T>(after: T) -> T {
    after.clone()
}

fn main() {
    println!("{}", describe(&Row(2)));
    println!("{:?}", twice(&Point(Small)));
}
