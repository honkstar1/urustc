//! The `.drectve` section of a COFF object: options the linker reads.

use super::conversions_h::ClassOfRef;
use super::entity_records_h::{ClassEntity, Entity, VariableEntity};
use super::function_records_h::FunctionEntity;
use super::fundamental_type_h::FundamentalType;
use super::ir_symbol_model_h::{
    DLL_EXPORT, DLL_IMPORT, GSM_READONLY, LLM_C, SBM_INTERNAL, SBM_WEAK, SF_OBJECT_ROOT,
};
use super::linker_pragma::{BSS_SEGMENT, CONST_SEGMENT, DATA_SEGMENT, SegmentChange};
use super::lowir_instruction_h::{Constant, Literal, SymbolId};
use super::lowir_program_h::{DataItem, Global, SymbolKind, SymbolMetadata};
use super::lowir_types_h::{DataItemKind, GlobalInit, Type, TypeKind, ValueKind};
use super::microsoft_exports_cpp::in_template;
use super::program_lowering_cpp::ProgramFailure;
use super::program_lowering_h::{EntryVariant, LoweringError, ProgramLowering, UnitLowering};
use super::semantic_graph_h::{BindingKind, ScopeKind};
use super::semantic_types_h::{Type as SemanticType, TypeKind as SemanticTypeKind, kConst};
use super::symbol_lowering_cpp::SymbolFailure;
use super::target_model_h::is_msvc;
use super::template_records_h::TemplateRole;
use super::vtable_records_h::VirtualBaseCount;
use crate::compat::BadAlloc;
use crate::compat::node::Must as _;

/// Whether the static data member `variable`, which no template defines, is
/// specialized by `template<>` in a class that is itself instantiated.
/// Microsoft's linker merges those, so that headers can define them without
/// `inline`.
pub(super) fn specialized_static_member(variable: &VariableEntity) -> bool {
    variable
        .base
        .owner
        .get()
        .filter(|owner| owner.kind == ScopeKind::Class)
        .and_then(|owner| owner.entity.get_as::<ClassEntity>())
        .and_then(|class| class.templ.get())
        .is_some_and(|facts| {
            facts.role.get() == TemplateRole::Specialization && !facts.explicit_specialization.get()
        })
}

/// The function template or the member of a class template that `function`
/// was instantiated from.
pub(super) fn function_template(function: &FunctionEntity) -> Option<&FunctionEntity> {
    function.primary.get().or_else(|| {
        let facts = function.templ.get()?;
        facts.pattern.get()
    })
}

/// The template or member that `function` takes `dllimport` and `dllexport`
/// from. An explicit specialization of a function template has only its own.
pub(super) fn storage_template(function: &FunctionEntity) -> Option<&FunctionEntity> {
    if function.primary.get().is_some() && function.explicit_specialization.get() {
        return None;
    }
    function_template(function)
}

/// The class template or member class that `class` takes them from. An explicit
/// specialization has only its own.
fn storage_pattern(class: &ClassEntity) -> Option<&ClassEntity> {
    let facts = class.templ.get()?;
    if facts.explicit_specialization.get() {
        return None;
    }
    facts.pattern.get()
}

impl<'a> ProgramLowering<'a> {
    /// Sets where the segment pragmas of the unit lowered next change sections.
    pub fn set_segment_changes(&self, changes: Vec<SegmentChange>) {
        *self.ms_program_.segment_changes_.borrow_mut() = changes;
    }

