//! Saving a computation with its memory, and continuing it in a later
//! process.
//!
//! [`run`] calls a function on a private stack, with every new block taken
//! from the image heap of [`crate::region_heap`]: both lie in one range at a
//! fixed address. [`Guest::checkpoint`] switches off that stack and writes the
//! used part of the range to a file. [`Snapshot::resume`], in a process of the same
//! executable, maps the file at the same addresses, to be copied where it is
//! written (`on_demand`), and switches onto the saved stack, where the
//! checkpoint returns a second time.
//!
//! The file holds only what is in the range. Whoever checkpoints sees to it
//! that no other thread runs, that no thread local or static holds state that
//! is needed later, and that nothing in the range points into the process's
//! other memory. Pointers into system libraries are moved along with them.
//! A saved file is trusted: resuming it runs what it says.

mod file;
pub(crate) mod on_demand;
mod scan;
mod switch;

use crate::region_heap::{self, IMAGE_BASE, SPAN, STACK_SPAN};
use std::ffi::c_void;
use std::marker::PhantomData;
use std::path::Path;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicPtr, AtomicUsize, Ordering};

unsafe extern "system" {
    fn VirtualAlloc(address: *mut c_void, size: usize, kind: u32, protect: u32) -> *mut c_void;
}

const MEM_COMMIT: u32 = 0x1000;
const PAGE_READWRITE: u32 = 0x04;
const PAGE_GUARD: u32 = 0x100;

const STACK_TOP: usize = IMAGE_BASE + SPAN;
const STACK_BOTTOM: usize = STACK_TOP - STACK_SPAN;
/// What is committed of a new private stack; the system commits the rest as
/// the stack grows into its guard page.
const FIRST_STACK: usize = 64 << 10;

/// Why no snapshot was made or used. The caller then does the work anew.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unusable(pub &'static str);

impl std::fmt::Display for Unusable {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(self.0)
    }
}

/// What a checkpoint wrote.
#[derive(Debug)]
pub struct Saved {
    /// The file's length.
    pub file_bytes: u64,
}

/// How a checkpoint returns.
pub enum Resume {
    /// In the process that called it: the file was written, or why not.
    Saved(Result<Saved, Unusable>),
    /// In a process that resumed the file, with what [`resume`] was given.
    Restored(Vec<u8>),
}

/// The function on the private stack. It stays on the thread whose stack that
/// is.
pub struct Guest {
    _stack: PhantomData<*mut ()>,
}

/// What the guest asks of the host, on the guest's stack.
struct Request {
    path: *const Path,
    info: *const [u8],
    reply: Option<Reply>,
}

const REQUEST_SIZE: usize = size_of::<Request>();

enum Reply {
    Saved(Result<Saved, Unusable>),
    Restored(*const [u8]),
}

static HOST_STACK: AtomicUsize = AtomicUsize::new(0);
static GUEST_STACK: AtomicUsize = AtomicUsize::new(0);
static REQUEST: AtomicPtr<Request> = AtomicPtr::new(null_mut());
/// The guest's exit status, once it has returned.
static STATUS: AtomicI32 = AtomicI32::new(0);
static RETURNED: AtomicBool = AtomicBool::new(false);
static RUNNING: AtomicBool = AtomicBool::new(false);

impl Guest {
    /// Writes the computation as it is here to `path`, with `info` for who
    /// opens it to read, and continues; a later [`Snapshot::resume`] continues
    /// here too.
    pub fn checkpoint(&mut self, path: &Path, info: &[u8]) -> Resume {
        let mut request = Request {
            path: &raw const *path,
            info: &raw const *info,
            reply: None,
        };
        REQUEST.store(&raw mut request, Ordering::Relaxed);
        // SAFETY: the host's stack is suspended in `serve`, which resumes
        // this one.
        unsafe {
            switch::urc_region_switch(GUEST_STACK.as_ptr(), HOST_STACK.load(Ordering::Relaxed));
        }
        match request.reply.take() {
            Some(Reply::Saved(saved)) => Resume::Saved(saved),
            // SAFETY: the resuming process keeps its input until this stack
            // suspends or returns, and the copy is made before either.
            Some(Reply::Restored(input)) => Resume::Restored(unsafe { (&*input).to_vec() }),
            None => Resume::Saved(Err(Unusable("the host did not answer"))),
        }
    }
}

/// [`Guest::checkpoint`] from anywhere on the private stack.
pub fn checkpoint(path: &Path, info: &[u8]) -> Resume {
    let here = 0_u8;
    let at = (&raw const here) as usize;
    if !RUNNING.load(Ordering::Relaxed) || !(STACK_BOTTOM..STACK_TOP).contains(&at) {
        return Resume::Saved(Err(Unusable("not on the private stack")));
    }
    Guest {
        _stack: PhantomData,
    }
    .checkpoint(path, info)
}

/// The guest's first frame.
///
/// # Safety
/// `work` points to a `Some` function, and the host is suspended.
unsafe extern "win64" fn enter<F: FnOnce(&mut Guest) -> i32>(work: *mut c_void) -> ! {
    // SAFETY: the caller's contract; the function moves to this stack.
    let work = unsafe { (*work.cast::<Option<F>>()).take() };
    if let Some(work) = work {
        STATUS.store(
            work(&mut Guest {
                _stack: PhantomData,
            }),
            Ordering::Relaxed,
        );
    }
    RETURNED.store(true, Ordering::Relaxed);
    let mut finished = 0;
    // SAFETY: the host's stack is suspended in `serve`; this one is never
    // resumed.
    unsafe {
        switch::urc_region_switch(&raw mut finished, HOST_STACK.load(Ordering::Relaxed));
    }
    std::process::abort()
}

