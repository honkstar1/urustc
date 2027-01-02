//! Writable pages of a loaded heap, made where the process first writes.
//!
//! Windows counts every page of a copy-on-write view against the memory that
//! all processes together may commit, whether or not it is ever copied. A
//! compile writes a third of the heap it loads, so the heap's views are only
//! readable at first, and the access violation of a first write makes the
//! blocks around it copy-on-write.

use crate::region_heap::IMAGE_BASE;
use std::ffi::c_void;
use std::sync::atomic::{AtomicUsize, Ordering};

#[repr(C)]
struct ExceptionRecord {
    code: u32,
    flags: u32,
    inner: *const ExceptionRecord,
    address: *const c_void,
    count: u32,
    parameters: [usize; 15],
}

#[repr(C)]
struct ExceptionPointers {
    record: *const ExceptionRecord,
    context: *const c_void,
}

type Handler = unsafe extern "system" fn(*const ExceptionPointers) -> i32;

unsafe extern "system" {
    fn AddVectoredExceptionHandler(first: u32, handler: Handler) -> *mut c_void;
    fn VirtualProtect(address: *mut c_void, size: usize, protect: u32, old: *mut u32) -> i32;
}

const ACCESS_VIOLATION: u32 = 0xC000_0005;
const WRITE: usize = 1;
const PAGE_READONLY: u32 = 0x02;
const PAGE_WRITECOPY: u32 = 0x08;
const CONTINUE_SEARCH: i32 = 0;
const CONTINUE_EXECUTION: i32 = -1;

/// What the first write to a place makes writable.
const UNIT: usize = 16 << 10;
/// The most that one write of a run from low to high addresses does.
const LONGEST: usize = 1 << 20;

/// The end of the loaded heap, or zero.
static END: AtomicUsize = AtomicUsize::new(0);
/// Where the last opened range ended, and its length.
static NEXT: AtomicUsize = AtomicUsize::new(0);
static LENGTH: AtomicUsize = AtomicUsize::new(0);

/// Makes `len` bytes at `start` copy-on-write if they only could be read.
fn open(start: usize, len: usize) -> bool {
    let mut old = 0;
    // SAFETY: the range lies in the loaded heap, whose pages stay readable
    // and keep their contents; the call fails if it is not within one view.
    let done = unsafe { VirtualProtect(start as *mut c_void, len, PAGE_WRITECOPY, &mut old) };
    done != 0 && old == PAGE_READONLY
}

/// # Safety
/// The system calls this with the record of an exception of this thread.
unsafe extern "system" fn on_exception(pointers: *const ExceptionPointers) -> i32 {
    // SAFETY: the caller's contract.
    let record = unsafe { &*(*pointers).record };
    let [kind, at, ..] = record.parameters;
    let end = END.load(Ordering::Relaxed);
    if record.code != ACCESS_VIOLATION || kind != WRITE || !(IMAGE_BASE..end).contains(&at) {
        return CONTINUE_SEARCH;
    }
    let start = at & !(UNIT - 1);
    let run = start == NEXT.load(Ordering::Relaxed);
    let mut len = UNIT;
    if run {
        len = (2 * LENGTH.load(Ordering::Relaxed))
            .min(LONGEST)
            .min(end - start);
    }
    if !open(start, len) {
        // The longer range left the view.
        if len == UNIT || !open(start, UNIT) {
            return CONTINUE_SEARCH;
        }
        len = UNIT;
    }
    NEXT.store(start + len, Ordering::Relaxed);
    LENGTH.store(len, Ordering::Relaxed);
    CONTINUE_EXECUTION
}

/// Starts to make the views from the image heap's base through `end`
/// writable as they are written. Returns whether that works for them: the
/// heap's header, which every process writes, is writable afterwards.
pub(super) fn start(end: usize) -> bool {
    if !open(IMAGE_BASE, UNIT) {
        return false;
    }
    if END.swap(end, Ordering::Relaxed) == 0 {
        // SAFETY: the handler only changes the protection of pages in the
        // loaded heap and allocates nothing.
        return !unsafe { AddVectoredExceptionHandler(1, on_exception) }.is_null();
    }
    true
}

/// Writes to the start of each page range of a block that the system may
/// write on the program's behalf, which raises no exception.
pub(crate) fn prepare(block: usize, size: usize) {
    let end = END.load(Ordering::Relaxed);
    if block >= end || block < IMAGE_BASE {
        return;
    }
    let last = (block + size).min(end);
    let mut at = block;
    while at < last {
        // SAFETY: the caller owns the block, which nothing else uses.
        unsafe { (at as *mut u8).write_volatile(0) };
        at = (at & !(UNIT - 1)) + UNIT;
    }
}
