//! What a link with a library's object needs of its metadata (version
//! 41): the native libraries it uses, the symbols it exports by name, the
//! crates it names (version 42) and the panic strategy and overflow checks
//! it was compiled with.

use super::wire::{Malformed, Reader, WResult, Writer};

/// The programs that a native library is for, by the C library's place in
/// them (`cfg(target_feature = "crt-static")` of `#[link]`). The program's
/// own command line decides, not the crate's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum When {
    #[default]
    Always = 0,
    /// The C library is in the program.
    Static = 1,
    /// The C library is a shared one.
    Shared = 2,
}

/// What a crate imports from a library of Windows without a file that
/// describes the library (`raw-dylib`).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Import {
    /// The linker's name.
    pub name: String,
    /// Its number in the library, which then has no name for it.
    pub ordinal: Option<u16>,
    /// Whether it is a function, and not a static.
    pub is_function: bool,
}

/// A native library, as `#[link]` or `-l` names it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct NativeLibrary {
    pub name: String,
    pub is_static: bool,
    /// A framework of macOS.
    pub is_framework: bool,
    /// A library of Windows that a link needs no file of: `imports` says all.
    pub is_raw: bool,
    pub imports: Vec<Import>,
    /// Not a library: its name is an argument for the linker (`link-arg`).
    pub is_argument: bool,
    /// Its name is a file's.
    pub verbatim: bool,
    /// All of a static library is linked, not what is needed of it.
    pub whole_archive: bool,
    /// A dynamic library is linked only if something needs it.
    pub as_needed: bool,
    /// A static library stays outside of an archive that has the crate's
    /// code (`-bundle`).
    pub unbundled: bool,
    /// A shared library made of the crate shows a static one's symbols.
    pub export_symbols: bool,
    pub when: When,
}

impl NativeLibrary {
    /// Whether another byte of a crate's metadata tells more of it.
    fn is_rare(&self) -> bool {
        self.is_framework || self.is_raw || self.when != When::Always
    }

    /// Whether it is for a program that has the C library in it, if
    /// `static_c`, or for one that has not.
    pub fn is_for(&self, static_c: bool) -> bool {
        match self.when {
            When::Always => true,
            When::Static => static_c,
            When::Shared => !static_c,
        }
    }
}

/// A library's link contract.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Link {
    pub unwind: bool,
    /// Whether its integer arithmetic checks for overflow: what its
    /// bodies do in a client too, but those that inherit the client's
    /// ([`super::HEAD_INHERITS`]).
    pub checks: bool,
    pub libraries: Vec<NativeLibrary>,
    /// The linker names of the definitions it exports.
    pub exports: Vec<String>,
    /// The crates its source names, by their places among its metadata's
    /// dependencies. As rustc loads the crates that are named, a program
    /// is linked with these and theirs.
    pub uses: Vec<u32>,
    /// The linker names of the statics `#[used]` keeps: a link takes the
    /// crate's object for them, whatever else needs it (version 43).
    pub kept: Vec<String>,
}

/// How a linked dylib consumed one dependency of its crate graph (version 49).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum DepLink {
    /// Dependency was not linked into the dylib.
    NotLinked = 0,
    /// Dependency's archive was linked statically into the dylib.
    Static = 1,
    /// Dependency was linked dynamically (`DT_NEEDED`).
    Dynamic = 2,
    /// Dependency was provided transitively inside another dynamically linked dylib.
    IncludedFromDylib = 3,
}

impl DepLink {
    pub fn of(tag: u8) -> WResult<DepLink> {
        Ok(match tag {
            0 => DepLink::NotLinked,
            1 => DepLink::Static,
            2 => DepLink::Dynamic,
            3 => DepLink::IncludedFromDylib,
            _ => return Err(Malformed("invalid metadata dylib dependency format")),
        })
    }
}

/// Encodes `section::DYLIB_DEPS`: empty for non-dylib artifacts (`None`), or
/// tag `1`, count and one [`DepLink`] byte per graph dependency for a linked
/// dylib (`Some`).
pub fn write_dylib_deps(w: &mut Writer, deps: Option<&[DepLink]>) {
    let Some(deps) = deps else {
        return;
    };
    w.u8(1);
    w.u32(deps.len() as u32);
    for &dep in deps {
        w.u8(dep as u8);
    }
}

