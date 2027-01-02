//! The saved file: a header, the segments of the image heap and the private
//! stack from the saved stack pointer's 64 KiB block, each at an offset that
//! a view can be mapped from. Runs of 64 KiB blocks that are zero or free are
//! left out and are fresh pages when the file is loaded; other free memory is
//! written as zeros. The file has no holes: Windows reads a sparse file from
//! the disk again for every mapping.

use super::scan::{LibraryWords, Relocations};
use super::{STACK_BOTTOM, STACK_TOP, Saved, Unusable, on_demand, switch};
use crate::region_heap::{self, IMAGE_BASE, SPAN};
use std::cmp::Reverse;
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
    fn VirtualFree(address: *mut c_void, size: usize, kind: u32) -> i32;
}

const PAGE_WRITECOPY: u32 = 0x08;
const FILE_MAP_COPY: u32 = 0x01;
const FILE_MAP_READ: u32 = 0x04;
const MEM_COMMIT: u32 = 0x1000;
const MEM_RESERVE: u32 = 0x2000;
const MEM_RELEASE: u32 = 0x8000;
const PAGE_READWRITE: u32 = 0x04;
const PAGE_GUARD: u32 = 0x100;

/// The granularity of views.
const BLOCK: usize = 64 << 10;
/// What one request writes. Windows takes more than twice as long for the
/// hundreds of megabytes of a large request.
const PIECE: usize = 4 << 20;
static ZEROS: [u8; BLOCK] = [0; BLOCK];
/// The most runs of blank blocks that are left out of the file. Each takes a
/// view of its own for what follows it, so only the largest ones do.
const MAX_GAPS: usize = 48;
const MAGIC: u64 = u64::from_le_bytes(*b"urcheap5");
/// The header's words before the caller's information.
const WORDS: usize = 15;
/// The distance of the lines of memory that the digest covers.
const SAMPLE: usize = 256 << 10;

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
        Some(hash(bytes.len() as u64, &bytes))
    })
}

fn hash(mut hash: u64, bytes: &[u8]) -> u64 {
    let mut add = |word: u64| {
        hash = (hash.rotate_left(5) ^ word).wrapping_mul(0x517c_c1b7_2722_0a95);
    };
    let (words, rest) = bytes.as_chunks::<8>();
    words.iter().for_each(|word| add(u64::from_le_bytes(*word)));
    rest.iter().for_each(|&byte| add(u64::from(byte)));
    hash
}

