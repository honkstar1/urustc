//! A slice of one of two element types, with a tag that says which.

use super::*;

const EITHER_SLICE_EMPTY: u8 = 0;
const EITHER_SLICE_LEFT: u8 = 1;
const EITHER_SLICE_RIGHT: u8 = 2;

/// Compact 16-byte `#[repr(C)]` tagged either-slice draft (`Empty` / `&'id [A]` / `&'id [B]`).
///
/// Erases directly into [`EitherSlice<A, B>`] inside a monotonic `'id` arena
/// via [`crate::arena_h::EraseInArena`].
#[repr(C)]
pub struct EitherSliceDraft<'id, A, B> {
    data: *const (),
    len: u32,
    tag: u8,
    _pad: [u8; 3],
    _borrow: PhantomData<(&'id [A], &'id [B])>,
}

impl<A, B> Clone for EitherSliceDraft<'_, A, B> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}
impl<A, B> Copy for EitherSliceDraft<'_, A, B> {}

impl<A, B> Default for EitherSliceDraft<'_, A, B> {
    #[inline(always)]
    fn default() -> Self {
        Self::empty()
    }
}

impl<A, B> Zeroed for EitherSliceDraft<'_, A, B> {
    const ZEROED: Self = Self::empty();
}

impl<A, B> CppDefault for EitherSliceDraft<'_, A, B> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl<'id, A, B> EitherSliceDraft<'id, A, B> {
    #[inline(always)]
    pub const fn empty() -> Self {
        Self {
            data: std::ptr::null(),
            len: 0,
            tag: EITHER_SLICE_EMPTY,
            _pad: [0; 3],
            _borrow: PhantomData,
        }
    }

    #[inline(always)]
    pub fn from_left(slice: &'id [A]) -> Self {
        let len = crate::node::expect_u32_len(slice.len());
        Self {
            data: if len == 0 {
                std::ptr::null()
            } else {
                slice.as_ptr().cast()
            },
            len,
            tag: EITHER_SLICE_LEFT,
            _pad: [0; 3],
            _borrow: PhantomData,
        }
    }

    #[inline(always)]
    pub fn from_right(slice: &'id [B]) -> Self {
        let len = crate::node::expect_u32_len(slice.len());
        Self {
            data: if len == 0 {
                std::ptr::null()
            } else {
                slice.as_ptr().cast()
            },
            len,
            tag: EITHER_SLICE_RIGHT,
            _pad: [0; 3],
            _borrow: PhantomData,
        }
    }

    #[inline(always)]
    pub const fn len(&self) -> u32 {
        self.len
    }

    #[inline(always)]
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    #[inline(always)]
    pub fn as_left(&self) -> Option<&'id [A]> {
        if self.tag != EITHER_SLICE_LEFT {
            return None;
        }
        if self.len == 0 {
            return Some(&[]);
        }
        // SAFETY: `EITHER_SLICE_LEFT` with `len > 0` was constructed by
        // `from_left` from a live `&'id [A]` of length `len`.
        Some(unsafe { std::slice::from_raw_parts(self.data.cast::<A>(), self.len as usize) })
    }

    #[inline(always)]
    pub(crate) const fn into_raw_parts(self) -> (*const (), u32, u8) {
        (self.data, self.len, self.tag)
    }

    #[inline(always)]
    pub fn as_right(&self) -> Option<&'id [B]> {
        if self.tag != EITHER_SLICE_RIGHT {
            return None;
        }
        if self.len == 0 {
            return Some(&[]);
        }
        // SAFETY: `EITHER_SLICE_RIGHT` with `len > 0` was constructed by
        // `from_right` from a live `&'id [B]` of length `len`.
        Some(unsafe { std::slice::from_raw_parts(self.data.cast::<B>(), self.len as usize) })
    }
}

