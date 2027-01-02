//! A changed object that a patcher loads has to find the constants it had by
//! name: each gets a section and Clang's name for it, and any object's serves.
use super::*;

impl ObjectCompiler<'_> {
    /// Moves the constants of a hotpatch object out of the shared `.rdata`.
    pub(super) fn name_constants(&mut self, out: &mut ObjectFile) -> Result<(), Error> {
        if !self.emitter_.code_options_.hotpatch || !target_model_h::is_msvc(self.image_.target) {
            return Ok(());
        }
        let mut made = std::collections::HashMap::new();
        for at in 0..self.image_.constant_list_.len() {
            let (symbol, size) = self.image_.constant_list_[at];
            let prefix: &[u8] = match size {
                4 | 8 => b"__real@",
                16 => b"__xmm@",
                32 => b"__ymm@",
                _ => continue,
            };
            let offset = self.image_.symbol(symbol).offset as usize;
            let bytes = self.image_.rodata_[offset..offset + size as usize].to_vec();
            let mut name = prefix.to_vec();
            for byte in bytes.iter().rev() {
                for digit in [byte >> 4, byte & 15] {
                    name.push(b"0123456789abcdef"[usize::from(digit)]);
                }
            }
            let slot = self.slot(symbol) as usize;
            let (section, added) = match made.get(&name) {
                Some(&found) => found,
                None => {
                    let section =
                        out.add_section_name(c".rdata", SectionKind::Rodata, size.into())?;
                    let own = &mut out.sections[section as usize];
                    vector::insert_copy(&mut own.bytes, &bytes)?;
                    own.size = u64::from(size);
                    let spelled = out.add_string(&name)?;
                    let added = out.add_symbol(&object::Symbol {
                        name: spelled,
                        binding: Binding::Weak,
                        r#type: SymbolType::Object,
                        section,
                        size: u64::from(size),
                        ..Default::default()
                    })?;
                    self.patch_constants_.push((added, section));
                    made.insert(name, (section, added));
                    (section, added)
                }
            };
            self.placement_[slot] = Placement {
                section,
                offset: 0,
                size: 0,
            };
            self.object_symbol_.set_at(slot, added);
        }
        Ok(())
    }

    /// After the other groups, whose indexes `add_groups` relies on.
    pub(super) fn group_constants(&mut self, out: &mut ObjectFile) -> Result<(), Error> {
        for &(signature, section) in &self.patch_constants_ {
            let mut group = object::Group {
                signature,
                plain: false,
                sections: Vec::new(),
            };
            vector::push(&mut group.sections, section)?;
            out.sections[section as usize].group = out.groups.len() as u32;
            vector::push(&mut out.groups, group)?;
        }
        Ok(())
    }
}
