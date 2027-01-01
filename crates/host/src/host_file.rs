// SPDX-License-Identifier: Apache-2.0
//! Files by path or descriptor, as the C library has them.
//! The compiler retains refill, retry and diagnostic policy.

use super::process_abi::host_malloc;
pub use super::stdio::Stat as HostStat;
use std::cell::UnsafeCell;
use std::ffi::{c_int, c_void};
use std::fs::File;
use std::mem::MaybeUninit;
use std::ptr::NonNull;
use std::sync::atomic::{AtomicBool, Ordering};

#[cfg(not(windows))]
mod descriptors;
#[cfg(not(windows))]
pub use descriptors::*;
#[cfg(not(windows))]
use descriptors::{EINTR, read_once};
#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::*;
#[cfg(windows)]
use windows::{EINTR, read_once};

/// A regular file by its numbers, open for reading if finding them opened it.
pub struct RegularFile {
    pub device: u64,
    pub inode: u64,
    pub opened: Option<File>,
}

/// The size of a file and when it was written, in seconds and nanoseconds
/// since 1970.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct FileStamp {
    pub size: i64,
    pub written: (i64, i64),
}

/// The stamp of a regular file from its whole record.
fn stamp_of(record: &HostStat) -> Option<FileStamp> {
    (record.mode & 0o170_000 == 0o100_000).then_some(FileStamp {
        size: record.size,
        written: (record.times[2], record.times[3]),
    })
}

/// What a folder is known to hold.
pub enum FolderNames {
    Known(Vec<Box<[u8]>>),
    Missing,
    Unknown,
}

/// Retry only an interrupted filebuf read, preserving every other errno.
#[inline]
fn read_some(file: &File, output: &mut [MaybeUninit<u8>]) -> Result<usize, c_int> {
    loop {
        match read_once(file, output) {
            Err(EINTR) => continue,
            result => return result,
        }
    }
}

/// Replace the valid prefix of an already allocated filebuf with one read.
/// On error its length remains zero. Storage past the read is not touched.
#[inline]
pub fn refill_prefix(file: &File, buffer: &mut Vec<u8>, window: usize) -> Result<(), c_int> {
    buffer.clear();
    let count = read_some(file, &mut buffer.spare_capacity_mut()[..window])?;
    // SAFETY: read_some initialized exactly the first count bytes of the
    // window, and after clear the window starts at the buffer's first byte.
    unsafe { buffer.set_len(count) };
    Ok(())
}

/// Extract until the requested window is full, EOF, or a non-interrupted
/// error. The result lends only the prefix initialized by these reads.
#[inline]
pub fn fill_prefix<'a>(file: &File, output: &'a mut [MaybeUninit<u8>]) -> Result<&'a [u8], c_int> {
    let mut filled = 0;
    while filled < output.len() {
        match read_some(file, &mut output[filled..]) {
            Ok(0) => break,
            Ok(count) => filled += count,
            Err(code) => return Err(code),
        }
    }
    // SAFETY: each read initialized exactly its count at the next unfilled
    // position. No byte after that combined initialized prefix is lent.
    Ok(unsafe { output[..filled].assume_init_ref() })
}

/// Initialize a window for the default streambuf that writes initialized
/// bytes. Host readers that can fill an uninitialized window never call it.
#[inline]
pub fn zeroed_window(output: &mut [MaybeUninit<u8>]) -> &mut [u8] {
    for slot in output.iter_mut() {
        slot.write(0);
    }
    // SAFETY: every element just became an initialized u8, and no other
    // references to this exclusive window live for the duration of the loan.
    unsafe { output.assume_init_mut() }
}

/// Size of the automatic C++ `char chunk[1 << 16]` of a whole-file read loop.
pub const READ_CHUNK_BYTES: usize = 1 << 16;

// A C++ automatic chunk costs only the stack pages the host actually fills.
// Rust probes every page of a frame this large on entry, so the same array
// as a local would touch sixteen pages for a two-kilobyte file. The chunk is
// therefore one process-lifetime block of untouched zero-fill storage, lent to
// one read loop at a time; its bytes are as indeterminate between loans as the
// C++ array is on entry. No allocation is made for it.
struct ReadChunk {
    busy: AtomicBool,
    bytes: UnsafeCell<[MaybeUninit<u8>; READ_CHUNK_BYTES]>,
}
// SAFETY: bytes is reached only by the single caller that currently holds
// busy, which with_read_chunk acquires and releases around each loan.
unsafe impl Sync for ReadChunk {}
static READ_CHUNK: ReadChunk = ReadChunk {
    busy: AtomicBool::new(false),
    bytes: UnsafeCell::new([MaybeUninit::uninit(); READ_CHUNK_BYTES]),
};

/// Lend the read chunk to one synchronous read loop. A loop that starts while
/// another holds the chunk (only concurrent threads can) uses an ordinary
/// automatic array instead, with identical results.
#[inline(always)]
pub fn with_read_chunk<R>(read: impl FnOnce(&mut [MaybeUninit<u8>]) -> R) -> R {
    if READ_CHUNK
        .busy
        .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
        .is_err()
    {
        return with_automatic_read_chunk(read);
    }
    struct Release;
    impl Drop for Release {
        fn drop(&mut self) {
            READ_CHUNK.busy.store(false, Ordering::Release);
        }
    }
    let _release = Release;
    // SAFETY: the successful exchange above makes this call the only holder
    // of busy until _release drops after read returns, so this is the only
    // reference to bytes; MaybeUninit slots need no initialized contents.
    read(unsafe { &mut *READ_CHUNK.bytes.get() })
}

#[cold]
#[inline(never)]
fn with_automatic_read_chunk<R>(read: impl FnOnce(&mut [MaybeUninit<u8>]) -> R) -> R {
    let mut chunk = [const { MaybeUninit::<u8>::uninit() }; READ_CHUNK_BYTES];
    read(&mut chunk)
}

/// One malloc request that remains opaque and is freed once on drop.
pub struct HostMallocBlock(NonNull<c_void>);

impl HostMallocBlock {
    pub fn new(size: usize) -> Option<Self> {
        NonNull::new(host_malloc(size)).map(Self)
    }
}

impl Drop for HostMallocBlock {
    fn drop(&mut self) {
        // SAFETY: the block came from malloc in new, and this sole owner frees
        // it once.
        unsafe { free(self.0.as_ptr()) }
    }
}

// SAFETY: free takes a block of the same C library's malloc, once.
unsafe extern "C" {
    fn free(block: *mut c_void);
}
