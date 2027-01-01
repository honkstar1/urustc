//! Virtual bases in Microsoft's ABI: the vbptrs of a class, its vbtables and
//! the access through them, the vtordisp fields, and the vbase destructor.

use super::entity_records_h::{BaseClass, ClassEntity};
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::{FunctionLowering, Place, RValue};
use super::function_records_h::FunctionEntity;
use super::ir_symbol_model_h::*;
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::kNoId;
use super::lowir_instruction_h::{BlockId, SymbolId, Value};
use super::lowir_local_kinds_h::BlockKind;
use super::lowir_program_h::{Parameter, Signature, SymbolKind, SymbolMetadata};
use super::lowir_types_h::{
    BinaryOp, ComparePredicate, ConvertOp, Opcode, Type, TypeKind, ValueKind,
};
use super::microsoft_mangling_cpp::special::MsSpecialName;
use super::program_lowering_cpp::BaseRouteFailure;
use super::program_lowering_h::*;
use super::symbol_lowering_cpp::SymbolFailure;
use super::target_model_h::is_msvc;
use super::vftables_cpp::owner_class;
use super::vtable_lowering_cpp::ScalarItem;
use super::vtable_records_h::{VirtualBaseCount, VirtualBaseView};
use crate::compat::{BadAlloc, node::Must as _, vector};
use std::ptr;

/// What a thunk does when a constructor or destructor may run with the virtual
/// base that holds the vfptr away from where the class's layout puts it.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Vtordisp {
    /// Where the 32-bit displacement is from the vfptr. `this` moves back by it.
    pub at: i32,
    /// For an overrider in another virtual base: how far the class's vbptr is
    /// before the vfptr, and that base's byte offset in the vbtable.
    pub base: Option<(i32, u32)>,
}

/// One vbptr of a class.
#[derive(Clone)]
pub struct Vbtable<'u> {
    // Of the vbptr in the class.
    pub offset: u64,
    // The outermost class that shares the vbptr, which the table lists the
    // virtual bases of.
    pub cls: &'u ClassEntity,
}

/// One vfptr or vbptr of a class, and the bases its table's name takes.
pub struct TablePath<'u> {
    // Of the pointer in the class.
    offset: u64,
    // Of the pointer in the innermost virtual base around it, or in the class.
    within: u64,
    // The virtual bases around the pointer, the innermost first.
    vbases: Vec<&'u ClassEntity>,
    name: Vec<&'u ClassEntity>,
    // The base that the name takes next if it is not the only one.
    next: Option<&'u ClassEntity>,
}

pub type TablePaths<'u> = std::rc::Rc<Vec<TablePath<'u>>>;

/// The name of the table for the pointer at `offset`.
pub(super) fn table_name<'u>(paths: &TablePaths<'u>, offset: u64) -> Vec<&'u ClassEntity> {
    let path = paths.iter().find(|path| path.offset == offset);
    path.map(|path| path.name.clone()).unwrap_or_default()
}

fn holds(list: &[&ClassEntity], cls: &ClassEntity) -> bool {
    list.iter().any(|other| ptr::eq(*other, cls))
}

