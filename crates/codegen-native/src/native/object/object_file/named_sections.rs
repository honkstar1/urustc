//! The sections whose names the source gives.
use super::allocation_cpp::Error;
use super::backend_error_h::BackendError;
use super::lowir_startup_sections_h::{finalizer_section, initializer_section};
use super::object_file_h::{ObjectFile, SectionKind};
use crate::compat::{BadAlloc, ordered_map::OrderedMap};
use std::ffi::CStr;

/// The sections of an object by name and kind. A linker joins sections of one
/// name, but in an object each has its own flags: a function and a variable
/// in `.mine` need two.
#[derive(Default)]
pub struct NamedSections {
    index_: OrderedMap<(u32, u8), u32>,
}

/// Whether `name` is one of `families`, or continues one after a dot.
fn member(name: &[u8], families: &[&[u8]]) -> bool {
    families.iter().any(|family| {
        let rest = name.strip_prefix(*family);
        rest.is_some_and(|rest| rest.is_empty() || rest[0] == b'.')
    })
}

/// The kind of the section `name` when it holds contents of the kind `kind`.
/// Linkers know some names, whose sections need the kind that belongs to them.
/// `zero` tells whether all bytes of the contents are zero.
fn kind_by_name(name: &CStr, kind: SectionKind, zero: bool) -> Result<SectionKind, Error> {
    let bytes = name.to_bytes();
    let thread = matches!(kind, SectionKind::TlsData | SectionKind::TlsBss);
    let zeros = bytes.starts_with(b".gnu.linkonce.b.") || member(bytes, &[b".bss", b".sbss"]);
    let thread_zeros = member(bytes, &[b".tbss"]);
    if zeros || thread_zeros {
        if !zero || kind == SectionKind::Text {
            return Err(BackendError::from_cstr(c"a .bss section holds only zeros")?.into());
        }
        if thread != thread_zeros {
            return Err(misplaced_thread_storage()?);
        }
        return Ok(if thread {
            SectionKind::TlsBss
        } else {
            SectionKind::Bss
        });
    }
    if !thread && member(bytes, &[b".tdata"]) {
        return Err(misplaced_thread_storage()?);
    }
    let mut priority = 0;
    Ok(match kind {
        SectionKind::TlsBss => SectionKind::TlsData,
        SectionKind::Rodata | SectionKind::Data | SectionKind::Bss => {
            if initializer_section(name, &mut priority) {
                SectionKind::InitArray
            } else if finalizer_section(name, &mut priority) {
                SectionKind::FiniArray
            } else if kind == SectionKind::Bss {
                SectionKind::Data
            } else {
                kind
            }
        }
        _ => kind,
    })
}

fn misplaced_thread_storage() -> Result<Error, BadAlloc> {
    Ok(
        BackendError::from_cstr(c"thread-local variables and others cannot share a section")?
            .into(),
    )
}

impl NamedSections {
    /// The section of `out` that is called `name`, the spelling of the number
    /// `id`, for contents of the kind `kind`. The section's own kind can differ.
    pub fn place(
        &mut self,
        out: &mut ObjectFile,
        (id, name): (u32, &CStr),
        kind: SectionKind,
        zero: bool,
    ) -> Result<u32, Error> {
        let kind = kind_by_name(name, kind, zero)?;
        let key = (id, kind as u8);
        let (index, inserted) = self
            .index_
            .emplace_copy_entry(&key, || Ok::<_, BadAlloc>((key, 0)))?;
        if inserted {
            *index = Self::add(out, name, kind)?;
        }
        Ok(*index)
    }

    /// Like `place`, but a section that nothing else shares, such as one that
    /// linkers keep or drop with its symbol.
    pub fn separate(
        out: &mut ObjectFile,
        name: &CStr,
        kind: SectionKind,
        zero: bool,
    ) -> Result<u32, Error> {
        let kind = kind_by_name(name, kind, zero)?;
        Ok(Self::add(out, name, kind)?)
    }

    fn add(out: &mut ObjectFile, name: &CStr, kind: SectionKind) -> Result<u32, BadAlloc> {
        let index = out.add_section_name(name, kind, 1)?;
        let section = &mut out.sections[index as usize];
        section.elf_note = name.to_bytes().starts_with(b".note");
        section.named = true;
        Ok(index)
    }
}
