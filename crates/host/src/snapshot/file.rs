//! The saved file: a header, the image heap from its base and the private
//! stack from the saved stack pointer's 64 KiB block, each at an offset that
//! a view can be mapped from. Blocks of zeros are holes.

use super::scan::Relocations;
use super::{STACK_BOTTOM, STACK_TOP, Saved, Unusable, switch};
use crate::region_heap::{self, IMAGE_BASE, SPAN};
use std::ffi::c_void;
use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::os::windows::io::AsRawHandle;
use std::path::Path;
use std::ptr::null_mut;
use std::sync::OnceLock;

unsafe extern "system" {
    fn GetModuleHandleW(name: *const u16) -> *mut c_void;
    fn CreateFileMappingW(
        file: *mut c_void,
        security: *mut c_void,
        protect: u32,
        size_high: u32,
        size_low: u32,
        name: *const u16,
    ) -> *mut c_void;
    fn MapViewOfFileEx(
        mapping: *mut c_void,
        access: u32,
        offset_high: u32,
        offset_low: u32,
        bytes: usize,
        address: *mut c_void,
    ) -> *mut c_void;
    fn UnmapViewOfFile(address: *const c_void) -> i32;
    fn GetCurrentProcess() -> *mut c_void;
    fn PrefetchVirtualMemory(
        process: *mut c_void,
        count: usize,
        ranges: *const [usize; 2],
        flags: u32,
    ) -> i32;
    fn CloseHandle(handle: *mut c_void) -> i32;
    fn VirtualAlloc(address: *mut c_void, size: usize, kind: u32, protect: u32) -> *mut c_void;
    fn DeviceIoControl(
        device: *mut c_void,
        code: u32,
        input: *const c_void,
        input_size: u32,
        output: *mut c_void,
        output_size: u32,
        returned: *mut u32,
        overlapped: *mut c_void,
    ) -> i32;
}

const PAGE_WRITECOPY: u32 = 0x08;
const FILE_MAP_COPY: u32 = 0x01;
const MEM_COMMIT: u32 = 0x1000;
const MEM_RESERVE: u32 = 0x2000;
const PAGE_NOACCESS: u32 = 0x01;
const PAGE_READWRITE: u32 = 0x04;
const PAGE_GUARD: u32 = 0x100;
const FSCTL_SET_SPARSE: u32 = 0x0009_00c4;

/// The granularity of views and of the file's holes.
const BLOCK: usize = 64 << 10;
const MAGIC: u64 = u64::from_le_bytes(*b"urcheap1");
/// The header's words before the caller's information.
const WORDS: usize = 13;

/// The address the executable is loaded at.
fn executable_base() -> usize {
    // SAFETY: a null name asks for the executable's own module.
    unsafe { GetModuleHandleW(std::ptr::null()) as usize }
}

/// A digest of the executable's file.
fn build_id() -> Option<u64> {
    static ID: OnceLock<Option<u64>> = OnceLock::new();
    *ID.get_or_init(|| {
        let bytes = std::fs::read(std::env::current_exe().ok()?).ok()?;
        let mut hash = bytes.len() as u64;
        let (words, rest) = bytes.as_chunks::<8>();
        for word in words {
            hash = (hash.rotate_left(5) ^ u64::from_le_bytes(*word))
                .wrapping_mul(0x517c_c1b7_2722_0a95);
        }
        for &byte in rest {
            hash = (hash.rotate_left(5) ^ u64::from(byte)).wrapping_mul(0x517c_c1b7_2722_0a95);
        }
        Some(hash)
    })
}

/// # Safety
/// `len` bytes at `address` are committed and nothing writes them meanwhile.
unsafe fn memory<'a>(address: usize, len: usize) -> &'a [u8] {
    // SAFETY: the caller's contract.
    unsafe { std::slice::from_raw_parts(address as *const u8, len) }
}