/// A digest of the header's `tables` and of a line of memory in every
/// [`SAMPLE`] bytes of the `parts`. It finds a file whose contents never
/// reached the disk, or not all of them, before anything in it is used; a
/// digest of all bytes would read what most compiles do not need.
///
/// # Safety
/// `line` may be called for every 64 bytes in the `parts`, which are no smaller.
unsafe fn digest(tables: &[u8], parts: &[(usize, usize)], line: impl Fn(usize) -> [u8; 64]) -> u64 {
    parts
        .iter()
        .flat_map(|&(start, end)| (start..end - 63).step_by(SAMPLE))
        .fold(hash(0, tables), |digest, at| hash(digest, &line(at)))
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

/// Whether the memory from `from` to `to` is zero outside the `unused` runs,
/// which are sorted by address and end after `from`.
fn blank(from: usize, to: usize, unused: &[(usize, usize)]) -> bool {
    let zero = |from: usize, to: usize| {
        // SAFETY: the heap is committed below its top, and only this thread
        // runs.
        from >= to || unsafe { memory(from, to - from) }.iter().all(|&b| b == 0)
    };
    let mut at = from;
    for &(start, len) in unused.iter().take_while(|run| run.0 < to) {
        if !zero(at, start) {
            return false;
        }
        at = start + len;
    }
    zero(at, to)
}

/// The segments of the heap up to `top` that the file holds, as offsets from
/// its base and lengths in whole blocks: all but the largest runs of blank
/// blocks.
fn segments(top: usize, unused: &[(usize, usize)]) -> Vec<(usize, usize)> {
    let end = top.next_multiple_of(BLOCK);
    let mut gaps: Vec<(usize, usize)> = Vec::new();
    let mut run = 0;
    for block in (IMAGE_BASE..end).step_by(BLOCK) {
        while unused.get(run).is_some_and(|r| r.0 + r.1 <= block) {
            run += 1;
        }
        if blank(block, top.min(block + BLOCK), &unused[run..]) {
            match gaps.last_mut() {
                Some(gap) if gap.1 == block => gap.1 += BLOCK,
                _ => gaps.push((block, block + BLOCK)),
            }
        }
    }
    gaps.sort_unstable_by_key(|gap| Reverse(gap.1 - gap.0));
    gaps.truncate(MAX_GAPS);
    gaps.sort_unstable();
    gaps.push((end, end));
    let mut segments = Vec::with_capacity(gaps.len());
    let mut at = IMAGE_BASE;
    for (start, next) in gaps {
        if start > at {
            segments.push((at - IMAGE_BASE, start - at));
        }
        at = next;
    }
    segments
}

/// Writes a part's bytes, with zeros for `unused`, which is sorted by address.
fn write_part(file: &mut File, part: &Part, unused: &[(usize, usize)]) -> std::io::Result<()> {
    file.seek(SeekFrom::Start(part.offset))?;
    let mut at = part.start;
    for &(start, len) in unused
        .iter()
        .filter(|run| run.0 < part.end && run.0 + run.1 > part.start)
    {
        let (start, end) = (start.max(part.start), (start + len).min(part.end));
        write_pieces(file, at, start)?;
        for from in (start..end).step_by(ZEROS.len()) {
            file.write_all(&ZEROS[..ZEROS.len().min(end - from)])?;
        }
        at = end;
    }
    write_pieces(file, at, part.end)
}

/// Writes the memory from `from` to `to`, a part's used pages.
fn write_pieces(file: &mut File, from: usize, to: usize) -> std::io::Result<()> {
    // SAFETY: a part's used pages are committed, and only this thread runs.
    for piece in unsafe { memory(from, to - from) }.chunks(PIECE) {
        file.write_all(piece)?;
    }
    Ok(())
}

/// Saves the range while the guest is suspended at `stack`.
pub(super) fn save(
    path: &Path,
    info: &[u8],
    stack: usize,
    request: usize,
) -> Result<Saved, Unusable> {
    let build = build_id().ok_or(Unusable("the executable cannot be read"))?;
    if region_heap::overflowed() {
        return Err(Unusable("the header does not fit in the heap"));
    }
    let (extent, committed, dirty) = region_heap::save_extent();
    let unused = region_heap::unused_pages();
    let heap_len = extent.top.next_multiple_of(BLOCK) - IMAGE_BASE;
    let stack_low = stack / BLOCK * BLOCK;
    // SAFETY: the guest is suspended and the heap is not used until the words
    // are put back.
    let library =
        unsafe { LibraryWords::clear(&[(IMAGE_BASE, extent.top), (stack, STACK_TOP)], &unused) };
    let relocations = library.relocations().encode();
    let segments = segments(extent.top, &unused);
    let packed: usize = segments.iter().map(|segment| segment.1).sum();
    let header_len =
        (WORDS * 8 + info.len() + relocations.len() + segments.len() * 16).next_multiple_of(BLOCK);
    let mut offset = header_len;
    let mut parts = Vec::with_capacity(segments.len() + 1);
    for &(at, len) in &segments {
        parts.push(Part {
            start: IMAGE_BASE + at,
            end: (IMAGE_BASE + at + len).min(extent.top),
            offset: offset as u64,
        });
        offset += len;
    }
    parts.push(Part {
        start: stack,
        end: STACK_TOP,
        offset: (header_len + packed + (stack - stack_low)) as u64,
    });
    let length = (header_len + packed + (STACK_TOP - stack_low)) as u64;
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
        segments.len() as u64,
        length,
        0,
    ];
    let mut header = Vec::with_capacity(header_len);
    header.extend(words.iter().flat_map(|word| word.to_le_bytes()));
    header.extend_from_slice(info);
    header.extend_from_slice(&relocations);
    let numbers = segments.iter().flat_map(|&(at, len)| [at, len]);
    header.extend(numbers.flat_map(|number| (number as u64).to_le_bytes()));
    let sampled: Vec<_> = parts
        .iter()
        .map(|part| (part.start, part.end.next_multiple_of(BLOCK)))
        .collect();
    // SAFETY: the parts are committed through the blocks they end in, or end
    // at the heap's top, where the line reads nothing.
    let sum = unsafe {
        digest(&header, &sampled, |at| {
            let next = unused.partition_point(|run| run.0 <= at);
            let free = next > 0 && at < unused[next - 1].0 + unused[next - 1].1;
            if free || (extent.top..stack).contains(&at) {
                [0; 64]
            } else {
                (at as *const [u8; 64]).read()
            }
        })
    };
    header[(WORDS - 1) * 8..WORDS * 8].copy_from_slice(&sum.to_le_bytes());
    let written = write(path, &header, &parts, &unused, length);
    region_heap::unsave(committed, dirty);
    drop(library);
    written.map_err(|_| {
        let _ = std::fs::remove_file(path);
        Unusable("the file cannot be written")
    })?;
    Ok(Saved { file_bytes: length })
}

