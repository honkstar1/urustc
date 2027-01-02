//! The compiler's allocator on 64-bit Windows.
//!
//! Every block, of any size, comes from a heap that is one reserved range of
//! addresses, committed in steps of [`STEP`] bytes. There are two heaps, each
//! described by a [`Heap`] header at its own base: the ordinary one, and the
//! image heap at a fixed address, whose contents [`crate::snapshot`] saves
//! and maps again in a later process. [`select`] names the heap that new
//! blocks come from; a block is returned to the heap its address lies in.
//!
//! A block of up to [`SMALL`] bytes has a size class, and each thread has a
//! seat per heap with a free list per class, filled from chunks of the heap;
//! such a block is never merged or split, and taking or returning one takes
//! no lock. A larger block is a run of pages from the heap's free spans,
//! which merge with their neighbours. No block has a header, and memory stays
//! committed once it was, so reusing it faults no page.
//!
//! All of a heap's state lies inside its range, so an image heap mapped
//! again works where it left off.

use crate::snapshot::on_demand;
use std::alloc::{GlobalAlloc, Layout, System};
use std::arch::asm;
use std::ffi::c_void;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicUsize, Ordering};

unsafe extern "system" {
    fn VirtualAlloc(address: *mut c_void, size: usize, kind: u32, protect: u32) -> *mut c_void;
    fn VirtualFree(address: *mut c_void, size: usize, kind: u32) -> i32;
    fn AcquireSRWLockExclusive(lock: *mut usize);
    fn ReleaseSRWLockExclusive(lock: *mut usize);
    fn TlsAlloc() -> u32;
    fn TlsSetValue(index: u32, value: *mut c_void) -> i32;
}

const MEM_COMMIT: u32 = 0x1000;
const MEM_RESERVE: u32 = 0x2000;
const MEM_RELEASE: u32 = 0x8000;
const PAGE_READWRITE: u32 = 0x04;

/// Where the image heap's range starts. A saved heap is only good at the
/// same address. Windows places what asks for no address at random between 0
/// and 3 TiB, and libraries just below 128 TiB.
pub const IMAGE_BASE: usize = 0x5000_0000_0000;
/// The image heap's reserved addresses, its stack included.
pub const SPAN: usize = 8 << 30;
/// Where the ordinary heap starts: right after the image heap, so that 32-bit
/// offsets from [`IMAGE_BASE`] reach it (`urc_memory::stored`). Without these
/// addresses the system's allocator serves the program.
const ORDINARY_BASE: usize = IMAGE_BASE + SPAN;
const ORDINARY_SPAN: usize = 56 << 30;
/// The part at the end of a heap's range that is left for a private stack.
pub const STACK_SPAN: usize = 64 << 20;
/// How much of a range is committed at a time.
const STEP: usize = 16 << 20;

pub(crate) const PAGE: usize = 4096;
/// Blocks' step in the smallest classes and every block's alignment.
const GRAIN: usize = 16;
/// The largest block with a class of its own in steps of [`GRAIN`].
const FINE: usize = 1024;
/// The largest block of a size class.
const SMALL: usize = 32 << 10;
/// Classes 1..=64 step by [`GRAIN`]; each doubling above [`FINE`] has four.
const CLASSES: usize = FINE / GRAIN + 5 * 4 + 1;
/// What a seat takes from the heap at a time.
const CHUNK: usize = 256 << 10;

/// The heaps.
const ORDINARY: usize = 0;
const IMAGE: usize = 1;

/// A heap's header, at its base.
#[repr(C)]
struct Heap {
    /// An `SRWLOCK`, free when zero, which only the system touches.
    lock: usize,
    state: State,
}

/// What a heap's lock protects.
#[repr(C)]
struct State {
    /// The first address no block was taken from and the end of the
    /// committed part.
    top: usize,
    committed: usize,
    /// Memory from here on was never written.
    dirty: usize,
    /// The end of the part blocks come from.
    limit: usize,
    /// The free runs of pages below `top`, by address.
    spans: *mut Span,
    /// The seats of ended threads.
    vacant: *mut Seat,
}

struct Span {
    size: usize,
    next: *mut Span,
}

/// One thread's lists and its chunk.
struct Seat {
    /// Each class's first free block; a free block's first word is the next.
    free: [*mut u8; CLASSES],
    next: usize,
    end: usize,
    /// Whether the chunk's unused part was never written.
    clean: bool,
    vacant: *mut Seat,
}

pub(crate) const SEAT_SIZE: usize = size_of::<Seat>();

