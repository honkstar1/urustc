//! The length in `Uint<{ 128 / Limb::BITS }>` needs an impl of `Limb`. That
//! `impl U128` is none is known from the struct that the alias names, before
//! the arguments of the struct are.

pub struct Uint<const LIMBS: usize>([u64; LIMBS]);

pub type U128 = Uint<{ 128 / Limb::BITS }>;
/// An alias of an alias names the same struct.
pub type Wide = U128;
pub type U256 = Uint<{ 2 * U128::LIMBS }>;

impl<const LIMBS: usize> Uint<LIMBS> {
    pub const LIMBS: usize = LIMBS;

    pub fn sum(&self) -> u64 {
        let mut sum = 0;
        for limb in &self.0 {
            sum += limb;
        }
        sum
    }
}

impl U128 {
    pub fn from_halves(high: u64, low: u64) -> Self {
        Uint([low, high])
    }

    pub fn halves(&self) -> (u64, u64) {
        let [low, high] = self.0;
        (high, low)
    }
}

impl Wide {
    pub fn join(self, high: Self) -> U256 {
        let ([a, b], [c, d]) = (self.0, high.0);
        Uint([a, b, c, d])
    }
}

impl U256 {
    pub const BITS: usize = Self::LIMBS * Limb::BITS;
}

/// The impl that the alias needs comes last.
pub struct Limb(pub u64);

impl Limb {
    pub const BITS: usize = 8 * size_of::<u64>();

    pub fn wide(self) -> Wide {
        U128::from_halves(0, self.0)
    }
}

/// This impl may have the constant that its own length needs.
#[cfg(header_cycle)]
impl Uint<{ U256::EXTRA }> {
    pub const EXTRA: usize = 5;
}

#[cfg(second_impl)]
impl Uint<2> {
    pub fn halves(&self) -> (u64, u64) {
        (0, 0)
    }
}

fn main() {
    let number = Limb(7).wide();
    println!("{:?} {}", number.halves(), Wide::LIMBS);
    let joined = number.join(Uint::<2>::from_halves(1, 2));
    println!("{:?} {} {}", joined.0, joined.sum(), U256::BITS);
}
