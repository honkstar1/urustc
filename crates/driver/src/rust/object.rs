//! A program's object, and what the driver reads and changes of one: the
//! symbols it defines, for a library's index, and its personality.
//!
//! The backend writes GCC-compatible unwind tables that name the host's
//! C++ personality; Rust's landing pads run under std's
//! `rust_eh_personality`, the `eh_personality` language item.

use std::ops::Range;

use super::{coff, macho};
use urc_codegen_native::native_program::{
    Placement, SectionOptions, compile_placed_members, validate,
};
use urc_codegen_wasm::command;
use urc_common::compat::threads::Threads;
use urc_common::target_model_h::is_wasm;
use urc_frontend_rust::compile::Object;
use urc_frontend_rust::configuration::Platform;
use urc_frontend_rust::isa::features::{Features, Table};
use urc_frontend_rust::metadata::extent::{MACHO, MODULE, OBJECT, SECTION, write_number};
use urc_lowir::lowir_program_h::Program;

/// How a program's object is compiled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Code {
    /// The optimization level, 0 to 3.
    pub level: u32,
    /// Whether each symbol has a section of its own.
    pub sections: bool,
    pub placement: Placement,
    /// Whether its independent parts are archive members of their own.
    pub members: bool,
    /// Whether it may have vectors where its source has none.
    pub vectors: bool,
    /// The threads that may work on it, which leave no trace in it.
    pub threads: Threads,
}

/// [`Code::vectors`] of a crate for `platform` that has `features`. Nothing is
/// known of the host of a module without a system. It may refuse an instruction
/// that the module doesn't say it needs.
pub fn vectors(platform: Platform, features: Features) -> bool {
    platform != Platform::Wasm32Unknown || Table::of(platform).has(features, "simd128")
}

/// Compiles `program` as `code` says. `Err` says why it cannot.
pub fn compile(program: Program, code: Code) -> Result<Object, String> {
    let sections = SectionOptions {
        function_sections: code.sections,
        data_sections: code.sections,
    };
    // Apple's linker takes a section apart at each symbol.
    let sections = match sections.supported(program.target) {
        true => sections,
        false => SectionOptions::default(),
    };
    // As rustc's objects call the functions of libraries.
    let placement = Placement {
        got_calls: true,
        probed: true,
        ..code.placement
    };
    super::inspect::write_program(&program)?;
    let mut members = Vec::new();
    let bytes = if is_wasm(program.target) {
        module(program, code)
    } else {
        compile_placed_members(
            program,
            code.level,
            placement,
            sections,
            code.threads,
            code.members.then_some(&mut members),
        )
        .map_err(|why| why.to_string())
    };
    let bytes = bytes.map_err(|why| format!("cannot compile the program's object: {why}"))?;
    Ok(Object { bytes, members })
}

/// [`compile`] for WebAssembly, where every symbol is on its own.
fn module(mut program: Program, code: Code) -> Result<Vec<u8>, String> {
    match validate(&mut program, code.threads) {
        Ok(None) => command::compile(program, code.level, code.vectors, code.threads),
        Ok(Some(wrong)) => Err(String::from_utf8_lossy(wrong.as_bytes()).into_owned()),
        Err(error) => Err(format!("{:?}", error.into_kind())),
    }
}

/// The formats of objects with symbols that the driver reads.
enum Format {
    /// Or none of these.
    Elf,
    MachO,
    Coff,
}

impl Format {
    fn of(object: &[u8]) -> Format {
        if object.starts_with(MACHO) {
            Format::MachO
        } else if coff::is_object(object) {
            Format::Coff
        } else {
            Format::Elf
        }
    }
}

const HOST: &[u8] = b"__gxx_personality_v0\0";
/// The same length, so every string and offset stays.
const RUST: &[u8] = b"rust_eh_personality\0\0";