static BASES: [AtomicUsize; 2] = [AtomicUsize::new(0), AtomicUsize::new(0)];
/// Where in the thread environment block each heap's seat is kept.
static SEATS: [AtomicUsize; 2] = [AtomicUsize::new(0), AtomicUsize::new(0)];
static SLOTS: [AtomicUsize; 2] = [AtomicUsize::new(0), AtomicUsize::new(0)];
/// The heap new blocks come from.
static CURRENT: AtomicUsize = AtomicUsize::new(ORDINARY);
/// Whether the image heap ran out, so that blocks meant for it came from the
/// ordinary heap and the image cannot be saved.
static OVERFLOWED: AtomicBool = AtomicBool::new(false);
/// Nothing made, being made, made, or no heap: the system's allocator.
static STATE: AtomicU8 = AtomicU8::new(0);
const READY: u8 = 2;
const WITHOUT: u8 = 3;

/// The program's allocator.
pub struct Allocator;

/// A `TlsAlloc` slot's place in the thread environment block, for the 64
/// slots that lie in the block itself.
fn new_slot(heap: usize) -> bool {
    // SAFETY: `TlsAlloc` takes nothing and returns a slot or an error value.
    let slot = unsafe { TlsAlloc() };
    if slot >= 64 {
        return false;
    }
    SLOTS[heap].store(slot as usize, Ordering::Relaxed);
    SEATS[heap].store(0x1480 + 8 * slot as usize, Ordering::Relaxed);
    true
}

/// This thread's seat of `heap`, or null.
#[inline(always)]
fn seat_of(heap: usize) -> *mut Seat {
    let offset = SEATS[heap].load(Ordering::Relaxed);
    let seat: *mut Seat;
    // SAFETY: `offset` is a thread local storage slot of this process inside
    // the thread environment block, which `gs` addresses; reading it changes
    // nothing, not even the last error that `TlsGetValue` would clear.
    unsafe {
        asm!("mov {seat}, gs:[{offset}]", seat = out(reg) seat, offset = in(reg) offset,
             options(nostack, preserves_flags, readonly));
    }
    seat
}

fn set_seat(heap: usize, seat: *mut Seat) {
    let slot = SLOTS[heap].load(Ordering::Relaxed) as u32;
    // SAFETY: the slot was made by `new_slot`.
    unsafe { TlsSetValue(slot, seat.cast()) };
}

/// Reserves a heap's range at `address` and writes
/// its header. The private stack grows into the range's end, and Wine gives
/// the pages it commits for that the access they were reserved with.
fn create(address: usize, span: usize) -> usize {
    // SAFETY: reserving address space touches no memory of the program.
    let base =
        unsafe { VirtualAlloc(address as *mut c_void, span, MEM_RESERVE, PAGE_READWRITE) } as usize;
    if base == 0 {
        return 0;
    }
    // SAFETY: the first step lies in the range just reserved.
    let made = unsafe { VirtualAlloc(base as *mut c_void, STEP, MEM_COMMIT, PAGE_READWRITE) };
    if made.is_null() {
        // SAFETY: nothing uses the range that was just reserved.
        unsafe { VirtualFree(base as *mut c_void, 0, MEM_RELEASE) };
        return 0;
    }
    // SAFETY: the committed part is writable, zeroed and used by nothing
    // else, and begins with room for the header.
    unsafe {
        (base as *mut Heap).write(Heap {
            lock: 0,
            state: State {
                top: base + PAGE,
                committed: base + STEP,
                dirty: base + PAGE,
                limit: base + span - STACK_SPAN,
                spans: null_mut(),
                vacant: null_mut(),
            },
        });
    }
    base
}

/// Makes the ordinary heap, once; whether there is one.
#[cold]
#[inline(never)]
fn start() -> bool {
    loop {
        match STATE.compare_exchange(0, 1, Ordering::Acquire, Ordering::Acquire) {
            Ok(_) => break,
            Err(READY) => return true,
            Err(WITHOUT) => return false,
            Err(_) => std::thread::yield_now(),
        }
    }
    let mut base = 0;
    if new_slot(ORDINARY) && new_slot(IMAGE) {
        base = create(ORDINARY_BASE, ORDINARY_SPAN);
    }
    BASES[ORDINARY].store(base, Ordering::Relaxed);
    let state = if base == 0 { WITHOUT } else { READY };
    STATE.store(state, Ordering::Release);
    state == READY
}

/// Holds a heap's lock.
struct Locked(*mut Heap);

