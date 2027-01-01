//! The saved memory points into system libraries, such as at the C library's
//! streams. Windows loads those at another address after a restart, so the
//! file lists these pointers and the process that resumes it moves them.

use super::{IMAGE_BASE, SPAN, Unusable};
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
    fn GetModuleFileNameW(module: *mut c_void, name: *mut u16, size: u32) -> u32;
    fn LoadLibraryW(name: *const u16) -> *mut c_void;
}

const MEM_COMMIT: u32 = 0x1000;
const MEM_IMAGE: u32 = 0x0100_0000;

/// A library that the saved memory points into.
#[derive(Debug, PartialEq, Eq)]
struct Module {
    path: Vec<u16>,
    base: usize,
    /// When it was linked and how large it is.
    version: u64,
}

/// The words of the saved memory that point into libraries.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Relocations {
    modules: Vec<Module>,
    /// Each word's address and the index of the module it points into.
    words: Vec<(usize, usize)>,
}

/// The link time and size of the module loaded at `base`.
///
/// # Safety
/// `base` is a loaded module's.
unsafe fn version(base: usize) -> u64 {
    // SAFETY: the caller's contract; a module starts with its PE headers,
    // which hold the offset of the signature, the time after it and the size
    // in the optional header.
    unsafe {
        let headers = base + (base as *const u32).byte_add(0x3c).read_unaligned() as usize;
        let time = (headers as *const u32).byte_add(8).read_unaligned();
        let size = (headers as *const u32).byte_add(0x50).read_unaligned();
        u64::from(time) << 32 | u64::from(size)
    }
}

/// The modules other than the executable, by address.
fn modules() -> Vec<(usize, usize, usize)> {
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
            regions.push((found.base, end, found.allocation_base));
        }
        address = end;
    }
}

impl Relocations {
    /// The words in the `parts`, each from its start to its end, that point
    /// into a library, leaving out the `unused` runs. Any word with such a
    /// value counts: a value that only looks like one is far less likely than
    /// one in 2^40, as libraries lie high in the address space.
    ///
    /// # Safety
    /// The parts are committed memory that nothing writes meanwhile.
    pub unsafe fn of(parts: &[(usize, usize)], unused: &[(usize, usize)]) -> Self {
        let regions = modules();
        let low = regions.first().map_or(usize::MAX, |region| region.0);
        let mut found = Self::default();
        let mut bases = Vec::new();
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
                    if let Some(&(_, region_end, base)) = next.checked_sub(1).map(|i| &regions[i])
                        && value < region_end
                    {
                        let index = bases.iter().position(|&b| b == base).unwrap_or_else(|| {
                            bases.push(base);
                            bases.len() - 1
                        });
                        found.words.push((at, index));
                    }
                }
                at += 8;
            }
        }
        for base in bases {
            let mut path = vec![0_u16; 1 << 12];
            // SAFETY: `base` is a loaded module's; the name is written within
            // the buffer.
            let (len, version) = unsafe {
                let size = path.len() as u32;
                let len = GetModuleFileNameW(base as *mut c_void, path.as_mut_ptr(), size);
                (len, version(base))
            };
            path.truncate(len as usize);
            found.modules.push(Module {
                path,
                base,
                version,
            });
        }
        found
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        let number = |out: &mut Vec<u8>, value: u64| out.extend_from_slice(&value.to_le_bytes());
        number(&mut out, self.modules.len() as u64);
        for module in &self.modules {
            number(&mut out, module.base as u64);
            number(&mut out, module.version);
            number(&mut out, module.path.len() as u64);
            out.extend(module.path.iter().flat_map(|unit| unit.to_le_bytes()));
        }
        number(&mut out, self.words.len() as u64);
        for &(at, module) in &self.words {
            number(&mut out, at as u64);
            number(&mut out, module as u64);
        }
        out
    }

    pub fn decode(mut bytes: &[u8]) -> Option<Self> {
        fn number(bytes: &mut &[u8]) -> Option<usize> {
            let (word, rest) = bytes.split_first_chunk()?;
            *bytes = rest;
            usize::try_from(u64::from_le_bytes(*word)).ok()
        }
        let mut found = Self::default();
        for _ in 0..number(&mut bytes)? {
            let base = number(&mut bytes)?;
            let version = number(&mut bytes)? as u64;
            let len = number(&mut bytes)?;
            let (path, rest) = bytes.split_at_checked(len.checked_mul(2)?)?;
            bytes = rest;
            let path = path
                .as_chunks::<2>()
                .0
                .iter()
                .map(|&b| u16::from_le_bytes(b));
            found.modules.push(Module {
                path: path.collect(),
                base,
                version,
            });
        }
        for _ in 0..number(&mut bytes)? {
            let at = number(&mut bytes)?;
            let module = number(&mut bytes)?;
            if module >= found.modules.len() {
                return None;
            }
            found.words.push((at, module));
        }
        bytes.is_empty().then_some(found)
    }

    /// How far each module has moved in this process, which loads it if it
    /// must.
    pub fn deltas(&self) -> Result<Vec<usize>, Unusable> {
        let delta = |module: &Module| {
            let mut path = module.path.clone();
            path.push(0);
            // SAFETY: the name is terminated; the module is one the creating
            // process had loaded from this place.
            let base = unsafe { LoadLibraryW(path.as_ptr()) } as usize;
            // SAFETY: a loaded module's handle is its base.
            if base == 0 || unsafe { version(base) } != module.version {
                return Err(Unusable("a system library changed"));
            }
            Ok(base.wrapping_sub(module.base))
        };
        self.modules.iter().map(delta).collect()
    }

    /// Whether every word lies in one of the `parts`.
    pub fn within(&self, parts: &[(usize, usize)]) -> bool {
        self.words.iter().all(|&(at, _)| {
            at % 8 == 0
                && (IMAGE_BASE..IMAGE_BASE + SPAN).contains(&at)
                && parts.iter().any(|&(start, end)| at >= start && at < end)
        })
    }

    /// Moves the words by what [`Self::deltas`] found.
    ///
    /// # Safety
    /// The words are mapped, writable and used by nothing yet.
    pub unsafe fn apply(&self, deltas: &[usize]) {
        for &(at, module) in &self.words {
            if deltas[module] != 0 {
                // SAFETY: the caller's contract.
                unsafe {
                    let word = at as *mut usize;
                    word.write(word.read().wrapping_add(deltas[module]));
                }
            }
        }
    }
}
