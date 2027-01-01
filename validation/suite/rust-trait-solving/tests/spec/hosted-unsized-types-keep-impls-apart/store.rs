/// A value is kept as it is if it can be copied out and moved about.
pub trait Kept {
    fn kept(&self) -> String;
}

impl<T: Clone + Unpin> Kept for T {
    fn kept(&self) -> String {
        format!("{} bytes", size_of_val(&self.clone()))
    }
}

/// `where [T]: Never` is a clause that cannot hold: no slice is `Sized`.
pub trait Never: Sized {}

/// The same by way of another supertrait, or of a where clause.
pub trait Seldom: Never {}

pub trait Hardly
where
    Self: Clone,
{
}

/// A slice may have this one.
pub trait Later {}