/// While tables share a name, each of them takes its next base into it.
fn tell_apart(paths: &mut [TablePath<'_>]) {
    loop {
        let same = |a: &TablePath<'_>, b: &TablePath<'_>| {
            a.name.len() == b.name.len() && a.name.iter().zip(&b.name).all(|(a, b)| ptr::eq(*a, *b))
        };
        let shared: Vec<bool> = paths
            .iter()
            .map(|path| {
                path.next.is_some() && paths.iter().filter(|other| same(path, other)).count() > 1
            })
            .collect();
        if !shared.contains(&true) {
            return;
        }
        for (path, shared) in paths.iter_mut().zip(shared) {
            if shared {
                path.name.extend(path.next.take());
            }
        }
    }
}

// The first non-virtual base with virtual bases lends the class its vbptr.
fn vbptr_base(cls: &ClassEntity) -> Option<&BaseClass> {
    let mut next = cls.bases.get();
    while let Some(edge) = next {
        next = edge.next.get();
        if !edge.is_virtual.get() && VirtualBaseCount(edge.class()) != 0 {
            return Some(edge);
        }
    }
    None
}

/// The base of `cls` that introduced its vbptr, `cls` itself without one, and
/// the base's offset. Entry 0 of a vbtable leads back to its start.
pub(super) fn vbptr_introducer(mut cls: &ClassEntity) -> (&ClassEntity, u64) {
    let mut at = 0;
    while let Some(edge) = vbptr_base(cls) {
        at += edge.offset.get();
        cls = edge.class();
    }
    (cls, at)
}

/// Whether the constructor has Microsoft's hidden argument.
pub(super) fn takes_most_derived(function: &FunctionEntity) -> bool {
    function.constructor.get() && VirtualBaseCount(owner_class(function)) != 0
}

pub(super) fn ms_vbptr(cls: &ClassEntity) -> u64 {
    u64::from(cls.virtuals.get().must().ms_vbptr.get())
}

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    pub(super) fn push_most_derived_parameter(
        &self,
        function: &'u FunctionEntity,
        signature: &mut Signature,
    ) -> Result<(), SymbolFailure> {
        if !is_msvc(self.program_.target()) || !takes_most_derived(function) {
            return Ok(());
        }
        let parameter = Parameter {
            metadata: Default::default(),
            name: crate::compat::cpp_try!(self.argument_name(signature.parameter_count)),
            r#type: Type::scalar(TypeKind::I32),
        };
        crate::compat::cpp_try!(self.program_.push_parameter(parameter));
        signature.parameter_count += 1;
        Ok(())
    }

    pub fn has_vtordisp(&self, cls: &'u ClassEntity, base: &'u ClassEntity) -> bool {
        VirtualBaseView(cls).iter().any(|found| {
            let found = found.base_record();
            found.vtordisp.get() && ptr::eq(found.class(), base)
        })
    }

    // The symbol a definition of the entry takes: Microsoft's `??1` is the
    // destructor without the virtual bases.
    pub(super) fn definition_symbol(
        &self,
        function: &'u FunctionEntity,
        variant: EntryVariant,
    ) -> Result<SymbolId, SymbolFailure> {
        if function.destructor.get() && is_msvc(self.program_.target()) {
            return self.function_symbol(function);
        }
        self.entry_symbol(function, variant)
    }

    /// `??_D`, which every unit that destroys a complete object defines.
    pub fn vbase_destructor(
        &self,
        destructor: &'u FunctionEntity,
    ) -> Result<SymbolId, SymbolFailure> {
        let key = ptr::from_ref(destructor) as usize;
        if let Some(found) = self.ms_unit_.vbase_destructors_.borrow().get(&key) {
            return Ok(*found);
        }
        let cls = owner_class(destructor);
        let object =
            crate::compat::cpp_try!(self.ms_special_name(MsSpecialName::VbaseDestructor(cls)));
        let mut spelling = crate::compat::cpp_try!(self.function_spelling(destructor));
        crate::compat::cpp_try!(spelling.append(b"__vbase"));
        // The image that exports a class has its vbase destructor too.
        let imported = self.imported_member(destructor);
        let internal = !imported && crate::compat::cpp_try!(self.unit_local_function(destructor));
        let symbol = crate::compat::cpp_try!(self.generated_symbol(&object, &spelling, internal));
        self.ms_unit_
            .vbase_destructors_
            .borrow_mut()
            .insert(key, symbol);
        if self.program_.symbol(symbol as usize).kind != SymbolKind::Unresolved {
            return Ok(symbol);
        }
        let signature = crate::compat::cpp_try!(self.function_signature(
            destructor,
            false,
            EntryVariant::Complete
        ));
        let kind = if imported {
            SymbolKind::FunctionDeclaration
        } else {
            SymbolKind::FunctionDefinition
        };
        crate::compat::cpp_try!(self.program_.declare_function(symbol, kind, signature));
        let mut metadata = self.program_.symbol(symbol as usize).metadata;
        metadata.facts.binding = if internal { SBM_INTERNAL } else { SBM_WEAK };
        if !internal {
            metadata.object = crate::compat::cpp_try!(self.intern_bytes(object.as_bytes()));
        }
        if !internal && self.exported_member(destructor) {
            metadata.facts.dll = DLL_EXPORT;
            metadata.facts.flags |= SF_OBJECT_ROOT.0;
        }
        self.program_.set_symbol_metadata(symbol as usize, metadata);
        if imported {
            return Ok(symbol);
        }
        crate::compat::cpp_try!(vector::push(
            &mut self.ms_unit_.deleting_queue_.borrow_mut(),
            (destructor, symbol),
        ));
        crate::compat::cpp_try!(self.demand(destructor, EntryVariant::Complete));
        Ok(symbol)
    }

    // The virtual bases in the order of the slots of the class's vbtable: those
    // of the base that shares the vbptr first.
    fn vbtable_order(&self, cls: &'u ClassEntity) -> Result<Vec<&'u ClassEntity>, BadAlloc> {
        let mut order = match vbptr_base(cls) {
            Some(edge) => crate::compat::cpp_try!(self.vbtable_order(edge.class())),
            None => Vec::new(),
        };
        let start = crate::compat::cpp_try!(self.virtual_base_order(cls));
        for i in 0..VirtualBaseCount(cls) as usize {
            let base = self.virtual_order_store_.at(start + i).base.get().must();
            if !order.iter().any(|seen| ptr::eq(*seen, base)) {
                crate::compat::cpp_try!(vector::push(&mut order, base));
            }
        }
        Ok(order)
    }

    /// The byte offset in `cls`'s vbtable of the entry for `base`.
    pub fn vbtable_slot(
        &self,
        cls: &'u ClassEntity,
        base: &'u ClassEntity,
    ) -> Result<u64, BaseRouteFailure> {
        crate::compat::cpp_try!(self.size_of(cls.base.r#type.get().must(), 0));
        let order = crate::compat::cpp_try!(self.vbtable_order(cls));
        let Some(at) = order.iter().position(|seen| ptr::eq(*seen, base)) else {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                0,
                c"a virtual base the class does not have",
            ))
            .into());
        };
        Ok(4 * (at as u64 + 1))
    }

    /// The paths of all vfptrs or, with `virtual_tables` unset, vbptrs of
    /// `cls`. `own` is the offset of the pointer that no base brings.
    pub(super) fn table_paths(
        &self,
        cls: &'u ClassEntity,
        virtual_tables: bool,
        own: Option<u64>,
    ) -> Result<TablePaths<'u>, SymbolFailure> {
        let key = (ptr::from_ref(cls) as usize, virtual_tables);
        if let Some(found) = self.ms_unit_.ms_table_paths_.borrow().get(&key) {
            return Ok(found.clone());
        }
        let mut paths = Vec::new();
        if let Some(offset) = own {
            paths.push(TablePath {
                offset,
                within: offset,
                vbases: Vec::new(),
                name: Vec::new(),
                next: Some(cls),
            });
        }
        let mut seen: Vec<&'u ClassEntity> = Vec::new();
        let mut next = cls.bases.get();
        while let Some(edge) = next {
            next = edge.next.get();
            let base = edge.class();
            if !base.dynamic.get() || (edge.is_virtual.get() && holds(&seen, base)) {
                continue;
            }
            for path in self.base_table_paths(base, virtual_tables)?.iter() {
                // An earlier base has brought this virtual base.
                if path.vbases.iter().any(|vbase| holds(&seen, vbase)) {
                    continue;
                }
                let mut path = TablePath {
                    offset: 0,
                    within: path.within,
                    vbases: path.vbases.clone(),
                    name: path.name.clone(),
                    next: path.next,
                };
                if !path.name.last().is_some_and(|last| ptr::eq(*last, base)) {
                    path.next = Some(base);
                }
                if edge.is_virtual.get() {
                    path.vbases.push(base);
                } else if path.vbases.is_empty() {
                    path.within += edge.offset.get();
                }
                path.offset = path.within;
                if let Some(vbase) = path.vbases.first() {
                    path.offset += crate::compat::cpp_try!(self.ms_virtual_base_at(cls, vbase));
                }
                paths.push(path);
            }
            if edge.is_virtual.get() {
                seen.push(base);
            }
            seen.extend(
                VirtualBaseView(base)
                    .iter()
                    .map(|base| base.base_record().class()),
            );
        }
        tell_apart(&mut paths);
        let paths = TablePaths::new(paths);
        self.ms_unit_
            .ms_table_paths_
            .borrow_mut()
            .insert(key, paths.clone());
        Ok(paths)
    }

    fn base_table_paths(
        &self,
        base: &'u ClassEntity,
        virtual_tables: bool,
    ) -> Result<TablePaths<'u>, SymbolFailure> {
        if !virtual_tables {
            return self.vbtable_paths(base);
        }
        let own = self.vftables(base)?.iter().find_map(|table| table.own());
        self.table_paths(base, true, own)
    }

    fn vbtable_paths(&self, cls: &'u ClassEntity) -> Result<TablePaths<'u>, SymbolFailure> {
        crate::compat::cpp_try!(self.size_of(cls.base.r#type.get().must(), 0));
        let own = (VirtualBaseCount(cls) != 0 && vbptr_base(cls).is_none()).then(|| ms_vbptr(cls));
        self.table_paths(cls, false, own)
    }

    fn ms_virtual_base_at(
        &self,
        cls: &'u ClassEntity,
        base: &'u ClassEntity,
    ) -> Result<u64, SymbolFailure> {
        self.virtual_base_offset(cls, base).or_else(|_| {
            let message = c"a virtual base the class does not have";
            Err(crate::compat::cpp_try!(LoweringError::new(0, message)).into())
        })
    }

    // The vbptrs of the class without those of its virtual bases.
    fn own_vbtables(
        &self,
        cls: &'u ClassEntity,
        tables: &mut Vec<Vbtable<'u>>,
    ) -> Result<(), BadAlloc> {
        if VirtualBaseCount(cls) == 0 {
            return Ok(());
        }
        let first = tables.len();
        let mut next = cls.bases.get();
        while let Some(edge) = next {
            next = edge.next.get();
            if edge.is_virtual.get() {
                continue;
            }
            let from = tables.len();
            crate::compat::cpp_try!(self.own_vbtables(edge.class(), tables));
            for table in &mut tables[from..] {
                table.offset += edge.offset.get();
            }
        }
        let vbptr = ms_vbptr(cls);
        if let Some(table) = tables[first..]
            .iter_mut()
            .find(|table| table.offset == vbptr)
        {
            table.cls = cls;
        } else {
            crate::compat::cpp_try!(vector::push(tables, Vbtable { offset: vbptr, cls }));
        }
        Ok(())
    }

    pub fn vbtables(&self, cls: &'u ClassEntity) -> Result<Vec<Vbtable<'u>>, BaseRouteFailure> {
        crate::compat::cpp_try!(self.size_of(cls.base.r#type.get().must(), 0));
        let mut tables = Vec::new();
        crate::compat::cpp_try!(self.own_vbtables(cls, &mut tables));
        for base in crate::compat::cpp_try!(self.vbtable_order(cls)) {
            let at = crate::compat::cpp_try!(self.virtual_base_offset(cls, base));
            let from = tables.len();
            crate::compat::cpp_try!(self.own_vbtables(base, &mut tables));
            for table in &mut tables[from..] {
                table.offset += at;
            }
        }
        Ok(tables)
    }

    // The symbol of one vbtable of `cls`, defined with COMDAT linkage in every
    // unit that uses it.
    fn vbtable_symbol(
        &self,
        cls: &'u ClassEntity,
        table: &Vbtable<'u>,
    ) -> Result<SymbolId, SymbolFailure> {
        let name = table_name(&self.vbtable_paths(cls)?, table.offset);
        let object = crate::compat::cpp_try!(self.ms_special_name(MsSpecialName::VbTable {
            class: cls,
            path: &name,
        }));
        let mut spelling = crate::compat::cpp_try!(self.class_spelling(cls));
        let suffix = format!("__vbtable${}", table.offset);
        crate::compat::cpp_try!(spelling.append(suffix.as_bytes()));
        let internal =
            crate::compat::cpp_try!(self.entity_locality(&cls.base)) != Locality::External;
        let key = (ptr::from_ref(cls) as usize, table.offset);
        if let Some(found) = self.ms_unit_.vbtable_symbols_.borrow().get(&key) {
            return Ok(*found);
        }
        let symbol = crate::compat::cpp_try!(self.generated_symbol(&object, &spelling, internal));
        self.ms_unit_
            .vbtable_symbols_
            .borrow_mut()
            .insert(key, symbol);
        if self.program_.symbol(symbol as usize).kind != SymbolKind::Unresolved {
            return Ok(symbol);
        }
        let mut entries = vec![0i64 - ms_vbptr(vbptr_introducer(table.cls).0) as i64];
        let Ok(order) = self.vbtable_order(table.cls) else {
            return Err(crate::compat::cpp_try!(LoweringError::new(0, c"out of memory")).into());
        };
        for base in order {
            let Ok(at) = self.virtual_base_offset(cls, base) else {
                return Err(crate::compat::cpp_try!(LoweringError::new(
                    0,
                    c"a virtual base the class does not have",
                ))
                .into());
            };
            crate::compat::cpp_try!(vector::push(&mut entries, at as i64 - table.offset as i64));
        }
        let mut metadata = SymbolMetadata::default();
        metadata.facts.binding = if internal { SBM_INTERNAL } else { SBM_WEAK };
        if !internal {
            metadata.facts.visibility = self.class_visibility(cls, true);
        }
        self.export_with_class(cls, &mut metadata);
        let first = self.program_.data_items_len() as u32;
        for entry in entries {
            crate::compat::cpp_try!(
                self.data_item(&ScalarItem(TypeKind::I32, u64::from(entry as i32 as u32)))
            );
        }
        crate::compat::cpp_try!(self.define_data(symbol, first, metadata));
        Ok(symbol)
    }

    /// The offset of the subobject of class `base` in `cls`.
    pub fn subobject_offset(
        &self,
        cls: &'u ClassEntity,
        base: &'u ClassEntity,
    ) -> Result<u64, BaseRouteFailure> {
        if ptr::eq(cls, base) {
            return Ok(0);
        }
        let route = crate::compat::cpp_try!(self.base_route(cls, base, 0));
        match route.via {
            Some(via) => {
                Ok(crate::compat::cpp_try!(self.virtual_base_offset(cls, via)) + route.offset)
            }
            None => Ok(route.offset),
        }
    }

    /// The virtual base of `cls` that holds the byte at `offset`, with the
    /// base's offset.
    pub fn holding_virtual_base(
        &self,
        cls: &'u ClassEntity,
        offset: u64,
    ) -> Option<(&'u ClassEntity, u64)> {
        let mut found: Option<(&'u ClassEntity, u64)> = None;
        for base in VirtualBaseView(cls) {
            let record = base.base_record();
            let at = record.offset.get();
            if at <= offset && found.is_none_or(|(_, best)| at > best) {
                found = Some((record.base.get().must(), at));
            }
        }
        found
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub(super) fn bind_most_derived(
        &self,
        function: &'u FunctionEntity,
        first_written: u32,
    ) -> Result<(), EmissionFailure> {
        if !is_msvc(self.program_.target()) || !takes_most_derived(function) {
            return Ok(());
        }
        let signature = function.base.r#type.get().must().canonical_type();
        if signature.variadic {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                0,
                c"a variadic constructor of a class with virtual bases for the Microsoft ABI",
            ))
            .into());
        }
        // An implicit copy binds no name to its source, so count the type's.
        let index = first_written + signature.param_count();
        self.ms_function_
            .most_derived_
            .set(Value::temp(self.builder_.parameter(index)));
        Ok(())
    }

    /// Starts what only the constructor of a complete object does, and stores
    /// the vbptrs there. Returns the block to continue at.
    pub(super) fn begin_most_derived(
        &self,
        cls: &'u ClassEntity,
        location: u32,
    ) -> Result<Option<BlockId>, EmissionFailure> {
        if !is_msvc(self.program_.target()) || VirtualBaseCount(cls) == 0 {
            return Ok(None);
        }
        let narrow = Type::scalar(TypeKind::I32);
        let flag = RValue {
            value: self.ms_function_.most_derived_.get(),
            r#type: narrow,
        };
        let build = crate::compat::cpp_try!(self.new_block(BlockKind::BasecastAdjust));
        let done = crate::compat::cpp_try!(self.new_block(BlockKind::BasecastEnd));
        let zero = crate::compat::cpp_try!(self.integer(narrow, 0));
        let condition =
            crate::compat::cpp_try!(self.compare(ComparePredicate::Ne, narrow, &flag, &zero));
        crate::compat::cpp_try!(self.branch(&condition, build, done));
        crate::compat::cpp_try!(self.place(build));
        crate::compat::cpp_try!(self.store_vbptrs(cls, location));
        Ok(Some(done))
    }

    /// Ends what `begin_most_derived` starts. The unwind region of the virtual
    /// bases built there goes on after the join, so that both ways into it
    /// have it: its cleanup asks again who built them.
    pub(super) fn end_most_derived(&self, done: Option<BlockId>) -> Result<(), EmissionFailure> {
        let Some(done) = done else {
            return Ok(());
        };
        let open = self.constructor_region_.get() && !self.terminated_.get();
        if open {
            crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
        }
        crate::compat::cpp_try!(self.jump(done));
        crate::compat::cpp_try!(self.place(done));
        if open {
            let cleanup = self.constructor_cleanup_.get();
            crate::compat::cpp_try!(self.emit_marker(Opcode::EhCleanup, cleanup));
        }
        Ok(())
    }

    /// Starts the destruction of `base` while a constructor unwinds, which is
    /// only of what this call built: a virtual base if it is the most derived.
    /// Returns the block to `jump` to and `place` afterwards.
    pub(super) fn begin_built_base(
        &self,
        base: &'u BaseClass,
    ) -> Result<Option<BlockId>, EmissionFailure> {
        if !self.microsoft_virtual_base_of_constructor(base) {
            return Ok(None);
        }
        let narrow = Type::scalar(TypeKind::I32);
        let flag = RValue {
            value: self.ms_function_.most_derived_.get(),
            r#type: narrow,
        };
        let built = crate::compat::cpp_try!(self.new_block(BlockKind::BasecastAdjust));
        let done = crate::compat::cpp_try!(self.new_block(BlockKind::BasecastEnd));
        let zero = crate::compat::cpp_try!(self.integer(narrow, 0));
        let condition =
            crate::compat::cpp_try!(self.compare(ComparePredicate::Ne, narrow, &flag, &zero));
        crate::compat::cpp_try!(self.branch(&condition, built, done));
        crate::compat::cpp_try!(self.place(built));
        Ok(Some(done))
    }

    /// Whether what a delegating constructor destroys when its body throws
    /// holds virtual bases that it may not have built.
    pub(super) fn delegated_base_object(&self) -> bool {
        is_msvc(self.program_.target())
            && self.function_.get().is_some_and(|function| {
                takes_most_derived(function) && !function.delegation.is_null()
            })
    }

    /// `??_D` of the object for a complete one, `??1` for a base subobject.
    pub(super) fn destroy_delegated_object(&self, location: u32) -> Result<(), EmissionFailure> {
        let destructor = self.function_owner_class().destructor.get().must();
        let object = crate::compat::cpp_try!(self.this_pointer(location));
        let narrow = Type::scalar(TypeKind::I32);
        let flag = RValue {
            value: self.ms_function_.most_derived_.get(),
            r#type: narrow,
        };
        let complete = crate::compat::cpp_try!(self.new_block(BlockKind::BasecastAdjust));
        let base = crate::compat::cpp_try!(self.new_block(BlockKind::BasecastAdjust));
        let done = crate::compat::cpp_try!(self.new_block(BlockKind::BasecastEnd));
        let zero = crate::compat::cpp_try!(self.integer(narrow, 0));
        let condition =
            crate::compat::cpp_try!(self.compare(ComparePredicate::Ne, narrow, &flag, &zero));
        crate::compat::cpp_try!(self.branch(&condition, complete, base));
        for (block, variant) in [
            (complete, EntryVariant::Complete),
            (base, EntryVariant::Base),
        ] {
            crate::compat::cpp_try!(self.place(block));
            crate::compat::cpp_try!(self.call_special(
                destructor,
                variant,
                object,
                &[],
                location,
                false,
            ));
            crate::compat::cpp_try!(self.jump(done));
        }
        self.place(done)
    }

    pub(super) fn microsoft_virtual_base_of_constructor(&self, base: &BaseClass) -> bool {
        base.is_virtual.get()
            && is_msvc(self.program_.target())
            && self
                .function_
                .get()
                .is_some_and(|function| function.constructor.get())
    }

    /// `object`, a vfptr's address, moved as `vtordisp` says.
    pub(super) fn apply_vtordisp(
        &self,
        object: Value,
        vtordisp: Vtordisp,
    ) -> Result<Value, EmissionFailure> {
        let narrow = Type::scalar(TypeKind::I32);
        let mut field: Place = crate::compat::zeroed::zeroed();
        field.storage =
            crate::compat::cpp_try!(self.offset_pointer(object, i64::from(vtordisp.at) as u64));
        let moved = crate::compat::cpp_try!(self.load(narrow, &field));
        let zero = crate::compat::cpp_try!(self.integer(narrow, 0));
        let moved = crate::compat::cpp_try!(self.binary(BinaryOp::Sub, narrow, &zero, &moved, 0));
        let moved = crate::compat::cpp_try!(self.convert_op(
            ConvertOp::SExt,
            Type::scalar(TypeKind::I64),
            &moved,
        ));
        let byte = Type::scalar(TypeKind::I8);
        let object = crate::compat::cpp_try!(self.index(byte, 0, object, &moved)).value;
        let Some((back, slot)) = vtordisp.base else {
            return Ok(object);
        };
        let holder = crate::compat::cpp_try!(self.offset_pointer(object, -i64::from(back) as u64));
        self.msvc_through_vbptr(holder, slot.into())
    }

    /// Calls `??1`, then destroys the virtual bases, the last built first.
    pub(super) fn lower_vbase_destructor(
        &self,
        destructor: &'u FunctionEntity,
    ) -> Result<(), EmissionFailure> {
        let cls = owner_class(destructor);
        let object = Value::temp(self.builder_.parameter(0));
        crate::compat::cpp_try!(self.call_body_destructor(destructor, object));
        let Ok(start) = self.lowering_.virtual_base_order(cls) else {
            return Err(crate::compat::cpp_try!(LoweringError::new(0, c"out of memory")).into());
        };
        for i in (0..VirtualBaseCount(cls) as usize).rev() {
            let base = self.lowering_.virtual_order_store_.at(start + i).class();
            let Some(own) = base.destructor.get() else {
                continue;
            };
            if own.trivial.get() {
                continue;
            }
            let at = crate::compat::cpp_try!(self.lowering_.virtual_base_offset(cls, base));
            let address = crate::compat::cpp_try!(self.offset_pointer(object, at));
            crate::compat::cpp_try!(self.call_body_destructor(own, address));
        }
        let mut inst = make_instruction(Opcode::Return, Type::scalar(TypeKind::Void));
        inst.ops[0] = Value::none();
        self.terminate(&inst)
    }

    /// The `this` of a destructor for `object`. Like any virtual function,
    /// `??1` takes the virtual base whose table alone holds it, where the
    /// class itself has that base; `??_D` takes the object.
    pub(super) fn destructor_this(
        &self,
        function: &'u FunctionEntity,
        variant: EntryVariant,
        object: Value,
    ) -> Result<Value, EmissionFailure> {
        if !function.destructor.get()
            || variant != EntryVariant::Base
            || !is_msvc(self.program_.target())
        {
            return Ok(object);
        }
        let at = crate::compat::cpp_try!(self.lowering_.msvc_this_offset(function));
        if at == 0 {
            Ok(object)
        } else {
            self.offset_pointer(object, at)
        }
    }

    fn call_body_destructor(
        &self,
        destructor: &'u FunctionEntity,
        object: Value,
    ) -> Result<(), EmissionFailure> {
        let base = self.arguments_.len();
        let object =
            crate::compat::cpp_try!(self.destructor_this(destructor, EntryVariant::Base, object));
        crate::compat::cpp_try!(self.arguments_.push(object));
        crate::compat::cpp_try!(self.lowering_.demand(destructor, EntryVariant::Complete));
        let callee = Value::symbol(crate::compat::cpp_try!(
            self.lowering_.function_symbol(destructor)
        ));
        crate::compat::cpp_try!(self.emit_call(
            Type::scalar(TypeKind::Void),
            callee,
            base,
            kNoId,
            false,
            false,
        ));
        Ok(())
    }

    pub(super) fn microsoft_destructor(&self) -> bool {
        is_msvc(self.program_.target())
            && self
                .function_
                .get()
                .is_some_and(|function| function.destructor.get())
    }

    /// Passes a constructor of a class with virtual bases whether it builds
    /// them: Microsoft's last, hidden argument.
    pub(super) fn push_most_derived(
        &self,
        function: &'u FunctionEntity,
        variant: EntryVariant,
    ) -> Result<(), EmissionFailure> {
        if takes_most_derived(function) && is_msvc(self.program_.target()) {
            let value = if self.is_delegated_object(function) {
                self.ms_function_.most_derived_.get()
            } else {
                let flag = u64::from(variant == EntryVariant::Complete);
                let narrow = Type::scalar(TypeKind::I32);
                crate::compat::cpp_try!(self.integer(narrow, flag)).value
            };
            crate::compat::cpp_try!(self.arguments_.push(value));
        }
        Ok(())
    }

    // Whether the arguments pushed last are those of the constructor that this
    // one delegates to, which then builds the virtual bases only if this does.
    fn is_delegated_object(&self, target: &'u FunctionEntity) -> bool {
        let object = self.ms_function_.delegated_object_.get();
        let count = target
            .base
            .r#type
            .get()
            .must()
            .canonical_type()
            .param_count();
        let Some(at) = self.arguments_.len().checked_sub(count as usize + 1) else {
            return false;
        };
        let pushed = self.arguments_.at(at);
        object.kind != ValueKind::None && pushed.kind == object.kind && pushed.index == object.index
    }

    /// The address of the virtual base `base` of `object`, of class `cls`,
    /// through the object's vbptr.
    pub fn msvc_virtual_base_address(
        &self,
        object: Value,
        cls: &'u ClassEntity,
        base: &'u ClassEntity,
    ) -> Result<Value, EmissionFailure> {
        let slot = crate::compat::cpp_try!(self.lowering_.vbtable_slot(cls, base));
        let holder = crate::compat::cpp_try!(self.offset_pointer(object, ms_vbptr(cls)));
        self.msvc_through_vbptr(holder, slot)
    }

    // The virtual base with the entry at `slot` in the table of the vbptr at
    // `holder`.
    fn msvc_through_vbptr(&self, holder: Value, slot: u64) -> Result<Value, EmissionFailure> {
        let pointer = self.program_.pointer_type();
        let mut vbptr: Place = crate::compat::zeroed::zeroed();
        vbptr.storage = holder;
        let table = crate::compat::cpp_try!(self.load(pointer, &vbptr)).value;
        let mut entry: Place = crate::compat::zeroed::zeroed();
        entry.storage = crate::compat::cpp_try!(self.offset_pointer(table, slot));
        let narrow = Type::scalar(TypeKind::I32);
        let offset = crate::compat::cpp_try!(self.load(narrow, &entry));
        let offset = crate::compat::cpp_try!(self.convert_op(
            ConvertOp::SExt,
            Type::scalar(TypeKind::I64),
            &offset,
        ));
        Ok(
            crate::compat::cpp_try!(self.index(Type::scalar(TypeKind::I8), 0, holder, &offset,))
                .value,
        )
    }

    /// `object`, of class `cls`, moved to the subobject at offset `at` of the
    /// class, which may lie in a virtual base.
    pub fn msvc_adjust_this(
        &self,
        object: Value,
        cls: &'u ClassEntity,
        at: u64,
    ) -> Result<Value, EmissionFailure> {
        match self.lowering_.holding_virtual_base(cls, at) {
            Some((base, offset)) => {
                let holder =
                    crate::compat::cpp_try!(self.msvc_virtual_base_address(object, cls, base));
                self.offset_pointer(holder, at - offset)
            }
            None => self.offset_pointer(object, at),
        }
    }

    /// Stores the vbptrs of a complete object of `cls`.
    pub fn store_vbptrs(&self, cls: &'u ClassEntity, location: u32) -> Result<(), EmissionFailure> {
        let pointer = self.program_.pointer_type();
        for table in crate::compat::cpp_try!(self.lowering_.vbtables(cls)) {
            let symbol = crate::compat::cpp_try!(self.lowering_.vbtable_symbol(cls, &table));
            let this = crate::compat::cpp_try!(self.this_pointer(location));
            let mut vbptr: Place = crate::compat::zeroed::zeroed();
            vbptr.storage = crate::compat::cpp_try!(self.offset_pointer(this, table.offset));
            let mut source: Place = crate::compat::zeroed::zeroed();
            source.storage = Value::symbol(symbol);
            let address = RValue {
                value: crate::compat::cpp_try!(self.address_of(&source)),
                r#type: pointer,
            };
            crate::compat::cpp_try!(self.store(pointer, &address, &vbptr));
        }
        Ok(())
    }

    /// Sets the vtordisp before each virtual base that has one to how far the
    /// base is from where the class's own layout puts it.
    pub fn store_vtordisps(
        &self,
        cls: &'u ClassEntity,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        for base in VirtualBaseView(cls) {
            let record = base.base_record();
            if !record.vtordisp.get() {
                continue;
            }
            let target = record.class();
            let slot = crate::compat::cpp_try!(self.lowering_.vbtable_slot(cls, target));
            let at = crate::compat::cpp_try!(self.lowering_.virtual_base_offset(cls, target));
            let pointer = self.program_.pointer_type();
            let narrow = Type::scalar(TypeKind::I32);
            let this = crate::compat::cpp_try!(self.this_pointer(location));
            let mut vbptr: Place = crate::compat::zeroed::zeroed();
            vbptr.storage = crate::compat::cpp_try!(self.offset_pointer(this, ms_vbptr(cls)));
            let table = crate::compat::cpp_try!(self.load(pointer, &vbptr)).value;
            let mut entry: Place = crate::compat::zeroed::zeroed();
            entry.storage = crate::compat::cpp_try!(self.offset_pointer(table, slot));
            let found = crate::compat::cpp_try!(self.load(narrow, &entry));
            let declared = crate::compat::cpp_try!(
                self.integer(narrow, u64::from((at - ms_vbptr(cls)) as u32))
            );
            let moved =
                crate::compat::cpp_try!(self.binary(BinaryOp::Sub, narrow, &found, &declared, 0,));
            let object = crate::compat::cpp_try!(self.msvc_virtual_base_address(this, cls, target));
            let mut field: Place = crate::compat::zeroed::zeroed();
            field.storage =
                crate::compat::cpp_try!(self.offset_pointer(object, 0u64.wrapping_sub(4)));
            crate::compat::cpp_try!(self.store(narrow, &moved, &field));
        }
        Ok(())
    }
}
