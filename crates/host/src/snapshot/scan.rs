//! The saved memory points into system libraries, which another process may
//! have at another address and another machine in another version. Only the
//! pointers to the C library's standard streams are in use, and the process
//! that resumes the file puts its own there. The rest is what earlier calls
//! left in memory that is not initialized since. The file holds null for all
//! of them, so that it does not depend on where the libraries are, and so that
//! a use of the rest that should not be fails at once rather than after the
//! next restart.

use super::{IMAGE_BASE, SPAN};
use crate::process_abi::Standard;
use std::ffi::c_void;

#[repr(C)]
#[derive(Default)]
struct Information {
    base: usize,
    allocation_base: usize,
    allocation_protect: u32,
    partition: u32,
    size: usize,
    state: u32,
    protect: u32,
    kind: u32,
    padding: u32,
}

unsafe extern "system" {
    fn VirtualQuery(address: *const c_void, information: *mut Information, size: usize) -> usize;
    fn GetModuleHandleW(name: *const u16) -> *mut c_void;
}

const MEM_COMMIT: u32 = 0x1000;
const MEM_IMAGE: u32 = 0x0100_0000;

const STREAMS: [Standard; 3] = [Standard::Input, Standard::Output, Standard::Error];

/// The words of the saved memory that point at the standard streams.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Relocations {
    /// Each word's address and the number of its stream.
    words: Vec<(usize, usize)>,
}

/// The words of this process's memory that point into libraries. They are
/// null while this value lives.
pub struct LibraryWords {
    /// Each word's address and what it held.
    words: Vec<(usize, usize)>,
}

/// The start and end of each part of the modules other than the executable, by
/// address.
fn modules() -> Vec<(usize, usize)> {
    // SAFETY: a null name asks for the executable's own module.
    let executable = unsafe { GetModuleHandleW(std::ptr::null()) } as usize;
    let mut regions = Vec::with_capacity(1024);
    let mut address = 0x1_0000_usize;
    loop {
        let mut found = Information::default();
        // SAFETY: the query only writes `found`.
        let got = unsafe {
            VirtualQuery(
                address as *const c_void,
                &raw mut found,
                size_of::<Information>(),
            )
        };
        if got == 0 || found.size == 0 {
            return regions;
        }
        let end = found.base + found.size;
        if found.state == MEM_COMMIT
            && found.kind == MEM_IMAGE
            && found.allocation_base != executable
        {
            regions.push((found.base, end));
        }
        address = end;
    }
}

impl LibraryWords {
    /// Clears the words in the `parts`, each from its start to its end, that
    /// point into a library, leaving out the `unused` runs. Any word with such
    /// a value counts: a value that only looks like one is far less likely
    /// than one in 2^40, as libraries lie high in the address space.
    ///
    /// # Safety
    /// The parts are committed memory that nothing else uses while the value
    /// lives.
    pub unsafe fn clear(parts: &[(usize, usize)], unused: &[(usize, usize)]) -> Self {
        let regions = modules();
        let low = regions.first().map_or(usize::MAX, |region| region.0);
        let mut found = Self { words: Vec::new() };
        for &(start, end) in parts {
            let mut at = start;
            let mut runs = unused
                .iter()
                .filter(|run| run.0 >= start && run.0 < end)
                .peekable();
            while at + 8 <= end {
                if let Some(&&(run, len)) = runs.peek()
                    && run <= at
                {
                    at = run + len;
                    runs.next();
                    continue;
                }
                // SAFETY: the caller's contract.
                let value = unsafe { (at as *const usize).read() };
                if value >= low {
                    let next = regions.partition_point(|region| region.0 <= value);
                    let region = next.checked_sub(1).map(|i| regions[i]);
                    if region.is_some_and(|(_, region_end)| value < region_end) {
                        found.words.push((at, value));
                        // SAFETY: the caller's contract.
                        unsafe { (at as *mut usize).write(0) };
                    }
                }
                at += 8;
            }
        }
        found
    }

    /// The words that point at the standard streams.
    pub fn relocations(&self) -> Relocations {
        let streams = STREAMS.map(|stream| stream.file() as usize);
        let words = self.words.iter().filter_map(|&(at, value)| {
            let stream = streams.iter().position(|&stream| stream == value)?;
            Some((at, stream))
        });
        Relocations {
            words: words.collect(),
        }
    }
}

impl Drop for LibraryWords {
    fn drop(&mut self) {
        for &(at, value) in &self.words {
            // SAFETY: `clear`'s contract; the word is one it read there.
            unsafe { (at as *mut usize).write(value) };
        }
    }
}

impl Relocations {
    pub fn encode(&self) -> Vec<u8> {
        let numbers = self.words.iter().flat_map(|&(at, stream)| [at, stream]);
        numbers
            .flat_map(|number| (number as u64).to_le_bytes())
            .collect()
    }

    pub fn decode(bytes: &[u8]) -> Option<Self> {
        let (words, rest) = bytes.as_chunks::<16>();
        let words = words.iter().map(|word| {
            let number = u128::from_le_bytes(*word);
            (number as u64 as usize, (number >> 64) as usize)
        });
        let words: Vec<_> = words.collect();
        let known = words.iter().all(|&(_, stream)| stream < STREAMS.len());
        (rest.is_empty() && known).then_some(Self { words })
    }

    /// Whether every word lies in one of the `parts`.
    pub fn within(&self, parts: &[(usize, usize)]) -> bool {
        self.words.iter().all(|&(at, _)| {
            at % 8 == 0
                && (IMAGE_BASE..IMAGE_BASE + SPAN).contains(&at)
                && parts.iter().any(|&(start, end)| at >= start && at < end)
        })
    }

    /// Points the words at this process's streams.
    ///
    /// # Safety
    /// The words are mapped, writable and used by nothing yet.
    pub unsafe fn apply(&self) {
        let streams = STREAMS.map(|stream| stream.file() as usize);
        for &(at, stream) in &self.words {
            // SAFETY: the caller's contract.
            unsafe { (at as *mut usize).write(streams[stream]) };
        }
    }
}