/// Writes the file under its own name, as a build system that keeps outputs
/// in memory knows it. The header is last: a file that was not finished has
/// none and is refused.
fn write(
    path: &Path,
    header: &[u8],
    parts: &[Part],
    unused: &[(usize, usize)],
    length: u64,
) -> std::io::Result<()> {
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(path)?;
    file.set_len(length)?;
    for part in parts {
        write_part(&mut file, part, unused)?;
    }
    file.seek(SeekFrom::Start(0))?;
    file.write_all(header)
}

/// A mapped image, ready to be resumed.
pub(super) struct Image {
    /// The saved stack pointer.
    pub stack: usize,
    /// The lowest committed address of the stack.
    pub limit: usize,
    pub request: usize,
}

/// Views and pages for the gaps between them, which are released again
/// unless kept.
#[derive(Default)]
struct Views {
    views: Vec<usize>,
    gaps: Vec<usize>,
}

impl Drop for Views {
    fn drop(&mut self) {
        for &view in &self.views {
            if view != 0 {
                // SAFETY: the address is a view this value mapped, which
                // nothing refers to.
                unsafe { UnmapViewOfFile(view as *const c_void) };
            }
        }
        for &gap in &self.gaps {
            // SAFETY: the pages are this value's, which nothing refers to.
            unsafe { VirtualFree(gap as *mut c_void, 0, MEM_RELEASE) };
        }
    }
}

/// A saved file whose header has been read.
pub(super) struct Header {
    file: File,
    words: [u64; WORDS],
    pub info: Vec<u8>,
    relocations: Relocations,
    /// The heap's saved segments, in the order the file holds them.
    segments: Vec<(usize, usize)>,
    /// The header's bytes, with zero for the digest.
    tables: Vec<u8>,
}

/// Whether the segments are runs of whole blocks, in order, within `len`.
fn ordered(segments: &[(usize, usize)], len: usize) -> bool {
    let mut end = 0;
    segments.iter().all(|&(at, size)| {
        let fits = at % BLOCK == 0
            && size % BLOCK == 0
            && size != 0
            && at >= end
            && at <= len
            && size <= len - at;
        end = at.wrapping_add(size);
        fits
    })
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
        count,
        length,
        _,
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
        || count > length / BLOCK as u64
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
    let mut table = vec![0; count as usize * 16];
    file.read_exact(&mut table)
        .map_err(|_| Unusable("the file is cut off"))?;
    let segments: Vec<_> = table
        .as_chunks::<16>()
        .0
        .iter()
        .map(|pair| {
            let number = u128::from_le_bytes(*pair);
            (number as u64 as usize, (number >> 64) as usize)
        })
        .collect();
    if !ordered(&segments, words[5] as usize) || !placed(&words) {
        return Err(Unusable("the file is damaged"));
    }
    bytes[(WORDS - 1) * 8..].fill(0);
    Ok(Header {
        file,
        words,
        relocations,
        segments,
        tables: [&bytes[..], &info, &moved, &table].concat(),
        info,
    })
}