/// Decodes `section::DYLIB_DEPS`, validating that a linked dylib lists one
/// format for each of `expected_deps` dependencies.
pub fn read_dylib_deps(r: &mut Reader<'_>, expected_deps: usize) -> WResult<Option<Vec<DepLink>>> {
    if r.is_done() {
        return Ok(None);
    }
    if r.u8()? != 1 {
        return Err(Malformed("invalid metadata dylib dependencies"));
    }
    let n = r.count(1)?;
    if n as usize != expected_deps {
        return Err(Malformed("invalid metadata dylib dependencies"));
    }
    let deps = r.list(n, |r| DepLink::of(r.u8()?))?;
    if !r.is_done() {
        return Err(Malformed("invalid metadata dylib dependencies"));
    }
    Ok(Some(deps))
}

/// The function a `#[global_allocator]` defines ([`crate::expand`]'s
/// `allocator`).
const ALLOCATOR: &str = "__rust_alloc";

/// What a crate exports for the other crates of a program alone: the
/// functions of a `#[global_allocator]`, and the `#[panic_handler]`.
const INTERNAL: [&str; 7] = [
    ALLOCATOR,
    "__rust_alloc_error_handler",
    "__rust_alloc_zeroed",
    "__rust_dealloc",
    "__rust_no_alloc_shim_is_unstable_v2",
    "__rust_realloc",
    "panic_impl",
];

impl Link {
    /// Whether the crate has the program's `#[global_allocator]`.
    pub fn allocates(&self) -> bool {
        self.exports.iter().any(|name| name == ALLOCATOR)
    }

    /// The linker names that a shared library with the crate shows to others.
    pub fn shown(&self) -> impl Iterator<Item = &String> {
        (self.exports.iter()).filter(|name| !INTERNAL.contains(&name.as_str()))
    }

    pub fn write(&self, w: &mut Writer) {
        self.write_section(w, true);
    }

    /// Writes the `section::LINK` payload, recording whether `self.uses` is an
    /// authoritative dependency use set (`uses_recorded`) or usage information
    /// is unavailable (e.g. hosted sysroot crates).
    pub fn write_section(&self, w: &mut Writer, uses_recorded: bool) {
        w.u8(u8::from(self.unwind) | u8::from(self.checks) << 1 | u8::from(uses_recorded) << 2);
        w.u32(self.libraries.len() as u32);
        for library in &self.libraries {
            w.str(&library.name);
            w.u8(u8::from(library.is_static)
                | u8::from(library.verbatim) << 1
                | u8::from(library.whole_archive) << 2
                | u8::from(library.as_needed) << 3
                | u8::from(library.unbundled) << 4
                | u8::from(library.export_symbols) << 5
                | u8::from(library.is_argument) << 6
                | u8::from(library.is_rare()) << 7);
            if library.is_rare() {
                w.u8(library.when as u8
                    | u8::from(library.is_framework) << 4
                    | u8::from(library.is_raw) << 5);
            }
            if library.is_raw {
                w.u32(library.imports.len() as u32);
                for import in &library.imports {
                    w.str(&import.name);
                    w.u8(u8::from(import.is_function) | u8::from(import.ordinal.is_some()) << 1);
                    if let Some(ordinal) = import.ordinal {
                        w.u16(ordinal);
                    }
                }
            }
        }
        w.u32(self.exports.len() as u32);
        self.exports.iter().for_each(|name| w.str(name));
        w.u32(self.uses.len() as u32);
        self.uses.iter().for_each(|&at| w.u32(at));
        w.u32(self.kept.len() as u32);
        self.kept.iter().for_each(|name| w.str(name));
    }

    pub fn read(r: &mut Reader<'_>) -> WResult<Link> {
        Self::read_section(r).map(|(link, _)| link)
    }