/// Names `rust_eh_personality` wherever the `object`'s symbol names say the
/// host's personality, the reference `DW.ref.` cell's included. Other objects
/// of the link keep their own.
pub fn bind_personality(object: &mut [u8]) {
    let names = match Format::of(object) {
        Format::MachO => macho::names(object),
        Format::Coff => coff::names(object),
        Format::Elf => Elf(object).symbols().map(|(_, names)| names),
    };
    let Some(names) = names else {
        return;
    };
    let names = &mut object[names];
    let mut at = 0;
    while let Some(found) = (names[at..].windows(HOST.len())).position(|bytes| bytes == HOST) {
        at += found;
        names[at..at + RUST.len()].copy_from_slice(RUST);
    }
}

/// What precedes and follows `metadata` in an object whose one section
/// holds it, which a reader finds by its name
/// ([`urc_frontend_rust::metadata::extent`]). A linker drops the section, or with
/// `kept` leaves it in its output unread by the program.
pub fn around(platform: Platform, metadata: &[u8], kept: bool) -> (Vec<u8>, Vec<u8>) {
    const HEADER: usize = 64;
    const PROGBITS: u32 = 1;
    const STRTAB: u32 = 3;
    const EXCLUDE: u64 = 1 << 31;
    const RETAIN: u64 = 1 << 21;
    const GNU: u8 = 3;
    let machine: u16 = match platform {
        Platform::X86_64Linux => 62,
        Platform::AArch64Linux => 183,
        Platform::Wasm32Wasi | Platform::Wasm32Unknown => {
            return (module_before(metadata.len()), Vec::new());
        }
        Platform::X86_64MacOS | Platform::AArch64MacOS => {
            return macho::around(platform, metadata, kept);
        }
        Platform::X86_64Windows => return coff::around(metadata, kept),
    };
    let mut names = vec![0];
    names.extend_from_slice(SECTION.as_bytes());
    names.push(0);
    let strings = names.len();
    names.extend_from_slice(b".shstrtab\0");
    let at = HEADER + metadata.len();
    let table = (at + names.len()).next_multiple_of(8);
    let mut out = Vec::with_capacity(HEADER);
    out.extend_from_slice(OBJECT);
    // The version, the ABI and no padding. The flag that keeps a section is
    // an extension of the GNU ABI, and GNU ld heeds it in such an object
    // alone.
    out.extend_from_slice(&[1, if kept { GNU } else { 0 }, 0, 0, 0, 0, 0, 0, 0, 0]);
    // A relocatable object without an entry or segments.
    for half in [1, machine, 1, 0] {
        out.extend_from_slice(&half.to_le_bytes());
    }
    for word in [0, 0, table as u64] {
        out.extend_from_slice(&word.to_le_bytes());
    }
    for half in [0, 0, HEADER as u16, 0, 0, HEADER as u16, 3, 2] {
        out.extend_from_slice(&half.to_le_bytes());
    }
    let mut after = names;
    let length = after.len();
    // The first record names no section.
    after.resize(table + HEADER - at, 0);
    let flags = if kept { RETAIN } else { EXCLUDE };
    let records = [
        (1, PROGBITS, flags, HEADER, metadata.len()),
        (strings as u32, STRTAB, 0, at, length),
    ];
    for (name, kind, flags, at, len) in records {
        after.extend_from_slice(&name.to_le_bytes());
        after.extend_from_slice(&kind.to_le_bytes());
        for word in [flags, 0, at as u64, len as u64, 0, 1, 0] {
            after.extend_from_slice(&word.to_le_bytes());
        }
    }
    (out, after)
}

