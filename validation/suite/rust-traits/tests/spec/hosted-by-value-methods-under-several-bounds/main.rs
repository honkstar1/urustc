//! Two bounds name one trait with different arguments. A receiver `&T` is no
//! `T` under either of them, so a method that takes `self` by value is called on
//! the value behind the reference.

use std::ops::{AddAssign, Div, Mul};

trait Cast<T>: Copy {
    fn cast(self) -> T;
}

macro_rules! casts {
    ($($from:ty => $($to:ty)*;)*) => {$($(
        impl Cast<$to> for $from {
            fn cast(self) -> $to {
                self as $to
            }
        }
    )*)*};
}
casts! {
    u16 => u8 u32;
    f32 => f32 f64;
    f64 => f32;
}

/// Scales `weights` to a sum of 1, computed with the precision of `W`.
fn normalize<T, W>(weights: &[T]) -> Vec<T>
where
    T: Cast<f32> + Cast<W>,
    W: Cast<T> + Cast<f32> + From<f32> + AddAssign + Div<Output = W> + Mul<Output = W>,
{
    let mut sum = W::from(0.0);
    for weight in weights {
        sum += weight.cast();
    }
    let scale = W::from(1.0) / sum;
    let mut scaled = Vec::new();
    for weight in weights {
        let wide: W = weight.cast();
        scaled.push((wide * scale).cast());
    }
    scaled
}

/// The result decides which of the two is called.
fn narrow<I: Cast<u8> + Cast<u32>>(indexes: &[I]) -> (Vec<u8>, u32) {
    let (mut bytes, mut sum) = (Vec::new(), 0u32);
    for index in indexes {
        bytes.push(index.cast());
        let wide: u32 = index.cast();
        sum += wide;
    }
    (bytes, sum)
}

/// A method that borrows takes the same receiver as it is.
trait Show<T> {
    fn show(&self, as_what: T) -> String;
}

impl Show<char> for u8 {
    fn show(&self, _: char) -> String {
        char::from(*self).to_string()
    }
}

impl Show<u32> for u8 {
    fn show(&self, more: u32) -> String {
        (*self as u32 + more).to_string()
    }
}

fn both<T: Show<char> + Show<u32>>(value: &T) -> String {
    value.show('c') + &value.show(1000)
}

#[cfg(not_copy)]
trait Take<T> {
    fn take(self) -> T;
}

#[cfg(not_copy)]
fn moved<T: Take<u8> + Take<u32>>(value: &T) -> u32 {
    value.take()
}

fn main() {
    println!("{:?}", normalize::<f32, f64>(&[1.0, 2.0, 1.0]));
    println!("{:?}", normalize::<f32, f32>(&[3.0, 1.0]));
    println!("{:?}", narrow(&[1u16, 2, 259]));
    println!("{}", both(&b'x'));
}
