//! `__declspec(dllimport)`: the address of another image's symbol is what its
//! `__imp_` cell holds, which the import library defines. Direct calls keep
//! the name itself, for which the library has a thunk; code that takes a
//! function's address loads the cell too.

use super::super::ir_symbol_model_h::DLL_IMPORT;
use super::*;

impl ObjectCompiler<'_> {
    pub(super) fn import_relocations(
        &mut self,
        p: &Program,
        out: &mut ObjectFile,
    ) -> Result<(), Error> {
        // Of each of the object's symbols: whether it is imported, and how
        // relocations use it.
        const IMPORTED: u8 = 1;
        const BY_CELL: u8 = 2;
        const DIRECT: u8 = 4;
        let by_cell = |kind| {
            matches!(
                kind,
                object::R_X86_64_GOTPCREL
                    | object::R_X86_64_GOTPCRELX
                    | object::R_X86_64_REX_GOTPCRELX
            )
        };
        let mut imports = Vec::new();
        let mut uses = Vec::new();
        for s in 0..p.symbols.len() as u32 {
            let symbol = &p.symbols[s as usize];
            if symbol.metadata.facts.dll != DLL_IMPORT
                || !matches!(
                    symbol.kind,
                    SymbolKind::GlobalDeclaration | SymbolKind::FunctionDeclaration
                )
            {
                continue;
            }
            let known = self.object_symbol_.at(self.slot(s) as usize);
            if known != 0 {
                uses.resize(out.symbols.len(), 0u8);
                uses[known as usize] = IMPORTED;
                imports.push(known);
            }
        }
        if imports.is_empty() {
            return Ok(());
        }
        for section in &mut out.sections {
            for asked in &mut section.relocations {
                let used = &mut uses[asked.symbol as usize];
                if *used & IMPORTED != 0 && load_address(&mut section.bytes, asked) {
                    asked.r#type = object::R_X86_64_GOTPCREL;
                }
                *used |= if by_cell(asked.r#type) {
                    BY_CELL
                } else {
                    DIRECT
                };
            }
        }
        let mut cells = vec![0u32; uses.len()];
        for symbol in imports {
            let used = uses[symbol as usize];
            if used & BY_CELL == 0 || cells[symbol as usize] != 0 {
                continue;
            }
            let mut name = b"__imp_".to_vec();
            name.extend_from_slice(out.symbol_name_cstr(symbol).to_bytes());
            let name = crate::compat::cpp_try!(out.add_string(&name));
            cells[symbol as usize] = if used & DIRECT == 0 {
                // No library defines the plain name of a variable, so the
                // object must not ask for it.
                out.symbols[symbol as usize].name = name;
                symbol
            } else {
                let symbol = object::Symbol {
                    name,
                    binding: Binding::Global,
                    ..object::Symbol::default()
                };
                crate::compat::cpp_try!(out.add_symbol(&symbol))
            };
        }
        for section in &mut out.sections {
            for relocation in &mut section.relocations {
                let cell = cells[relocation.symbol as usize];
                if cell != 0 && by_cell(relocation.r#type) {
                    relocation.symbol = cell;
                    relocation.r#type = object::R_X86_64_PC32;
                }
            }
        }
        Ok(())
    }
}

/// Turns the `lea symbol(%rip), reg` that `asked` belongs to into a load,
/// which takes the same bytes.
fn load_address(bytes: &mut [u8], asked: &object::Relocation) -> bool {
    let at = asked.offset as usize;
    if asked.r#type != object::R_X86_64_PC32 && asked.r#type != object::R_X86_64_PLT32 {
        return false;
    }
    // REX.W, the opcode, and a ModRM byte that addresses from %rip.
    let Some(&mut [rex, ref mut opcode, modrm]) =
        at.checked_sub(3).and_then(|from| bytes.get_mut(from..at))
    else {
        return false;
    };
    if rex & !4 != 0x48 || *opcode != 0x8d || modrm & 0xc7 != 5 {
        return false;
    }
    *opcode = 0x8b;
    true
}
