//! The header `From<Digits<<Small as Curve>::Size>> for Point` is known once the
//! length in `Size` is, and that value selects impls of its own. An impl that
//! waits for the value cannot be one of them.

use std::marker::PhantomData;

struct Count<const N: usize>;

trait Size {
    const N: usize;
}

impl<const N: usize> Size for Count<N> {
    const N: usize = N;
}

struct Digits<S>(PhantomData<S>);

trait Curve {
    const LIMIT: u8;
    type Size: Size;
}

/// A view of the digits by a pointer cast, which the value is read through.
#[repr(transparent)]
struct View([u8]);

const fn view(digits: &mut [u8]) -> &mut View {
    unsafe { &mut *(digits as *mut [u8] as *mut View) }
}

const fn size(limit: u8) -> usize {
    let mut digits = [limit; 3];
    let view = view(&mut digits);
    view.0[1] = 9;
    (view.0[0] + view.0[1] + view.0[2]) as usize
}

struct Point(usize);

impl From<Digits<<Small as Curve>::Size>> for Point {
    fn from(_: Digits<<Small as Curve>::Size>) -> Point {
        Point(<Small as Curve>::Size::N)
    }
}

struct Small;
struct Large;

impl Curve for Small {
    const LIMIT: u8 = 2;
    type Size = Count<{ size(<Small as Curve>::LIMIT) }>;
}

impl Curve for Large {
    const LIMIT: u8 = 3;
    type Size = Count<{ size(Large::LIMIT) }>;
}

impl From<Digits<<Large as Curve>::Size>> for Point {
    fn from(_: Digits<<Large as Curve>::Size>) -> Point {
        Point(<Large as Curve>::Size::N + 100)
    }
}

/// Two impls that differ by these lengths alone.
trait Name {
    const NAME: &'static str;
}

impl Name for Digits<<Small as Curve>::Size> {
    const NAME: &'static str = "small";
}

impl Name for Digits<<Large as Curve>::Size> {
    const NAME: &'static str = "large";
}

/// The length depends on the impl whose header names it.
#[cfg(cycle)]
impl Curve for [u8; <[u8; 1] as Curve>::LIMIT as usize] {
    const LIMIT: u8 = 1;
    type Size = Count<1>;
}

fn main() {
    let small = Point::from(Digits::<Count<13>>(PhantomData));
    let large = Point::from(Digits::<Count<15>>(PhantomData));
    println!("{} {}", small.0, large.0);
    println!(
        "{} {}",
        Digits::<Count<13>>::NAME,
        Digits::<Count<15>>::NAME
    );
}