/// Lifetime-erased, non-`Copy`, interior-mutable twin of [`EitherSliceDraft`]
/// stored directly inside a monotonic `'id` arena.
///
/// Invariant in `A` and `B`: the setters store through a shared projection
/// to this field, so a covariant marker would let the projection name the
/// field at a supertype and store elements the declared type reads back too
/// long.
///
/// ```
/// use urc_memory::arena_slice::{EitherSlice, EitherSliceDraft};
/// use urc_memory::node::DraftVal;
/// struct Rec<'a> {
///     e: EitherSlice<&'a u64, ()>,
/// }
/// let x = 3u64;
/// let elems: [&u64; 1] = [&x];
/// let mut draft = DraftVal::new(Rec { e: EitherSlice::empty() });
/// draft.set_either_slice(|r| &r.e, EitherSliceDraft::from_left(&elems));
/// assert_eq!(*draft.e.as_left().unwrap()[0], 3);
/// ```
///
/// A field declared with `'static` elements no longer accepts shorter ones
/// (S-I-A4):
///
/// ```compile_fail,E0597
/// use urc_memory::arena_slice::{EitherSlice, EitherSliceDraft};
/// use urc_memory::node::DraftVal;
/// struct Rec {
///     e: EitherSlice<&'static u64, ()>,
/// }
/// let leaked: &'static u64 = {
///     let short = Box::new(0xfee1_u64);
///     let elems: [&u64; 1] = [&*short];
///     let mut draft = DraftVal::new(Rec { e: EitherSlice::empty() });
///     draft.set_either_slice(|r| &r.e, EitherSliceDraft::from_left(&elems));
///     draft.e.as_left().unwrap()[0]
/// };
/// println!("{leaked}");
/// ```
#[repr(C)]
pub struct EitherSlice<A, B> {
    data: Cell<*const ()>,
    len: Cell<u32>,
    tag: Cell<u8>,
    _pad: [u8; 3],
    _types: PhantomData<(*mut A, *mut B)>,
}

impl<A, B> Default for EitherSlice<A, B> {
    #[inline(always)]
    fn default() -> Self {
        Self::empty()
    }
}

impl<A, B> Zeroed for EitherSlice<A, B> {
    const ZEROED: Self = Self::empty();
}

impl<A, B> CppDefault for EitherSlice<A, B> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl<A, B> EitherSlice<A, B> {
    #[inline(always)]
    pub const fn empty() -> Self {
        Self {
            data: Cell::new(std::ptr::null()),
            len: Cell::new(0),
            tag: Cell::new(EITHER_SLICE_EMPTY),
            _pad: [0; 3],
            _types: PhantomData,
        }
    }

    #[inline(always)]
    pub fn clear(&self) {
        self.data.set(std::ptr::null());
        self.len.set(0);
        self.tag.set(EITHER_SLICE_EMPTY);
    }

    /// # Safety
    /// `(data, len, tag)` must come from an [`EitherSliceDraft`] whose target
    /// slice lives at least as long as this stationary holder can be read.
    #[inline(always)]
    pub(crate) unsafe fn set_raw(&self, data: *const (), len: u32, tag: u8) {
        self.data.set(data);
        self.len.set(len);
        self.tag.set(tag);
    }

    /// # Safety
    /// Same contract as [`Self::set_raw`], constructing an `EitherSlice` value
    /// for placement inside a branded draft or arena record.
    #[inline(always)]
    pub(crate) const unsafe fn from_raw(data: *const (), len: u32, tag: u8) -> Self {
        Self {
            data: Cell::new(data),
            len: Cell::new(len),
            tag: Cell::new(tag),
            _pad: [0; 3],
            _types: PhantomData,
        }
    }

    #[inline(always)]
    pub fn to_draft(&self) -> EitherSliceDraft<'_, A, B> {
        EitherSliceDraft {
            data: self.data.get(),
            len: self.len.get(),
            tag: self.tag.get(),
            _pad: self._pad,
            _borrow: PhantomData,
        }
    }

    #[inline(always)]
    pub fn len(&self) -> u32 {
        self.len.get()
    }

    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.len.get() == 0
    }

    #[inline(always)]
    pub fn as_left(&self) -> Option<&[A]> {
        self.to_draft().as_left()
    }

    #[inline(always)]
    pub fn as_right(&self) -> Option<&[B]> {
        self.to_draft().as_right()
    }
}

// SAFETY: `EitherSliceDraft<'id, A, B>` and `EitherSlice<A, B>` have identical
// 16-byte `#[repr(C)]` layout, `EitherSlice` has no drop glue and is `!Copy`
// with private fields, and every accessor binds borrows to `&self`.
unsafe impl<'id, A: 'id, B: 'id> crate::arena_h::EraseInArena<'id> for EitherSliceDraft<'id, A, B> {
    type Stored = EitherSlice<A, B>;
}

const _: () = {
    assert!(
        size_of::<EitherSliceDraft<'static, u32, u64>>() == crate::host_layout(12, 16)
            && align_of::<EitherSliceDraft<'static, u32, u64>>() == size_of::<usize>()
    );
    assert!(
        size_of::<EitherSlice<u32, u64>>() == crate::host_layout(12, 16)
            && align_of::<EitherSlice<u32, u64>>() == size_of::<usize>()
    );
};
