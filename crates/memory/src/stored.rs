//! A pointer as a record of a long-lived arena stores it.
//!
//! On 64-bit Windows the compiler's heaps lie at fixed addresses
//! (`urc_host::region_heap`), so a stored pointer is the 32-bit distance from
//! `BASE` in units of four bytes; null is zero. Every target lies in that
//! window: arena blocks come from it in every process (`alloc`). Everywhere
//! else a stored pointer is the pointer.

#[cfg_attr(
    all(windows, target_arch = "x86_64", not(miri)),
    path = "stored/compact.rs"
)]
#[cfg_attr(
    not(all(windows, target_arch = "x86_64", not(miri))),
    path = "stored/wide.rs"
)]
mod imp;

#[cfg(all(windows, target_arch = "x86_64", not(miri)))]
pub use imp::BASE;
pub use imp::{StoredNonNull, StoredPtr};
pub(crate) use imp::{alloc, dealloc};

/// Whether stored pointers are narrower than pointers.
pub const COMPACT: bool = cfg!(all(windows, target_arch = "x86_64", not(miri)));

const _: () = assert!(size_of::<StoredPtr<u64>>() == if COMPACT { 4 } else { size_of::<usize>() });