/// A part of the range to write: its addresses and its place in the file.
struct Part {
    start: usize,
    end: usize,
    offset: u64,
}

/// Writes a part's bytes, leaving holes for zero blocks and for `unused`,
/// which is sorted by address; the bytes written.
fn write_part(file: &mut File, part: &Part, unused: &[(usize, usize)]) -> std::io::Result<u64> {
    let mut written = 0;
    let mut at = part.start;
    let mut runs = unused
        .iter()
        .filter(|run| run.0 >= part.start && run.0 < part.end);
    let mut run = runs.next();
    let mut put = |file: &mut File, from: usize, to: usize| -> std::io::Result<()> {
        if from < to {
            file.seek(SeekFrom::Start(part.offset + (from - part.start) as u64))?;
            // SAFETY: the part's used pages are committed, and only this
            // thread runs.
            file.write_all(unsafe { memory(from, to - from) })?;
            written += (to - from) as u64;
        }
        Ok(())
    };
    // Bytes from `from` on are to be written.
    let mut from = at;
    while at < part.end {
        if let Some(&(start, len)) = run
            && start <= at
        {
            put(file, from, at)?;
            at = (start + len).min(part.end);
            from = at;
            run = runs.next();
            continue;
        }
        let stop = run.map_or(part.end, |run| run.0).min(part.end);
        let next = (at + 1).next_multiple_of(BLOCK).min(stop);
        // SAFETY: as above.
        if unsafe { memory(at, next - at) }.iter().all(|&b| b == 0) {
            put(file, from, at)?;
            from = next;
        }
        at = next;
    }
    put(file, from, at)?;
    Ok(written)
}

/// Saves the range while the guest is suspended at `stack`.
pub(super) fn save(
    path: &Path,
    info: &[u8],
    stack: usize,
    request: usize,
) -> Result<Saved, Unusable> {
    let build = build_id().ok_or(Unusable("the executable cannot be read"))?;
    let (extent, committed, dirty) = region_heap::save_extent();
    let unused = region_heap::unused_pages();
    let heap_len = extent.top.next_multiple_of(BLOCK) - IMAGE_BASE;
    let stack_low = stack / BLOCK * BLOCK;
    // SAFETY: the guest is suspended and the heap is not used from here.
    let relocations =
        unsafe { Relocations::of(&[(IMAGE_BASE, extent.top), (stack, STACK_TOP)], &unused) }
            .encode();
    let header_len = (WORDS * 8 + info.len() + relocations.len()).next_multiple_of(BLOCK);
    let parts = [
        Part {
            start: IMAGE_BASE,
            end: extent.top,
            offset: header_len as u64,
        },
        Part {
            start: stack,
            end: STACK_TOP,
            offset: (header_len + heap_len + (stack - stack_low)) as u64,
        },
    ];
    let length = (header_len + heap_len + (STACK_TOP - stack_low)) as u64;
    let words: [u64; WORDS] = [
        MAGIC,
        build,
        executable_base() as u64,
        IMAGE_BASE as u64,
        SPAN as u64,
        heap_len as u64,
        stack_low as u64,
        stack as u64,
        request as u64,
        extent.seat as u64,
        info.len() as u64,
        relocations.len() as u64,
        length,
    ];
    let mut header = Vec::with_capacity(header_len);
    header.extend(words.iter().flat_map(|word| word.to_le_bytes()));
    header.extend_from_slice(info);
    header.extend_from_slice(&relocations);
    let mut name = path.as_os_str().to_owned();
    name.push(format!(".{}.tmp", std::process::id()));
    let temporary = Path::new(&name);
    let written = write(temporary, &header, &parts, &unused, length)
        .and_then(|written| std::fs::rename(temporary, path).map(|()| written));
    region_heap::unsave(committed, dirty);
    let written_bytes = written.map_err(|_| {
        let _ = std::fs::remove_file(temporary);
        Unusable("the file cannot be written")
    })?;
    Ok(Saved {
        file_bytes: length,
        written_bytes,
    })
}

