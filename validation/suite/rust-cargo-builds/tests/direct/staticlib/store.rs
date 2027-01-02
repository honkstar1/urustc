//! Compiled twice, to two libraries of one program. Each has its own allocator and counts
//! the blocks that it asked for itself.
use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

struct Counted;

static BLOCKS: AtomicU32 = AtomicU32::new(0);

unsafe impl GlobalAlloc for Counted {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        BLOCKS.fetch_add(1, Relaxed);
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, at: *mut u8, layout: Layout) {
        unsafe { System.dealloc(at, layout) }
    }
}

#[global_allocator]
static COUNTED: Counted = Counted;

fn blocks(count: u32) -> u32 {
    let before = BLOCKS.load(Relaxed);
    for n in 0..count {
        drop(black_box(Box::new(n)));
    }
    BLOCKS.load(Relaxed) - before
}

#[cfg(not(second))]
#[unsafe(no_mangle)]
pub extern "C" fn first_store(count: u32) -> u32 {
    blocks(count)
}

#[cfg(second)]
#[unsafe(no_mangle)]
pub extern "C" fn second_store(count: u32) -> u32 {
    blocks(count)
}
