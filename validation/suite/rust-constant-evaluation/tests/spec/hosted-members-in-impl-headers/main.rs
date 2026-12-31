//! An inherent impl's header may ask for a member of its own type. Another
//! impl has it, and only that one's header is needed for the answer.

#[derive(Clone, Copy)]
pub struct Uint<const N: usize>([u32; N]);

type U128 = Uint<4>;
type U256 = Uint<{ 2 * U128::LIMBS }>;

impl<const N: usize> Uint<N> {
    const LIMBS: usize = N;

    const fn count() -> usize {
        N
    }

    const fn zero() -> Self {
        Uint([0; N])
    }

    const fn with<T: Copy>(extra: T) -> (T, usize) {
        (extra, N)
    }

    const fn limbs(&self) -> usize {
        N
    }
}

impl Uint<{ U256::LIMBS / 2 }> {
    fn concat(self, high: Self) -> U256 {
        let mut all = U256::zero();
        all.0[..4].copy_from_slice(&self.0);
        all.0[4..].copy_from_slice(&high.0);
        all
    }
}

trait Split {
    type Half;
    fn split(self) -> (Self::Half, Self::Half);
}

impl Split for U256 {
    type Half = Uint<{ <U256>::count() / 2 }>;

    fn split(self) -> (Self::Half, Self::Half) {
        let [a, b, c, d, e, f, g, h] = self.0;
        (Uint([a, b, c, d]), Uint([e, f, g, h]))
    }
}

/// Generic and through a value.
impl Uint<{ Uint::<2>::with('a').1 + Uint::<1>::zero().limbs() }> {
    const NAME: &str = "three limbs";
}

/// Another type's function.
pub struct Width<const N: usize>;

impl<const N: usize> Width<N> {
    const fn bytes() -> usize {
        N / 8
    }
}

impl Uint<{ Width::<48>::bytes() }> {
    const NAME: &str = "six limbs";
}

#[cfg(own)]
impl Uint<{ Uint::<9>::NEXT }> {
    const NEXT: usize = 9;
}

#[cfg(mutual)]
impl Uint<{ Uint::<9>::NEXT }> {
    const LAST: usize = 9;
}
#[cfg(mutual)]
impl Uint<{ Uint::<9>::LAST }> {
    const NEXT: usize = 9;
}

fn main() {
    let whole = Uint([1, 2, 3, 4]).concat(Uint([5, 6, 7, 8]));
    let (low, high) = whole.split();
    println!("{:?} {:?} {:?}", whole.0, low.0, high.concat(low).0);
    println!("{}, {}", Uint::<3>::NAME, Uint::<6>::NAME);
    let (name, limbs) = Uint::<5>::with("five");
    println!("{name} {limbs} {} {}", whole.limbs(), Width::<64>::bytes());
}
