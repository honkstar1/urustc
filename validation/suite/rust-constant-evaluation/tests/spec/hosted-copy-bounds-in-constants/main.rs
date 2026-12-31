//! A constant may not destroy a value whose type could have a destructor. A
//! `Copy` bound rules that out: for a parameter, for an associated type, and for
//! a struct or an `Option` with such a field.

trait Field: Copy {
    const ZERO: Self;
    const ROOT: Option<Self>;
}

impl Field for u8 {
    const ZERO: u8 = 0;
    const ROOT: Option<u8> = Some(4);
}

trait Config {
    type Base: Field;
}

struct Pair<C: Config> {
    real: C::Base,
    other: C::Base,
}

impl<C: Config> Pair<C> {
    const fn new(real: C::Base, other: C::Base) -> Self {
        Pair { real, other }
    }

    /// The `match` copies out of a temporary `Option<C::Base>`.
    const ROOT: Option<Self> = match C::Base::ROOT {
        Some(root) => Some(Self::new(root, C::Base::ZERO)),
        None => None,
    };
}

struct Modulus<T> {
    bits: u32,
    root: T,
}

trait Ring {
    type Element: Field;
    const MODULUS: Modulus<Self::Element>;
}

/// Reads one field of a temporary `Modulus`.
const fn bits<R: Ring>() -> u32 {
    const { R::MODULUS.bits }
}

#[cfg(no_copy)]
const fn first<T, R: Get<T>>() -> u32 {
    const { R::MODULUS.bits }
}

#[cfg(no_copy)]
trait Get<T> {
    const MODULUS: Modulus<T>;
}

struct Small;

impl Config for Small {
    type Base = u8;
}

impl Ring for Small {
    type Element = u8;
    const MODULUS: Modulus<u8> = Modulus { bits: 7, root: 3 };
}

fn main() {
    if let Some(Pair { real, other }) = Pair::<Small>::ROOT {
        println!("{real} {other}");
    }
    println!("{} {}", bits::<Small>(), Small::MODULUS.root);
}
