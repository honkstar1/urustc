//! `impl<F: Flag> Type for Bits<F>` is an impl for `Bits<F, <F as Flag>::Raw>`
//! by the default of `Bits`. To find the value of an associated constant, first
//! match `F`, then ask whether the other argument is what `F::Raw` stands for.

use std::marker::PhantomData;

trait Flag {
    type Raw: Copy;
    const ALL: Self::Raw;
}

/// A set of flags `F`, kept as a number `N`.
struct Bits<F: Flag, N = <F as Flag>::Raw>(N, PhantomData<F>);

trait Type {
    const NAME: &'static str;
    const DEPTH: usize = Self::NAME.len();
}

impl Type for u8 {
    const NAME: &'static str = "y";
}

impl Type for u16 {
    const NAME: &'static str = "qu";
}

impl<F: Flag + Type> Type for Bits<F> {
    const NAME: &'static str = F::NAME;
}

/// This impl is for another number, so the two don't overlap.
impl Type for Bits<Access, u32> {
    const NAME: &'static str = "wide";
}

enum Access {}

impl Flag for Access {
    type Raw = u8;
    const ALL: u8 = 0b111;
}

impl Type for Access {
    const NAME: &'static str = <u8 as Type>::NAME;
}

enum Mode {}

impl Flag for Mode {
    type Raw = u16;
    const ALL: u16 = 0x1ff;
}

impl Type for Mode {
    const NAME: &'static str = <u16 as Type>::NAME;
}

/// Two arguments of the trait and of the type name one associated type.
trait Limit<N> {
    const LIMIT: N;
}

impl<F: Flag> Limit<F::Raw> for Bits<F, F::Raw> {
    const LIMIT: F::Raw = F::ALL;
}

const NAME: &str = <Bits<Access> as Type>::NAME;
static NAMES: [&str; 3] = [
    NAME,
    <Bits<Mode, u16> as Type>::NAME,
    <Bits<Access, u32> as Type>::NAME,
];

/// An array as long as the name of its flags' type.
fn depths() -> [u8; <Bits<Mode> as Type>::DEPTH] {
    [1; <Bits<Mode> as Type>::DEPTH]
}

fn limit<F: Flag>(_: &Bits<F>) -> F::Raw {
    <Bits<F> as Limit<F::Raw>>::LIMIT
}

#[cfg(other_number)]
const WRONG: &str = <Bits<Mode, u32> as Type>::NAME;

#[cfg(other_argument)]
const WRONG: u16 = <Bits<Access> as Limit<u16>>::LIMIT;

fn main() {
    println!("{NAMES:?} {:?}", depths());
    let bits = Bits::<Access>(5, PhantomData);
    println!("{} of {}", bits.0, limit(&bits));
    println!("{}", limit(&Bits::<Mode>(1, PhantomData)));
}
