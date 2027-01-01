use std::ops::RangeInclusive;
use std::ptr;

/// A slot of a free list. An empty one points to nothing.
pub struct Slot<T: 'static>(*mut T);

/// The address of an empty slot, which lives for the whole program.
pub fn empty<T>() -> &'static *mut T {
    &ptr::null_mut()
}

pub fn width<T>() -> &'static usize {
    &size_of::<T>()
}

impl<T> Slot<T> {
    pub fn new(value: Option<&mut T>) -> Self {
        Slot(value.map_or(*empty(), |value| value as *mut T))
    }

    fn is(&self, other: &'static *mut T) -> bool {
        ptr::eq(self.0, *other)
    }

    pub fn is_empty(&self) -> bool {
        self.is(&ptr::null_mut())
    }

    /// The sizes from `least` on that fit, or all if none is given.
    pub fn fits(&self, least: Option<&'static RangeInclusive<usize>>) -> bool {
        let sizes = least.unwrap_or(&RangeInclusive::new(0, 8));
        !self.is_empty() && sizes.contains(width::<T>())
    }
}
