//! Stored pointers as whole pointers.

use std::marker::PhantomData;
use std::ptr::NonNull;

pub(crate) use std::alloc::{alloc, dealloc};

/// A nullable pointer in a record. It is `Copy`, as the pointer is.
#[repr(transparent)]
pub struct StoredPtr<T>(*mut T, PhantomData<*mut T>);

impl<T> Clone for StoredPtr<T> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for StoredPtr<T> {}

impl<T> StoredPtr<T> {
    pub const NULL: Self = Self(std::ptr::null_mut(), PhantomData);

    #[inline(always)]
    pub fn new(target: *const T) -> Self {
        Self(target.cast_mut(), PhantomData)
    }

    #[inline(always)]
    pub fn get(self) -> *mut T {
        self.0
    }

    #[inline(always)]
    pub const fn is_null(self) -> bool {
        self.0.is_null()
    }

    /// Whether [`StoredPtr::new`] can hold `target`.
    #[inline(always)]
    pub fn reaches(_target: *const T) -> bool {
        true
    }
}

/// [`StoredPtr`] that is never null, with its niche.
#[repr(transparent)]
pub struct StoredNonNull<T>(NonNull<T>);

impl<T> Clone for StoredNonNull<T> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for StoredNonNull<T> {}

impl<T> StoredNonNull<T> {
    /// # Safety
    /// `target` is not null.
    #[inline(always)]
    pub unsafe fn new_unchecked(target: *const T) -> Self {
        // SAFETY: the caller's contract.
        Self(unsafe { NonNull::new_unchecked(target.cast_mut()) })
    }

    #[inline(always)]
    pub fn as_ptr(self) -> *mut T {
        self.0.as_ptr()
    }
}
