//! The static native libraries that a crate's archive carries: `#[link(kind =
//! "static")]` without `-bundle`. A client needs no `-L` for them. Their
//! objects become members beside the crate's own, and a linker takes the ones
//! that a program calls for. All those of a `+whole-archive` library are
//! linked, so that library is one member, which a link takes out again.

use std::path::{Path, PathBuf};

use super::archive::{self, Entry};
use super::files::{Mark, Trace};
use super::link;
use super::object;
use super::options::{NativeLibrary, Options};
use urc_frontend_rust::configuration::Platform;
use urc_frontend_rust::metadata::extent::MEMBER;
use urc_frontend_rust::metadata::pack::hash;

/// Whether an archive that has a crate's code has `library` as well.
pub fn is_bundled(library: &NativeLibrary) -> bool {
    library.is_static && !library.unbundled
}

/// A library that the archive of a crate holds as one member.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Packed {
    pub archive: PathBuf,
    pub member: String,
}

impl Packed {
    /// `library` in the `archive` of a crate, if that has it in one piece.
    pub fn of(library: &NativeLibrary, archive: &Path) -> Option<Packed> {
        (is_bundled(library) && library.whole_archive).then(|| Packed {
            archive: archive.to_owned(),
            member: link::file_name(library),
        })
    }

    /// The library's bytes.
    pub fn read(&self) -> Result<Vec<u8>, String> {
        let source = Source::open(&self.archive)?;
        let members = archive::members(&source.archive.bytes);
        let members = members.map_err(|why| failed(&self.archive, &why))?;
        let found = members.iter().find(|(name, _)| *name == self.member);
        let content = found.and_then(|(_, bytes)| object::content(bytes));
        content.map(<[u8]>::to_vec).ok_or_else(|| {
            let why = format!("it does not have the library `{}`", self.member);
            failed(&self.archive, &why)
        })
    }
}

/// The libraries that the archive of a crate with `libraries` carries, each
/// with its file.
pub fn sources<'l>(
    (options, provided): (&Options, &Path),
    libraries: &'l [NativeLibrary],
) -> Result<Vec<(&'l NativeLibrary, Source)>, String> {
    let bundled = libraries.iter().filter(|library| is_bundled(library));
    let found = bundled.map(|library| {
        let path = link::find((options, provided), library)?;
        Ok((library, Source::open(&path)?))
    });
    found.collect()
}

/// Adds `sources` to what decides the result of a unit: their files, and
/// that no folder before theirs has a library of the name.
pub fn record(trace: &mut Trace, at: (&Options, &Path), sources: &[(&NativeLibrary, Source)]) {
    for (library, source) in sources {
        let others = link::places(at, library).take_while(|path| path != source.path());
        trace.absent.extend(others);
        for file in std::iter::once(&source.archive).chain(&source.objects) {
            trace.files.push((file.path.clone(), hash(&[&file.bytes])));
            trace.marks.push(file.mark);
        }
    }
}

/// The members of the archive of a crate for `platform` that carries
/// `sources`.
pub fn members<'s>(
    platform: Platform,
    sources: &'s [(&NativeLibrary, Source)],
) -> Result<Vec<Entry<'s>>, String> {
    let mut entries = Vec::new();
    for (library, source) in sources {
        let explained = |why: String| failed(source.path(), &why);
        if library.whole_archive {
            let whole = source.whole(platform).map_err(explained)?;
            let (before, after) = object::around(platform, &whole, false);
            entries.push(Entry {
                name: link::file_name(library),
                parts: vec![before.into(), whole.into(), after.into()],
                defines: Vec::new(),
            });
            continue;
        }
        for (name, member) in source.members().map_err(explained)? {
            entries.push(entry(platform, name, member).map_err(explained)?);
        }
    }
    Ok(entries)
}

/// The member `name` with the bytes `object`.
pub fn entry(platform: Platform, name: String, object: &[u8]) -> Result<Entry<'_>, String> {
    Ok(Entry {
        name,
        parts: vec![object.into()],
        defines: match platform.is_wasm() {
            true => urc_codegen_wasm::command::definitions(object)?,
            false => (object::definitions(object).iter())
                .map(|name| name.to_vec())
                .collect(),
        },
    })
}

/// A file that goes into an archive.
pub struct Part {
    pub path: PathBuf,
    /// What it was before it was read.
    mark: Option<Mark>,
    bytes: Vec<u8>,
}

impl Part {
    fn read(path: PathBuf) -> Result<Part, String> {
        let mark = Mark::of(&path);
        let bytes = std::fs::read(&path)
            .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
        Ok(Part { path, mark, bytes })
    }
}

/// An archive whose objects another one takes.
pub struct Source {
    pub archive: Part,
    /// The objects of a thin archive, which only names them: other files.
    pub objects: Vec<Part>,
}

impl Source {
    pub fn open(path: &Path) -> Result<Source, String> {
        let archive = Part::read(path.to_owned())?;
        let mut objects = Vec::new();
        if let Some(names) = archive::thin_members(&archive.bytes) {
            for name in names.map_err(|why| failed(path, &why))? {
                objects.push(Part::read(path.with_file_name(name))?);
            }
        }
        Ok(Source { archive, objects })
    }

    pub fn path(&self) -> &Path {
        &self.archive.path
    }

    /// Its objects and their names, without a crate's metadata. Those of a
    /// library that it holds as one member are among them.
    pub fn members(&self) -> Result<Vec<(String, &[u8])>, String> {
        let name = |path: &Path| {
            path.file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into()
        };
        if archive::is_thin(&self.archive.bytes) {
            let objects = self.objects.iter();
            return Ok(objects.map(|one| (name(&one.path), &*one.bytes)).collect());
        }
        let mut objects = Vec::new();
        for (name, member) in archive::members(&self.archive.bytes)? {
            match object::content(member) {
                _ if name == MEMBER => {}
                Some(whole) => objects.extend(archive::members(whole)?),
                None => objects.push((name, member)),
            }
        }
        Ok(objects)
    }

    /// An archive with all of its objects in it.
    fn whole(&self, platform: Platform) -> Result<Vec<u8>, String> {
        if !archive::is_thin(&self.archive.bytes) {
            return Ok(self.archive.bytes.clone());
        }
        let members = self.members()?.into_iter();
        let entries = members.map(|(name, member)| entry(platform, name, member));
        archive::write(platform, &entries.collect::<Result<Vec<_>, _>>()?)
    }
}

pub fn failed(path: &Path, why: &str) -> String {
    format!("failed to add native library {}: {why}", path.display())
}
