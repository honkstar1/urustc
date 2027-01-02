//! Relocatable objects in the format of 64-bit Windows.
use super::object_file_h::*;
use crate::codeview_build_cpp::CodeViewBuild;
use crate::compat::byte_string::{ByteString, StringError};
use crate::compat::decimal;
use crate::compat::stdio;
use std::collections::BTreeMap;
use std::ffi::CStr;

const MACHINE_AMD64: u16 = 0x8664;
const HEADER: usize = 20;
/// The header of an object with more sections than a symbol can tell apart
/// in two bytes. It begins with a processor that is none, and the number that
/// marks this kind. In such an object they have four bytes.
const LARGE_HEADER: usize = 56;
const LARGE: [u8; 28] = [
    0, 0, 0xff, 0xff, 2, 0, 0x64, 0x86, 0, 0, 0, 0, 0xc7, 0xa1, 0xba, 0xd1, 0xee, 0xba, 0xa9, 0x4b,
    0xaf, 0x20, 0xfa, 0xf6, 0x6a, 0xa4, 0xdc, 0xb8,
];
const FEW_SECTIONS: usize = 0x7fff;
const SECTION_HEADER: usize = 40;
const RELOCATION: usize = 10;

// What a section's flags say.
const CODE: u32 = 0x20;
const INITIALIZED: u32 = 0x40;
const UNINITIALIZED: u32 = 0x80;
const REMOVE: u32 = 0x800;
const COMDAT: u32 = 0x1000;
const MANY_RELOCATIONS: u32 = 0x0100_0000;
const DISCARDABLE: u32 = 0x0200_0000;
const EXECUTE: u32 = 0x2000_0000;
const READ: u32 = 0x4000_0000;
const WRITE: u32 = 0x8000_0000;

// The classes of symbols, and the type of those that name functions.
const EXTERNAL: u8 = 2;
const STATIC: u8 = 3;
const WEAK_EXTERNAL: u8 = 105;
const FUNCTION: u16 = 0x20;
const SELECT_LARGEST: u8 = 6;
/// The type `void`, which linkers do not read. It marks what no library
/// shows, since the format has no visibilities.
const HIDDEN: u16 = 1;
/// Another such type marks what stays in a program that does not use it.
const RETAINED: u16 = 2;

const SELECT_NO_DUPLICATES: u8 = 1;
/// Any one of the sections with this symbol serves.
const SELECT_ANY: u8 = 2;
const SELECT_ASSOCIATIVE: u8 = 5;
/// Nobody looks in a library for the symbol, or the symbol is an alias.
const SEARCH_NOLIBRARY: u32 = 1;
const SEARCH_ALIAS: u32 = 3;

const ABSOLUTE: i32 = -1;

/// Why an object has no form in this format.
enum Refused {
    Why(&'static str),
    Memory(StringError),
}

impl From<StringError> for Refused {
    fn from(error: StringError) -> Self {
        Refused::Memory(error)
    }
}

struct CoffSection {
    name: Vec<u8>,
    flags: u32,
    align: u64,
    size: u64,
    bytes: Vec<u8>,
    relocations: Vec<(u32, Target, u16)>,
    /// The object's symbol whose section any object may give.
    leader: Option<u32>,
    /// Whether no other object may give it.
    sole: bool,
}

/// What a relocation names.
#[derive(Clone, Copy)]
enum Target {
    /// The section of that number, which counts from 0.
    Section(usize),
    /// A symbol of the object.
    Symbol(u32),
    /// The cell in the section of that number.
    Cell(usize),
}

/// The symbol table while it is written, and the names it refers to.
#[derive(Default)]
struct Symbols {
    /// Whether the object is a large one.
    large: bool,
    records: Vec<u8>,
    count: u32,
    names: Vec<u8>,
}

impl Symbols {
    /// The eight bytes that stand for `name`.
    fn name(&mut self, name: &[u8]) -> [u8; 8] {
        let mut field = [0; 8];
        if name.len() <= 8 {
            field[..name.len()].copy_from_slice(name);
        } else {
            // The names follow the length of all of them.
            let at = 4 + self.names.len() as u32;
            field[4..].copy_from_slice(&at.to_le_bytes());
            self.names.extend_from_slice(name);
            self.names.push(0);
        }
        field
    }

