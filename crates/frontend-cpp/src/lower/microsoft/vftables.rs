//! Microsoft's virtual function tables: one table per vfptr of a class, the
//! order of their slots, the `this` an overrider takes, and the thunks.

use super::entity_records_h::{ClassEntity, VariableEntity};
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::FunctionLowering;
use super::function_records_h::FunctionEntity;
use super::identifier_table_h::Identifier;
use super::ir_symbol_model_h::*;
use super::lowir_instruction_h::{SymbolId, kNoId};
use super::lowir_program_h::{SymbolKind, SymbolMetadata};
use super::microsoft_mangling_cpp::special::{Adjustor, MsSpecialName};
use super::program_lowering_h::*;
use super::semantic_graph_h::BindingKind;
use super::semantic_types_h::{Type, TypeKind};
use super::symbol_lowering_cpp::SymbolFailure;
use super::target_model_h::is_msvc;
use super::token_kind_h::TokenKind;
use super::virtual_bases_cpp::{Vtordisp, ms_vbptr, table_name};
use super::vtable_lowering_cpp::EntryItem;
use super::vtable_records_h::{VirtualBaseCount, VirtualBaseView};
use crate::compat::{byte_string::ByteString, node::Must as _, vector};
use std::ptr;
use std::rc::Rc;

/// A thunk's target, what it adds to `this` and to the result, and what it
/// does to `this` first.
pub type ThunkKey = (SymbolId, i64, Option<i64>, Option<Vtordisp>);

// Implicit or defaulted on its first declaration, or defined here with an
// empty compound statement.
fn empty_body(function: &FunctionEntity) -> bool {
    if function.implicit.get() || (function.defaulted.get() && function.defined.get()) {
        return true;
    }
    function.body.borrow().is_some_and(|body| {
        body.try_block.get().is_none()
            && body
                .body
                .get()
                .is_some_and(|body| body.get().items.iter().next().is_none())
    })
}

#[derive(Clone, Copy)]
pub struct VfSlot<'u> {
    pub overrider: &'u FunctionEntity,
    // The function that made the slot: callers expect its result type.
    pub introducer: &'u FunctionEntity,
}

#[derive(Clone)]
pub struct Vftable<'u> {
    // Of the vfptr in the class.
    pub offset: u64,
    // The subobjects from the class down to the base that brought the vfptr.
    pub path: Vec<(&'u ClassEntity, u64)>,
    // The bases that tell the table's name from those of the class's others.
    pub name: Vec<&'u ClassEntity>,
    pub slots: Vec<VfSlot<'u>>,
    // The virtual base the subobject lies in.
    pub vbase: Option<&'u ClassEntity>,
}

impl Vftable<'_> {
    /// The offset of the vfptr if the class has it from no base.
    pub fn own(&self) -> Option<u64> {
        (self.path.len() == 1).then_some(self.offset)
    }
}

pub type Vftables<'u> = Rc<Vec<Vftable<'u>>>;

fn result_of(function: &FunctionEntity) -> &Type {
    let signature = function.base.r#type.get().must().canonical_type();
    signature.element_type().must()
}

pub fn owner_class(function: &FunctionEntity) -> &ClassEntity {
    let owner = function.base.owner.get().must();
    let entity = owner.entity.get().must();
    entity
        .r#type
        .get()
        .must()
        .unqualified_type()
        .class_entity()
        .must()
}

impl ProgramLowering<'_> {
    pub fn msvc_pure_call(&self) -> &'static [u8] {
        if is_msvc(self.program_.target()) {
            super::target_model_h::windows_runtime::PURE_CALL
        } else {
            b"__cxa_pure_virtual"
        }
    }
}