fn write(
    path: &Path,
    header: &[u8],
    parts: &[Part],
    unused: &[(usize, usize)],
    length: u64,
) -> std::io::Result<u64> {
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(path)?;
    let mut returned = 0;
    // SAFETY: the handle is the open file's; the control code takes no
    // buffers. A file system without holes refuses, and zeros are written.
    unsafe {
        DeviceIoControl(
            file.as_raw_handle(),
            FSCTL_SET_SPARSE,
            std::ptr::null(),
            0,
            null_mut(),
            0,
            &raw mut returned,
            null_mut(),
        );
    }
    file.write_all(header)?;
    let mut written = header.len() as u64;
    for part in parts {
        written += write_part(&mut file, part, unused)?;
    }
    file.set_len(length)?;
    Ok(written)
}

/// A mapped image, ready to be resumed.
pub(super) struct Image {
    /// The saved stack pointer.
    pub stack: usize,
    /// The lowest committed address of the stack.
    pub limit: usize,
    pub request: usize,
}

/// Views that are unmapped again unless kept.
struct Views([usize; 2]);

impl Drop for Views {
    fn drop(&mut self) {
        for view in self.0 {
            if view != 0 {
                // SAFETY: the address is a view this value mapped, which
                // nothing refers to.
                unsafe { UnmapViewOfFile(view as *const c_void) };
            }
        }
    }
}

/// A saved file whose header has been read.
pub(super) struct Header {
    file: File,
    words: [u64; WORDS],
    pub info: Vec<u8>,
    relocations: Relocations,
}

/// Reads the header of the file at `path`, if this executable saved it.
pub(super) fn open(path: &Path) -> Result<Header, Unusable> {
    let mut file = File::open(path).map_err(|_| Unusable("no saved file"))?;
    let mut bytes = [0_u8; WORDS * 8];
    file.read_exact(&mut bytes)
        .map_err(|_| Unusable("the file is cut off"))?;
    let mut words = [0_u64; WORDS];
    for (word, bytes) in words.iter_mut().zip(bytes.as_chunks::<8>().0) {
        *word = u64::from_le_bytes(*bytes);
    }
    let [
        magic,
        build,
        executable,
        base,
        span,
        ..,
        info_len,
        moved_len,
        length,
    ] = words;
    if magic != MAGIC {
        return Err(Unusable("not a saved file of this version"));
    }
    if Some(build) != build_id() {
        return Err(Unusable("saved by another executable"));
    }
    if executable != executable_base() as u64 {
        return Err(Unusable("the executable is loaded at another address"));
    }
    if base != IMAGE_BASE as u64 || span != SPAN as u64 {
        return Err(Unusable("saved for another range"));
    }
    if file.metadata().map(|m| m.len()).ok() != Some(length)
        || info_len > length
        || moved_len > length
    {
        return Err(Unusable("the file is cut off"));
    }
    let mut info = vec![0; info_len as usize];
    file.read_exact(&mut info)
        .map_err(|_| Unusable("the file is cut off"))?;
    let mut moved = vec![0; moved_len as usize];
    file.read_exact(&mut moved)
        .map_err(|_| Unusable("the file is cut off"))?;
    let relocations = Relocations::decode(&moved).ok_or(Unusable("the file is damaged"))?;
    Ok(Header {
        file,
        words,
        info,
        relocations,
    })
}