/// The bytes that `object` holds, if it is [`around`] some.
pub fn content(object: &[u8]) -> Option<&[u8]> {
    const HEADER: usize = 64;
    let word = |bytes: &[u8], at: usize| {
        let word = bytes.get(at..at + 8)?.try_into().ok()?;
        usize::try_from(u64::from_le_bytes(word)).ok()
    };
    if object.starts_with(OBJECT) {
        // The one section, whose record follows that of none.
        let record = object.get(word(object, 0x28)?..)?.get(HEADER..)?;
        let (at, length) = (word(record, 0x18)?, word(record, 0x20)?);
        let (content, names) = object.get(at..)?.split_at_checked(length)?;
        let own = at == HEADER && names.strip_prefix(b"\0")?.starts_with(SECTION.as_bytes());
        return own.then_some(content);
    }
    match Format::of(object) {
        Format::MachO => return macho::content(object),
        Format::Coff => return coff::content(object),
        Format::Elf => {}
    }
    let empty = module_before(0);
    let (before, mut rest) = object.split_at_checked(empty.len() - 2 - SECTION.len())?;
    if !empty.starts_with(before) {
        return None;
    }
    // How long the custom section is.
    let (mut length, mut shift) = (0, 0);
    loop {
        let byte = *rest.split_off_first()?;
        length |= usize::from(byte & 0x7f).checked_shl(shift)?;
        shift += 7;
        if byte & 0x80 == 0 {
            break;
        }
    }
    let whole = (rest.len() == length).then_some(rest)?;
    let content = whole.strip_prefix(&[SECTION.len() as u8])?;
    content.strip_prefix(SECTION.as_bytes())
}

/// What precedes `length` bytes of metadata in a relocatable WebAssembly
/// module whose last section holds them: a linker takes a module only with a
/// section `linking`, here one that lists nothing.
fn module_before(length: usize) -> Vec<u8> {
    const LINKING: &[u8] = b"linking\x02";
    let mut out = MODULE.to_vec();
    out.extend_from_slice(&[0, LINKING.len() as u8 + 1, LINKING.len() as u8 - 1]);
    out.extend_from_slice(LINKING);
    out.push(0);
    write_number(&mut out, (1 + SECTION.len() + length) as u32);
    out.push(SECTION.len() as u8);
    out.extend_from_slice(SECTION.as_bytes());
    out
}

/// The names of the symbols that a shared library with `object` can show: the
/// ones that it defines for others and does not hide.
pub fn shown(object: &[u8]) -> Vec<Vec<u8>> {
    const HIDDEN: [u8; 2] = [1, 2];
    let names = match Format::of(object) {
        Format::MachO => macho::definitions(object, true),
        Format::Coff => coff::definitions(object, true),
        Format::Elf => selected(object, |other| !HIDDEN.contains(&(other & 3))),
    };
    names.into_iter().map(<[u8]>::to_vec).collect()
}

/// The names of the data that `object`, one for Windows, defines for others.
pub fn data(object: &[u8]) -> Vec<&[u8]> {
    match Format::of(object) {
        Format::Coff => coff::data(object),
        Format::MachO | Format::Elf => Vec::new(),
    }
}

/// The names of the symbols `object` defines for others.
pub fn definitions(object: &[u8]) -> Vec<&[u8]> {
    match Format::of(object) {
        Format::MachO => macho::definitions(object, false),
        Format::Coff => coff::definitions(object, false),
        Format::Elf => selected(object, |_| true),
    }
}

/// The definitions whose visibility `wanted` takes.
fn selected(object: &[u8], wanted: impl Fn(u8) -> bool) -> Vec<&[u8]> {
    /// Symbols for other objects: global, weak, and the GNU system's that a
    /// process has once.
    const BINDINGS: [u8; 3] = [1, 2, 10];
    const SYMBOL: usize = 24;
    let elf = Elf(object);
    let Some((symbols, names)) = elf.symbols() else {
        return Vec::new();
    };
    let names = &object[names];
    let mut found = Vec::new();
    for symbol in object[symbols].as_chunks::<SYMBOL>().0 {
        let (binding, section) = (symbol[4] >> 4, (symbol[6], symbol[7]));
        let global = BINDINGS.contains(&binding) && section != (0, 0) && wanted(symbol[5]);
        let at = u32::from_le_bytes([symbol[0], symbol[1], symbol[2], symbol[3]]) as usize;
        if let Some(name) = names.get(at..).filter(|_| global) {
            let end = name.iter().position(|&byte| byte == 0);
            found.push(&name[..end.unwrap_or(name.len())]);
        }
    }
    found
}

