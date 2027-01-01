//! Stored pointers as 32-bit offsets, and blocks within their reach.

use std::alloc::Layout;
use std::ffi::c_void;
use std::marker::PhantomData;
use std::num::NonZeroU32;
use std::ptr::NonNull;
use std::sync::atomic::{AtomicU8, AtomicUsize, Ordering};

unsafe extern "system" {
    fn VirtualAlloc(address: *mut c_void, size: usize, kind: u32, protect: u32) -> *mut c_void;
    fn VirtualFree(address: *mut c_void, size: usize, kind: u32) -> i32;
}

const MEM_COMMIT: u32 = 0x1000;
const MEM_RESERVE: u32 = 0x2000;
const MEM_RELEASE: u32 = 0x8000;
const PAGE_READWRITE: u32 = 0x04;
/// The step of the addresses that `VirtualAlloc` reserves at.
const GRANULE: usize = 64 << 10;

/// Where the window starts: the image heap's base.
pub const BASE: usize = 0x5000_0000_0000;
/// The step of the offsets, and the alignment a target needs.
const UNIT: usize = 4;
/// The bytes a stored pointer reaches.
const WINDOW: usize = (u32::MAX as usize + 1) * UNIT;

#[inline(always)]
fn encode(address: usize) -> u32 {
    // One comparison: a misaligned or lower address rotates to a large number.
    let offset = address
        .wrapping_sub(BASE)
        .rotate_right(UNIT.trailing_zeros());
    if offset > u32::MAX as usize {
        unreachable_target(address);
    }
    offset as u32
}

#[cold]
#[inline(never)]
fn unreachable_target(address: usize) -> ! {
    panic!(
        "a stored pointer cannot reach {address:#x}: a target is {UNIT}-byte aligned \
         and at most {} GiB above {BASE:#x}",
        WINDOW >> 30
    );
}

#[inline(always)]
fn decode(word: u32) -> usize {
    let address = BASE + word as usize * UNIT;
    if word == 0 { 0 } else { address }
}

/// A nullable pointer in a record. It is `Copy`, as the pointer is.
#[repr(transparent)]
pub struct StoredPtr<T>(u32, PhantomData<*mut T>);

impl<T> Clone for StoredPtr<T> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for StoredPtr<T> {}

impl<T> StoredPtr<T> {
    pub const NULL: Self = Self(0, PhantomData);

    #[inline(always)]
    pub fn new(target: *const T) -> Self {
        if target.is_null() {
            return Self::NULL;
        }
        Self(encode(target.expose_provenance()), PhantomData)
    }

    /// The pointer, with the provenance that [`StoredPtr::new`] exposed.
    #[inline(always)]
    pub fn get(self) -> *mut T {
        std::ptr::with_exposed_provenance_mut(decode(self.0))
    }

    #[inline(always)]
    pub const fn is_null(self) -> bool {
        self.0 == 0
    }

    /// Whether [`StoredPtr::new`] can hold `target`.
    #[inline(always)]
    pub fn reaches(target: *const T) -> bool {
        target.is_null() || (reaches(target.cast()) && target.addr().is_multiple_of(UNIT))
    }
}

/// [`StoredPtr`] that is never null, with its niche.
#[repr(transparent)]
pub struct StoredNonNull<T>(NonZeroU32, PhantomData<NonNull<T>>);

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
        // SAFETY: only null and `BASE` itself encode as zero. The window starts
        // at a heap's header or at unreserved addresses, neither a target.
        let word = unsafe { NonZeroU32::new_unchecked(encode(target.expose_provenance())) };
        Self(word, PhantomData)
    }

    /// The pointer, with the provenance that
    /// [`StoredNonNull::new_unchecked`] exposed.
    #[inline(always)]
    pub fn as_ptr(self) -> *mut T {
        std::ptr::with_exposed_provenance_mut(BASE + self.0.get() as usize * UNIT)
    }
}

#[inline]
fn reaches(block: *const u8) -> bool {
    block.addr().wrapping_sub(BASE) < WINDOW
}

/// Whether the program's allocator places its blocks within reach, as
/// `urc_host::region_heap` does: untested, yes or no.
static GLOBAL: AtomicU8 = AtomicU8::new(0);

#[inline]
fn global_reaches() -> bool {
    match GLOBAL.load(Ordering::Relaxed) {
        0 => {
            let probe = Box::new(0_u64);
            let near = reaches((&raw const *probe).cast());
            GLOBAL.store(if near { 1 } else { 2 }, Ordering::Relaxed);
            near
        }
        answer => answer == 1,
    }
}

/// A block of `layout` that stored pointers reach, or null: the program
/// allocator's, or else one of its own pages inside the window.
///
/// # Safety
/// `layout` has a size and an alignment of at most [`GRANULE`].
pub(crate) unsafe fn alloc(layout: Layout) -> *mut u8 {
    if global_reaches() {
        // SAFETY: the caller's contract.
        return unsafe { std::alloc::alloc(layout) };
    }
    /// Where the next block of own pages is tried.
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let Some(size) = layout.size().checked_next_multiple_of(GRANULE) else {
        return std::ptr::null_mut();
    };
    // Addresses are tried in turn, so that a released block's are used again
    // only once the window has been gone through.
    for _ in 0..WINDOW / GRANULE {
        let offset = NEXT.fetch_add(size, Ordering::Relaxed) % (WINDOW - GRANULE);
        if offset
            .checked_add(size)
            .is_none_or(|end| end > WINDOW - GRANULE)
        {
            continue;
        }
        let at = (BASE + GRANULE + offset) as *mut c_void;
        // SAFETY: reserving and committing addresses that are free touches no
        // memory of the program; it fails for any that are not.
        let block = unsafe { VirtualAlloc(at, size, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE) };
        if !block.is_null() {
            return block.cast();
        }
    }
    std::ptr::null_mut()
}

/// # Safety
/// `block` is from [`alloc`] of `layout` and no longer in use.
pub(crate) unsafe fn dealloc(block: *mut u8, layout: Layout) {
    if global_reaches() {
        // SAFETY: the caller's contract.
        unsafe { std::alloc::dealloc(block, layout) };
    } else {
        // SAFETY: the block is the whole of one reservation.
        unsafe { VirtualFree(block.cast(), 0, MEM_RELEASE) };
    }
}
