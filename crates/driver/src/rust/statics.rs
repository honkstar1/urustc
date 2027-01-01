//! Where a macro crate's host keeps what its macros can remember.
//!
//! Macros may keep a count or a table in statics, and rustc runs all those
//! of a crate in one process, in order. Another process can run some of them
//! at the same time only if they remember nothing. To tell, the compilation
//! compares the bytes of the host's statics before and after. Those of the
//! standard library do not count: it numbers its handles and threads there.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::ops::Range;
use std::path::Path;

use urc_frontend_rust::compile::symbol_prefix;

use super::hosted::CORE;
use super::libraries::HOSTED;

/// More bytes than this are not compared after each macro.
const MOST: u64 = 4096;

const WRITABLE: u64 = 2;
const LOAD: u64 = 1;
const EACH_THREAD: u64 = 7;
const READ_ONLY_LATER: u64 = 0x6474_e552;
const SYMBOLS: u64 = 2;
const DYNAMIC: u64 = 6;
const THREAD_LOCAL: u8 = 6;
const NEEDED: u64 = 1;

/// The libraries of the C library, which a macro may use. What another
/// shared library remembers is not seen.
const SYSTEM: [&str; 9] = [
    "ld-linux",
    "libc.",
    "libc.musl",
    "libdl.",
    "libgcc_s.",
    "libm.",
    "libpthread.",
    "librt.",
    "libutil.",
];

/// The host's own static that each thread has, whose address it knows.
const MARK: &str = "$s$4_4d41524b$";

/// Where a program has writable bytes that are not the standard library's.
pub struct Statics {
    /// Counted from its first byte in memory.
    pub shared: Vec<Range<u64>>,
    /// Those that each thread has, and where [`MARK`] is among them.
    pub local: Vec<Range<u64>>,
    pub mark: u64,
}

/// The statics of the Linux program `host`. There is no answer if it uses
/// another shared library or has no list of its symbols.
pub fn of(host: &Path) -> Option<Statics> {
    Program::open(host)?.statics()
}

/// A little-endian ELF file of 64 bits.
struct Program {
    file: File,
    header: Vec<u8>,
    sections: Vec<u8>,
}

/// `size` bytes of `bytes` at `at` as a number.
fn number(bytes: &[u8], at: usize, size: usize) -> Option<u64> {
    let mut word = [0; 8];
    word[..size].copy_from_slice(bytes.get(at..at.checked_add(size)?)?);
    Some(u64::from_le_bytes(word))
}

/// The text at `at` up to its zero.
fn text(bytes: &[u8], at: u64) -> Option<&str> {
    let rest = bytes.get(usize::try_from(at).ok()?..)?;
    let end = rest.iter().position(|&byte| byte == 0)?;
    std::str::from_utf8(&rest[..end]).ok()
}

/// Whether `symbol` is of a crate of the standard library: after the name of
/// the crate it has that of its build.
fn is_library(symbol: &str) -> bool {
    let named = symbol
        .split_once('$')
        .map(|(all, rest)| (all, rest.split_once('$')));
    let Some((all, Some((_, build)))) = named else {
        return false;
    };
    [HOSTED, CORE].iter().any(|known| {
        let known = symbol_prefix("", known);
        let mut known = known.splitn(3, '$');
        known.next() == Some(all) && known.nth(1).is_some_and(|known| build.starts_with(known))
    })
}

/// `ranges` without `taken`.
fn without(ranges: Vec<Range<u64>>, taken: &Range<u64>) -> Vec<Range<u64>> {
    let parts = ranges.into_iter().flat_map(|range| {
        let before = range.start..range.end.min(taken.start);
        let after = range.start.max(taken.end)..range.end;
        [before, after]
    });
    parts.filter(|part| part.start < part.end).collect()
}

impl Program {
    fn open(path: &Path) -> Option<Program> {
        let mut file = File::open(path).ok()?;
        let header = part(&mut file, 0, 64)?;
        if !header.starts_with(b"\x7fELF\x02\x01") {
            return None;
        }
        let count = number(&header, 60, 2)? * 64;
        let sections = part(&mut file, number(&header, 40, 8)?, count)?;
        Some(Program {
            file,
            header,
            sections,
        })
    }

    /// The first section of a kind, and the one it refers to.
    fn section(&mut self, kind: u64) -> Option<(Vec<u8>, Vec<u8>)> {
        let sections = self.sections.as_chunks::<64>().0;
        let of_kind = |section: &&[u8; 64]| number(*section, 4, 4) == Some(kind);
        let found = sections.iter().find(of_kind)?;
        let linked = sections.get(number(found, 40, 4)? as usize)?;
        let mut content = |section: &[u8]| {
            part(
                &mut self.file,
                number(section, 24, 8)?,
                number(section, 32, 8)?,
            )
        };
        Some((content(found)?, content(linked)?))
    }

