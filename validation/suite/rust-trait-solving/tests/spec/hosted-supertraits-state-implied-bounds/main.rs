//! `trait Value: Means<Self::Plain, Is: Scale>` says that `Self::Plain` is
//! `Scale`. In the trait's own clauses `Self::Plain` is any type: no blanket
//! implementation of `Value` decides it.

trait Same<T> {
    type Is;
}

impl<T, U> Same<U> for T {
    type Is = U;
}

trait Means<T>: Same<T, Is = T> {}

impl<T, U> Means<U> for T {}

trait Scale {
    fn twice(self) -> Self;
}

trait Value: Sized + Means<Self::Plain, Is: Scale> {
    type Plain: Value;

    fn plain(&self) -> Self::Plain;

    fn twice_plain(&self) -> Self::Plain {
        self.plain().twice()
    }

    #[cfg(own_bound)]
    fn twice_self(self) -> Self {
        self.twice()
    }
}

trait RealField: Copy + Scale {}

impl<T: RealField> Value for T {
    type Plain = T;

    fn plain(&self) -> T {
        *self
    }
}

impl Scale for i32 {
    fn twice(self) -> i32 {
        self * 2
    }
}

impl RealField for i32 {}

/// A number that is stored negated.
struct Negated(i32);

impl Value for Negated {
    type Plain = i32;

    fn plain(&self) -> i32 {
        -self.0
    }
}

fn twice_all<V: Value>(values: &[V]) -> Vec<V::Plain> {
    values.iter().map(|value| value.plain().twice()).collect()
}

fn main() {
    println!("{} {}", 4.twice_plain(), Negated(5).twice_plain());
    println!("{:?}", twice_all(&[1, 2]));
    println!("{:?}", twice_all(&[Negated(3)]));
}