    /// Adds options, each after a space, to those of the unit lowered next.
    pub fn add_linker_options(&self, options: &[u8]) {
        self.ms_program_
            .linker_directives_
            .borrow_mut()
            .extend_from_slice(options);
    }
}

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    /// Applies `__declspec` `dllimport`, `dllexport` and `selectany` to a
    /// symbol of `entity`. A class gives the first two to its members, and a
    /// template to its specializations: `template` is the one `entity` was
    /// instantiated from.
    pub(super) fn microsoft_storage(
        &self,
        entity: &'u Entity,
        template: Option<&'u Entity>,
        member_template: bool,
        metadata: &mut SymbolMetadata,
    ) {
        if metadata.facts.binding == SBM_INTERNAL {
            return;
        }
        let dll = self.dll_storage(entity, template, member_template);
        metadata.facts.dll = dll;
        if dll == DLL_EXPORT {
            metadata.facts.flags |= SF_OBJECT_ROOT.0;
        }
        let attributes = self
            .unit_graph()
            .symbol_attributes_copy(std::ptr::from_ref(entity));
        if attributes.is_some_and(|attributes| attributes.select_any) {
            metadata.facts.binding = SBM_WEAK;
            metadata.facts.flags |= SF_OBJECT_ROOT.0;
        }
    }

    /// Exports the table or function that the compiler makes for `cls`.
    pub(super) fn export_with_class(&self, cls: &'u ClassEntity, metadata: &mut SymbolMetadata) {
        if metadata.facts.binding != SBM_INTERNAL && self.exported_class(cls) {
            metadata.facts.dll = DLL_EXPORT;
            metadata.facts.flags |= SF_OBJECT_ROOT.0;
        }
    }

    /// Whether `cls` or its template is `dllexport`.
    pub(super) fn exported_class(&self, cls: &'u ClassEntity) -> bool {
        let graph = self.unit_graph();
        if graph.symbol_attribute_list.is_empty() {
            return false;
        }
        let exported = |class: &'u ClassEntity| {
            graph
                .symbol_attributes_copy(std::ptr::from_ref(&class.base))
                .is_some_and(|attributes| attributes.dll == DLL_EXPORT)
        };
        exported(cls) || storage_pattern(cls).is_some_and(exported)
    }

    /// Whether the variable `symbol` is `dllimport`.
    pub(super) fn imported_data(&self, symbol: SymbolId) -> bool {
        self.ms_program_.imported_data_.borrow().contains(&symbol)
    }

    /// Whether no data of the variable being lowered may hold the address of
    /// `symbol`, as another image's.
    pub(super) fn refused_address(&self, symbol: SymbolId) -> bool {
        self.imported_address(symbol) && !self.ms_program_.imported_allowed_.get()
    }

    /// Whether the address of `symbol` is another image's, which C++ takes at
    /// run time. C takes a function's from the import library's thunk.
    pub(super) fn imported_address(&self, symbol: SymbolId) -> bool {
        let imported = self.imported_data(symbol)
            || (!self.analyzer().c_source()
                && self.program_.symbol(symbol as usize).metadata.facts.dll == DLL_IMPORT);
        if imported {
            self.ms_program_.imported_named_.set(true);
        }
        imported
    }

    /// The `dllimport` or `dllexport` that `entity`, its template or its
    /// class is declared with, or zero.
    pub(super) fn dll_storage(
        &self,
        entity: &'u Entity,
        template: Option<&'u Entity>,
        member_template: bool,
    ) -> u8 {
        let graph = self.unit_graph();
        if graph.symbol_attribute_list.is_empty() {
            return 0;
        }
        let dll_of = |entity: &'u Entity| {
            graph
                .symbol_attributes_copy(std::ptr::from_ref(entity))
                .map(|attributes| attributes.dll)
                .filter(|&dll| dll != 0)
        };
        // A class gives its attribute to functions and variables, but not to
        // member templates.
        let class = entity
            .owner
            .get()
            .filter(|owner| owner.kind == ScopeKind::Class && !member_template)
            .and_then(|owner| owner.entity.get_as::<ClassEntity>());
        dll_of(entity)
            .or_else(|| template.and_then(dll_of))
            .or_else(|| class.and_then(|class| dll_of(&class.base)))
            .or_else(|| {
                class
                    .and_then(storage_pattern)
                    .and_then(|p| dll_of(&p.base))
            })
            .unwrap_or(0)
    }

    fn member_storage(&self, function: &'u FunctionEntity) -> u8 {
        let template = storage_template(function);
        self.dll_storage(
            &function.base,
            template.map(|template| &template.base),
            !function.primary.is_null(),
        )
    }

    /// Whether `function`, a member of a class, is `dllimport`.
    pub(super) fn imported_member(&self, function: &'u FunctionEntity) -> bool {
        self.member_storage(function) == DLL_IMPORT
    }

    /// Whether `function`, a member of a class, is `dllexport`.
    pub(super) fn exported_member(&self, function: &'u FunctionEntity) -> bool {
        self.member_storage(function) == DLL_EXPORT
    }

    /// Whether another image defines the inline `function`, so that the unit
    /// needs no definition of its own.
    pub(super) fn imported_inline(&self, function: &'u FunctionEntity) -> bool {
        if !is_msvc(self.program_.target()) {
            return false;
        }
        let template = function_template(function);
        (function.is_inline.get() || template.is_some_and(|template| template.is_inline.get()))
            && self.imported_member(function)
    }

    /// Demands the inline functions that `dllexport` makes this image define.
    pub(super) fn demand_exports(&self) -> Result<(), SymbolFailure> {
        let analyzer = self.analyzer();
        for index in 0..analyzer.dll_exports_len() {
            let entity = analyzer.dll_export_at(index);
            if in_template(entity) {
                continue;
            }
            if let Some(function) = entity.downcast::<FunctionEntity>() {
                self.demand_export(function.get())?;
                continue;
            }
            let Some(class) = entity.downcast::<ClassEntity>() else {
                continue;
            };
            // Sema listed the functions; the class's variables remain.
            let Some(scope) = class.get().scope.get() else {
                continue;
            };
            if let Some(destructor) = class.get().destructor.get() {
                self.demand_vbase_destructor(destructor)?;
            }
            let mut binding = scope.bindings.get();
            while let Some(current) = binding {
                binding = current.next.get();
                let member = current.entity.handle().filter(|member| {
                    member
                        .get()
                        .owner
                        .get()
                        .is_some_and(|owner| std::ptr::eq(owner, scope))
                });
                if current.kind == BindingKind::Function
                    && let Some(function) =
                        member.and_then(|member| member.downcast::<FunctionEntity>())
                    // The inline ones are listed themselves.
                    && !function.get().is_inline.get()
                {
                    self.demand_default_closure(function.get())?;
                }
                if current.kind == BindingKind::Variable
                    && let Some(variable) =
                        member.and_then(|member| member.downcast::<VariableEntity>())
                    && variable.get().is_inline().get()
                {
                    self.variable_symbol(variable.get())?;
                }
            }
        }
        Ok(())
    }

    /// An exported destructor comes with the vbase destructor.
    fn demand_vbase_destructor(&self, destructor: &'u FunctionEntity) -> Result<(), SymbolFailure> {
        if destructor.defined.get()
            && !destructor.deleted.get()
            && !destructor.trivial.get()
            && VirtualBaseCount(super::vftables_cpp::owner_class(destructor)) != 0
            && self.exported_member(destructor)
        {
            self.vbase_destructor(destructor)?;
        }
        Ok(())
    }

    fn demand_export(&self, function: &'u FunctionEntity) -> Result<(), SymbolFailure> {
        if function.destructor.get() && !function.templated.get() {
            self.demand_vbase_destructor(function)?;
        }
        if !function.is_inline.get() {
            // A member that is `dllexport` without its class.
            return self.demand_default_closure(function);
        }
        if function.templated.get() || function.deleted.get() || !function.defined.get() {
            return Ok(());
        }
        crate::compat::cpp_try!(self.demand(function, EntryVariant::Complete));
        self.demand_default_closure(function)
    }

    /// The distinct uuids of a class: its own or, for a specialization without
    /// one, those of its type arguments.
    fn collect_uuids(&self, ty: &'u SemanticType, uuids: &mut Vec<[u8; 16]>) {
        let Some(class) = ClassOfRef(ty.unqualified_type()) else {
            return;
        };
        let own = self
            .unit_graph()
            .symbol_attributes_copy(std::ptr::from_ref(class).cast())
            .and_then(|attributes| attributes.uuid);
        if let Some(uuid) = own {
            if !uuids.contains(&uuid) {
                uuids.push(uuid);
            }
            return;
        }
        let arguments = class.templ.get().and_then(|facts| facts.argument_types());
        for argument in arguments.unwrap_or(&[]).iter().flatten() {
            self.collect_uuids(argument, uuids);
        }
    }

    /// Makes `__uuidof_object<T>` the `_GUID` object of `T`'s uuid, by
    /// clang's name for it.
    pub(super) fn uuid_object(
        &self,
        variable: &'u VariableEntity,
        symbol: SymbolId,
        metadata: &mut SymbolMetadata,
    ) -> Result<(), SymbolFailure> {
        if !is_msvc(self.program_.target()) {
            return Ok(());
        }
        let named = variable.base.name.borrow();
        if named.is_none_or(|name| name.spelling_cstr().to_bytes() != b"__uuidof_object") {
            return Ok(());
        }
        let Some(&[Some(operand), Some(zero)]) = variable
            .templ
            .get()
            .and_then(|facts| facts.argument_types())
        else {
            return Ok(());
        };
        let mut ty = operand;
        loop {
            ty = ty.unqualified_type();
            ty = match ty.kind {
                SemanticTypeKind::Pointer
                | SemanticTypeKind::Array
                | SemanticTypeKind::LValueReference
                | SemanticTypeKind::RValueReference => ty.element_type().must(),
                _ => break,
            };
        }
        let null =
            ty.kind == SemanticTypeKind::Fundamental && ty.fundamental == FundamentalType::NullptrT;
        // `zero` is `char[2]` for the literal `0`.
        let zero = zero.bound == 2;
        let mut uuids = Vec::new();
        self.collect_uuids(ty, &mut uuids);
        let message = match uuids[..] {
            [uuid] => Ok(uuid),
            [] if null || zero => Ok([0; 16]),
            [] => Err(c"__uuidof of a type without __declspec(uuid)"),
            _ => Err(c"__uuidof of a type with several uuids"),
        };
        let uuid = match message {
            Ok(uuid) => uuid,
            Err(message) => {
                let location = variable
                    .templ
                    .get()
                    .map_or(0, |facts| facts.location().get());
                return Err(LoweringError::new(location, message)?.into());
            }
        };
        let [a0, a1, a2, a3, b0, b1, c0, c1, rest @ ..] = uuid;
        let mut name = format!(
            "_GUID_{:08x}_{:04x}_{:04x}_",
            u32::from_le_bytes([a0, a1, a2, a3]),
            u16::from_le_bytes([b0, b1]),
            u16::from_le_bytes([c0, c1]),
        );
        for (index, byte) in rest.iter().enumerate() {
            if index == 2 {
                name.push('_');
            }
            name.push_str(&format!("{byte:02x}"));
        }
        let name = self.intern_bytes(name.as_bytes())?;
        metadata.object = name;
        metadata.facts.linkage = LLM_C;
        metadata.facts.binding = SBM_WEAK;
        self.ms_program_
            .guid_objects_
            .borrow_mut()
            .push((symbol, name, uuid));
        Ok(())
    }

    /// Defines the `_GUID` objects the unit refers to.
    pub(super) fn emit_guid_objects(&self) -> Result<(), ProgramFailure> {
        let objects = std::mem::take(&mut *self.ms_program_.guid_objects_.borrow_mut());
        let mut defined = std::collections::BTreeSet::new();
        for (symbol, name, uuid) in objects {
            if !defined.insert(symbol) {
                continue;
            }
            self.define_bytes(symbol, &uuid)?;
            self.program_.set_symbol_object(symbol as usize, name);
            self.program_.set_symbol_binding(symbol as usize, SBM_WEAK);
            self.program_
                .set_symbol_storage(symbol as usize, GSM_READONLY);
        }
        Ok(())
    }

    fn define_bytes(&self, symbol: SymbolId, bytes: &[u8]) -> Result<(), ProgramFailure> {
        let first_item = self.program_.data_items_len() as u32;
        for &byte in bytes {
            self.program_.push_data_item(DataItem {
                kind: DataItemKind::Scalar,
                r#type: Type::scalar(TypeKind::I8),
                constant: Constant {
                    kind: ValueKind::Integer,
                    float_kind: TypeKind::Void,
                    bits: Literal {
                        low: u64::from(byte),
                        high: 0,
                    },
                },
                address: 0,
                amount: 0,
            })?;
        }
        let global = Global {
            typed: false,
            r#type: Type::scalar(TypeKind::Void),
            init: GlobalInit::Data,
            constant: Constant {
                kind: ValueKind::None,
                float_kind: TypeKind::Void,
                bits: Literal { low: 0, high: 0 },
            },
            address: 0,
            addend: 0,
            first_item,
            item_count: bytes.len() as u32,
        };
        self.program_
            .declare_global(symbol, SymbolKind::GlobalDefinition, &global)?;
        Ok(())
    }

    /// Puts the variable defined at `location` into the section the segment
    /// pragmas name there: constants, initialized data, or the rest.
    pub(super) fn place_in_segment(
        &self,
        variable: &'u VariableEntity,
        symbol: SymbolId,
        location: u32,
        initialized: bool,
        dynamic: bool,
    ) -> Result<(), BadAlloc> {
        // A COMDAT definition keeps its own section.
        if !is_msvc(self.program_.target())
            || variable.is_thread_local().get()
            // A C tentative definition stays where it is, as Clang has it.
            || (!initialized && self.analyzer().c_source())
            || self.program_.symbol(symbol as usize).metadata.facts.binding == SBM_WEAK
        {
            return Ok(());
        }
        let section = {
            let changes = self.ms_program_.segment_changes_.borrow();
            let after = changes.partition_point(|change| change.location <= location);
            let Some(change) = after.checked_sub(1).map(|at| &changes[at]) else {
                return Ok(());
            };
            let mut ty = variable.base.r#type.get().must();
            while ty.kind == SemanticTypeKind::Array {
                ty = ty.element_type().must();
            }
            let kind = if !initialized || dynamic {
                BSS_SEGMENT
            } else if ty.cv & kConst != 0 {
                CONST_SEGMENT
            } else {
                DATA_SEGMENT
            };
            if change.sections[kind].is_empty() {
                return Ok(());
            }
            self.intern_bytes(&change.sections[kind])?
        };
        self.program_.set_symbol_section(symbol as usize, section);
        Ok(())
    }

    /// Asks the linker to export every definition that says so. A copy made
    /// for inlining is internal, though its function is exported.
    fn add_exports(&self) -> Result<(), ProgramFailure> {
        for index in 0..self.program_.symbols_len() {
            let symbol = self.program_.symbol(index);
            let data = symbol.kind == SymbolKind::GlobalDefinition;
            if symbol.metadata.facts.dll != DLL_EXPORT
                || symbol.metadata.facts.binding == SBM_INTERNAL
                || !(data || symbol.kind == SymbolKind::FunctionDefinition)
            {
                continue;
            }
            let name = match symbol.metadata.object {
                0 => symbol.name,
                object => object,
            };
            let mut option = b" /EXPORT:".to_vec();
            self.program_
                .spelling_bytes_with(name, |name| option.extend_from_slice(name));
            if data {
                option.extend_from_slice(b",DATA");
            }
            self.add_linker_options(&option);
        }
        Ok(())
    }

    /// Gives the program the unit's linker options, for a target that has them.
    pub(super) fn emit_linker_directives(&self) -> Result<(), ProgramFailure> {
        crate::compat::cpp_try!(self.add_exports());
        let text = std::mem::take(&mut *self.ms_program_.linker_directives_.borrow_mut());
        if is_msvc(self.program_.target()) {
            self.program_.add_linker_option(&text);
        }
        Ok(())
    }
}