/// A little-endian ELF64 object.
struct Elf<'o>(&'o [u8]);

impl Elf<'_> {
    fn word(&self, at: usize, len: usize) -> Option<usize> {
        let mut bytes = [0; 8];
        bytes[..len].copy_from_slice(self.0.get(at..at + len)?);
        usize::try_from(u64::from_le_bytes(bytes)).ok()
    }

    /// The bytes of the symbol table and of the strings it names its
    /// symbols from.
    fn symbols(&self) -> Option<(Range<usize>, Range<usize>)> {
        const SYMTAB: usize = 2;
        if self.0.get(..OBJECT.len())? != OBJECT {
            return None;
        }
        let table = self.word(0x28, 8)?;
        let (size, count) = (self.word(0x3a, 2)?, self.word(0x3c, 2)?);
        // More sections than the header counts: the first one's size.
        let count = match count {
            0 => self.word(table + 0x20, 8)?,
            count => count,
        };
        let section = |index: usize| table + index * size;
        let bytes = |at: usize| -> Option<Range<usize>> {
            let (start, length) = (self.word(at + 0x18, 8)?, self.word(at + 0x20, 8)?);
            let range = start..start.checked_add(length)?;
            self.0.get(range.clone()).map(|_| range)
        };
        let kind = |index: usize| self.word(section(index) + 4, 4);
        let symbols = section((0..count).find(|&index| kind(index) == Some(SYMTAB))?);
        let names = section(self.word(symbols + 0x28, 4)?);
        Some((bytes(symbols)?, bytes(names)?))
    }
}

#[cfg(test)]
mod tests {
    use super::{HOST, Platform, RUST, around, bind_personality, content, definitions};
    use urc_frontend_rust::metadata::extent::Extent;

    #[test]
    fn metadata_is_found_in_every_platforms_object() {
        // Long enough that its length takes several bytes.
        let metadata: Vec<u8> = (0..70_000u32).map(|at| at as u8).collect();
        for platform in Platform::ALL {
            let (before, after) = around(platform, &metadata, true);
            let name = format!("urustc-object-{}-{}", platform.name(), std::process::id());
            let path = std::env::temp_dir().join(name);
            std::fs::write(&path, [&before[..], &metadata, &after].concat()).unwrap();
            let found = Extent::open(&path).and_then(|extent| extent.whole());
            // One without its last byte is no object.
            std::fs::write(&path, [&before[..], &metadata[1..]].concat()).unwrap();
            let short = Extent::open(&path).map(drop);
            std::fs::remove_file(&path).unwrap();
            assert!(found == Ok(metadata.clone()), "{}", platform.name());
            assert!(short.is_err(), "{}", platform.name());
        }
    }

    #[test]
    fn an_object_gives_back_what_it_holds() {
        for (platform, length) in Platform::ALL
            .into_iter()
            .flat_map(|platform| [0, 1, 200, 70_000].map(|length| (platform, length)))
        {
            let held: Vec<u8> = (0..length).map(|at| at as u8).collect();
            let (before, after) = around(platform, &held, false);
            let object = [&before[..], &held, &after].concat();
            assert_eq!(content(&object), Some(&held[..]), "{}", platform.name());
            for short in [0, 7, 20, before.len() - 1 + held.len() / 2] {
                assert_eq!(content(&object[..short]), None, "{}", platform.name());
            }
            assert_eq!(content(&held), None);
        }
    }

    #[test]
    fn the_names_keep_their_length() {
        assert_eq!(HOST.len(), RUST.len());
        let mut other = b"no object".to_vec();
        bind_personality(&mut other);
        assert_eq!(other, b"no object");
        assert!(definitions(&other).is_empty());
    }
}