    /// The number of the symbol added.
    fn add(
        &mut self,
        name: &[u8],
        (value, section, kind): (u32, i32, u16),
        class: u8,
        more: Option<[u8; 18]>,
    ) -> u32 {
        let name = self.name(name);
        self.records.extend_from_slice(&name);
        self.records.extend_from_slice(&value.to_le_bytes());
        let section = section.to_le_bytes();
        self.records
            .extend_from_slice(if self.large { &section } else { &section[..2] });
        self.records.extend_from_slice(&kind.to_le_bytes());
        self.records
            .extend_from_slice(&[class, u8::from(more.is_some())]);
        if let Some(more) = more {
            self.records.extend_from_slice(&more);
            self.records
                .extend_from_slice(if self.large { &[0; 2] } else { &[] });
        }
        let number = self.count;
        self.count += 1 + u32::from(more.is_some());
        number
    }
}

/// The name in this format of a section that the compiler itself names, by
/// ELF's customs. What follows a `$` orders a linker's input and is dropped.
fn own_name(name: &[u8]) -> Vec<u8> {
    const NAMES: [(&[u8], &[u8]); 7] = [
        (b".data.rel.ro", b".rdata"),
        (b".rodata", b".rdata"),
        (b".tdata", b".tls$"),
        (b".tbss", b".tls$"),
        (b".text", b".text"),
        (b".data", b".data"),
        (b".bss", b".bss"),
    ];
    for (elf, coff) in NAMES {
        match name.strip_prefix(elf) {
            Some([]) => return coff.to_vec(),
            Some([b'.', rest @ ..]) if coff.ends_with(b"$") => return [coff, rest].concat(),
            Some([b'.', rest @ ..]) => return [coff, b"$", rest].concat(),
            _ => {}
        }
    }
    name.to_vec()
}

fn flags(kind: SectionKind, name: &[u8]) -> u32 {
    match kind {
        SectionKind::Text => CODE | EXECUTE | READ,
        SectionKind::Rodata => INITIALIZED | READ,
        SectionKind::Bss => UNINITIALIZED | READ | WRITE,
        SectionKind::Metadata | SectionKind::MetadataStrings if name == b".drectve" => {
            REMOVE | 0x200
        }
        SectionKind::Metadata | SectionKind::MetadataStrings => INITIALIZED | DISCARDABLE | READ,
        _ => INITIALIZED | READ | WRITE,
    }
}

/// The type of a relocation, how many bytes it is of, and whether the place
/// that it is relative to is the end of those.
fn relocation(kind: RelocationType) -> Option<(u16, usize, bool)> {
    Some(match kind {
        R_X86_64_64 => (1, 8, false),
        R_X86_64_32 | R_X86_64_32S => (2, 4, false),
        R_COFF_ADDR32NB => (3, 4, false),
        R_X86_64_PC32 | R_X86_64_PLT32 => (4, 4, true),
        R_X86_64_GOTPCREL | R_X86_64_GOTPCRELX | R_X86_64_REX_GOTPCRELX => (4, 4, true),
        R_COFF_SECREL => (11, 4, false),
        _ => return None,
    })
}

fn by_cell(kind: RelocationType) -> bool {
    matches!(
        kind,
        R_X86_64_GOTPCREL | R_X86_64_GOTPCRELX | R_X86_64_REX_GOTPCRELX
    )
}

/// The family of linkers that an object is for.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CoffLinker {
    /// Takes one of each group's sections by the name of each section, which
    /// must therefore have the group's.
    Gnu,
    /// Goes by the group's symbol alone.
    Microsoft,
}