    /// Reads the `section::LINK` payload together with `uses_recorded`.
    pub fn read_section(r: &mut Reader<'_>) -> WResult<(Link, bool)> {
        let bits = r.u8()?;
        if bits > 7 {
            return Err(Malformed("invalid metadata link contract"));
        }
        let n = r.count(5)?;
        let mut libraries = Vec::with_capacity(n as usize);
        for _ in 0..n {
            let name = r.str()?.to_owned();
            let bits = r.u8()?;
            let more = if bits & 128 != 0 { r.u8()? } else { 0 };
            let when = match more & 15 {
                0 => When::Always,
                1 => When::Static,
                2 => When::Shared,
                _ => return Err(Malformed("invalid metadata native library")),
            };
            let is_raw = more & 32 != 0;
            let count = if is_raw { r.count(5)? } else { 0 };
            let imports = r.list(count, |r| {
                let (name, bits) = (r.str()?.to_owned(), r.u8()?);
                Ok(Import {
                    name,
                    ordinal: (bits & 2 != 0).then(|| r.u16()).transpose()?,
                    is_function: bits & 1 != 0,
                })
            })?;
            libraries.push(NativeLibrary {
                name,
                is_static: bits & 1 != 0,
                is_framework: more & 16 != 0,
                is_raw,
                imports,
                verbatim: bits & 2 != 0,
                whole_archive: bits & 4 != 0,
                as_needed: bits & 8 != 0,
                unbundled: bits & 16 != 0,
                export_symbols: bits & 32 != 0,
                is_argument: bits & 64 != 0,
                when,
            });
        }
        let n = r.count(4)?;
        let exports = (0..n).map(|_| r.str().map(str::to_owned));
        let exports = exports.collect::<WResult<_>>()?;
        let n = r.count(4)?;
        let uses = r.list(n, |r| r.u32())?;
        let n = r.count(4)?;
        let kept = (0..n).map(|_| r.str().map(str::to_owned));
        Ok((
            Link {
                unwind: bits & 1 != 0,
                checks: bits & 2 != 0,
                libraries,
                exports,
                uses,
                kept: kept.collect::<WResult<_>>()?,
            },
            bits & 4 != 0,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::super::wire::{Reader, Writer};
    use super::{DepLink, Import, Link, NativeLibrary, When, read_dylib_deps, write_dylib_deps};

    #[test]
    fn a_contract_reads_back() {
        let library = NativeLibrary {
            name: "z".into(),
            is_static: true,
            whole_archive: true,
            unbundled: true,
            ..NativeLibrary::default()
        };
        let shared = NativeLibrary {
            name: "c".into(),
            when: When::Shared,
            ..NativeLibrary::default()
        };
        assert!(shared.is_for(false) && !shared.is_for(true) && library.is_for(true));
        let import = |name: &str, ordinal| Import {
            name: name.into(),
            ordinal,
            is_function: ordinal.is_none(),
        };
        let raw = NativeLibrary {
            name: "w.dll".into(),
            verbatim: true,
            is_raw: true,
            imports: vec![import("f", None), import("g", Some(7))],
            ..NativeLibrary::default()
        };
        let link = Link {
            unwind: true,
            checks: true,
            libraries: vec![library, shared, raw],
            exports: vec!["a".into(), "__rust_alloc".into()],
            uses: vec![0, 2],
            kept: vec!["b".into()],
        };
        let mut w = Writer::default();
        link.write(&mut w);
        let mut r = Reader::new(&w.buf, 0);
        assert_eq!(Link::read(&mut r), Ok(link.clone()));
        assert!(r.is_done() && link.allocates());
    }

    #[test]
    fn uses_recorded_distinguishes_empty_from_unavailable() {
        let empty = Link::default();
        for recorded in [false, true] {
            let mut w = Writer::default();
            empty.write_section(&mut w, recorded);
            let mut r = Reader::new(&w.buf, 0);
            assert_eq!(Link::read_section(&mut r), Ok((empty.clone(), recorded)));
            assert!(r.is_done());
        }
    }

    #[test]
    fn dylib_deps_round_trip_and_validate() {
        let mut w = Writer::default();
        write_dylib_deps(&mut w, None);
        let mut r = Reader::new(&w.buf, 0);
        assert_eq!(read_dylib_deps(&mut r, 3), Ok(None));

        let formats = [
            DepLink::Static,
            DepLink::Dynamic,
            DepLink::IncludedFromDylib,
            DepLink::NotLinked,
        ];
        let mut w = Writer::default();
        write_dylib_deps(&mut w, Some(&formats));
        let mut r = Reader::new(&w.buf, 0);
        assert_eq!(read_dylib_deps(&mut r, 4), Ok(Some(formats.to_vec())));
        let mut r = Reader::new(&w.buf, 0);
        assert!(read_dylib_deps(&mut r, 3).is_err());
    }
}