    fn statics(mut self) -> Option<Statics> {
        let (entries, names) = self.section(DYNAMIC)?;
        for entry in entries.as_chunks::<16>().0 {
            if number(entry, 0, 8)? == NEEDED {
                let name = text(&names, number(entry, 8, 8)?)?;
                SYSTEM.iter().find(|known| name.starts_with(*known))?;
            }
        }
        let count = number(&self.header, 56, 2)? * 56;
        let segments = part(&mut self.file, number(&self.header, 32, 8)?, count)?;
        let (mut writable, mut later, mut first) = (Vec::new(), Vec::new(), u64::MAX);
        let (mut local, mut mark) = (Vec::new(), None);
        for segment in segments.as_chunks::<56>().0 {
            let (kind, start) = (number(segment, 0, 4)?, number(segment, 16, 8)?);
            let range = start..start.checked_add(number(segment, 40, 8)?)?;
            if kind == LOAD {
                first = first.min(start);
            }
            if kind == EACH_THREAD {
                local.push(0..range.end - range.start);
            }
            if kind == READ_ONLY_LATER {
                later.push(range);
            } else if kind == LOAD && number(segment, 4, 4)? & WRITABLE != 0 {
                writable.push(range);
            }
        }
        for range in &later {
            writable = without(writable, range);
        }
        let (symbols, names) = self.section(SYMBOLS)?;
        let (mut others, mut local_others) = (Vec::new(), Vec::new());
        for symbol in symbols.as_chunks::<24>().0 {
            let (size, section) = (number(symbol, 16, 8)?, number(symbol, 6, 2)?);
            if size == 0 || section == 0 {
                continue;
            }
            let start = number(symbol, 8, 8)?;
            let range = start..start.checked_add(size)?;
            let each = symbol[4] & 15 == THREAD_LOCAL;
            let writes = |known: &Range<u64>| known.start < range.end && range.start < known.end;
            if !each && !writable.iter().any(writes) {
                continue;
            }
            let name = text(&names, number(symbol, 0, 4)?)?;
            if each && is_library(name) {
                if name.ends_with(MARK) {
                    mark = Some(range.start);
                }
                local_others.push(range);
            } else if !each && (is_library(name) || name.starts_with("DW.ref.")) {
                // The linker adds the address of what tells how to unwind.
                others.push(range);
            }
        }
        for range in &others {
            writable = without(writable, range);
        }
        for range in &local_others {
            local = without(local, range);
        }
        let all = writable.iter().chain(&local);
        let size: u64 = all.map(|range| range.end - range.start).sum();
        let moved = writable
            .iter()
            .map(|range| range.start - first..range.end - first);
        (size <= MOST).then_some(Statics {
            shared: moved.collect(),
            local,
            mark: mark?,
        })
    }
}

/// `size` bytes of `file` from `start` on.
fn part(file: &mut File, start: u64, size: u64) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    file.seek(SeekFrom::Start(start)).ok()?;
    file.take(size).read_to_end(&mut bytes).ok()?;
    (bytes.len() as u64 == size).then_some(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_name_of_a_static_tells_whose_it_is() {
        for build in [HOSTED, CORE] {
            assert!(is_library(&format!(
                "{}static$1",
                symbol_prefix("std", build)
            )));
        }
        assert!(is_library("rgc$3_737464$6_686f73746564$static$1636"));
        assert!(!is_library(
            "rgc$11_70726f635f6d6163726f32$16_66653662656164326433613431386366$s$4_494e4954$"
        ));
        assert!(!is_library("rgc$6_686f73746564$f"));
        assert!(!is_library("completed.0"));
    }

    #[test]
    fn what_is_known_is_taken_out_of_the_writable_bytes() {
        let all = vec![0..8, 16..64];
        assert_eq!(without(all.clone(), &(8..16)), all);
        assert_eq!(without(all.clone(), &(4..20)), [0..4, 20..64]);
        assert_eq!(without(all.clone(), &(24..32)), [0..8, 16..24, 32..64]);
        assert_eq!(without(all, &(0..64)), []);
    }

    #[test]
    fn what_is_no_program_has_no_answer() {
        assert!(of(Path::new("Cargo.toml")).is_none());
        assert!(of(Path::new("no-such-program")).is_none());
    }
}
