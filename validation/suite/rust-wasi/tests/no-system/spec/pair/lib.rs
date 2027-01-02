//! A module that another one imports functions from. Each has its own memory.

use std::alloc::{Layout, alloc};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

static STARTS: AtomicU32 = AtomicU32::new(0);

extern "C" fn start() {
    STARTS.fetch_add(1, Relaxed);
}

/// No host knows that it has to start this module, so its functions see to that themselves.
#[used]
#[unsafe(link_section = ".init_array")]
static START: extern "C" fn() = start;

#[link(wasm_import_module = "wasi_snapshot_preview1")]
unsafe extern "C" {
    fn sched_yield() -> u16;
}

mod again {
    //! The same function of the host, declared once more.
    #[link(wasm_import_module = "wasi_snapshot_preview1")]
    unsafe extern "C" {
        #[link_name = "sched_yield"]
        pub safe fn rest() -> u16;
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn starts() -> u32 {
    STARTS.load(Relaxed)
}

/// A call from inside is no call of the host.
#[unsafe(no_mangle)]
pub extern "C" fn starts_twice() -> u32 {
    let before = starts();
    before * 100 + starts()
}

#[unsafe(export_name = "make room")]
pub extern "C" fn room(size: usize) -> *mut u8 {
    unsafe { alloc(Layout::from_size_align(size, 1).unwrap()) }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn put(at: *mut u8, byte: u8) {
    unsafe { at.write(byte) };
}

/// The sum of `length` bytes at `at`, which are free afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sum(at: *mut u8, length: usize) -> u64 {
    let bytes = unsafe { Vec::from_raw_parts(at, length, length) };
    bytes.iter().map(|&byte| u64::from(byte)).sum()
}

#[unsafe(no_mangle)]
pub extern "C" fn rests() -> bool {
    unsafe { sched_yield() == again::rest() }
}

#[unsafe(no_mangle)]
pub static LIMIT: u32 = 77;
