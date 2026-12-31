//! A long division by three, done by trait selection. At each digit an
//! associated type decides which of two implementations applies. Both would
//! go on to the next digit, so trying them before the associated type is
//! known takes `2^n` steps for `n` digits.

use std::marker::PhantomData;

struct Zero;
struct One;
struct End;
struct Digit<Bit, Rest>(PhantomData<(Bit, Rest)>);

/// What is left of the digits so far.
struct Nothing;
struct Single;
struct Double;

/// Twice `Self` plus the next digit, divided by three.
trait Take<Bit> {
    type Bit;
    type Left;
}

macro_rules! table {
    ($($left:ident $bit:ident => $quotient:ident $next:ident;)*) => {$(
        impl Take<$bit> for $left {
            type Bit = $quotient;
            type Left = $next;
        }
    )*};
}

table! {
    Nothing Zero => Zero Nothing;
    Nothing One => Zero Single;
    Single Zero => Zero Double;
    Single One => One Nothing;
    Double Zero => One Single;
    Double One => One Double;
}

trait Divide<Left> {
    type Quotient: Value;
}

impl<Left> Divide<Left> for End {
    type Quotient = End;
}

impl<Bit, Rest, Left: Take<Bit>> Divide<Left> for Digit<Bit, Rest>
where
    Rest: Emit<Left::Bit, Left::Left>,
{
    type Quotient = <Rest as Emit<Left::Bit, Left::Left>>::Quotient;
}

/// Writes `Bit` and divides the digits after it.
trait Emit<Bit, Left> {
    type Quotient: Value;
}

impl<Rest: Divide<Left>, Left> Emit<Zero, Left> for Rest {
    type Quotient = Digit<Zero, Rest::Quotient>;
}

impl<Rest: Divide<Left>, Left> Emit<One, Left> for Rest {
    type Quotient = Digit<One, Rest::Quotient>;
}

trait Value {
    const DIGITS: u32;
    const VALUE: u64;
}

impl Value for End {
    const DIGITS: u32 = 0;
    const VALUE: u64 = 0;
}

impl<Rest: Value> Value for Digit<Zero, Rest> {
    const DIGITS: u32 = Rest::DIGITS + 1;
    const VALUE: u64 = Rest::VALUE;
}

impl<Rest: Value> Value for Digit<One, Rest> {
    const DIGITS: u32 = Rest::DIGITS + 1;
    const VALUE: u64 = Rest::VALUE + (1 << Rest::DIGITS);
}

macro_rules! number {
    () => { End };
    (0 $($rest:tt)*) => { Digit<Zero, number!($($rest)*)> };
    (1 $($rest:tt)*) => { Digit<One, number!($($rest)*)> };
}

fn third<N: Value + Divide<Nothing>>() -> u64 {
    N::Quotient::VALUE
}

/// No row of the table takes a remainder for a digit.
#[cfg(no_row)]
fn wrong() -> u64 {
    <Digit<Nothing, number!(1 0 1)> as Divide<Nothing>>::Quotient::VALUE
}

fn main() {
    type Number = number!(1 1 0 1 0 0 1 1 1 0 1 1 0 1 1 1 0 0 1 0 1 1 0 1);
    println!("{} {}", Number::VALUE, third::<Number>());
    println!("{}", <number!(1 0 0 1) as Divide<Single>>::Quotient::VALUE);
}