impl Locked {
    /// # Safety
    /// `heap` is a live heap's header.
    unsafe fn new(heap: *mut Heap) -> Self {
        // SAFETY: the header's lock word is an `SRWLOCK`.
        unsafe { AcquireSRWLockExclusive(&raw mut (*heap).lock) };
        Self(heap)
    }

    fn heap(&mut self) -> &mut State {
        // SAFETY: the lock gives this thread the state, which the reference
        // covers without the lock word.
        unsafe { &mut (*self.0).state }
    }

    /// Commits through `end`.
    fn commit(&mut self, end: usize) -> bool {
        let heap = self.heap();
        if end <= heap.committed {
            return true;
        }
        if end > heap.limit {
            return false;
        }
        let from = heap.committed;
        let to = (end - from).next_multiple_of(STEP).min(heap.limit - from) + from;
        // SAFETY: the range is reserved and belongs to this heap.
        let made =
            unsafe { VirtualAlloc(from as *mut c_void, to - from, MEM_COMMIT, PAGE_READWRITE) };
        if made.is_null() {
            return false;
        }
        heap.committed = to;
        true
    }

    /// `size` bytes of whole pages, and whether they are still zero.
    fn take(&mut self, size: usize) -> (usize, bool) {
        let heap = self.heap();
        // The smallest free span that holds the block.
        let mut best: *mut *mut Span = null_mut();
        let mut link = &raw mut heap.spans;
        // SAFETY: the list's spans are free memory of this heap, each with
        // its node at its start, and the lock is held.
        unsafe {
            while !(*link).is_null() {
                let span = *link;
                if (*span).size >= size && (best.is_null() || (*span).size < (**best).size) {
                    best = link;
                    if (*span).size == size {
                        break;
                    }
                }
                link = &raw mut (*span).next;
            }
            if !best.is_null() {
                let span = *best;
                let rest = (*span).size - size;
                if rest == 0 {
                    *best = (*span).next;
                    return (span as usize, false);
                }
                // The block is the span's end, so its node stays in place.
                (*span).size = rest;
                return (span as usize + rest, false);
            }
        }
        let start = heap.top;
        let Some(end) = start.checked_add(size) else {
            return (0, false);
        };
        if !self.commit(end) {
            return (0, false);
        }
        let heap = self.heap();
        let clean = start >= heap.dirty;
        heap.top = end;
        heap.dirty = heap.dirty.max(end);
        (start, clean)
    }

    /// Returns a run of pages, merging it with free neighbours.
    fn give(&mut self, start: usize, size: usize) {
        let heap = self.heap();
        let mut link = &raw mut heap.spans;
        let mut before: *mut *mut Span = null_mut();
        // SAFETY: as in `take`; the returned pages are no longer in use and
        // have room for a node.
        unsafe {
            while !(*link).is_null() && (*link as usize) < start {
                before = link;
                link = &raw mut (**link).next;
            }
            let after = *link;
            let mut node = start as *mut Span;
            node.write(Span { size, next: after });
            if !after.is_null() && start + size == after as usize {
                (*node).size += (*after).size;
                (*node).next = (*after).next;
            }
            *link = node;
            if !before.is_null() {
                let previous = *before;
                if previous as usize + (*previous).size == start {
                    (*previous).size += (*node).size;
                    (*previous).next = (*node).next;
                    node = previous;
                    link = before;
                }
            }
            if node as usize + (*node).size == heap.top {
                heap.top = node as usize;
                *link = (*node).next;
            }
        }
    }

    /// Grows the run at `start` from `old` to `new` bytes where it lies.
    fn extend(&mut self, start: usize, old: usize, new: usize) -> bool {
        let (end, more) = (start + old, new - old);
        if end == self.heap().top {
            let Some(grown) = start.checked_add(new) else {
                return false;
            };
            if !self.commit(grown) {
                return false;
            }
            let heap = self.heap();
            heap.top = grown;
            heap.dirty = heap.dirty.max(grown);
            return true;
        }
        let mut link = &raw mut self.heap().spans;
        // SAFETY: as in `take`.
        unsafe {
            while !(*link).is_null() && (*link as usize) < end {
                link = &raw mut (**link).next;
            }
            let span = *link;
            if span as usize != end || (*span).size < more {
                return false;
            }
            let rest = (*span).size - more;
            let next = (*span).next;
            if rest == 0 {
                *link = next;
            } else {
                let moved = (end + more) as *mut Span;
                moved.write(Span { size: rest, next });
                *link = moved;
            }
        }
        true
    }
}

