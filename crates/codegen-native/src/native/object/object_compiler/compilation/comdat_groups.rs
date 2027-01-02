//! The groups of sections that linkers keep or drop together.
use super::*;

impl ObjectCompiler<'_> {
    pub(super) fn add_groups(&mut self, p: &Program, out: &mut ObjectFile) -> Result<(), Error> {
        let section_count = out.sections.len();
        let mut exports = Vec::<Vec<u32>>::new();
        crate::compat::cpp_try!(vector::resize_default(&mut exports, section_count));
        let mut grouped = Vec::new();
        crate::compat::cpp_try!(vector::resize(&mut grouped, section_count, 0u8));
        for &symbol in &self.grouped_ {
            let section = (&self.placement_)[self.slot(symbol) as usize].section;
            grouped[section as usize] = 1;
        }
        for (k, symbol) in out.symbols.iter().enumerate() {
            if (symbol.section as usize) < grouped.len()
                && grouped[symbol.section as usize] != 0
                && symbol.binding != Binding::Local
            {
                crate::compat::cpp_try!(vector::push(
                    &mut exports[symbol.section as usize],
                    k as u32,
                ));
            }
        }
        for i in 0..self.grouped_.len() {
            let symbol = (&self.grouped_)[i];
            let mut group = object::Group {
                signature: crate::compat::cpp_try!(self.object_symbol(p, out, symbol)),
                plain: !self.comdat_definition(p, symbol),
                sections: Vec::new(),
            };
            let section = (&self.placement_)[self.slot(symbol) as usize].section;
            let names = &mut exports[section as usize];
            if self.image_.target == Target::Linux && names.len() > 1 {
                crate::compat::sort::sort(names, |a, b| {
                    out.symbol_name_cstr(a) < out.symbol_name_cstr(b)
                });
                let mut key =
                    crate::compat::cpp_try!(ByteString::from_bytes(b"__cppgm_comdat_exports."));
                for &name in names.iter() {
                    let text = out.symbol_name_cstr(name).to_bytes();
                    let length = crate::compat::cpp_try!(crate::compat::decimal::unsigned(
                        text.len() as u64,
                    ));
                    crate::compat::cpp_try!(key.append(length.as_bytes()));
                    crate::compat::cpp_try!(key.push_back(b':'));
                    crate::compat::cpp_try!(key.append(text));
                }
                let mut signature = (&out.symbols)[group.signature as usize];
                signature.name = crate::compat::cpp_try!((*out).add_string_string(&key));
                signature.size = 0;
                signature.binding = Binding::Local;
                signature.r#type = SymbolType::None;
                group.signature = crate::compat::cpp_try!((*out).add_symbol(&signature));
            }
            crate::compat::cpp_try!(vector::push(&mut group.sections, section));
            (&mut out.sections)[section as usize].group = out.groups.len() as u32;
            crate::compat::cpp_try!(vector::push(&mut out.groups, group));
        }
        for member in &self.group_members_ {
            let section = (&self.placement_)[self.slot(member.0) as usize].section;
            let g = out.sections[section as usize].group as usize;
            if g >= self.grouped_.len() {
                return Err(crate::compat::cpp_try!(InternalError::from_cstr(
                    c"an LSDA of a function without its group",
                    InternalError::kNoLocation,
                ))
                .into());
            }
            crate::compat::cpp_try!(vector::push(&mut (&mut out.groups)[g].sections, member.1,));
            (&mut out.sections)[member.1 as usize].group = g as u32;
        }
        // Microsoft's linker drops the members of a group with its first section.
        if target_model_h::is_msvc(self.image_.target) {
            // A thread's storage lies between the runtime's `.tls` and
            // `.tls$ZZZ`, so a variable's section has no suffix.
            let tls = out.add_string(b".tls$")?;
            for section in &mut out.sections {
                if matches!(section.kind, SectionKind::TlsData | SectionKind::TlsBss) {
                    section.name = tls;
                    section.named = true;
                }
            }
            for group in &out.groups {
                for &member in &group.sections[1..] {
                    out.sections[member as usize].associated = group.sections[0];
                }
            }
        }
        for &(owner, member) in &self.associated_ {
            let section = (&self.placement_)[self.slot(owner) as usize].section;
            if grouped.get(section as usize).copied().unwrap_or(0) == 0 {
                return Err(BackendError::from_cstr(
                    c"unsupported: an initializer of a selectable variable in a named section",
                )?
                .into());
            }
            let g = out.sections[section as usize].group;
            vector::push(&mut out.groups[g as usize].sections, member)?;
            out.sections[member as usize].group = g;
            out.sections[member as usize].associated = section;
        }
        for c in &self.cells_ {
            if c.shared {
                let mut group = object::Group {
                    signature: c.symbol,
                    plain: false,
                    sections: Vec::new(),
                };
                crate::compat::cpp_try!(vector::push(&mut group.sections, c.section));
                (&mut out.sections)[c.section as usize].group = out.groups.len() as u32;
                crate::compat::cpp_try!(vector::push(&mut out.groups, group,));
            }
        }
        Ok(())
    }
}
