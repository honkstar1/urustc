//! Archives: a library's (`.rlib`) holds its metadata and one or more
//! objects, a static library's the objects of many. The symbol index lets the
//! linker select only the members it needs.

use std::borrow::Cow;

use super::{object, parts};
use urc_common::archive_h;
use urc_common::compat::byte_string::ByteString;
use urc_frontend_rust::configuration::Platform;
use urc_frontend_rust::metadata::extent::{ARCHIVE, HEADER, MEMBER};

/// The object's member name.
const OBJECT: &str = "unit.o";

/// A member of an archive to write.
pub struct Entry<'e> {
    pub name: String,
    /// Its bytes, one part after another.
    pub parts: Vec<Cow<'e, [u8]>>,
    /// The symbols that a linker takes it for.
    pub defines: Vec<Vec<u8>>,
}

impl Entry<'_> {
    fn length(&self) -> usize {
        self.parts.iter().map(|part| part.len()).sum()
    }
}

/// The archive of a library's `metadata` and `code`, with the members of its
/// native libraries `beside` them ([`super::bundle`]).
pub fn library(
    platform: Platform,
    metadata: &[u8],
    code: &[u8],
    beside: Vec<Entry<'_>>,
) -> Result<Vec<u8>, String> {
    with_members(platform, metadata, (code, &[]), beside)
}

/// The archive of a library whose object is in several members: `code`, and
/// `members`.
pub fn with_members(
    platform: Platform,
    metadata: &[u8],
    (code, members): (&[u8], &[Vec<u8>]),
    beside: Vec<Entry<'_>>,
) -> Result<Vec<u8>, String> {
    // An object of its own, as linkers read every member as one.
    let (before, after) = object::around(platform, metadata, false);
    let mut entries = vec![Entry {
        name: MEMBER.to_owned(),
        parts: vec![before.into(), metadata.into(), after.into()],
        defines: Vec::new(),
    }];
    let object = |name: String, bytes| Entry {
        name,
        parts: vec![Cow::Borrowed(bytes)],
        defines: (object::definitions(bytes).iter())
            .map(|name| name.to_vec())
            .collect(),
    };
    let parts = match platform.is_windows() {
        true => parts::split(code),
        false => Vec::new(),
    };
    let (code, members) = match parts.split_first() {
        Some((first, others)) => (first.as_slice(), others),
        None => (code, members),
    };
    entries.push(object(OBJECT.to_owned(), code));
    let parts = members.iter().enumerate();
    entries.extend(parts.map(|(i, bytes)| object(format!("part{i}.o"), bytes)));
    entries.extend(beside);
    write(platform, &entries)
}