impl Drop for Locked {
    fn drop(&mut self) {
        // SAFETY: this value holds the lock.
        unsafe { ReleaseSRWLockExclusive(&raw mut (*self.0).lock) };
    }
}

/// The class of a block of `size` bytes, from 1 to [`SMALL`].
#[inline(always)]
fn class(size: usize) -> usize {
    if size <= FINE {
        size.div_ceil(GRAIN)
    } else {
        let top = (size - 1).ilog2() as usize;
        FINE / GRAIN + (top - 10) * 4 + ((size - 1) >> (top - 2)) - 3
    }
}

/// The bytes of a class's blocks.
#[inline(always)]
const fn class_size(class: usize) -> usize {
    if class <= FINE / GRAIN {
        class * GRAIN
    } else {
        let above = class - FINE / GRAIN - 1;
        (5 + above % 4) << (8 + above / 4)
    }
}

/// A new seat, or one an ended thread left, for this thread.
#[cold]
#[inline(never)]
fn take_seat(heap: usize) -> *mut Seat {
    let base = BASES[heap].load(Ordering::Relaxed) as *mut Heap;
    if base.is_null() {
        return null_mut();
    }
    // SAFETY: a made heap's header stays.
    let seat = vacant_seat(&mut unsafe { Locked::new(base) });
    if !seat.is_null() {
        set_seat(heap, seat);
    }
    seat
}

/// Returns a small block for a thread without a seat. It may be a thread that
/// gave its seat back and is ending ([`on_worker`]), so it only borrows one.
///
/// # Safety
/// `block` lies in `heap`, holds `class`'s bytes and is no longer in use.
#[cold]
#[inline(never)]
unsafe fn give_unseated(heap: usize, block: *mut u8, class: usize) {
    let base = BASES[heap].load(Ordering::Relaxed) as *mut Heap;
    // SAFETY: the heap holds a block, so it was made.
    let mut locked = unsafe { Locked::new(base) };
    let seat = vacant_seat(&mut locked);
    if !seat.is_null() {
        // SAFETY: the seat was vacant, so no thread uses it, and the lock is
        // held until it is vacant again; the caller's contract.
        unsafe {
            (*seat).give(block, class);
            (*seat).vacant = locked.heap().vacant;
        }
        locked.heap().vacant = seat;
    }
}

/// A seat that no thread has, or null.
fn vacant_seat(locked: &mut Locked) -> *mut Seat {
    let mut seat = locked.heap().vacant;
    if seat.is_null() {
        let (chunk, _) = locked.take(CHUNK);
        if chunk == 0 {
            return null_mut();
        }
        seat = chunk as *mut Seat;
        // SAFETY: the chunk is writable, aligned to a page, larger than a
        // seat and used by nothing else.
        unsafe {
            seat.write(Seat {
                free: [null_mut(); CLASSES],
                next: chunk + size_of::<Seat>().next_multiple_of(GRAIN),
                end: chunk + CHUNK,
                clean: false,
                vacant: null_mut(),
            });
        }
    } else {
        // SAFETY: a seat in the list is live, and the lock is held.
        locked.heap().vacant = unsafe { (*seat).vacant };
    }
    seat
}

impl Seat {
    /// A block of `class`, and whether it is still zero.
    ///
    /// # Safety
    /// This seat is the calling thread's seat of `heap`.
    #[inline(always)]
    unsafe fn small(&mut self, heap: usize, class: usize) -> (*mut u8, bool) {
        let first = self.free[class];
        if !first.is_null() {
            // SAFETY: a free block's first word is the next free block.
            self.free[class] = unsafe { first.cast::<*mut u8>().read() };
            return (first, false);
        }
        let (block, end) = (self.next, self.next + class_size(class));
        if end <= self.end {
            self.next = end;
            return (block as *mut u8, self.clean);
        }
        // SAFETY: the caller's contract.
        unsafe { self.refill(heap, class) }
    }

