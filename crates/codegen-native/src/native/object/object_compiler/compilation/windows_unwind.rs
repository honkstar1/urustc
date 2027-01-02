//! The unwind tables in the objects of 64-bit Windows.
use super::*;

impl ObjectCompiler<'_> {
    /// The tables of Windows: a list of the functions, and what each does with
    /// its frame, which its exception table follows.
    pub(super) fn place_windows_unwind(
        &mut self,
        p: &Program,
        out: &mut ObjectFile,
    ) -> Result<(), Error> {
        let mut shared = None;
        for u in 0..self.unwind_.len() {
            let entry = (&self.unwind_)[u];
            let range = (&self.ranges_)[entry.range as usize];
            if range.dropped {
                continue;
            }
            if entry.types_count != 0 {
                return Err(BackendError::from_cstr(
                    c"unsupported on 64-bit Windows: a handler of some types",
                )?
                .into());
            }
            // Such a table belongs to C++ exceptions, whose runtime for this
            // target is not the one these objects would call.
            if entry.lsda_count != 0 && target_model_h::is_msvc(p.target) {
                return Err(BackendError::from_cstr(
                    c"unsupported for x86_64-pc-windows-msvc: C++ exception handling \
                      (throw, catch, noexcept and destructors during unwinding); \
                      compile with -fno-exceptions",
                )?
                .into());
            }
            let comdat = range.symbol < self.program_symbols_
                && (self.comdat_definition(p, range.symbol)
                    || self.sole_definition(p, range.symbol));
            let (functions, frames) = match shared.filter(|_| !comdat) {
                Some(sections) => sections,
                None => {
                    let functions = out.add_section_name(c".pdata", SectionKind::Rodata, 4)?;
                    let frames = out.add_section_name(c".xdata", SectionKind::Rodata, 4)?;
                    if comdat {
                        for section in [functions, frames] {
                            vector::push(&mut self.group_members_, (range.symbol, section))?;
                        }
                    } else {
                        shared = Some((functions, frames));
                    }
                    (functions, frames)
                }
            };
            let mut place = |offset, target_section, addend| {
                let relocation = UnwindRelocation {
                    section: functions,
                    offset,
                    cell: kNoCell,
                    target_section,
                    addend,
                };
                vector::push(&mut self.unwind_relocations_, relocation)
            };
            let list = out.sections[functions as usize].bytes.len() as u64;
            let frame = align_up(out.sections[frames as usize].bytes.len() as u64, 4);
            place(list, range.section, range.base as i64)?;
            let end = range.base.wrapping_add(u64::from(entry.code_bytes));
            place(list + 4, range.section, end as i64)?;
            place(list + 8, frames, frame as i64)?;
            let section = &mut out.sections[functions as usize];
            vector::insert_copy(&mut section.bytes, &[0; 12])?;
            section.size = section.bytes.len() as u64;
            let section = &mut out.sections[frames as usize];
            vector::resize(&mut section.bytes, frame as usize, 0)?;
            let first = entry.cfi_first as usize;
            let codes = &(&self.cfi_pool_)[first..first + entry.cfi_count as usize];
            vector::insert_copy(&mut section.bytes, codes)?;
            let handler = section.bytes.len() as u64;
            let first = entry.lsda_first as usize;
            let table = &(&self.lsda_pool_)[first..first + entry.lsda_count as usize];
            vector::insert_copy(&mut section.bytes, table)?;
            section.size = section.bytes.len() as u64;
            if entry.cxx != 0 {
                let place = windows_cxx_tables::Place {
                    frame: entry.cxx - 1,
                    range,
                    comdat,
                    functions,
                    frames,
                };
                self.place_cxx_tables(out, place)?;
            }
            if entry.lsda_count != 0 {
                let personality = self.cell(self.personality_)?;
                let relocation = UnwindRelocation {
                    section: frames,
                    offset: handler - 4,
                    cell: personality,
                    target_section: 0,
                    addend: 0,
                };
                vector::push(&mut self.unwind_relocations_, relocation)?;
            }
            #[cfg(not(feature = "telemetry-off"))]
            {
                let bytes = 12 + u64::from(entry.cfi_count) + u64::from(entry.lsda_count);
                self.stats_.unwind_bytes = self.stats_.unwind_bytes.wrapping_add(bytes);
            }
        }
        Ok(())
    }
}
