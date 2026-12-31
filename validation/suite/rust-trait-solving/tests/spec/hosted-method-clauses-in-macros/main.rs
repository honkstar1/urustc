//! `T::Real` in a method means the associated type of the bound that the
//! method's own clause gives, also where a macro expands to the path and its
//! text stands outside the method.

trait Scalar {
    type Real: Default + Copy + std::fmt::Debug;
    fn real(&self) -> Self::Real;
}

impl Scalar for f32 {
    type Real = f32;
    fn real(&self) -> f32 {
        *self
    }
}

impl Scalar for (u8, u8) {
    type Real = u8;
    fn real(&self) -> u8 {
        self.0
    }
}

trait Named {
    type Name: Default + std::fmt::Debug;
}

impl Named for f32 {
    type Name = String;
}

/// `T::Real` is in the text that the method gives the macro.
macro_rules! zeros {
    ($ty:ty, $count:expr) => {
        [<$ty as Default>::default(); $count]
    };
}

struct Column<T>(Vec<T>);

impl<T> Column<T> {
    fn padded(&self) -> Vec<T::Real>
    where
        T: Scalar,
    {
        let mut all = zeros!(T::Real, 2).to_vec();
        all.extend(self.0.iter().map(T::real));
        all
    }

    fn sized(&self) -> usize
    where
        T: Scalar,
    {
        macro_rules! size {
            () => {
                size_of::<T::Real>()
            };
        }
        self.0.len() * size!()
    }

    fn name(&self) -> String
    where
        T: Named,
    {
        format!("{:?}", T::Name::default())
    }

    /// This method has no clause.
    #[cfg(no_clause)]
    fn first(&self) -> usize {
        zeros!(T::Real, 2).len()
    }

    /// The clause gives another name.
    #[cfg(other_clause)]
    fn second(&self) -> usize
    where
        T: Named,
    {
        zeros!(T::Real, 2).len()
    }
}

fn main() {
    let column = Column(vec![1.5f32, 2.5]);
    println!("{:?} {}", column.padded(), column.sized());
    println!("{}", column.name());
    println!("{:?}", Column(vec![(3, 4)]).padded());
}