impl Header {
    /// Maps the file over the image range.
    pub fn load(&self) -> Result<Image, Unusable> {
        if !region_heap::image_is_unused() {
            return Err(Unusable("the image range is already in use"));
        }
        let [
            ..,
            heap_len,
            stack_low,
            stack,
            request,
            seat,
            info_len,
            moved_len,
            _,
        ] = self.words;
        let header_len =
            (WORDS * 8 + info_len as usize + moved_len as usize).next_multiple_of(BLOCK) as u64;
        let [heap_len, stack_low, stack] = [heap_len, stack_low, stack].map(|word| word as usize);
        let parts = [(IMAGE_BASE, IMAGE_BASE + heap_len), (stack, STACK_TOP)];
        if !self.relocations.within(&parts) {
            return Err(Unusable("the file is damaged"));
        }
        let deltas = self.relocations.deltas()?;
        let views = map(&self.file, header_len, heap_len, stack_low)?;
        // SAFETY: the words are in the copy-on-write views, which nothing
        // uses yet.
        unsafe { self.relocations.apply(&deltas) };
        // The rest of the stack's range stays to grow into.
        // SAFETY: reserving free addresses touches no memory.
        let rest = unsafe {
            VirtualAlloc(
                STACK_BOTTOM as *mut c_void,
                stack_low - STACK_BOTTOM,
                MEM_RESERVE,
                PAGE_NOACCESS,
            )
        };
        if rest.is_null() || !commit_guard(stack_low) {
            return Err(Unusable("the stack's range is taken"));
        }
        // SAFETY: the saved heap is mapped at its base through `heap_len`.
        if !unsafe { region_heap::adopt(IMAGE_BASE + heap_len, seat as usize) } {
            return Err(Unusable("the image range is taken"));
        }
        std::mem::forget(views);
        debug_assert!(stack + switch::LIMIT_AT < STACK_TOP);
        Ok(Image {
            stack,
            limit: stack_low,
            request: request as usize,
        })
    }
}

/// Puts the guard page below the mapped stack.
fn commit_guard(limit: usize) -> bool {
    if limit <= STACK_BOTTOM + region_heap::PAGE {
        return false;
    }
    let page = (limit - region_heap::PAGE) as *mut c_void;
    // SAFETY: the page lies in the range reserved for the stack.
    !unsafe {
        VirtualAlloc(
            page,
            region_heap::PAGE,
            MEM_COMMIT,
            PAGE_READWRITE | PAGE_GUARD,
        )
    }
    .is_null()
}

/// Maps the heap and the stack copy-on-write at their addresses.
fn map(file: &File, header_len: u64, heap_len: usize, stack_low: usize) -> Result<Views, Unusable> {
    // SAFETY: the handle is the open file's; the mapping takes its size.
    let mapping = unsafe {
        CreateFileMappingW(
            file.as_raw_handle(),
            null_mut(),
            PAGE_WRITECOPY,
            0,
            0,
            std::ptr::null(),
        )
    };
    if mapping.is_null() {
        return Err(Unusable("the file cannot be mapped"));
    }
    let mut views = Views([0; 2]);
    let parts = [
        (IMAGE_BASE, header_len, heap_len),
        (
            stack_low,
            header_len + heap_len as u64,
            STACK_TOP - stack_low,
        ),
    ];
    for (view, (address, offset, len)) in views.0.iter_mut().zip(parts) {
        // SAFETY: a view at a fixed address is only made where nothing is.
        *view = unsafe {
            MapViewOfFileEx(
                mapping,
                FILE_MAP_COPY,
                (offset >> 32) as u32,
                offset as u32,
                len,
                address as *mut c_void,
            )
        } as usize;
    }
    // SAFETY: the views keep the mapping; the handle is used no further.
    unsafe { CloseHandle(mapping) };
    if views.0.contains(&0) {
        return Err(Unusable("the saved addresses are taken"));
    }
    // Read the file in large requests rather than a page fault at a time,
    // which took longer than analyzing the prefix anew. It is only a hint.
    let ranges = parts.map(|(address, _, len)| [address, len]);
    // SAFETY: both ranges are the views just mapped.
    unsafe { PrefetchVirtualMemory(GetCurrentProcess(), ranges.len(), ranges.as_ptr(), 0) };
    Ok(views)
}