    /// # Safety
    /// As [`Seat::small`].
    #[cold]
    #[inline(never)]
    unsafe fn refill(&mut self, heap: usize, class: usize) -> (*mut u8, bool) {
        let base = BASES[heap].load(Ordering::Relaxed) as *mut Heap;
        // SAFETY: a seat belongs to a made heap.
        let (chunk, clean) = unsafe { Locked::new(base) }.take(CHUNK);
        if chunk == 0 {
            return (null_mut(), false);
        }
        if chunk == self.end {
            self.clean &= clean;
        } else {
            // The old chunk's rest becomes free blocks.
            let mut rest = self.end - self.next;
            while rest >= GRAIN {
                let mut fit = if rest <= FINE {
                    rest / GRAIN
                } else {
                    class_below(rest)
                };
                fit = fit.min(CLASSES - 1);
                // SAFETY: the piece lies in the seat's unused part.
                unsafe { self.give(self.next as *mut u8, fit) };
                self.next += class_size(fit);
                rest -= class_size(fit);
            }
            self.next = chunk;
            self.clean = clean;
        }
        self.end = chunk + CHUNK;
        let block = self.next;
        self.next += class_size(class);
        (block as *mut u8, self.clean)
    }

    /// # Safety
    /// `block` holds `class`'s bytes and is no longer in use.
    #[inline(always)]
    unsafe fn give(&mut self, block: *mut u8, class: usize) {
        // SAFETY: the caller's contract; every class holds a word.
        unsafe { block.cast::<*mut u8>().write(self.free[class]) };
        self.free[class] = block;
    }
}

/// The largest class whose blocks fit in `size` bytes above [`FINE`].
fn class_below(size: usize) -> usize {
    let mut fit = class(size.min(SMALL));
    while class_size(fit) > size {
        fit -= 1;
    }
    fit
}

/// The heap `block` lies in.
#[inline(always)]
fn heap_of(block: *const u8) -> Option<usize> {
    let address = block as usize;
    for (heap, span) in [(ORDINARY, ORDINARY_SPAN), (IMAGE, SPAN)] {
        let base = BASES[heap].load(Ordering::Relaxed);
        if base != 0 && address.wrapping_sub(base) < span {
            return Some(heap);
        }
    }
    None
}

/// A block of `size` bytes aligned to [`GRAIN`], and whether it is still
/// zero.
///
/// # Safety
/// The ordinary heap was made, or `size` fails; `size` is not zero.
#[inline(always)]
unsafe fn take(size: usize) -> (*mut u8, bool) {
    let heap = CURRENT.load(Ordering::Relaxed);
    // SAFETY: the caller's contract.
    let block = unsafe { take_from(heap, size) };
    if block.0.is_null() && heap == IMAGE {
        OVERFLOWED.store(true, Ordering::Relaxed);
        CURRENT.store(ORDINARY, Ordering::Relaxed);
        // SAFETY: as above.
        return unsafe { take_from(ORDINARY, size) };
    }
    block
}

/// [`take`] from `heap`.
///
/// # Safety
/// As [`take`].
#[inline(always)]
unsafe fn take_from(heap: usize, size: usize) -> (*mut u8, bool) {
    if size <= SMALL {
        let mut seat = seat_of(heap);
        if seat.is_null() {
            seat = take_seat(heap);
            if seat.is_null() {
                return (null_mut(), false);
            }
        }
        // SAFETY: a seat is live for good and this thread is its only user.
        let block = unsafe { (*seat).small(heap, class(size)) };
        if size > FINE && heap == IMAGE {
            on_demand::prepare(block.0 as usize, size);
        }
        return block;
    }
    let base = BASES[heap].load(Ordering::Relaxed) as *mut Heap;
    if base.is_null() || size > ORDINARY_SPAN {
        return (null_mut(), false);
    }
    // SAFETY: a made heap's header stays.
    let (start, clean) = unsafe { Locked::new(base) }.take(size.next_multiple_of(PAGE));
    if heap == IMAGE {
        on_demand::prepare(start, size);
    }
    (start as *mut u8, clean)
}

/// Returns a block that [`take`] made for `size` bytes.
///
/// # Safety
/// `block` lies in `heap` and is no longer in use.
#[inline(always)]
unsafe fn give(heap: usize, block: *mut u8, size: usize) {
    if size <= SMALL {
        let seat = seat_of(heap);
        // SAFETY: this thread is the seat's only user; caller's contract.
        unsafe {
            if seat.is_null() {
                give_unseated(heap, block, class(size));
            } else {
                (*seat).give(block, class(size));
            }
        }
        return;
    }
    let base = BASES[heap].load(Ordering::Relaxed) as *mut Heap;
    // SAFETY: a made heap's header stays.
    unsafe { Locked::new(base) }.give(block as usize, size.next_multiple_of(PAGE));
}

