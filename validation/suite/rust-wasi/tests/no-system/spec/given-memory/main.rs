//! Linked with `--import-memory`: its memory is that of another module, which has used it.

use std::hint::black_box;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

#[repr(C)]
struct Part {
    at: *const u8,
    length: usize,
}

#[link(wasm_import_module = "wasi_snapshot_preview1")]
unsafe extern "C" {
    fn fd_write(file: u32, parts: *const Part, count: usize, written: *mut usize) -> u16;
}

// Nobody says that the host has it. `--allow-undefined` takes that for granted.
unsafe extern "C" {
    safe fn full(at: usize) -> u8;
}

unsafe extern "C" {
    static __heap_base: u8;
    static __data_end: u8;
}

static EMPTY: [AtomicU32; 10_000] = [const { AtomicU32::new(0) }; 10_000];
static ODD: [AtomicU32; 3] = [AtomicU32::new(0), AtomicU32::new(5), AtomicU32::new(0)];
static NOTHING: AtomicU32 = AtomicU32::new(0);

fn sum(numbers: &[AtomicU32]) -> u64 {
    let numbers = black_box(numbers).iter();
    numbers.map(|number| u64::from(number.load(Relaxed))).sum()
}

#[unsafe(no_mangle)]
extern "C" fn _start() {
    let sums = [sum(&EMPTY), sum(&ODD), sum(std::slice::from_ref(&NOTHING))];
    let pages = core::arch::wasm32::memory_size::<0>();
    let (end, heap) = (&raw const __data_end as usize, &raw const __heap_base as usize);
    let last = EMPTY.as_ptr_range().end as usize;
    let placed = last <= end && end <= heap && heap <= pages << 16 && heap % 16 == 0;
    // The data of this module lies where the other one's was.
    let text = format!("{sums:?} {pages} {placed} {}\n", full(299_999));
    let part = Part {
        at: text.as_ptr(),
        length: text.len(),
    };
    unsafe { fd_write(1, &part, 1, &mut 0) };
}

fn main() {}