/// Runs the guest until it returns, writing a file for each checkpoint.
///
/// # Safety
/// `GUEST_STACK` is a suspended stack inside the image range.
unsafe fn serve(mut resume_at: usize) -> i32 {
    RETURNED.store(false, Ordering::Relaxed);
    loop {
        region_heap::select_image();
        // SAFETY: the guest's stack is suspended, by `prepare`, by its last
        // switch here or by the file it came from.
        unsafe { switch::urc_region_switch(HOST_STACK.as_ptr(), resume_at) };
        region_heap::select_ordinary();
        if RETURNED.load(Ordering::Relaxed) {
            return STATUS.load(Ordering::Relaxed);
        }
        resume_at = GUEST_STACK.load(Ordering::Relaxed);
        let request = REQUEST.load(Ordering::Relaxed);
        // SAFETY: the suspended guest keeps its request, path and info until
        // it is resumed.
        unsafe {
            let (path, info) = (&*(*request).path, &*(*request).info);
            let saved = file::save(path, info, resume_at, request as usize);
            (*request).reply = Some(Reply::Saved(saved));
        }
    }
}

/// Commits the top of a new private stack and the guard page below it.
fn commit_stack(limit: usize) -> bool {
    // SAFETY: both pages ranges lie in the range reserved for the stack.
    unsafe {
        let guard = (limit - region_heap::PAGE) as *mut c_void;
        !VirtualAlloc(
            guard,
            region_heap::PAGE,
            MEM_COMMIT,
            PAGE_READWRITE | PAGE_GUARD,
        )
        .is_null()
            && (limit == STACK_TOP
                || !VirtualAlloc(
                    limit as *mut c_void,
                    STACK_TOP - limit,
                    MEM_COMMIT,
                    PAGE_READWRITE,
                )
                .is_null())
    }
}

/// Holds the one guest's place.
struct Running;

impl Running {
    fn new() -> Result<Self, Unusable> {
        if !region_heap::is_installed() {
            return Err(Unusable(
                "the region allocator is not the program's allocator",
            ));
        }
        if RUNNING.swap(true, Ordering::Acquire) {
            return Err(Unusable("a computation already runs on the private stack"));
        }
        Ok(Self)
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        RUNNING.store(false, Ordering::Release);
    }
}

/// Runs `work` where [`Guest::checkpoint`] can save it; its result. An error
/// means that `work` was not run.
///
/// What `work` captures and every block it allocated before this call stay
/// outside the saved range, so a function that will checkpoint captures only
/// values and references into the executable.
pub fn run<F>(work: F) -> Result<i32, Unusable>
where
    F: FnOnce(&mut Guest) -> i32 + 'static,
{
    let _running = Running::new()?;
    if !region_heap::select_image() {
        return Err(Unusable("the image range is taken"));
    }
    region_heap::select_ordinary();
    let limit = STACK_TOP - FIRST_STACK;
    if !commit_stack(limit) {
        return Err(Unusable("no memory for the private stack"));
    }
    // The function goes to the top of the private stack, so that what its
    // first frames leave there is the same address in every process.
    const { assert!(size_of::<Option<F>>() <= FIRST_STACK / 2 && align_of::<Option<F>>() <= 16) };
    let start = (STACK_TOP - size_of::<Option<F>>()) / 16 * 16;
    let kept = start as *mut Option<F>;
    // SAFETY: the stack's top is committed and unused, with room for the
    // function and the first frame below it; `enter` does not return and
    // takes the function, which nothing else uses.
    unsafe {
        kept.write(Some(work));
        let stack = switch::prepare(
            start,
            STACK_TOP,
            limit,
            STACK_BOTTOM,
            enter::<F>,
            kept.cast(),
        );
        Ok(serve(stack))
    }
}

/// A saved computation.
pub struct Snapshot(file::Header);

impl Snapshot {
    /// Opens the file at `path` if this executable saved it.
    pub fn open(path: &Path) -> Result<Self, Unusable> {
        file::open(path).map(Self)
    }

    /// What its checkpoint was given.
    pub fn info(&self) -> &[u8] {
        &self.0.info
    }

    /// Continues the computation, whose checkpoint returns
    /// [`Resume::Restored`] with a copy of `input`; its result. An error means
    /// that nothing of it ran.
    pub fn resume(self, input: &[u8]) -> Result<i32, Unusable> {
        let _running = Running::new()?;
        let image = self.0.load()?;
        let request = image.request as *mut Request;
        REQUEST.store(request, Ordering::Relaxed);
        // SAFETY: `load` mapped the saved stack, which holds the request at
        // this address; the saved stack is suspended in `checkpoint`.
        unsafe {
            (&raw mut (*request).reply).write(Some(Reply::Restored(&raw const *input)));
            ((image.stack + switch::LIMIT_AT) as *mut usize).write(image.limit);
            Ok(serve(image.stack))
        }
    }
}

#[cfg(test)]
mod tests;