/// A block of `layout`, and whether it is still zero.
///
/// # Safety
/// `GlobalAlloc::alloc`'s contract.
#[inline(always)]
unsafe fn obtain(layout: Layout) -> (*mut u8, bool) {
    if STATE.load(Ordering::Acquire) != READY && !start() {
        // SAFETY: the caller's contract.
        return (unsafe { System.alloc(layout) }, false);
    }
    if layout.align() <= GRAIN {
        // SAFETY: the heap is made and the size is not zero.
        return unsafe { take(layout.size()) };
    }
    // A wider alignment lies inside a larger block whose address is kept
    // just before it.
    let Some(size) = layout.size().checked_add(layout.align()) else {
        return (null_mut(), false);
    };
    // SAFETY: as above; the aligned address leaves at least a word before it
    // and `layout.size()` bytes after it inside the block.
    unsafe {
        let (block, clean) = take(size);
        if block.is_null() {
            return (block, false);
        }
        let skip = layout.align() - (block as usize & (layout.align() - 1));
        let aligned = block.add(skip);
        aligned.cast::<*mut u8>().sub(1).write(block);
        (aligned, clean)
    }
}

// SAFETY: a block is a block of its class or a run of whole pages of one
// heap, handed out once until it is returned, at least `GRAIN`-aligned and
// as large as asked; wider alignments are cut out of a larger one. Which of
// these a block is follows from its layout, and which heap from its address.
unsafe impl GlobalAlloc for Allocator {
    #[inline]
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: the caller's contract.
        unsafe { obtain(layout).0 }
    }

    #[inline]
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        // SAFETY: the caller's contract; a made block holds `size` bytes.
        unsafe {
            let (block, clean) = obtain(layout);
            if !block.is_null() && !clean {
                block.write_bytes(0, layout.size());
            }
            block
        }
    }

    #[inline]
    unsafe fn dealloc(&self, block: *mut u8, layout: Layout) {
        let Some(heap) = heap_of(block) else {
            // SAFETY: a block outside both heaps is the system's.
            return unsafe { System.dealloc(block, layout) };
        };
        // SAFETY: the caller returns a block of this heap made for `layout`.
        unsafe {
            if layout.align() <= GRAIN {
                give(heap, block, layout.size());
            } else {
                let whole = block.cast::<*mut u8>().sub(1).read();
                give(heap, whole, layout.size() + layout.align());
            }
        }
    }

    unsafe fn realloc(&self, block: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let size = layout.size();
        if let Some(heap) = heap_of(block)
            && layout.align() <= GRAIN
        {
            if size <= SMALL && new_size <= SMALL {
                if class(size) == class(new_size) {
                    return block;
                }
            } else if size > SMALL && new_size > SMALL {
                let (old, new) = (size.next_multiple_of(PAGE), new_size.next_multiple_of(PAGE));
                if new == old {
                    return block;
                }
                let base = BASES[heap].load(Ordering::Relaxed) as *mut Heap;
                // SAFETY: a made heap's header stays.
                let mut locked = unsafe { Locked::new(base) };
                if new < old {
                    locked.give(block as usize + new, old - new);
                    return block;
                }
                if locked.extend(block as usize, old, new) {
                    if heap == IMAGE {
                        on_demand::prepare(block as usize + old, new - old);
                    }
                    return block;
                }
            }
        }
        // SAFETY: `new_size` is a size the caller may ask for at this
        // alignment; the new block and the old hold the copied bytes and do
        // not overlap; the old block is returned once.
        unsafe {
            let moved = self.alloc(Layout::from_size_align_unchecked(new_size, layout.align()));
            if !moved.is_null() {
                std::ptr::copy_nonoverlapping(block, moved, size.min(new_size));
                self.dealloc(block, layout);
            }
            moved
        }
    }
}

/// Runs `work` on a further thread; its seats are another thread's to use
/// once it is done.
pub fn on_worker<R>(work: impl FnOnce() -> R) -> R {
    struct Held;
    impl Drop for Held {
        fn drop(&mut self) {
            for heap in [ORDINARY, IMAGE] {
                let base = BASES[heap].load(Ordering::Relaxed) as *mut Heap;
                if base.is_null() {
                    continue;
                }
                let seat = seat_of(heap);
                if !seat.is_null() {
                    set_seat(heap, null_mut());
                    // SAFETY: this thread held the seat until the line above.
                    let mut locked = unsafe { Locked::new(base) };
                    // SAFETY: as above, and the lock is held.
                    unsafe { (*seat).vacant = locked.heap().vacant };
                    locked.heap().vacant = seat;
                }
            }
        }
    }
    let _held = Held;
    work()
}

/// Whether the image heap ran out ([`take`]).
pub(crate) fn overflowed() -> bool {
    OVERFLOWED.load(Ordering::Relaxed)
}

