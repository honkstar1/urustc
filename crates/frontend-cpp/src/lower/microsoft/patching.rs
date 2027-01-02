//! Initializers of an object that Live Coding patches. The patched module's
//! `.CRT$XCU` pointers are matched by name against those already run, so each
//! variable has a function and a pointer of its own, named as Microsoft does.
use super::ast_types_h::Initializer;
use super::entity_records_h::VariableEntity;
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::{FunctionLowering, FunctionLoweringScope};
use super::ir_symbol_model_h::SBM_WEAK;
use super::lowir_instruction_h::{SymbolId, kNoId};
use super::lowir_types_h::{Type, TypeKind};
use super::microsoft_mangling_cpp::special::MsSpecialName;
use super::microsoft_writer_h::MsWriter;
use super::program_lowering_h::{EntryVariant, ProgramLowering, UnitLowering};
use super::string_literals_h::StringCodeUnits;
use super::symbol_lowering_cpp::SymbolFailure;
use super::target_model_h::is_msvc;
use crate::compat::byte_string::ByteString;
use crate::compat::node::{Must as _, RefNode};

impl ProgramLowering<'_> {
    pub fn set_patchable_initializers(&self, on: bool) {
        self.ms_program_.patchable_.set(on);
    }

    /// Gives a string literal Clang's name, by which any object's serves.
    pub(super) fn name_literal(
        &self,
        symbol: SymbolId,
        unit: Type,
        units: &StringCodeUnits<'_>,
        wide: bool,
    ) -> Result<(), SymbolFailure> {
        if !is_msvc(self.program_.target()) {
            return Ok(());
        }
        let width = match unit.kind() {
            TypeKind::I8 | TypeKind::U8 => 1,
            TypeKind::I16 | TypeKind::U16 => 2,
            _ => 4,
        };
        let name = literal_name(units, width, wide);
        // Literals of other types with the same bytes stay private.
        if !self
            .ms_program_
            .literal_names_
            .borrow_mut()
            .insert(name.clone())
        {
            return Ok(());
        }
        let name = self.intern_bytes(&name)?;
        self.program_.set_symbol_object(symbol as usize, name);
        self.program_.set_symbol_binding(symbol as usize, SBM_WEAK);
        Ok(())
    }
}

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    /// The function that exit runs for `global` needs a name of its own too.
    pub(super) fn name_atexit_helper(
        &self,
        function: SymbolId,
        global: SymbolId,
    ) -> Result<(), SymbolFailure> {
        if self.ms_program_.patchable_.get() {
            let mut name = self.object_spelling(global)?;
            name.append(b"$atexit$")?;
            let name = self.intern_bytes(name.as_bytes())?;
            self.program_.set_symbol_object(function as usize, name);
        }
        Ok(())
    }

    /// Names `function` as `variable`'s `??__E`, where the object is patched.
    pub(super) fn name_initializer(
        &self,
        function: SymbolId,
        variable: &'u VariableEntity,
    ) -> Result<(), SymbolFailure> {
        if self.ms_program_.patchable_.get() {
            let name = self.ms_special_name(MsSpecialName::DynamicInitializer(variable))?;
            let name = self.intern_bytes(name.as_bytes())?;
            self.program_.set_symbol_object(function as usize, name);
        }
        Ok(())
    }

    /// Names the `.CRT$XCU` pointer of `global`'s initializer.
    pub(super) fn name_initializer_pointer(
        &self,
        pointer: SymbolId,
        global: SymbolId,
    ) -> Result<(), SymbolFailure> {
        if self.ms_program_.patchable_.get() {
            let mut name = self.object_spelling(global)?;
            name.append(b"$initializer$")?;
            let name = self.intern_bytes(name.as_bytes())?;
            self.program_.set_symbol_object(pointer as usize, name);
        }
        Ok(())
    }

    /// The ordered initialization of `global`: its value where `dynamic`, and
    /// the registration of its destructor where `registered`.
    pub(super) fn ordered_initialization(
        &self,
        global: SymbolId,
        variable: &'u VariableEntity,
        initializer: Option<RefNode<'u, Initializer>>,
        location: u32,
        stages: (bool, bool),
    ) -> Result<(), SymbolFailure> {
        if !self.ms_program_.patchable_.get() {
            let body = self.initializer_function()?;
            body.initialize_global(global, variable, initializer, location, stages)?;
            return Ok(());
        }
        let name = self.object_spelling(global)?;
        let spelling = ByteString::concat(b"__cppgm_init__", name.as_bytes())?;
        let function = self.internal_procedure(spelling.as_bytes())?;
        self.name_initializer(function, variable)?;
        {
            let scope = FunctionLoweringScope::new(self, function, None, EntryVariant::Complete)?;
            let body = scope.lowering();
            body.initialize_global(global, variable, initializer, location, stages)?;
            body.finish_initializer()?;
        }
        self.release_definition(function)?;
        let pointer = self.associated_pointer(b".CRT$XCU", function, kNoId)?;
        self.name_initializer_pointer(pointer, global)
    }
}

const CRC_TABLE: [u32; 256] = {
    let mut table = [0; 256];
    let mut at = 0;
    while at < 256 {
        let mut crc = at as u32;
        let mut bit = 0;
        while bit < 8 {
            crc = (crc >> 1) ^ (0xedb8_8320 & (crc & 1).wrapping_neg());
            bit += 1;
        }
        table[at] = crc;
        at += 1;
    }
    table
};

/// `??_C@_`: the kind, the size in bytes, the CRC and the first 32 bytes, or
/// for `wchar_t` the first 64 with the high byte of each unit first.
fn literal_name(units: &StringCodeUnits<'_>, width: u64, wide: bool) -> Vec<u8> {
    let size = units.size() as u64 * width;
    let byte = |at: u64| (units.unit((at / width) as _) >> (8 * (at % width))) as u8;
    let mut crc = u32::MAX;
    for at in 0..size {
        crc = (crc >> 8) ^ CRC_TABLE[usize::from(crc as u8 ^ byte(at))];
    }
    let mut name = MsWriter::default();
    name.put(if wide { b"??_C@_1" } else { b"??_C@_0" });
    name.number(size as i64);
    name.number(i64::from(crc));
    for at in 0..size.min(if wide { 64 } else { 32 }) {
        let next = byte(if wide {
            at - at % width + width - 1 - at % width
        } else {
            at
        });
        match next {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'_' | b'$' => name.byte(next),
            0xc1..=0xda | 0xe1..=0xfa => name.put(&[b'?', next & 0x7f]),
            _ => match b",/\\:. \n\t'-".iter().position(|&special| special == next) {
                Some(index) => name.put(&[b'?', b'0' + index as u8]),
                None => name.put(&[b'?', b'$', b'A' + (next >> 4), b'A' + (next & 15)]),
            },
        }
    }
    name.byte(b'@');
    name.finish()
}

impl<'u> FunctionLowering<'_, '_, 'u> {
    fn initialize_global(
        &self,
        global: SymbolId,
        variable: &'u VariableEntity,
        initializer: Option<RefNode<'u, Initializer>>,
        location: u32,
        (dynamic, registered): (bool, bool),
    ) -> Result<(), EmissionFailure> {
        let ty = variable.base.r#type.get().must();
        if !dynamic {
        } else if Self::object_class(ty).is_some() && !ty.is_reference() {
            self.construct_global(global, variable, initializer, location)?;
        } else {
            self.lower_dynamic_initializer(global, variable, initializer.must(), location)?;
        }
        if registered {
            self.register_destruction(global, ty, location, false)?;
        }
        Ok(())
    }
}