impl FunctionLowering<'_, '_, '_> {
    pub fn refuse_on_msvc(
        &self,
        location: u32,
        feature: &'static std::ffi::CStr,
    ) -> Result<(), EmissionFailure> {
        if !is_msvc(self.program_.target()) {
            return Ok(());
        }
        Err(crate::compat::cpp_try!(LoweringError::new(location, feature)).into())
    }
}

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    pub fn vftables(&self, cls: &'u ClassEntity) -> Result<Vftables<'u>, SymbolFailure> {
        let key = ptr::from_ref(cls) as usize;
        if let Some(found) = self.ms_unit_.vftable_cache_.borrow().get(&key) {
            return Ok(found.clone());
        }
        // The bases have their offsets once the class has been laid out.
        crate::compat::cpp_try!(self.size_of(cls.base.r#type.get().must(), 0));
        let mut tables: Vec<Vftable<'u>> = Vec::new();
        let mut base = cls.bases.get();
        while let Some(edge) = base {
            base = edge.next.get();
            if edge.is_virtual.get() || !edge.class().dynamic.get() {
                continue;
            }
            let at = edge.offset.get();
            for table in crate::compat::cpp_try!(self.vftables(edge.class()))
                .iter()
                .filter(|table| table.vbase.is_none())
            {
                let mut table = table.clone();
                table.offset += at;
                for step in &mut table.path {
                    step.1 += at;
                }
                table.path.insert(0, (cls, 0));
                tables.push(table);
            }
        }
        crate::compat::cpp_try!(self.virtual_base_vftables(cls, &mut tables));
        tables.sort_by_key(|table| table.offset);
        for function in crate::compat::cpp_try!(self.ordered_virtuals(cls)) {
            crate::compat::cpp_try!(self.place_in_vftables(cls, function, &mut tables));
        }
        crate::compat::cpp_try!(self.final_overriders(cls, &mut tables));
        let own = tables.iter().find_map(Vftable::own);
        let paths = self.table_paths(cls, true, own)?;
        for table in &mut tables {
            table.name = table_name(&paths, table.offset);
        }
        let tables = Rc::new(tables);
        self.ms_unit_
            .vftable_cache_
            .borrow_mut()
            .insert(key, tables.clone());
        Ok(tables)
    }

    // Clang's CanSkipVTablePointerInitialization: the destructor leaves the
    // vfptrs alone when the class is final, or when neither its body nor that
    // of any member's destructor can make a virtual call. A class whose
    // functions another image defines and does not export then needs no table.
    pub fn destructor_keeps_tables(
        &self,
        function: &'u FunctionEntity,
        cls: &'u ClassEntity,
    ) -> bool {
        is_msvc(self.program_.target())
            && VirtualBaseCount(cls) == 0
            && (cls.is_final.get() || (empty_body(function) && self.members_destroy_trivially(cls)))
    }

    fn members_destroy_trivially(&self, cls: &'u ClassEntity) -> bool {
        let mut next = cls.members.get();
        while let Some(member) = next {
            next = member.next.get();
            let Some(variable) = member.variable.get_as::<VariableEntity>() else {
                continue;
            };
            let mut ty = variable.base.r#type.get().must();
            while ty.unqualified_type().kind == TypeKind::Array {
                ty = ty.unqualified_type().element_type().must();
            }
            let Some(held) = ty.unqualified_type().class_entity() else {
                continue;
            };
            // An anonymous union's destructor is never called.
            let skipped = held.anonymous.get() && held.key.get() == TokenKind::KW_UNION;
            if !skipped && !self.destroys_trivially(held) {
                return false;
            }
        }
        true
    }

    // Whether destroying a whole object of `cls` runs no statement.
    fn destroys_trivially(&self, cls: &'u ClassEntity) -> bool {
        let key = ptr::from_ref(cls) as usize;
        if let Some(found) = self.ms_unit_.trivial_destruction_.borrow().get(&key) {
            return *found;
        }
        let trivial = match cls.destructor.get() {
            Some(destructor) if destructor.trivial.get() => true,
            destructor => {
                let mut trivial = destructor.is_none_or(empty_body);
                let mut base = cls.bases.get();
                while let Some(edge) = base
                    && trivial
                {
                    base = edge.next.get();
                    trivial = edge.is_virtual.get() || self.destroys_trivially(edge.class());
                }
                trivial
                    && VirtualBaseView(cls)
                        .iter()
                        .all(|base| self.destroys_trivially(base.base_record().class()))
                    && self.members_destroy_trivially(cls)
            }
        };
        self.ms_unit_
            .trivial_destruction_
            .borrow_mut()
            .insert(key, trivial);
        trivial
    }

    // The tables of the virtual bases follow those of the class's own part.
    fn virtual_base_vftables(
        &self,
        cls: &'u ClassEntity,
        tables: &mut Vec<Vftable<'u>>,
    ) -> Result<(), SymbolFailure> {
        for base in VirtualBaseView(cls) {
            let base = base.base_record().class();
            if !base.dynamic.get() {
                continue;
            }
            let Ok(at) = self.virtual_base_offset(cls, base) else {
                return Err(crate::compat::cpp_try!(LoweringError::new(
                    0,
                    c"a virtual base the class does not have",
                ))
                .into());
            };
            for table in crate::compat::cpp_try!(self.vftables(base))
                .iter()
                .filter(|table| table.vbase.is_none())
            {
                let mut table = table.clone();
                table.offset += at;
                table.vbase = Some(base);
                for step in &mut table.path {
                    step.1 += at;
                }
                table.path.insert(0, (cls, 0));
                tables.push(table);
            }
        }
        Ok(())
    }

    // A slot of a virtual base takes the overrider that the most derived class
    // has, which may come from any base.
    fn final_overriders(
        &self,
        cls: &'u ClassEntity,
        tables: &mut [Vftable<'u>],
    ) -> Result<(), SymbolFailure> {
        for table in tables {
            let Some(holder) = table.vbase else {
                continue;
            };
            for slot in &mut table.slots {
                if let Some(found) = self.final_overrider(cls, slot, holder) {
                    slot.overrider = found;
                }
            }
        }
        Ok(())
    }

    // The overrider of a slot of the virtual base `holder` in `cls`, which has
    // it or is it. Another subobject of the slot's class has slots of its own.
    fn final_overrider(
        &self,
        cls: &'u ClassEntity,
        slot: &VfSlot<'u>,
        holder: &'u ClassEntity,
    ) -> Option<&'u FunctionEntity> {
        if ptr::eq(cls, holder) {
            return Some(slot.overrider);
        }
        if !VirtualBaseView(cls)
            .iter()
            .any(|base| ptr::eq(base.base_record().class(), holder))
        {
            return None;
        }
        if slot.introducer.destructor.get() {
            return cls.destructor.get();
        }
        if let Some(found) = self.analyzer().declared_overrider(cls, slot.introducer) {
            return Some(found.as_ref());
        }
        let mut best: Option<&'u FunctionEntity> = None;
        let mut base = cls.bases.get();
        while let Some(edge) = base {
            base = edge.next.get();
            let Some(found) = self.final_overrider(edge.class(), slot, holder) else {
                continue;
            };
            let derives = best.is_none_or(|best| {
                let owner = owner_class(found);
                let other = owner_class(best);
                !ptr::eq(owner, other) && self.derives_from(owner, other)
            });
            if derives {
                best = Some(found);
            }
        }
        best
    }

    fn derives_from(&self, cls: &'u ClassEntity, other: &'u ClassEntity) -> bool {
        let mut base = cls.bases.get();
        while let Some(edge) = base {
            base = edge.next.get();
            if ptr::eq(edge.class(), other) || self.derives_from(edge.class(), other) {
                return true;
            }
        }
        false
    }

    // The class's virtual functions in declaration order, the overloads of a
    // name together and in reverse. A name's place is that of its first
    // declaration of any kind: a using-declaration, a field or a function
    // that is not virtual counts.
    fn ordered_virtuals(
        &self,
        cls: &'u ClassEntity,
    ) -> Result<Vec<&'u FunctionEntity>, SymbolFailure> {
        let mut declared: Vec<&'u FunctionEntity> = Vec::new();
        let scope = cls.scope.get().must();
        let mut next = scope.bindings.get();
        while let Some(binding) = next {
            next = binding.next.get();
            if binding.kind == BindingKind::Function
                && binding.entity.get().must().owner.ptr() == cls.scope.ptr()
                && let Some(function) = binding.entity.get_as::<FunctionEntity>()
                && function.is_virtual.get()
                // A definition outside the class binds the function again.
                && !declared.iter().any(|seen| ptr::eq(*seen, function))
            {
                declared.push(function);
            }
        }
        for member in [
            cls.destructor.get(),
            cls.copy_assignment.get(),
            cls.move_assignment.get(),
        ] {
            if let Some(member) = member
                && member.is_virtual.get()
                && !declared.iter().any(|seen| ptr::eq(*seen, member))
            {
                declared.push(member);
            }
        }
        let mut ordered: Vec<&'u FunctionEntity> = Vec::with_capacity(declared.len());
        let mut place = |name: &Identifier| {
            if ordered
                .iter()
                .all(|seen| !ptr::eq(seen.base.name.borrow().must(), name))
            {
                ordered.extend(
                    declared
                        .iter()
                        .rev()
                        .filter(|function| ptr::eq(function.base.name.borrow().must(), name)),
                );
            }
        };
        // The scope's own list leaves function templates out.
        let mut templates: Vec<(u32, &'u Identifier)> = Vec::new();
        for function in &declared {
            let name = function.base.name.borrow().must();
            if !templates.iter().any(|(_, seen)| ptr::eq(*seen, name))
                && let Some(ordinal) = self.analyzer().first_member_template(scope, name)
            {
                templates.push((ordinal, name));
            }
        }
        templates.sort_by_key(|(ordinal, _)| *ordinal);
        let mut templates = templates.into_iter().peekable();
        let mut next = scope.bindings.get();
        while let Some(binding) = next {
            next = binding.next.get();
            while let Some((_, name)) =
                templates.next_if(|(ordinal, _)| *ordinal < binding.ordinal.get())
            {
                place(name);
            }
            if let Some(name) = binding
                .entity
                .get()
                .and_then(|entity| entity.name.borrow())
                .or_else(|| binding.name.borrow())
            {
                place(name);
            }
        }
        for function in &declared {
            place(function.base.name.borrow().must());
        }
        Ok(ordered)
    }

    fn place_in_vftables(
        &self,
        cls: &'u ClassEntity,
        function: &'u FunctionEntity,
        tables: &mut Vec<Vftable<'u>>,
    ) -> Result<(), SymbolFailure> {
        let mut found = false;
        for table in tables.iter_mut() {
            let (mut own, mut covariant) = (false, false);
            for slot in &mut table.slots {
                let overrides = self
                    .analyzer()
                    .declared_overrider(cls, slot.introducer)
                    .is_some_and(|node| ptr::eq(node.as_ref(), function));
                if !overrides {
                    continue;
                }
                slot.overrider = function;
                found = true;
                covariant |=
                    crate::compat::cpp_try!(self.returns_adjusted(function, slot.introducer));
                own |= ptr::eq(result_of(function), result_of(slot.introducer));
            }
            // A result that once needed adjusting gets a slot of its own
            // type.
            if covariant && !own {
                table.slots.push(VfSlot {
                    overrider: function,
                    introducer: function,
                });
            }
        }
        if found {
            return Ok(());
        }
        if tables.first().is_none_or(|table| table.offset != 0) {
            tables.insert(
                0,
                Vftable {
                    offset: 0,
                    path: vec![(cls, 0)],
                    name: Vec::new(),
                    slots: Vec::new(),
                    vbase: None,
                },
            );
        }
        tables[0].slots.push(VfSlot {
            overrider: function,
            introducer: function,
        });
        Ok(())
    }

    fn returns_adjusted(
        &self,
        overrider: &'u FunctionEntity,
        introducer: &'u FunctionEntity,
    ) -> Result<bool, SymbolFailure> {
        if overrider.destructor.get() || ptr::eq(overrider, introducer) {
            return Ok(false);
        }
        let mut result: ResultAdjustment<'u> = crate::compat::zeroed::zeroed();
        Ok(crate::compat::cpp_try!(self.result_adjustment(
            overrider,
            introducer,
            &mut result,
            None,
        )))
    }

    // The vfptr a virtual call of `function` reads, as an offset in its class,
    // and the slot.
    pub fn vftable_location(
        &self,
        function: &'u FunctionEntity,
    ) -> Result<(u64, u32), SymbolFailure> {
        let tables = crate::compat::cpp_try!(self.vftables(owner_class(function)));
        for own_result in [true, false] {
            for table in tables.iter() {
                for (index, slot) in table.slots.iter().enumerate() {
                    if ptr::eq(slot.overrider, function)
                        && (!own_result || ptr::eq(result_of(function), result_of(slot.introducer)))
                        && !crate::compat::cpp_try!(
                            self.returns_adjusted(function, slot.introducer)
                        )
                    {
                        return Ok((table.offset, index as u32));
                    }
                }
            }
        }
        Err(crate::compat::cpp_try!(LoweringError::new(
            0,
            c"a virtual function without a vftable slot",
        ))
        .into())
    }

    // The slot a pointer to a virtual member function names. Only the
    // primary table's slots are supported there.
    pub fn member_slot(&self, function: &'u FunctionEntity) -> Result<u32, SymbolFailure> {
        if !is_msvc(self.program_.target()) {
            return Ok(function.vtable_slot());
        }
        let (at, slot) = crate::compat::cpp_try!(self.vftable_location(function));
        if at != 0 || function.destructor.get() {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                0,
                c"a pointer to a virtual function of a secondary base for the Microsoft ABI",
            ))
            .into());
        }
        Ok(slot)
    }

    // What a caller adds to a pointer to the function's class to get the
    // `this` the function takes: the first subobject whose slot it overrides.
    pub fn msvc_this_offset(&self, function: &'u FunctionEntity) -> Result<u64, SymbolFailure> {
        let cls = owner_class(function);
        if !function.is_virtual.get() || function.destructor.get() && VirtualBaseCount(cls) == 0 {
            return Ok(0);
        }
        // A destructor takes the class, unless only the tables of virtual bases
        // hold it: then the first of those.
        if function.destructor.get() {
            let mut first = u64::MAX;
            for table in crate::compat::cpp_try!(self.vftables(cls)).iter() {
                if !table
                    .slots
                    .iter()
                    .any(|slot| ptr::eq(slot.overrider, function))
                {
                    continue;
                }
                let Some(holder) = table.vbase else {
                    return Ok(0);
                };
                first = first.min(crate::compat::cpp_try!(
                    self.virtual_base_offset(cls, holder)
                ));
            }
            return Ok(if first == u64::MAX { 0 } else { first });
        }
        Ok(crate::compat::cpp_try!(self.vftable_location(function)).0)
    }

    // The table of `cls` that a use of the class brings. With virtual bases
    // there may be no vfptr at offset 0, or none at all.
    pub fn class_vftable(&self, cls: &'u ClassEntity) -> Result<SymbolId, SymbolFailure> {
        let tables = crate::compat::cpp_try!(self.vftables(cls));
        if tables.iter().any(|table| table.offset == 0) {
            return self.vftable_symbol(cls, 0);
        }
        match tables.first() {
            Some(table) => self.vftable_symbol(cls, table.offset),
            None => Ok(kNoId),
        }
    }

    // The symbol of the table of `cls` for the vfptr at `offset`, defined with
    // COMDAT linkage in every unit that uses it.
    pub fn vftable_symbol(
        &self,
        cls: &'u ClassEntity,
        offset: u64,
    ) -> Result<SymbolId, SymbolFailure> {
        let key = (ptr::from_ref(cls) as usize, offset);
        if let Some(found) = self.ms_unit_.vftable_symbols_.borrow().get(&key) {
            return Ok(*found);
        }
        let tables = crate::compat::cpp_try!(self.vftables(cls));
        let table = tables.iter().find(|table| table.offset == offset).must();
        let object = crate::compat::cpp_try!(self.ms_special_name(MsSpecialName::VfTable {
            class: cls,
            path: &table.name,
        }));
        let mut spelling = crate::compat::cpp_try!(self.class_spelling(cls));
        crate::compat::cpp_try!(spelling.append(b"__vftable"));
        if offset != 0 {
            let suffix = format!("${offset}");
            crate::compat::cpp_try!(spelling.append(suffix.as_bytes()));
        }
        let internal =
            crate::compat::cpp_try!(self.entity_locality(&cls.base)) != Locality::External;
        let symbol = crate::compat::cpp_try!(self.generated_symbol(&object, &spelling, internal));
        self.ms_unit_
            .vftable_symbols_
            .borrow_mut()
            .insert(key, symbol);
        if self.program_.symbol(symbol as usize).kind != SymbolKind::Unresolved {
            return Ok(symbol);
        }
        let mut targets = Vec::new();
        for slot in &table.slots {
            let target = crate::compat::cpp_try!(self.vftable_entry(table, slot, internal));
            crate::compat::cpp_try!(vector::push(&mut targets, target));
        }
        let mut metadata = SymbolMetadata::default();
        metadata.facts.binding = if internal { SBM_INTERNAL } else { SBM_WEAK };
        if !internal {
            metadata.facts.visibility = self.class_visibility(cls, true);
        }
        self.export_with_class(cls, &mut metadata);
        let locator = if self.rtti_data() {
            // The runtime looks before the object for a vtordisp.
            let displaced = match table.vbase {
                Some(base) if self.has_vtordisp(cls, base) => {
                    let Ok(at) = self.virtual_base_offset(cls, base) else {
                        return Err(crate::compat::cpp_try!(LoweringError::new(
                            0,
                            c"a virtual base the class does not have",
                        ))
                        .into());
                    };
                    offset - at + 4
                }
                _ => 0,
            };
            Some(self.ms_locator_item(cls, offset, displaced, &table.name)?)
        } else {
            None
        };
        let first = self.program_.data_items_len() as u32;
        if let Some(locator) = locator {
            self.data_item(&locator)?;
        }
        for target in &targets {
            crate::compat::cpp_try!(self.data_item(&EntryItem(&self.program_, *target)));
        }
        crate::compat::cpp_try!(self.define_data(symbol, first, metadata));
        Ok(symbol)
    }

    pub fn generated_symbol(
        &self,
        object: &ByteString,
        spelling: &ByteString,
        internal: bool,
    ) -> Result<SymbolId, SymbolFailure> {
        if !internal {
            return Ok(crate::compat::cpp_try!(
                self.external_symbol(object.as_bytes(), spelling.as_bytes())
            ));
        }
        let symbol = crate::compat::cpp_try!(self.new_symbol(spelling.as_bytes()));
        let key = crate::compat::cpp_try!(self.local_object(object.as_bytes(), false));
        self.symbol_objects_.set_at(symbol as usize, key);
        Ok(symbol)
    }

    fn vftable_entry(
        &self,
        table: &Vftable<'u>,
        slot: &VfSlot<'u>,
        internal_table: bool,
    ) -> Result<SymbolId, SymbolFailure> {
        let function = slot.overrider;
        if function.pure.get() || function.deleted.get() {
            return self.pure_virtual_symbol();
        }
        let cls = owner_class(function);
        let subobject = match table.path.iter().find(|step| ptr::eq(step.0, cls)) {
            Some(step) => step.1,
            None => {
                let complete = table.path.first().must().0;
                let Ok(at) = self.subobject_offset(complete, cls) else {
                    return Err(crate::compat::cpp_try!(LoweringError::new(
                        0,
                        c"an overrider without a subobject",
                    ))
                    .into());
                };
                at
            }
        };
        // Added to the slot's `this` to get the overrider's.
        let within = crate::compat::cpp_try!(self.msvc_this_offset(function));
        let mut adjustment = (subobject + within) as i64 - table.offset as i64;
        let target = if function.destructor.get() {
            crate::compat::cpp_try!(self.demand_destruction(function));
            crate::compat::cpp_try!(self.deleting_destructor(function))
        } else {
            crate::compat::cpp_try!(self.demand(function, EntryVariant::Complete));
            crate::compat::cpp_try!(self.function_symbol(function))
        };
        let mut result: ResultAdjustment<'u> = crate::compat::zeroed::zeroed();
        let covariant = crate::compat::cpp_try!(self.returns_adjusted(function, slot.introducer));
        if covariant {
            crate::compat::cpp_try!(self.result_adjustment(
                function,
                slot.introducer,
                &mut result,
                None,
            ));
        }
        // An overrider outside a virtual base that has a vtordisp takes `this`
        // moved by it first.
        let complete = table.path.first().must().0;
        let moved = table.vbase.filter(|base| {
            !ptr::eq(cls, *base)
                && !self.derives_from(base, cls)
                && self.has_vtordisp(complete, base)
        });
        let mut vtordisp = None;
        if let Some(base) = moved {
            let at = crate::compat::cpp_try!(self.virtual_base_offset(complete, base));
            let holder = self.holding_virtual_base(complete, subobject);
            let other = match holder.filter(|_| !ptr::eq(cls, complete)) {
                Some((holder, start)) => {
                    adjustment = (subobject - start + within) as i64;
                    let back = table.offset as i64 - ms_vbptr(complete) as i64;
                    Some((
                        back as i32,
                        crate::compat::cpp_try!(self.vbtable_slot(complete, holder)) as u32,
                    ))
                }
                None => None,
            };
            vtordisp = Some(Vtordisp {
                at: (at as i64 - table.offset as i64) as i32 - 4,
                base: other,
            });
        }
        if adjustment == 0 && !covariant && vtordisp.is_none() {
            return Ok(target);
        }
        // The thunk reads a covariant result's virtual base from an Itanium table.
        if covariant && result.via.is_some() {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                0,
                c"a covariant return through a virtual base for the Microsoft ABI",
            ))
            .into());
        }
        self.msvc_thunk(
            function,
            target,
            adjustment,
            covariant.then_some(result),
            internal_table,
            vtordisp,
        )
    }

    fn msvc_thunk(
        &self,
        function: &'u FunctionEntity,
        target: SymbolId,
        adjustment: i64,
        result: Option<ResultAdjustment<'u>>,
        internal_table: bool,
        vtordisp: Option<Vtordisp>,
    ) -> Result<SymbolId, SymbolFailure> {
        let returned = result.map(|result| result.offset);
        let key = (target, adjustment, returned, vtordisp);
        if let Some(found) = self.ms_unit_.msvc_thunks_.borrow().get(&key) {
            return Ok(*found);
        }
        let mut suffix = format!("$thunk{adjustment}");
        if let Some(moved) = vtordisp {
            let (back, slot) = moved.base.unwrap_or_default();
            suffix += &format!("$vtordisp{}${back}${slot}", moved.at);
        }
        if let Some(returned) = returned {
            suffix += &format!("$result{returned}");
        }
        let object = if result.is_none() {
            crate::compat::cpp_try!(self.ms_special_name(MsSpecialName::Adjustor {
                function,
                adjustor: Adjustor {
                    offset: adjustment,
                    vtordisp,
                },
            }))
        } else {
            // Only this compiler's units share such a thunk.
            let mut object =
                crate::compat::cpp_try!(self.function_object(function, EntryVariant::Complete));
            crate::compat::cpp_try!(object.append(suffix.as_bytes()));
            object
        };
        let mut spelling = crate::compat::cpp_try!(self.function_spelling(function));
        crate::compat::cpp_try!(spelling.append(suffix.as_bytes()));
        let internal =
            internal_table || crate::compat::cpp_try!(self.unit_local_function(function));
        let symbol = crate::compat::cpp_try!(self.generated_symbol(&object, &spelling, internal));
        self.ms_unit_.msvc_thunks_.borrow_mut().insert(key, symbol);
        let signature = if function.destructor.get() {
            crate::compat::cpp_try!(self.deleting_signature())
        } else {
            crate::compat::cpp_try!(self.virtual_call_signature(function))
        };
        // The hidden result pointer precedes `this` in this signature.
        let this_index = u32::from(
            !function.destructor.get()
                && (crate::compat::cpp_try!(self.indirect_result_function(function))
                    || crate::compat::cpp_try!(self.member_result_in_memory(result_of(function)))),
        );
        // The backend's jump thunk adjusts the System V receiver register, so
        // the thunk is a call, which cannot forward variable arguments.
        if function.base.r#type.get().must().canonical_type().variadic {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                0,
                c"an adjusting thunk of a variadic virtual function for the Microsoft ABI",
            ))
            .into());
        }
        crate::compat::cpp_try!(self.thunks_.push(Thunk {
            symbol,
            target,
            this_index,
            vtordisp,
            adjustment: ThisAdjustment {
                offset: adjustment,
                vcall: 0,
                unused: false,
            },
            has_result: result.is_some(),
            result: result.unwrap_or_else(crate::compat::zeroed::zeroed),
            jump: false,
            signature,
            internal,
            strong: false,
            function,
            variant: EntryVariant::Complete,
        }));
        Ok(symbol)
    }

    pub fn vftable_offsets(&self, cls: &'u ClassEntity) -> Result<Vec<u64>, SymbolFailure> {
        let tables = crate::compat::cpp_try!(self.vftables(cls));
        Ok(tables.iter().map(|table| table.offset).collect())
    }
}
