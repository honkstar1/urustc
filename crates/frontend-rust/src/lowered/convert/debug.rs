//! What a debugger is told ([`crate::lowered::places`]) in the records of
//! `urc-lowir`.

use super::{Encoder, memory};
use crate::lowered::Sym;
use crate::lowered::places::{Place, Places, Record};
use urc_common::compat::BadAlloc;
use urc_common::compat::owned::Owned;
use urc_lowir::lowir_builder_h::BodyParts;
use urc_lowir::lowir_debug_info_h::{
    DebugFunctionName, DebugInfo, DebugLexicalScope, DebugLocal, DebugNames, DebugPath, DebugSpace,
    DebugType,
};
use urc_lowir::lowir_instruction_h::DebugLocation;

/// DWARF's number of Rust.
const RUST: u32 = 0x1c;

impl Encoder<'_, '_, '_> {
    fn debug_name(&mut self, name: &str) -> Result<u32, String> {
        match name.is_empty() {
            true => Ok(0),
            false => self.program.intern_name(name.as_bytes()).map_err(memory),
        }
    }

    /// States the unit, the spaces of its functions and the types of its
    /// variables.
    pub(super) fn debug_tables(&mut self) -> Result<(), String> {
        let Some(tables) = self.p.debug.as_deref() else {
            return Ok(());
        };
        let mut names = DebugNames::new().map_err(memory)?;
        names.language = RUST;
        names.source = self.debug_name(&tables.source)?;
        names.producer = self.debug_name(&tables.producer)?;
        names.directory = self.debug_name(&tables.directory)?;
        for (parent, name) in tables.spaces.iter().skip(1) {
            let name = self.debug_name(name)?;
            let parent = *parent;
            names.spaces.push(DebugSpace { parent, name });
        }
        let names = Owned::try_new_with(|| Ok::<_, BadAlloc>(names)).map_err(memory)?;
        self.program.debug_names.reset(Some(names));
        for (&file, name) in &tables.files {
            let name = self.debug_name(name)?;
            self.files.insert(file, name);
        }
        if tables.types.is_empty() {
            return Ok(());
        }
        let mut info = DebugInfo::new().map_err(memory)?;
        for record in tables.types.iter().skip(1) {
            let record = self.debug_type(record)?;
            info.types.push(record);
        }
        let info = Owned::try_new_with(|| Ok::<_, BadAlloc>(info)).map_err(memory)?;
        self.program.debug.reset(Some(info));
        Ok(())
    }

    fn debug_type(&mut self, record: &Record) -> Result<DebugType, String> {
        Ok(DebugType {
            kind: record.kind,
            encoding: record.encoding,
            name: self.debug_name(&record.name)?,
            parent: record.parent,
            r#type: record.of,
            flags: record.flags,
            bytes: record.bytes,
            bit_offset: record.offset * 8,
            count: record.count,
            constant: record.constant,
        })
    }

    /// Gives procedure `symbol`, which is `sym`, its name to a debugger.
    fn call_function(&mut self, symbol: u32, sym: Sym) -> Result<(), String> {
        let Some(tables) = self.p.debug.as_deref() else {
            return Ok(());
        };
        if let Some((space, name, method)) = tables.functions.get(&sym) {
            let name = self.debug_name(name)?;
            if let Some(names) = self.program.debug_names.get_mut() {
                if tables.main == Some(sym) {
                    names.main = symbol;
                }
                let at = symbol as usize;
                if names.functions.len() <= at {
                    let none = DebugFunctionName::default();
                    names.functions.resize(at + 1, none);
                }
                let (space, method) = (*space, *method);
                names.functions[at] = DebugFunctionName {
                    name,
                    space,
                    method,
                };
            }
        }
        Ok(())
    }

    /// Gives procedure `symbol`, which is `sym`, and the instructions of its
    /// body `parts` the places `places`.
    pub(super) fn locate(
        &mut self,
        symbol: u32,
        sym: Sym,
        places: Option<&Places>,
        parts: &mut BodyParts,
    ) -> Result<(), String> {
        let Some(tables) = self.p.debug.as_deref() else {
            return Ok(());
        };
        let Some(places) = places else {
            return self.call_function(symbol, sym);
        };
        self.call_function(symbol, sym)?;
        let owner = self.program.symbols[symbol as usize].name;
        // The scopes of a procedure follow each other.
        let mut first = 0;
        if let Some(info) = self.program.debug.get_mut() {
            first = info.scopes.len() as u32 - 1;
            for &parent in places.scopes.iter().skip(1) {
                info.scopes.push(DebugLexicalScope {
                    owner,
                    parent: if parent == 0 { 0 } else { first + parent },
                    next: 0,
                });
            }
        }
        let scoped = !self.program.debug.is_null();
        let nowhere = DebugLocation {
            file: 0,
            line: 0,
            column: 0,
            scope: 0,
        };
        let location = |this: &Self, place: &Place| DebugLocation {
            file: this.files.get(&place.file).copied().unwrap_or(0),
            line: place.line,
            column: place.column,
            scope: match place.scope {
                scope if scope != 0 && scoped => first + scope,
                _ => 0,
            },
        };
        let detail = self.program.symbols[symbol as usize].detail as usize;
        if let Some(declared) = places.list.first() {
            self.program.functions[detail].location = location(self, declared);
        }
        parts.locations = places.list.iter().map(|at| location(self, at)).collect();
        if places.variables.is_empty() || !scoped {
            return Ok(());
        }
        let mut locals = Vec::with_capacity(places.variables.len());
        for variable in &places.variables {
            let Some(name) = tables.names.get(&variable.name) else {
                continue;
            };
            let declaration = (variable.declared.as_ref()).map(|at| location(self, at));
            locals.push(DebugLocal {
                slot: variable.slot,
                r#type: tables.type_of.get(&variable.ty).copied().unwrap_or(0),
                name: self.debug_name(name)?,
                declaration: declaration.unwrap_or(nowhere),
                scope: match variable.scope {
                    0 => 0,
                    scope => first + scope,
                },
                parameter: variable.parameter,
                path: DebugPath(variable.path),
                offset: variable.offset,
            });
        }
        if let Some(info) = self.program.debug.get_mut() {
            let at = symbol as usize;
            if info.functions.len() <= at {
                info.functions.resize_with(at + 1, Default::default);
            }
            info.functions[at].locals = locals;
        }
        Ok(())
    }
}