/// Makes the image heap, if it does not exist, and has new blocks come from
/// it; whether it could be made.
pub(crate) fn select_image() -> bool {
    if STATE.load(Ordering::Acquire) != READY && !start() {
        return false;
    }
    if BASES[IMAGE].load(Ordering::Relaxed) == 0 {
        let base = create(IMAGE_BASE, SPAN);
        if base == 0 {
            return false;
        }
        BASES[IMAGE].store(base, Ordering::Relaxed);
    }
    CURRENT.store(IMAGE, Ordering::Relaxed);
    true
}

/// Has new blocks come from the ordinary heap.
pub(crate) fn select_ordinary() {
    CURRENT.store(ORDINARY, Ordering::Relaxed);
}

/// Whether the program's blocks come from these heaps.
pub(crate) fn is_installed() -> bool {
    let block = Box::new(0_u64);
    heap_of((&raw const *block).cast()).is_some()
}

/// Whether the image heap's range holds nothing of this process yet.
pub(crate) fn image_is_unused() -> bool {
    BASES[IMAGE].load(Ordering::Relaxed) == 0
}

/// What a saved image heap holds besides its memory.
#[derive(Clone, Copy)]
pub(crate) struct Extent {
    /// The seat of the saving thread.
    pub seat: usize,
    /// One past the last byte a block was taken from.
    pub top: usize,
}

/// The image heap's used part, for the thread that saves it. Its committed
/// end is set to `end` until [`Extent`] is restored with [`unsave`].
pub(crate) fn save_extent() -> (Extent, usize, usize) {
    let heap = IMAGE_BASE as *mut Heap;
    // SAFETY: the image heap was made and no other thread uses it.
    let mut locked = unsafe { Locked::new(heap) };
    let header = locked.heap();
    let (top, committed, dirty) = (header.top, header.committed, header.dirty);
    let end = top.next_multiple_of(1 << 16);
    // The mapped file is committed through its end, and nothing beyond the
    // top has been kept.
    header.committed = end;
    header.dirty = end;
    (
        Extent {
            seat: seat_of(IMAGE) as usize,
            top,
        },
        committed,
        dirty,
    )
}

/// Undoes what [`save_extent`] set for the file.
pub(crate) fn unsave(committed: usize, dirty: usize) {
    // SAFETY: as in `save_extent`.
    let mut locked = unsafe { Locked::new(IMAGE_BASE as *mut Heap) };
    let header = locked.heap();
    header.committed = committed;
    header.dirty = dirty;
}

/// The image heap's free runs of pages, without the page that holds each
/// run's node: nothing is read from them again before it is written.
pub(crate) fn unused_pages() -> Vec<(usize, usize)> {
    let mut runs = Vec::new();
    // SAFETY: the image heap was made; the lock keeps its list still.
    let mut locked = unsafe { Locked::new(IMAGE_BASE as *mut Heap) };
    let mut span = locked.heap().spans;
    while !span.is_null() {
        // SAFETY: a span in the list holds its node.
        let Span { size, next } = unsafe { span.read() };
        if size > PAGE {
            runs.push((span as usize + PAGE, size - PAGE));
        }
        span = next;
    }
    runs
}

/// Takes over an image heap mapped at [`IMAGE_BASE`], whose header and used
/// part are there: reserves the rest of its range, gives the calling thread
/// `seat` and has new blocks come from it.
///
/// # Safety
/// A saved image heap is mapped at [`IMAGE_BASE`] through `mapped_end`,
/// the extent it was saved with.
pub(crate) unsafe fn adopt(mapped_end: usize, seat: usize) -> bool {
    if STATE.load(Ordering::Acquire) != READY && !start() {
        return false;
    }
    let limit = IMAGE_BASE + SPAN - STACK_SPAN;
    // SAFETY: reserving the free rest of the range touches no memory.
    let rest = unsafe {
        VirtualAlloc(
            mapped_end as *mut c_void,
            limit - mapped_end,
            MEM_RESERVE,
            PAGE_READWRITE,
        )
    };
    if rest.is_null() {
        return false;
    }
    BASES[IMAGE].store(IMAGE_BASE, Ordering::Relaxed);
    set_seat(IMAGE, seat as *mut Seat);
    CURRENT.store(IMAGE, Ordering::Relaxed);
    true
}

#[cfg(test)]
mod tests {
    use super::{CLASSES, SMALL, class, class_size, heap_of};
    use std::alloc::{GlobalAlloc, Layout, alloc, alloc_zeroed, dealloc, realloc};