struct Writer<'o> {
    object: &'o ObjectFile,
    linker: CoffLinker,
    sections: Vec<CoffSection>,
    /// The cells with the addresses of symbols that may be in another image,
    /// by the symbols' names: as GCC has them, which a linker can fill when
    /// the program starts.
    cells: BTreeMap<&'o [u8], usize>,
    build: Option<&'o CodeViewBuild>,
}

/// The numbers of the symbols that relocations name.
struct Numbers {
    /// Of each section's.
    sections: Vec<u32>,
    /// Of each of the object's own.
    symbols: Vec<u32>,
    /// Of the cells', by the numbers of their sections.
    cells: BTreeMap<usize, u32>,
}

impl Numbers {
    fn of(&self, target: Target) -> u32 {
        match target {
            Target::Section(at) => self.sections[at],
            Target::Symbol(at) => self.symbols[at as usize],
            Target::Cell(at) => self.cells[&at],
        }
    }
}

impl<'o> Writer<'o> {
    fn string(&self, at: u32) -> &'o [u8] {
        let from = &self.object.strings[at as usize..];
        CStr::from_bytes_until_nul(from).map_or(&[], CStr::to_bytes)
    }

    /// The number of an object's section in this file.
    fn place(section: u32) -> usize {
        section as usize - 1
    }

    fn sections(&mut self) -> Result<(), Refused> {
        for section in &self.object.sections[1..] {
            let given = self.string(section.name);
            let name = if section.named {
                given.to_vec()
            } else {
                own_name(given)
            };
            let mut bytes = section.bytes.clone();
            let flags = flags(section.kind, &name);
            // Every thread's storage begins as a copy of the whole section.
            if section.kind == SectionKind::TlsBss {
                bytes.resize(section.size as usize, 0);
            }
            if section.kind == SectionKind::Bss {
                bytes.clear();
            }
            self.sections.push(CoffSection {
                name,
                flags,
                align: section.align.max(1),
                size: section.size,
                bytes,
                relocations: Vec::new(),
                leader: None,
                sole: false,
            });
        }
        // GNU's linker takes one of each name's sections, and does not know
        // of sections that share another one's fate.
        let sole = self.linker == CoffLinker::Microsoft;
        for group in self.object.groups.iter().filter(|g| sole || !g.plain) {
            let name = self.string(self.object.symbols[group.signature as usize].name);
            for &section in &group.sections {
                let own = &mut self.sections[Self::place(section)];
                own.flags |= COMDAT;
                own.leader = Some(group.signature);
                own.sole = group.plain;
                if !self.object.sections[section as usize].named {
                    let kind = own.name.split(|&byte| byte == b'$').next().unwrap();
                    own.name = if self.linker == CoffLinker::Gnu {
                        [kind, name].join(&b'$')
                    } else if kind == b".tls" {
                        // Between the first and the last of the C library's.
                        b".tls$".to_vec()
                    } else {
                        kind.to_vec()
                    };
                }
            }
        }
        Ok(())
    }

    /// The CodeView sections, after all that symbols or relocations are of.
    fn codeview(&mut self) {
        let Some((symbols, types)) = self.build.map(CodeViewBuild::sections) else {
            return;
        };
        let named = [(&b".debug$S"[..], Some(symbols)), (b".debug$T", types)];
        for (name, bytes) in named {
            let Some(bytes) = bytes else { continue };
            self.sections.push(CoffSection {
                name: name.to_vec(),
                flags: INITIALIZED | DISCARDABLE | READ,
                align: 4,
                size: bytes.len() as u64,
                bytes,
                relocations: Vec::new(),
                leader: None,
                sole: false,
            });
        }
    }

    fn cell(&mut self, symbol: u32) -> usize {
        let name = self.string(self.object.symbols[symbol as usize].name);
        let next = self.sections.len();
        let at = *self.cells.entry(name).or_insert(next);
        if at == next {
            self.sections.push(CoffSection {
                name: [b".rdata$.refptr.", name].concat(),
                flags: INITIALIZED | READ | COMDAT,
                align: 8,
                size: 8,
                bytes: vec![0; 8],
                relocations: vec![(0, Target::Symbol(symbol), 1)],
                leader: None,
                sole: false,
            });
        }
        at
    }

    /// Whether the object is for patching a running program: every reference
    /// then names a symbol, as matching a changed object against it needs.
    fn patchable(&self) -> bool {
        self.build.is_some_and(|build| build.hotpatch)
    }

    fn relocations(&mut self) -> Result<(), Refused> {
        let patchable = self.patchable();
        for (at, section) in self.object.sections[1..].iter().enumerate() {
            for asked in &section.relocations {
                let Some((kind, bytes, relative)) = relocation(asked.r#type) else {
                    if asked.r#type == R_X86_64_NONE {
                        continue;
                    }
                    return Err(Refused::Why("no such relocation in objects for Windows"));
                };
                let mut addend = asked.addend;
                if relative {
                    addend += 4;
                }
                let symbol = &self.object.symbols[asked.symbol as usize];
                let own = symbol.binding == Binding::Local
                    && symbol.section != kUndefinedSection
                    && symbol.section < kAbsoluteSection;
                let target = if by_cell(asked.r#type) {
                    Target::Cell(self.cell(asked.symbol))
                } else if own && !(patchable && self.named(asked.symbol)) {
                    addend += symbol.value as i64;
                    let place = Self::place(symbol.section);
                    // Another object may give the section, so that this one's
                    // is not in the program: its leader is, wherever it is.
                    match self.sections[place].leader {
                        Some(leader)
                            if self.object.symbols[leader as usize].section == symbol.section =>
                        {
                            addend -= self.object.symbols[leader as usize].value as i64;
                            Target::Symbol(leader)
                        }
                        _ => Target::Section(place),
                    }
                } else {
                    Target::Symbol(asked.symbol)
                };
                let to = &mut self.sections[at];
                let field = asked.offset as usize;
                let Some(field) = to.bytes.get_mut(field..field + bytes) else {
                    return Err(Refused::Why("a relocation outside its section"));
                };
                if bytes == 4 && i32::try_from(addend).is_err() {
                    return Err(Refused::Why("an address too far from its symbol"));
                }
                field.copy_from_slice(&addend.to_le_bytes()[..bytes]);
                to.relocations.push((asked.offset as u32, target, kind));
            }
        }
        Ok(())
    }

    /// Whether the object's symbol `at` has a name of its own.
    fn named(&self, at: u32) -> bool {
        let symbol = &self.object.symbols[at as usize];
        !matches!(symbol.r#type, SymbolType::Section | SymbolType::File)
            && !self.string(symbol.name).is_empty()
    }

    /// Writes the symbols.
    fn symbols(&self, out: &mut Symbols) -> Result<Numbers, Refused> {
        let mut numbers = vec![0; self.object.symbols.len()];
        let mut own = Vec::with_capacity(self.sections.len());
        for (at, section) in self.sections.iter().enumerate() {
            let mut more = [0; 18];
            more[..4].copy_from_slice(&(section.size as u32).to_le_bytes());
            let count = u16::try_from(section.relocations.len()).unwrap_or(u16::MAX);
            more[4..6].copy_from_slice(&count.to_le_bytes());
            if section.flags & COMDAT != 0 {
                more[14] = if section.sole {
                    SELECT_NO_DUPLICATES
                } else {
                    SELECT_ANY
                };
            }
            // The sections of the cells have no counterpart in the object.
            let given = self.object.sections.get(at + 1);
            if given.is_some_and(|section| section.largest) {
                more[14] = SELECT_LARGEST;
            }
            let associated = given.map_or(0, |section| section.associated);
            if associated != 0 {
                let leader = associated.to_le_bytes();
                more[12..14].copy_from_slice(&leader[..2]);
                more[14] = SELECT_ASSOCIATIVE;
                more[16..18].copy_from_slice(&leader[2..]);
            }
            let number = at as i32 + 1;
            own.push(out.add(&section.name, (0, number, 0), STATIC, Some(more)));
        }
        let mut cells = BTreeMap::new();
        for (name, &at) in &self.cells {
            let name = [b".refptr.", *name].concat();
            cells.insert(at, out.add(&name, (0, at as i32 + 1, 0), EXTERNAL, None));
        }
        // The symbol that names a section's group comes before the section's
        // others.
        let leaders = self.sections.iter().filter_map(|section| section.leader);
        let mut leads = vec![false; self.object.symbols.len()];
        for leader in leaders {
            if !std::mem::replace(&mut leads[leader as usize], true) {
                numbers[leader as usize] = self.symbol(out, leader, true, &numbers)?;
            }
        }
        for at in 1..self.object.symbols.len() as u32 {
            let symbol = &self.object.symbols[at as usize];
            let local = symbol.binding == Binding::Local;
            // A relocation goes by the section, and so does everything else
            // that looks for a constant of this file alone.
            let constant = self.linker == CoffLinker::Microsoft
                && !self.patchable()
                && symbol.r#type == SymbolType::Object
                && self
                    .object
                    .sections
                    .get(symbol.section as usize)
                    .is_some_and(|section| section.kind == SectionKind::Rodata);
            let skipped = matches!(symbol.r#type, SymbolType::Section | SymbolType::File)
                || local && (constant || self.string(symbol.name).is_empty());
            if !skipped && !leads[at as usize] {
                numbers[at as usize] = self.symbol(out, at, false, &numbers)?;
            }
        }
        if self.patchable() {
            self.section_names(out)?;
        }
        Ok(Numbers {
            sections: own,
            symbols: numbers,
            cells,
        })
    }

    /// Gives each section of the image that no symbol names one of its own: a
    /// patcher drops the others from a changed object. The prefixes are those
    /// it knows for tables it never strips.
    fn section_names(&self, out: &mut Symbols) -> Result<(), Refused> {
        let mut named = vec![false; self.sections.len()];
        for at in 1..self.object.symbols.len() as u32 {
            let symbol = &self.object.symbols[at as usize];
            let defined = symbol.section != kUndefinedSection && symbol.section < kAbsoluteSection;
            if defined && self.named(at) {
                named[Self::place(symbol.section)] = true;
            }
        }
        for (at, section) in self.sections.iter().enumerate() {
            if named[at] || section.flags & (DISCARDABLE | REMOVE) != 0 || section.size == 0 {
                continue;
            }
            let prefix: &[u8] = match section.name.as_slice() {
                b".pdata" => b"$pdata$",
                b".xdata" => b"$unwind$",
                _ => b"$section$",
            };
            let number = decimal::unsigned(at as u64 + 1)?;
            let name = [prefix, number.as_bytes()].concat();
            out.add(&name, (0, at as i32 + 1, 0), STATIC, None);
        }
        Ok(())
    }

    fn symbol(
        &self,
        out: &mut Symbols,
        at: u32,
        leader: bool,
        numbers: &[u32],
    ) -> Result<u32, Refused> {
        let symbol = &self.object.symbols[at as usize];
        let name = self.string(symbol.name);
        let mut kind = match symbol.r#type {
            SymbolType::Function => FUNCTION,
            _ => 0,
        };
        // GNU's linker says so if objects give a symbol several such types.
        let hidden = matches!(symbol.visibility, Visibility::Hidden | Visibility::Internal);
        if hidden && symbol.section != kUndefinedSection {
            kind |= HIDDEN;
        }
        if symbol.retain {
            kind |= RETAINED;
        }
        let Ok(mut value) = u32::try_from(symbol.value) else {
            return Err(Refused::Why("a symbol's value is too large"));
        };
        let section = match symbol.section {
            kUndefinedSection => 0,
            kAbsoluteSection => ABSOLUTE,
            // One without a section is as large as its value says.
            kCommonSection => {
                value = symbol.size as u32;
                0
            }
            section => Self::place(section) as i32 + 1,
        };
        let class = match symbol.binding {
            Binding::Local => STATIC,
            _ => EXTERNAL,
        };
        if symbol.binding != Binding::Weak || leader {
            return Ok(out.add(name, (value, section, kind), class, None));
        }
        // A weak symbol stands for another one, unless the name is defined.
        // At the start of a group it is the symbol that names the group.
        let lead = (self.linker == CoffLinker::Microsoft && section > 0)
            .then(|| self.sections[Self::place(symbol.section)].leader)
            .flatten()
            .map(|lead| (lead as usize, &self.object.symbols[lead as usize]))
            .filter(|(_, lead)| (lead.section, lead.value) == (symbol.section, symbol.value));
        if let Some((lead, _)) = lead {
            let mut more = [0; 18];
            more[..4].copy_from_slice(&numbers[lead].to_le_bytes());
            more[4..8].copy_from_slice(&SEARCH_ALIAS.to_le_bytes());
            return Ok(out.add(name, (0, 0, kind), WEAK_EXTERNAL, Some(more)));
        }
        // Otherwise the other one's name has to differ from all others.
        let other = [b".weak.", name, b".default"].concat();
        let (place, search) = match section {
            0 => ((0, ABSOLUTE, 0), SEARCH_NOLIBRARY),
            _ => ((value, section, kind), SEARCH_ALIAS),
        };
        let class = if section == 0 { STATIC } else { EXTERNAL };
        let other = out.add(&other, place, class, None);
        let mut more = [0; 18];
        more[..4].copy_from_slice(&other.to_le_bytes());
        more[4..8].copy_from_slice(&search.to_le_bytes());
        Ok(out.add(name, (0, 0, kind), WEAK_EXTERNAL, Some(more)))
    }

    fn write(mut self, out: &mut Vec<u8>) -> Result<(), Refused> {
        self.sections()?;
        self.relocations()?;
        self.codeview();
        let large = self.sections.len() > FEW_SECTIONS;
        let mut symbols = Symbols {
            large,
            ..Symbols::default()
        };
        let numbers = self.symbols(&mut symbols)?;
        // The place of each section's bytes and relocations in the file.
        let header = if large { LARGE_HEADER } else { HEADER };
        let mut at = header + SECTION_HEADER * self.sections.len();
        let mut places = Vec::with_capacity(self.sections.len());
        for section in &self.sections {
            let bytes = at.next_multiple_of(16);
            let relocations = bytes + section.bytes.len();
            // With more than the header counts, the first one is the count.
            let many = section.relocations.len() >= usize::from(u16::MAX);
            let count = section.relocations.len() + usize::from(many);
            at = relocations + RELOCATION * count;
            places.push((bytes, relocations, count));
        }
        if u32::try_from(at + symbols.records.len() + symbols.names.len()).is_err() {
            return Err(Refused::Why("the object exceeds 4 GiB"));
        }
        out.clear();
        out.reserve(at + symbols.records.len() + symbols.names.len() + 4);
        let count = self.sections.len() as u32;
        // No time, so that the same program gives the same object.
        let words = if large {
            put(out, &LARGE);
            &[0, 0, 0, 0, count, at as u32, symbols.count][..]
        } else {
            put(out, &MACHINE_AMD64.to_le_bytes());
            put(out, &(count as u16).to_le_bytes());
            &[0, at as u32, symbols.count, 0]
        };
        for word in words {
            put(out, &word.to_le_bytes());
        }
        for (section, &(bytes, relocations, count)) in self.sections.iter().zip(&places) {
            let mut name = symbols.name(&section.name);
            if section.name.len() > 8 {
                let at = u32::from_le_bytes(name[4..].try_into().unwrap());
                name = far_name(at)?;
            }
            let power = section.align.trailing_zeros();
            if power > 13 {
                return Err(Refused::Why(
                    "Windows aligns nothing to more than 8192 bytes",
                ));
            }
            let mut flags = section.flags | (power + 1) << 20;
            if count > usize::from(u16::MAX) {
                flags |= MANY_RELOCATIONS;
            }
            put(out, &name);
            let place = |at: usize, some: bool| if some { at as u32 } else { 0 };
            for word in [
                0,
                0,
                section.size as u32,
                place(bytes, !section.bytes.is_empty()),
                place(relocations, count != 0),
                0,
            ] {
                put(out, &word.to_le_bytes());
            }
            let shown = u16::try_from(count).unwrap_or(u16::MAX);
            put(out, &shown.to_le_bytes());
            put(out, &0u16.to_le_bytes());
            put(out, &flags.to_le_bytes());
        }
        for (section, &(bytes, _, count)) in self.sections.iter().zip(&places) {
            out.resize(bytes, 0);
            put(out, &section.bytes);
            if count > section.relocations.len() {
                put(out, &(count as u32).to_le_bytes());
                put(out, &[0; RELOCATION - 4]);
            }
            for &(offset, target, kind) in &section.relocations {
                put(out, &offset.to_le_bytes());
                put(out, &numbers.of(target).to_le_bytes());
                put(out, &kind.to_le_bytes());
            }
        }
        put(out, &symbols.records);
        put(out, &(4 + symbols.names.len() as u32).to_le_bytes());
        put(out, &symbols.names);
        Ok(())
    }
}

