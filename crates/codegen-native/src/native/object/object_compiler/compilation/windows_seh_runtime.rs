//! The two routines through which `__try` regions run on 64-bit Windows.
//!
//! The front end makes functions of a guarded body, its filter and its
//! `__finally` block, which reach their function's locals through `env`. The
//! routines call them inside the only ranges that have scope tables:
//!
//! - `__urc_seh_try(env, body, filter)`: `body(env)`'s value, or -1 once
//!   `filter(pointers, env)` had the exception caught.
//! - `__urc_seh_finally(env, body, fin)`: `body(env)`'s value, after which and
//!   during an unwind `fin(abnormal, env)` runs.
use super::object;
use crate::compat::{BadAlloc, vector};
use crate::object_file_h::{
    Binding, Group, ObjectFile, Relocation, SectionKind, Symbol, SymbolType, kUndefinedSection,
};

/// `sub rsp, 56`, keep `env` and the third argument at `[rsp + 32]` and
/// `[rsp + 40]`, `call rdx`, `nop`.
const ENTRY: &[u8] = &[
    0x48, 0x83, 0xec, 0x38, 0x48, 0x89, 0x4c, 0x24, 0x20, 0x4c, 0x89, 0x44, 0x24, 0x28, 0xff, 0xd2,
    0x90,
];
/// The range of the call in [`ENTRY`], its return address included.
const GUARDED: (u32, u32) = (14, 17);
/// `add rsp, 56; ret`
const LEAVE: &[u8] = &[0x48, 0x83, 0xc4, 0x38, 0xc3];
/// `mov eax, -1`, where execution goes on after a caught exception.
const CAUGHT: &[u8] = &[0xb8, 0xff, 0xff, 0xff, 0xff];
/// What the system calls as `(first, frame)`: calls the third argument as
/// `(first, env)`. `mov rax, [rdx + 40]; mov rdx, [rdx + 32]; jmp rax`
const THUNK: &[u8] = &[0x48, 0x8b, 0x42, 0x28, 0x48, 0x8b, 0x52, 0x20, 0xff, 0xe0];
/// Keep the value, `fin(value != 0, env)`, give the value back.
const AFTER: &[u8] = &[
    0x89, 0x44, 0x24, 0x30, 0x31, 0xc9, 0x85, 0xc0, 0x0f, 0x95, 0xc1, 0x48, 0x8b, 0x54, 0x24, 0x20,
    0xff, 0x54, 0x24, 0x28, 0x8b, 0x44, 0x24, 0x30,
];
/// Version 1 with a handler for exceptions and unwinds; a prologue of four
/// bytes with one code: 56 bytes reserved.
const UNWIND: &[u8] = &[0x19, 4, 1, 0, 4, 0x62, 0, 0];

pub(super) fn symbol_named(out: &ObjectFile, name: &[u8]) -> Option<u32> {
    (1..out.symbols.len() as u32).find(|&at| {
        out.symbols[at as usize].section == kUndefinedSection
            && out.symbol_name_cstr(at).to_bytes() == name
    })
}