/// The archive of `entries` for `platform`'s linkers. Its index has each
/// symbol that a member defines, with the place where the member begins.
pub fn write(platform: Platform, entries: &[Entry<'_>]) -> Result<Vec<u8>, String> {
    match platform.is_macos() {
        true => apple(entries),
        false => gnu(entries),
    }
}

const LARGE: &str = "an archive cannot be larger than 4 GiB";

/// The archive as Apple's linker reads it, where a member's name is the
/// beginning of its bytes and an object begins at a multiple of 8.
fn apple(entries: &[Entry<'_>]) -> Result<Vec<u8>, String> {
    const INDEX: &str = "__.SYMDEF";
    const ALIGNMENT: usize = 8;
    // How long the name is, with the zeros that place what follows it.
    let named = |at: usize, name: &str| {
        let start = at + HEADER;
        (start + name.len() + 1).next_multiple_of(ALIGNMENT) - start
    };
    let symbols = || entries.iter().flat_map(|entry| &entry.defines);
    let text: usize = symbols().map(|name| name.len() + 1).sum();
    let text = text.next_multiple_of(ALIGNMENT);
    let records = 8 * symbols().count();
    let index = 4 + records + 4 + text;
    let after = |at: usize, name: &str, length: usize| {
        (at + HEADER + named(at, name) + length).next_multiple_of(ALIGNMENT)
    };
    // The index: how long its records are, each symbol's name and the place
    // of the member that defines it, and the names.
    let number = |value: usize| u32::try_from(value).map(u32::to_le_bytes);
    let number = |value: usize| number(value).map_err(|_| LARGE.to_owned());
    let mut table = Vec::with_capacity(index);
    table.extend_from_slice(&number(records)?);
    let mut offset = after(ARCHIVE.len(), INDEX, index);
    let mut name = 0;
    for entry in entries {
        for symbol in &entry.defines {
            table.extend_from_slice(&number(name)?);
            table.extend_from_slice(&number(offset)?);
            name += symbol.len() + 1;
        }
        offset = after(offset, &entry.name, entry.length());
    }
    number(offset)?;
    table.extend_from_slice(&number(text)?);
    for symbol in symbols() {
        table.extend_from_slice(symbol);
        table.push(0);
    }
    table.resize(index, 0);
    let mut out = Vec::with_capacity(offset);
    out.extend_from_slice(ARCHIVE);
    let mut write = |name: &str, parts: &[Cow<'_, [u8]>]| {
        let length: usize = parts.iter().map(|part| part.len()).sum();
        let (at, size) = (out.len(), named(out.len(), name));
        // What follows the last member's bytes belongs to it.
        let end = after(at, name, length);
        header(&mut out, &format!("#1/{size}"), end - at - HEADER);
        out.extend_from_slice(name.as_bytes());
        out.resize(at + HEADER + size, 0);
        parts.iter().for_each(|part| out.extend_from_slice(part));
        out.resize(end, 0);
    };
    write(INDEX, &[table.into()]);
    for entry in entries {
        write(&entry.name, &entry.parts);
    }
    debug_assert_eq!(out.len(), offset);
    Ok(out)
}

fn gnu(entries: &[Entry<'_>]) -> Result<Vec<u8>, String> {
    /// How long a name that a header states can be.
    const SHORT: usize = 15;
    // Longer names are in a member of their own.
    let mut long = Vec::new();
    let names: Vec<String> = (entries.iter())
        .map(|entry| match entry.name.len() <= SHORT {
            true => format!("{}/", entry.name),
            false => {
                let at = long.len();
                long.extend_from_slice(entry.name.as_bytes());
                long.extend_from_slice(b"/\n");
                format!("/{at}")
            }
        })
        .collect();
    // `readelf` takes the next header to follow their bytes directly.
    if long.len() % 2 == 1 {
        long.push(b'\n');
    }
    let symbols = || entries.iter().flat_map(|entry| &entry.defines);
    let text: usize = symbols().map(|name| name.len() + 1).sum();
    let count = symbols().count();
    let index = 4 + 4 * count + text;
    let after = |at: usize, length: usize| at + HEADER + length + length % 2;
    let mut offset = after(ARCHIVE.len(), index);
    if !long.is_empty() {
        offset = after(offset, long.len());
    }
    // The index: how many symbols there are, the offset of the member that
    // defines each, and their names.
    let mut table = Vec::with_capacity(index);
    let number = |value: usize| u32::try_from(value).map(u32::to_be_bytes);
    let large = |_| LARGE.to_owned();
    table.extend_from_slice(&number(count).map_err(large)?);
    for entry in entries {
        let place = number(offset).map_err(large)?;
        for _ in &entry.defines {
            table.extend_from_slice(&place);
        }
        offset = after(offset, entry.length());
    }
    for name in symbols() {
        table.extend_from_slice(name);
        table.push(0);
    }
    let mut out = Vec::with_capacity(offset);
    out.extend_from_slice(ARCHIVE);
    member(&mut out, "/", &[table.into()]);
    if !long.is_empty() {
        member(&mut out, "//", &[long.into()]);
    }
    for (entry, name) in entries.iter().zip(&names) {
        member(&mut out, name, &entry.parts);
    }
    debug_assert_eq!(out.len(), offset);
    Ok(out)
}

/// Appends the header of member `name`: name, time, owner, group, mode, size
/// and the header's end.
fn header(out: &mut Vec<u8>, name: &str, length: usize) {
    let header = format!(
        "{name:<16}{:<12}{:<6}{:<6}{:<8}{length:<10}`\n",
        0, 0, 0, 644
    );
    out.extend_from_slice(header.as_bytes());
}

/// Appends member `name`, its bytes in `parts` padded to an even length.
fn member(out: &mut Vec<u8>, name: &str, parts: &[Cow<'_, [u8]>]) {
    let length: usize = parts.iter().map(|part| part.len()).sum();
    header(out, name, length);
    parts.iter().for_each(|part| out.extend_from_slice(part));
    if length % 2 == 1 {
        out.push(b'\n');
    }
}

/// The members of the archive `bytes` and their names, but for its index.
pub fn members(bytes: &[u8]) -> Result<Vec<(String, &[u8])>, String> {
    const MEMORY: &str = "the compiler is out of memory";
    let (mut found, mut error) = (Vec::new(), ByteString::new());
    if !archive_h::members(bytes, &mut found, &mut error).map_err(|_| MEMORY)? {
        return Err(String::from_utf8_lossy(error.as_bytes()).into_owned());
    }
    let member = |member: &archive_h::Member| {
        let name = String::from_utf8_lossy(member.name.as_bytes()).into_owned();
        (name, &bytes[member.offset..member.offset + member.size])
    };
    Ok(found.iter().map(member).collect())
}

const THIN: &[u8] = b"!<thin>\n";

pub fn is_thin(bytes: &[u8]) -> bool {
    bytes.starts_with(THIN)
}

/// The files that the thin archive `bytes` names, relative to its folder: its
/// headers follow each other without the members' bytes (`ar rcT`). `None`
/// for any other file.
pub fn thin_members(bytes: &[u8]) -> Option<Result<Vec<String>, String>> {
    let mut rest = bytes.strip_prefix(THIN)?;
    let mut read = || -> Option<Vec<String>> {
        let (mut long, mut found) = (&[][..], Vec::new());
        while !rest.is_empty() {
            let (header, after) = rest.split_at_checked(HEADER)?;
            let text = |field: &[u8]| Some(str::from_utf8(field).ok()?.trim_end().to_owned());
            let (name, size) = (text(&header[..16])?, text(&header[48..58])?);
            rest = after;
            // The index and the table of names have their bytes.
            if matches!(&*name, "/" | "//" | "/SYM64/") {
                let size: usize = size.parse().ok()?;
                let (table, after) = rest.split_at_checked(size.checked_next_multiple_of(2)?)?;
                rest = after;
                if name == "//" {
                    long = table;
                }
                continue;
            }
            let name = match name.strip_prefix('/') {
                Some(at) => {
                    let tail = long.get(at.parse::<usize>().ok()?..)?;
                    text(tail.split(|&byte| byte == b'\n').next()?)?
                }
                None => name,
            };
            found.push(name.strip_suffix('/')?.to_owned());
        }
        Some(found)
    };
    Some(read().ok_or_else(|| "malformed archive".to_owned()))
}

#[cfg(test)]
mod tests {
    use super::{Entry, Platform, apple, gnu, library, members, thin_members};

    #[test]
    fn thin_archives_name_files() {
        let header = |name: &str, size: usize| {
            format!("{name:<16}{:<12}{:<6}{:<6}{:<8}{size:<10}`\n", 0, 0, 0, 644)
        };
        let text = [
            "!<thin>\n".to_owned(),
            header("/", 4),
            "\0\0\0\0".to_owned(),
            header("//", 17),
            "a.o/\nfolder/b.o/\n\n".to_owned(),
            header("/0", 900),
            header("/5", 7),
        ];
        let bytes = text.concat().into_bytes();
        let found = thin_members(&bytes).expect("a thin archive");
        assert_eq!(found.expect("two members"), ["a.o", "folder/b.o"]);
        assert!(thin_members(&bytes[..bytes.len() - 1]).is_some_and(|found| found.is_err()));
        assert!(thin_members(b"!<arch>\n").is_none());
    }

    #[test]
    fn the_name_table_has_an_even_length() {
        for (name, length) in [("seventeen-long.oo", "20"), ("sixteen--long.oo", "18")] {
            let entry = Entry {
                name: name.into(),
                parts: vec![b"ab"[..].into()],
                defines: vec![],
            };
            let bytes = gnu(&[entry]).expect("an archive");
            // After the index, whose count is all it has.
            let table = &bytes[8 + 60 + 4..];
            assert_eq!(table[..16], *b"//              ");
            assert_eq!(table[48..58].trim_ascii(), length.as_bytes());
            let next = 60 + length.parse::<usize>().unwrap();
            assert_eq!(table[next..next + 3], *b"/0 ");
        }
    }

    #[test]
    fn apples_members_are_aligned() {
        let entry = |name: &str, bytes: &'static [u8], defines: &[&str]| Entry {
            name: name.into(),
            parts: vec![bytes.into()],
            defines: defines.iter().map(|name| name.as_bytes().into()).collect(),
        };
        let bytes = apple(&[
            entry("short.o", b"abc", &["_one"]),
            entry("a-name-of-many-letters.o", b"de", &["_two", "_three"]),
        ])
        .unwrap();
        let word = |at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap()) as usize;
        assert_eq!(&bytes[8..14], b"#1/12 ");
        assert_eq!(&bytes[68..80], b"__.SYMDEF\0\0\0");
        // Three records of eight bytes, and the names.
        assert_eq!((word(80), word(80 + 4 + 24)), (24, 24));
        assert_eq!(&bytes[112..127], b"_one\0_two\0_thre");
        let places = [0, 1, 2].map(|at| (word(84 + 8 * at), word(88 + 8 * at)));
        assert_eq!(places.map(|(name, _)| name), [0, 5, 10]);
        assert_eq!(places[1].1, places[2].1);
        let found = members(&bytes).unwrap();
        for ((_, place), (name, start)) in places.iter().zip([
            ("short.o", &b"abc\0\0\0\0\0"[..]),
            ("a-name-of-many-letters.o", b"de\0\0\0\0\0\0"),
        ]) {
            assert_eq!(&bytes[*place..*place + 3], b"#1/");
            let (_, member) = found.iter().find(|(known, _)| known == name).unwrap();
            assert_eq!(*member, start);
            let at = member.as_ptr().addr() - bytes.as_ptr().addr();
            assert_eq!((at % 8, bytes[place + 60]), (0, name.as_bytes()[0]));
        }
    }

    #[test]
    fn members_are_even() {
        let bytes = library(Platform::X86_64Linux, b"xyz", b"", Vec::new()).unwrap();
        // The index has no symbol: its count alone.
        assert_eq!(&bytes[8..10], b"/ ");
        assert_eq!(&bytes[72..82], b"lib.rmeta/");
        // An object, which starts with its header.
        assert_eq!(&bytes[132..136], b"\x7fELF");
        assert_eq!(&bytes[196..199], b"xyz");
        let object = bytes.len() - 60;
        assert_eq!(&bytes[object..object + 7], b"unit.o/");
        assert_eq!(object % 2, 0);
    }

    #[test]
    fn members_read_back() {
        let entry = |name: &str, bytes: &'static [u8], defines: &[&str]| Entry {
            name: name.into(),
            parts: vec![bytes.into()],
            defines: defines.iter().map(|name| name.as_bytes().into()).collect(),
        };
        let bytes = gnu(&[
            entry("short.o", b"abc", &["one"]),
            entry("a-name-of-many-letters.o", b"de", &["two", "three"]),
            entry("another-name-of-many-letters.o", b"", &[]),
        ])
        .unwrap();
        let expected: [(&str, &[u8]); 3] = [
            ("short.o", b"abc"),
            ("a-name-of-many-letters.o", b"de"),
            ("another-name-of-many-letters.o", b""),
        ];
        let found = members(&bytes).unwrap();
        let found: Vec<_> = (found.iter())
            .map(|(name, bytes)| (name.as_str(), *bytes))
            .collect();
        assert_eq!(found, expected);
        // The index says where the member of each symbol begins.
        let place = |at: usize| {
            let at = 68 + 4 * at;
            u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap()) as usize
        };
        assert_eq!(place(0), 3);
        assert_eq!(&bytes[place(1)..place(1) + 8], b"short.o/");
        assert_eq!(&bytes[place(2)..place(2) + 3], b"/0 ");
        assert_eq!(place(2), place(3));
        assert_eq!(&bytes[84..98], b"one\0two\0three\0");
        assert!(members(b"!<arch>\nshort").is_err());
    }
}
