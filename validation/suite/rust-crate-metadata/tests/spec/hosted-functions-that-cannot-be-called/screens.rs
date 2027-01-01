//! Functions without parameters, as a macro may write them for any type: the
//! where-clauses of some can never hold.

/// Copies what it borrows, if that can be copied.
pub struct Borrowed<'a, T>(pub &'a T);

pub trait Copies<T> {
    fn copied(&self) -> T;
}

impl<T: Clone> Copies<T> for Borrowed<'_, T> {
    fn copied(&self) -> T {
        self.0.clone()
    }
}

pub trait FromShared: Sized {
    fn from_shared(shared: &Self) -> Self;
    fn kind() -> &'static str {
        "shared"
    }
}

/// Not `Clone`.
pub struct Screen {
    pub width: u32,
}

impl FromShared for Screen
where
    for<'a> Borrowed<'a, Self>: Copies<Self>,
{
    fn from_shared(shared: &Self) -> Self {
        Borrowed(shared).copied()
    }
}

impl Screen
where
    for<'a> Borrowed<'a, Self>: Copies<Self>,
{
    pub fn twice(&self) -> [Self; 2] {
        [Borrowed(self).copied(), Borrowed(self).copied()]
    }
}

pub fn widths(screen: &Screen) -> [u32; 2]
where
    for<'a> Borrowed<'a, Screen>: Copies<Screen>,
{
    screen.twice().map(|screen| screen.width)
}

/// The same for a type that is `Clone`.
#[derive(Clone)]
pub struct Point {
    pub x: u32,
}

impl FromShared for Point
where
    for<'a> Borrowed<'a, Self>: Copies<Self>,
{
    fn from_shared(shared: &Self) -> Self {
        Borrowed(shared).copied()
    }
}

/// An object of a trait with such a method.
pub trait Show {
    fn show(&self) -> u32;
    fn show_copy(&self) -> u32
    where
        for<'a> Borrowed<'a, Self>: Copies<Self>,
        Self: Sized;
}

impl Show for Screen {
    fn show(&self) -> u32 {
        self.width
    }
    fn show_copy(&self) -> u32
    where
        for<'a> Borrowed<'a, Self>: Copies<Self>,
    {
        Borrowed(self).copied().width
    }
}