    /// The crate's tests run on these heaps.
    #[global_allocator]
    static HEAP: super::Allocator = super::Allocator;

    #[test]
    fn classes_hold_their_sizes() {
        for size in 1..=SMALL {
            let class = class(size);
            assert!(class < CLASSES && class_size(class) >= size, "{size}");
            assert!(class_size(class - 1) < size, "{size}");
        }
    }

    #[test]
    fn blocks_keep_their_bytes_through_growth_and_reuse() {
        let mut blocks: Vec<(Vec<u8>, u8)> = Vec::new();
        let mut random = 0x9e37_79b9_7f4a_7c15_u64;
        for round in 0..20_000_u32 {
            random ^= random << 13;
            random ^= random >> 7;
            random ^= random << 17;
            let size = match random % 100 {
                0..70 => random as usize % 200,
                70..90 => random as usize % 40_000,
                _ => random as usize % 600_000,
            };
            let tag = round as u8;
            if blocks.len() > 200 || random % 5 == 0 && !blocks.is_empty() {
                let at = random as usize % blocks.len();
                let (bytes, kept) = blocks.swap_remove(at);
                assert!(bytes.iter().all(|&b| b == kept));
            } else if random % 5 == 1 && !blocks.is_empty() {
                let at = random as usize % blocks.len();
                let (bytes, kept) = &mut blocks[at];
                assert!(bytes.iter().all(|b| b == kept));
                bytes.resize(size, *kept);
                bytes.shrink_to_fit();
            } else {
                blocks.push((vec![tag; size], tag));
            }
        }
        for (bytes, kept) in blocks {
            assert!(bytes.iter().all(|&b| b == kept));
            assert!(bytes.is_empty() || heap_of(bytes.as_ptr()).is_some());
        }
    }

    #[test]
    fn zeroed_and_aligned_blocks() {
        for align in [1, 16, 32, 64, 4096, 1 << 16] {
            for size in [1, 40, 5000, 40_000, 1 << 20] {
                let layout = Layout::from_size_align(size, align).unwrap();
                // SAFETY: the layout has a size; each block is used within
                // it and returned with it.
                unsafe {
                    let first = alloc(layout);
                    assert!(!first.is_null() && first as usize % align == 0);
                    first.write_bytes(0xa5, size);
                    dealloc(first, layout);
                    let again = alloc_zeroed(layout);
                    assert!(again as usize % align == 0);
                    assert!((0..size).all(|i| again.add(i).read() == 0));
                    let grown = realloc(again, layout, size * 3);
                    assert!(grown as usize % align == 0);
                    assert!((0..size).all(|i| grown.add(i).read() == 0));
                    dealloc(grown, Layout::from_size_align(size * 3, align).unwrap());
                }
            }
        }
    }

    #[test]
    fn threads_allocate_and_free_each_others_blocks() {
        let mut passed: Vec<Vec<Box<[u64; 5]>>> = Vec::new();
        std::thread::scope(|scope| {
            let workers: Vec<_> = (0..8)
                .map(|worker| {
                    scope.spawn(move || {
                        super::on_worker(|| {
                            let mut kept = Vec::new();
                            for i in 0..20_000_u64 {
                                kept.push(Box::new([worker + i; 5]));
                                let large = vec![worker as u8; 40_000 + i as usize % 9000];
                                assert!(large.iter().all(|&b| b == worker as u8));
                            }
                            kept
                        })
                    })
                })
                .collect();
            for worker in workers {
                passed.push(worker.join().unwrap());
            }
        });
        for (worker, boxes) in passed.into_iter().enumerate() {
            for (i, value) in boxes.into_iter().enumerate() {
                assert_eq!(*value, [(worker + i) as u64; 5]);
            }
        }
    }

    #[test]
    fn an_ending_thread_keeps_no_seat() {
        use super::{ORDINARY, seat_of};
        let block = Box::new(1_u64);
        std::thread::spawn(move || {
            super::on_worker(|| drop(vec![0_u8; 100]));
            assert!(seat_of(ORDINARY).is_null());
            // What the thread still frees goes to a seat it does not keep.
            drop(block);
            assert!(seat_of(ORDINARY).is_null());
        })
        .join()
        .unwrap();
    }

    #[test]
    fn an_allocation_too_large_fails() {
        let layout = Layout::from_size_align(1 << 42, 8).unwrap();
        // SAFETY: the layout has a size.
        assert!(unsafe { super::Allocator.alloc(layout) }.is_null());
    }
}