/// Whether the heap's end, the stack, the request on it and the seat in the
/// heap lie where a saved file can have them.
fn placed(words: &[u64; WORDS]) -> bool {
    let [_, _, _, _, _, heap_len, stack_low, stack, request, seat, ..] =
        words.map(|word| word as usize);
    let aligned = |at: usize| at.is_multiple_of(align_of::<u64>());
    heap_len.is_multiple_of(BLOCK)
        && (BLOCK..=SPAN - region_heap::STACK_SPAN).contains(&heap_len)
        && stack_low.is_multiple_of(BLOCK)
        && (STACK_BOTTOM + BLOCK..STACK_TOP).contains(&stack_low)
        && aligned(stack)
        && (stack_low..stack_low + BLOCK).contains(&stack)
        && stack + switch::LIMIT_AT < STACK_TOP
        && aligned(request)
        && (stack..STACK_TOP - super::REQUEST_SIZE).contains(&request)
        && aligned(seat)
        // A thread that took no small block has none.
        && (seat == 0
            || (IMAGE_BASE..IMAGE_BASE + heap_len - region_heap::SEAT_SIZE).contains(&seat))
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
            _,
            sum,
        ] = self.words;
        let table_len = self.segments.len() * 16;
        let header_len = (WORDS * 8 + info_len as usize + moved_len as usize + table_len)
            .next_multiple_of(BLOCK) as u64;
        let [heap_len, stack_low, stack] = [heap_len, stack_low, stack].map(|word| word as usize);
        let parts = [(IMAGE_BASE, IMAGE_BASE + heap_len), (stack, STACK_TOP)];
        if !self.relocations.within(&parts) {
            return Err(Unusable("the file is damaged"));
        }
        let map = |access| {
            map(
                &self.file,
                access,
                header_len,
                &self.segments,
                heap_len,
                stack_low,
            )
        };
        let mut views = map(FILE_MAP_READ)?;
        if !on_demand::start(IMAGE_BASE + heap_len) {
            drop(views);
            views = map(FILE_MAP_COPY)?;
        }
        let mut sampled: Vec<_> = self
            .segments
            .iter()
            .map(|&(at, len)| (IMAGE_BASE + at, IMAGE_BASE + at + len))
            .collect();
        sampled.push((stack, STACK_TOP));
        // SAFETY: the parts are the views just mapped, whole blocks or the
        // stack from an address in its first one.
        if sum != unsafe { digest(&self.tables, &sampled, |at| (at as *const [u8; 64]).read()) } {
            return Err(Unusable("the file is damaged"));
        }
        // SAFETY: the words are in the copy-on-write views, which nothing
        // uses yet.
        unsafe { self.relocations.apply() };
        // The rest of the stack's range stays to grow into; Wine gives the
        // new pages the access they were reserved with.
        // SAFETY: reserving free addresses touches no memory.
        let rest = unsafe {
            VirtualAlloc(
                STACK_BOTTOM as *mut c_void,
                stack_low - STACK_BOTTOM,
                MEM_RESERVE,
                PAGE_READWRITE,
            )
        };
        if !rest.is_null() {
            views.gaps.push(rest as usize);
        }
        if rest.is_null() || !commit_guard(stack_low) {
            return Err(Unusable("the stack's range is taken"));
        }
        // SAFETY: the saved heap is mapped at its base through `heap_len`.
        if !unsafe { region_heap::adopt(IMAGE_BASE + heap_len, seat as usize) } {
            return Err(Unusable("the image range is taken"));
        }
        std::mem::forget(views);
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

/// Maps the heap's segments with `access` and the stack copy-on-write at
/// their addresses and commits zero pages between the segments.
fn map(
    file: &File,
    access: u32,
    header_len: u64,
    segments: &[(usize, usize)],
    heap_len: usize,
    stack_low: usize,
) -> Result<Views, Unusable> {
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
    let mut views = Views::default();
    // A build system that shows a process the files of another machine may
    // put a view where it is asked to only if the file has a view already.
    // SAFETY: the system chooses the address of a view that is only read.
    let first = unsafe { MapViewOfFileEx(mapping, FILE_MAP_READ, 0, 0, BLOCK, null_mut()) };
    views.views.push(first as usize);
    let mut offset = header_len;
    let mut parts = Vec::with_capacity(segments.len() + 1);
    for &(at, len) in segments {
        parts.push((IMAGE_BASE + at, offset, len, access));
        offset += len as u64;
    }
    parts.push((stack_low, offset, STACK_TOP - stack_low, FILE_MAP_COPY));
    let mut taken = false;
    for &(address, offset, len, access) in &parts {
        // SAFETY: a view at a fixed address is only made where nothing is.
        let view = unsafe {
            MapViewOfFileEx(
                mapping,
                access,
                (offset >> 32) as u32,
                offset as u32,
                len,
                address as *mut c_void,
            )
        } as usize;
        views.views.push(view);
        taken |= view != address;
    }
    // SAFETY: the views keep the mapping; the handle is used no further.
    unsafe { CloseHandle(mapping) };
    let mut at = 0;
    for &(start, len) in segments.iter().chain([&(heap_len, 0)]) {
        if start > at {
            // SAFETY: new pages are only made where nothing is.
            let gap = unsafe {
                VirtualAlloc(
                    (IMAGE_BASE + at) as *mut c_void,
                    start - at,
                    MEM_RESERVE | MEM_COMMIT,
                    PAGE_READWRITE,
                )
            };
            taken |= gap.is_null();
            if !gap.is_null() {
                views.gaps.push(gap as usize);
            }
        }
        at = start + len;
    }
    if taken {
        return Err(Unusable("the saved addresses are taken"));
    }
    // Read the file in large requests rather than a page fault at a time,
    // which took longer than analyzing the prefix anew. It is only a hint.
    let ranges: Vec<_> = parts.iter().map(|&(at, _, len, _)| [at, len]).collect();
    // SAFETY: the ranges are the views just mapped.
    unsafe { PrefetchVirtualMemory(GetCurrentProcess(), ranges.len(), ranges.as_ptr(), 0) };
    Ok(views)
}
