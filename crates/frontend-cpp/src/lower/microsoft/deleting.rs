//! The deleting destructor of Microsoft's ABI, the one destructor entry of a
//! vftable: `void* (this, unsigned flags)`. Flag 1 frees the storage, flag 2
//! destroys an array whose count precedes `this`.
//!
//! An object of a class lies in such an array only if a `new[]` made it, and
//! the vftable it then has is that of the image with the `new[]`. So only a
//! unit with one, or one that exports the class, defines the whole function.
//! The others define one without arrays under a name of its own, for which the
//! vftable's name stands unless another object defines that.

use super::entity_records_h::ClassEntity;
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::{FunctionLowering, FunctionLoweringScope, Place, RValue};
use super::function_records_h::FunctionEntity;
use super::ir_symbol_model_h::*;
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::{SignatureId, SymbolId, Value};
use super::lowir_local_kinds_h::{BlockKind, SlotKind};
use super::lowir_program_h::{ObjectAlias, Parameter, Signature, SymbolKind};
use super::lowir_types_h::{
    BinaryOp, ComparePredicate, Opcode, Type as IrType, TypeKind as IrKind,
};
use super::member_pointer_representation_cpp::AbiWordType;
use super::microsoft_mangling_cpp::special::MsSpecialName;
use super::program_lowering_cpp::ProgramFailure;
use super::program_lowering_h::*;
use super::symbol_lowering_cpp::SymbolFailure;
use super::target_model_h::cxx_abi;
use super::vtable_records_h::VirtualBaseCount;
use crate::compat::{node::Must as _, vector};
use std::ptr;

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    pub fn deleting_signature(&self) -> Result<SignatureId, SymbolFailure> {
        let pointer = self.program_.pointer_type();
        let first = self.program_.parameters_len();
        let object = Parameter {
            metadata: Default::default(),
            name: crate::compat::cpp_try!(self.argument_name(0)),
            r#type: pointer,
        };
        let flags = Parameter {
            metadata: Default::default(),
            name: crate::compat::cpp_try!(self.argument_name(1)),
            r#type: IrType::scalar(IrKind::I32),
        };
        crate::compat::cpp_try!(self.program_.push_parameter(object));
        crate::compat::cpp_try!(self.program_.push_parameter(flags));
        let signature = Signature {
            first_parameter: first as u32,
            parameter_count: 2,
            result: pointer,
            boundary: self.program_.c_boundary(),
        };
        Ok(crate::compat::cpp_try!(
            self.program_.add_signature(&signature)
        ))
    }

    pub fn deleting_destructor(
        &self,
        destructor: &'u FunctionEntity,
    ) -> Result<SymbolId, SymbolFailure> {
        let key = ptr::from_ref(destructor) as usize;
        if let Some(found) = self.ms_unit_.deleting_destructors_.borrow().get(&key) {
            return Ok(*found);
        }
        let object = crate::compat::cpp_try!(
            self.ms_special_name(MsSpecialName::VectorDeletingDestructor(destructor))
        );
        let mut spelling = crate::compat::cpp_try!(self.function_spelling(destructor));
        crate::compat::cpp_try!(spelling.append(b"__vector_deleting"));
        let internal = crate::compat::cpp_try!(self.unit_local_function(destructor));
        let symbol = crate::compat::cpp_try!(self.generated_symbol(&object, &spelling, internal));
        self.ms_unit_
            .deleting_destructors_
            .borrow_mut()
            .insert(key, symbol);
        let kind = self.program_.symbol(symbol as usize).kind;
        if kind == SymbolKind::FunctionDefinition {
            return Ok(symbol);
        }
        if !internal && self.exported_class(super::vftables_cpp::owner_class(destructor)) {
            self.ms_unit_.array_destructors_.borrow_mut().insert(key);
        }
        if kind == SymbolKind::Unresolved {
            let kind = if internal {
                SymbolKind::FunctionDefinition
            } else {
                SymbolKind::FunctionDeclaration
            };
            self.declare_deleting(symbol, kind, object.as_bytes(), internal)?;
        }
        crate::compat::cpp_try!(vector::push(
            &mut self.ms_unit_.deleting_queue_.borrow_mut(),
            (destructor, symbol),
        ));
        Ok(symbol)
    }

    fn declare_deleting(
        &self,
        symbol: SymbolId,
        kind: SymbolKind,
        object: &[u8],
        internal: bool,
    ) -> Result<(), SymbolFailure> {
        let signature = crate::compat::cpp_try!(self.deleting_signature());
        crate::compat::cpp_try!(self.program_.declare_function(symbol, kind, signature));
        let mut metadata = self.program_.symbol(symbol as usize).metadata;
        metadata.facts.binding = if internal { SBM_INTERNAL } else { SBM_WEAK };
        if !internal {
            metadata.object = crate::compat::cpp_try!(self.intern_bytes(object));
        }
        self.program_.set_symbol_metadata(symbol as usize, metadata);
        Ok(())
    }

    /// Notes a `new[]` of `cls`: if deleting one goes through the vftable, the
    /// deleting destructor there has to destroy arrays.
    pub fn note_array_new(&self, cls: &'u ClassEntity) -> Result<(), SymbolFailure> {
        let Some(destructor) = cls.destructor.get() else {
            return Ok(());
        };
        if !self.program_.abi().vector_deleting_destructors || !destructor.is_virtual.get() {
            return Ok(());
        }
        let destructor = destructor.denotes.get().unwrap_or(destructor);
        let key = ptr::from_ref(destructor) as usize;
        if !self.ms_unit_.array_destructors_.borrow_mut().insert(key) {
            return Ok(());
        }
        let mut scalar = self.ms_unit_.scalar_destructors_.borrow_mut();
        if let Some(at) = scalar.iter().position(|(d, ..)| ptr::eq(*d, destructor)) {
            let (_, symbol, _) = scalar.swap_remove(at);
            crate::compat::cpp_try!(vector::push(
                &mut self.ms_unit_.deleting_queue_.borrow_mut(),
                (destructor, symbol),
            ));
        }
        Ok(())
    }

    /// Lets the vftables' names stand for the functions that serve no arrays.
    pub fn alias_scalar_destructors(&self) -> Result<(), ProgramFailure> {
        for (_, symbol, scalar) in self.ms_unit_.scalar_destructors_.take() {
            let object = self.program_.symbol(symbol as usize).metadata.object;
            self.program_.drop_aliases(object);
            crate::compat::cpp_try!(self.weak_references_.push(symbol));
            crate::compat::cpp_try!(self.program_.push_alias(ObjectAlias {
                object,
                target: scalar,
            }));
        }
        Ok(())
    }

    /// The function that deletes without arrays, if it still needs a body.
    fn scalar_destructor(
        &self,
        destructor: &'u FunctionEntity,
        vector: SymbolId,
    ) -> Result<Option<SymbolId>, SymbolFailure> {
        let name = MsSpecialName::ScalarDeletingDestructor(destructor);
        let object = crate::compat::cpp_try!(self.ms_special_name(name));
        let mut spelling = crate::compat::cpp_try!(self.function_spelling(destructor));
        crate::compat::cpp_try!(spelling.append(b"__scalar_deleting"));
        let symbol = crate::compat::cpp_try!(self.generated_symbol(&object, &spelling, false));
        crate::compat::cpp_try!(vector::push(
            &mut self.ms_unit_.scalar_destructors_.borrow_mut(),
            (destructor, vector, symbol),
        ));
        if self.program_.symbol(symbol as usize).kind != SymbolKind::Unresolved {
            return Ok(None);
        }
        let kind = SymbolKind::FunctionDefinition;
        self.declare_deleting(symbol, kind, object.as_bytes(), false)?;
        Ok(Some(symbol))
    }

    pub fn emit_deleting_destructor(
        &self,
        destructor: &'u FunctionEntity,
        symbol: SymbolId,
    ) -> Result<(), EmissionFailure> {
        let key = ptr::from_ref(destructor) as usize;
        let vbase = self.ms_unit_.vbase_destructors_.borrow().get(&key) == Some(&symbol);
        let arrays = self.ms_unit_.array_destructors_.borrow().contains(&key);
        let mut symbol = symbol;
        let declared = self.program_.symbol(symbol as usize);
        if !vbase && declared.kind == SymbolKind::FunctionDeclaration {
            if arrays {
                self.program_.drop_aliases(declared.metadata.object);
                crate::compat::cpp_try!(self.program_.define_declared_function(symbol));
            } else if let Some(scalar) =
                crate::compat::cpp_try!(self.scalar_destructor(destructor, symbol))
            {
                symbol = scalar;
            } else {
                return Ok(());
            }
        }
        {
            let body = crate::compat::cpp_try!(FunctionLoweringScope::new(
                self,
                symbol,
                None,
                EntryVariant::Complete,
            ));
            if vbase {
                crate::compat::cpp_try!(body.lowering().lower_vbase_destructor(destructor));
            } else {
                crate::compat::cpp_try!(
                    body.lowering()
                        .lower_deleting_destructor(destructor, arrays)
                );
            }
        }
        crate::compat::cpp_try!(self.release_definition(symbol));
        Ok(())
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    fn lower_deleting_destructor(
        &self,
        destructor: &'u FunctionEntity,
        arrays: bool,
    ) -> Result<(), EmissionFailure> {
        let cls: &'u ClassEntity = super::vftables_cpp::owner_class(destructor);
        let ty = cls.base.r#type.get().must();
        let word = AbiWordType(self.program_.target());
        let i32 = IrType::scalar(IrKind::I32);
        // The vftable slot that a virtual base brought takes that base.
        let mut object = Value::temp(self.builder_.parameter(0));
        if VirtualBaseCount(cls) != 0 && destructor.is_virtual.get() {
            let at = crate::compat::cpp_try!(self.lowering_.vftable_location(destructor)).0;
            if at != 0 {
                object =
                    crate::compat::cpp_try!(self.offset_pointer(object, 0u64.wrapping_sub(at)));
            }
        }
        let flags = RValue {
            value: Value::temp(self.builder_.parameter(1)),
            r#type: i32,
        };
        let bytes = crate::compat::cpp_try!(self.lowering_.size_of(ty, 0));
        let alignment = crate::compat::cpp_try!(self.lowering_.alignment_of(ty, 0));
        if arrays {
            let array = crate::compat::cpp_try!(self.new_block(BlockKind::ArrayDeleteNonnull));
            let single = crate::compat::cpp_try!(self.new_block(BlockKind::DeleteNonnull));
            let condition = crate::compat::cpp_try!(self.flag_set(&flags, 2));
            crate::compat::cpp_try!(self.branch(&condition, array, single));
            crate::compat::cpp_try!(self.place(array));
            crate::compat::cpp_try!(self.delete_array(destructor, object, &flags));
            crate::compat::cpp_try!(self.place(single));
        }
        crate::compat::cpp_try!(self.call_destructor_directly(destructor, object));
        let free = crate::compat::cpp_try!(self.new_block(BlockKind::DeleteNonnull));
        let done = crate::compat::cpp_try!(self.new_block(BlockKind::DeleteEnd));
        let condition = crate::compat::cpp_try!(self.flag_set(&flags, 1));
        crate::compat::cpp_try!(self.branch(&condition, free, done));
        crate::compat::cpp_try!(self.place(free));
        let size = crate::compat::cpp_try!(self.integer(word, bytes));
        let deallocator = cls.virtuals.get().must().deleting_deallocator.get();
        crate::compat::cpp_try!(self.free_storage(deallocator, object, &size, 0, 0, alignment));
        crate::compat::cpp_try!(self.jump(done));
        crate::compat::cpp_try!(self.place(done));
        self.return_pointer(object)
    }

    /// Flag 2: destroys the elements from the last to the first.
    fn delete_array(
        &self,
        destructor: &'u FunctionEntity,
        object: Value,
        flags: &RValue,
    ) -> Result<(), EmissionFailure> {
        let cls: &'u ClassEntity = super::vftables_cpp::owner_class(destructor);
        let ty = cls.base.r#type.get().must();
        let word = AbiWordType(self.program_.target());
        let i8 = IrType::scalar(IrKind::I8);
        let bytes = crate::compat::cpp_try!(self.lowering_.size_of(ty, 0));
        let alignment = crate::compat::cpp_try!(self.lowering_.alignment_of(ty, 0));
        let cookie = alignment.max(u64::from(cxx_abi(self.program_.target()).word_bytes));
        let negative = crate::compat::cpp_try!(self.integer(word, 0u64.wrapping_sub(cookie)));
        let raw = crate::compat::cpp_try!(self.index(i8, 0, object, &negative)).value;
        let mut header: Place = crate::compat::zeroed::zeroed();
        header.storage = raw;
        let count = crate::compat::cpp_try!(self.load(word, &header));
        let mut remaining: Place = crate::compat::zeroed::zeroed();
        remaining.storage = Value::slot(crate::compat::cpp_try!(
            self.generated_slot(SlotKind::DestructorProgress, word)
        ));
        crate::compat::cpp_try!(self.store(word, &count, &remaining));
        let test = crate::compat::cpp_try!(self.new_block(BlockKind::ArrayDeleteNonnull));
        let next = crate::compat::cpp_try!(self.new_block(BlockKind::ArrayDeleteNonnull));
        let destroyed = crate::compat::cpp_try!(self.new_block(BlockKind::ArrayDeleteEnd));
        crate::compat::cpp_try!(self.jump(test));
        crate::compat::cpp_try!(self.place(test));
        let left = crate::compat::cpp_try!(self.load(word, &remaining));
        let zero = crate::compat::cpp_try!(self.integer(word, 0));
        let condition =
            crate::compat::cpp_try!(self.compare(ComparePredicate::Ne, word, &left, &zero));
        crate::compat::cpp_try!(self.branch(&condition, next, destroyed));
        crate::compat::cpp_try!(self.place(next));
        let one = crate::compat::cpp_try!(self.integer(word, 1));
        let index = crate::compat::cpp_try!(self.binary(BinaryOp::Sub, word, &left, &one, 0));
        crate::compat::cpp_try!(self.store(word, &index, &remaining));
        let size = crate::compat::cpp_try!(self.integer(word, bytes));
        let offset = crate::compat::cpp_try!(self.binary(BinaryOp::Mul, word, &index, &size, 0));
        let element = crate::compat::cpp_try!(self.index(i8, 0, object, &offset)).value;
        crate::compat::cpp_try!(self.call_destructor_directly(destructor, element));
        crate::compat::cpp_try!(self.jump(test));
        crate::compat::cpp_try!(self.place(destroyed));
        let free = crate::compat::cpp_try!(self.new_block(BlockKind::DeleteNonnull));
        let done = crate::compat::cpp_try!(self.new_block(BlockKind::DeleteEnd));
        let condition = crate::compat::cpp_try!(self.flag_set(flags, 1));
        crate::compat::cpp_try!(self.branch(&condition, free, done));
        crate::compat::cpp_try!(self.place(free));
        let size = crate::compat::cpp_try!(self.integer(word, bytes));
        let elements = crate::compat::cpp_try!(self.binary(BinaryOp::Mul, word, &count, &size, 0));
        let extra = crate::compat::cpp_try!(self.integer(word, cookie));
        let total = crate::compat::cpp_try!(self.binary(BinaryOp::Add, word, &elements, &extra, 0));
        let Ok(deallocator) = self.lowering_.analyzer().array_deallocation(cls) else {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                0,
                c"no usual operator delete[] for a virtual destructor",
            ))
            .into());
        };
        crate::compat::cpp_try!(self.free_storage(deallocator, raw, &total, 0, 0, alignment));
        crate::compat::cpp_try!(self.jump(done));
        crate::compat::cpp_try!(self.place(done));
        self.return_pointer(object)
    }

    pub fn flag_set(&self, flags: &RValue, bit: u64) -> Result<RValue, EmissionFailure> {
        let ty = flags.r#type;
        let mask = crate::compat::cpp_try!(self.integer(ty, bit));
        let value = crate::compat::cpp_try!(self.binary(BinaryOp::And, ty, flags, &mask, 0));
        let zero = crate::compat::cpp_try!(self.integer(ty, 0));
        self.compare(ComparePredicate::Ne, ty, &value, &zero)
    }

    fn call_destructor_directly(
        &self,
        destructor: &'u FunctionEntity,
        object: Value,
    ) -> Result<(), EmissionFailure> {
        let base = self.arguments_.len();
        crate::compat::cpp_try!(self.arguments_.push(object));
        crate::compat::cpp_try!(self.lowering_.demand(destructor, EntryVariant::Complete));
        let callee = Value::symbol(crate::compat::cpp_try!(
            self.lowering_
                .entry_symbol(destructor, EntryVariant::Complete)
        ));
        crate::compat::cpp_try!(self.emit_call(
            IrType::scalar(IrKind::Void),
            callee,
            base,
            super::lowir_instruction_h::kNoId,
            false,
            false,
        ));
        Ok(())
    }

    fn return_pointer(&self, value: Value) -> Result<(), EmissionFailure> {
        let mut inst = make_instruction(Opcode::Return, self.program_.pointer_type());
        inst.ops[0] = value;
        self.terminate(&inst)
    }
}