/// Defines those of the routines that the object refers to.
pub(super) fn add_seh_runtime(out: &mut ObjectFile) -> Result<(), BadAlloc> {
    let wanted = [
        symbol_named(out, b"__urc_seh_try"),
        symbol_named(out, b"__urc_seh_finally"),
    ];
    if wanted == [None, None] {
        return Ok(());
    }
    let personality = crate::target_model_h::windows_runtime::SEH_HANDLER;
    let handler = match symbol_named(out, personality) {
        Some(symbol) => symbol,
        None => {
            let name = out.add_string(personality)?;
            out.add_symbol(&Symbol {
                name,
                binding: Binding::Global,
                r#type: SymbolType::Function,
                ..Symbol::default()
            })?
        }
    };
    let local = |out: &mut ObjectFile, section, value| {
        out.add_symbol(&Symbol {
            section,
            value,
            ..Symbol::default()
        })
    };
    for (at, routine) in wanted.iter().enumerate() {
        let Some(symbol) = *routine else { continue };
        let text = out.add_section_name(c".text", SectionKind::Text, 16)?;
        let tables = out.add_section_name(c".xdata", SectionKind::Rodata, 4)?;
        let functions = out.add_section_name(c".pdata", SectionKind::Rodata, 4)?;
        let code_base = local(out, text, 0)?;
        let table_base = local(out, tables, 0)?;
        let finally = at == 1;
        let code = &mut out.sections[text as usize].bytes;
        let start = code.len().next_multiple_of(16);
        vector::resize(code, start, 0xcc)?;
        vector::insert_copy(code, ENTRY)?;
        if finally {
            vector::insert_copy(code, AFTER)?;
        }
        vector::insert_copy(code, LEAVE)?;
        let caught = code.len() - start;
        if !finally {
            vector::insert_copy(code, CAUGHT)?;
            vector::insert_copy(code, LEAVE)?;
        }
        let thunk = code.len() - start;
        if finally {
            // `movzx ecx, cl`: the system passes a byte.
            vector::insert_copy(code, &[0x0f, 0xb6, 0xc9])?;
        }
        vector::insert_copy(code, THUNK)?;
        let end = code.len();
        out.sections[text as usize].size = end as u64;

        let frame = out.sections[tables as usize].bytes.len();
        let table = &mut out.sections[tables as usize];
        vector::insert_copy(&mut table.bytes, UNWIND)?;
        // The handler, one scope: its range, filter or `__finally`, and where
        // execution goes on (none for `__finally`).
        vector::insert_copy(&mut table.bytes, &[0; 4])?;
        vector::insert_copy(&mut table.bytes, &1u32.to_le_bytes())?;
        vector::insert_copy(&mut table.bytes, &[0; 16])?;
        table.size = table.bytes.len() as u64;
        let entry = out.sections[functions as usize].bytes.len();
        let list = &mut out.sections[functions as usize];
        vector::insert_copy(&mut list.bytes, &[0; 12])?;
        list.size = list.bytes.len() as u64;

        let at_code = |out: &mut ObjectFile, section: u32, field: usize, place: usize| {
            let relocation = Relocation {
                offset: field as u64,
                r#type: object::R_COFF_ADDR32NB,
                symbol: code_base,
                addend: (start + place) as i64,
            };
            vector::push(&mut out.sections[section as usize].relocations, relocation)
        };
        let scope = frame + UNWIND.len() + 8;
        at_code(out, tables, scope, GUARDED.0 as usize)?;
        at_code(out, tables, scope + 4, GUARDED.1 as usize)?;
        at_code(out, tables, scope + 8, thunk)?;
        if !finally {
            at_code(out, tables, scope + 12, caught)?;
        }
        at_code(out, functions, entry, 0)?;
        at_code(out, functions, entry + 4, end - start)?;
        for (section, field, symbol, addend) in [
            (tables, frame + UNWIND.len(), handler, 0),
            (functions, entry + 8, table_base, frame as i64),
        ] {
            let relocation = Relocation {
                offset: field as u64,
                r#type: object::R_COFF_ADDR32NB,
                symbol,
                addend,
            };
            vector::push(&mut out.sections[section as usize].relocations, relocation)?;
        }
        let own = &mut out.symbols[symbol as usize];
        own.section = text;
        own.value = start as u64;
        own.size = (end - start) as u64;
        own.binding = Binding::Weak;
        own.r#type = SymbolType::Function;
        // Every object's is the same: linkers keep one, whose name a stack shows.
        let mut group = Group {
            signature: symbol,
            plain: false,
            sections: Vec::new(),
        };
        for section in [text, tables, functions] {
            out.sections[section as usize].group = out.groups.len() as u32;
            if section != text {
                out.sections[section as usize].associated = text;
            }
            vector::push(&mut group.sections, section)?;
        }
        vector::push(&mut out.groups, group)?;
    }
    Ok(())
}
