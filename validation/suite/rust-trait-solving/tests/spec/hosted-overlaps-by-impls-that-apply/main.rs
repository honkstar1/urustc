//! What `<Wide<N> as Convert<Signed<M>>>::Error` is decides whether two impls of
//! `Load` overlap. The header for every `T: Small` matches it too, but
//! `Signed<M>` is not `Small`, and no other crate can make it so. The impl that
//! is left says `Negative`.

struct Wide<const N: usize>([u32; N]);
struct Signed<const N: usize>(bool, [u32; N]);

#[derive(Debug)]
struct TooBig;
#[derive(Debug)]
struct Negative;

trait Small {
    fn digit(self) -> u32;
}

impl Small for u8 {
    fn digit(self) -> u32 {
        self.into()
    }
}

trait Convert<T>: Sized {
    type Error;
    fn convert(value: T) -> Result<Self, Self::Error>;
}

trait FromDigit {
    fn from_digit(digit: u32) -> Option<Self>
    where
        Self: Sized;
}

impl<const N: usize> FromDigit for Wide<N> {
    fn from_digit(digit: u32) -> Option<Self> {
        let mut digits = [0; N];
        *digits.first_mut()? = digit;
        Some(Wide(digits))
    }
}

impl<T: Small, W: FromDigit> Convert<T> for W {
    type Error = TooBig;
    fn convert(value: T) -> Result<W, TooBig> {
        W::from_digit(value.digit()).ok_or(TooBig)
    }
}

impl<const N: usize> Convert<Signed<N>> for Wide<N> {
    #[cfg(not(one_error))]
    type Error = Negative;
    #[cfg(not(one_error))]
    fn convert(value: Signed<N>) -> Result<Self, Negative> {
        match value {
            Signed(true, _) => Err(Negative),
            Signed(false, digits) => Ok(Wide(digits)),
        }
    }

    // The two impls below overlap with this one.
    #[cfg(one_error)]
    type Error = TooBig;
    #[cfg(one_error)]
    fn convert(value: Signed<N>) -> Result<Self, TooBig> {
        Ok(Wide(value.1))
    }
}

trait Load<T> {
    fn load(value: T) -> String;
}

impl<const N: usize, T> Load<T> for Wide<N>
where
    Self: Convert<T, Error = TooBig>,
{
    fn load(value: T) -> String {
        match Self::convert(value) {
            Ok(wide) => format!("digits {:?}", wide.0),
            Err(error) => format!("{error:?} for {N} digits"),
        }
    }
}

/// Any number of digits, cut to size.
impl<const N: usize, const M: usize> Load<Signed<M>> for Wide<N> {
    fn load(value: Signed<M>) -> String {
        format!("{} of {M} signed digits", N.min(value.1.len()))
    }
}

fn main() {
    println!("{}", Wide::<2>::load(7u8));
    println!("{}", Wide::<0>::load(7u8));
    println!("{}", Wide::<2>::load(Signed(false, [1, 2, 3])));
    for negative in [false, true] {
        match Wide::convert(Signed(negative, [4, 5])) {
            Ok(Wide(digits)) => println!("{digits:?}"),
            Err(error) => println!("{error:?}"),
        }
    }
}