fn put(out: &mut Vec<u8>, bytes: &[u8]) {
    out.extend_from_slice(bytes);
}

/// The name of a section whose spelling is at `at` among the names.
fn far_name(at: u32) -> Result<[u8; 8], Refused> {
    let number = decimal::unsigned(u64::from(at))?;
    let mut name = [0; 8];
    name[0] = b'/';
    match name[1..].get_mut(..number.len()) {
        Some(digits) => digits.copy_from_slice(number.as_bytes()),
        // Seven digits do not count them all: GNU's and LLVM's tools take six
        // of base 64 after a second slash.
        None => {
            const DIGITS: &[u8; 64] =
                b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
            name[1] = b'/';
            for (place, digit) in name[2..].iter_mut().rev().enumerate() {
                *digit = DIGITS[(at as u64 >> (6 * place)) as usize % 64];
            }
        }
    }
    Ok(name)
}

/// Writes `object` for `linker` to the file `path`, or says in `error` why it
/// is not there.
pub fn write_coff_object(
    object: &ObjectFile,
    linker: CoffLinker,
    build: Option<&CodeViewBuild>,
    path: &ByteString,
    error: &mut ByteString,
) -> Result<bool, StringError> {
    let mut image = Vec::new();
    if !encode(object, linker, build, &mut image, error)? {
        return Ok(false);
    }
    let written =
        stdio::Stream::open_terminated(path.as_bytes_with_nul(), c"wb").is_some_and(|mut file| {
            let written = file.write(&image) == image.len();
            // The stream is closed even after a short write.
            file.close() == 0 && written
        });
    if !written {
        error.move_assign(ByteString::concat(b"cannot write ", path.as_bytes())?);
    }
    Ok(written)
}

/// Writes `object` to `bytes`, or says in `error` why Windows' format cannot
/// have it.
pub fn encode_coff_object(
    object: &ObjectFile,
    linker: CoffLinker,
    bytes: &mut Vec<u8>,
    error: &mut ByteString,
) -> Result<bool, StringError> {
    encode(object, linker, None, bytes, error)
}

fn encode(
    object: &ObjectFile,
    linker: CoffLinker,
    build: Option<&CodeViewBuild>,
    bytes: &mut Vec<u8>,
    error: &mut ByteString,
) -> Result<bool, StringError> {
    let writer = Writer {
        object,
        linker,
        sections: Vec::with_capacity(object.sections.len()),
        cells: BTreeMap::new(),
        build,
    };
    match writer.write(bytes) {
        Ok(()) => Ok(true),
        Err(Refused::Memory(error)) => Err(error),
        Err(Refused::Why(why)) => {
            error.assign(why.as_bytes())?;
            Ok(false)
        }
    }
}
