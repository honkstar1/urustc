//! `throw` and `catch` for Microsoft's C++ runtime.
//!
//! `throw e` makes the object in a slot of the frame and calls
//! `_CxxThrowException(object, ThrowInfo)`; `throw;` passes two null pointers.
//!
//! A `try` keeps the blocks of the Itanium lowering, but a handler is entered
//! by `__urc_eh_catch(descriptor, adjectives, slot)`, and every way out of it
//! passes `__urc_eh_leave()`. `eh_handlers` makes functions of the handlers
//! from these two calls.

use super::ast_expressions_h::Expr;
use super::ast_statements_h::{Handler, TryStmt};
use super::entity_records_h::VariableEntity;
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::{Cleanup, EhContext, FunctionLowering, Local, Place, RValue};
use super::function_records_h::FunctionEntity;
use super::lowir_instruction_h::{Value, kNoId};
use super::lowir_local_kinds_h::BlockKind;
use super::lowir_types_h::{ComparePredicate, Opcode, Type, TypeKind};
use super::program_lowering_h::LoweringError;
use super::semantic_types_h::Type as SemanticType;
use crate::compat::node::{Must as _, Node};
use std::ffi::CStr;

pub(super) const CATCH: &[u8] = b"__urc_eh_catch";
pub(super) const LEAVE: &[u8] = b"__urc_eh_leave";

// Of a handler's type.
const CONST: u32 = 1;
const VOLATILE: u32 = 2;
const REFERENCE: u32 = 8;
const ELLIPSIS: u32 = 0x40;

impl<'u> FunctionLowering<'_, '_, 'u> {
    pub(crate) fn microsoft_exceptions(&self) -> bool {
        super::target_model_h::is_msvc(self.program_.target())
    }

    fn ms_refused<T>(&self, location: u32, message: &'static CStr) -> Result<T, EmissionFailure> {
        Err(LoweringError::new(location, message)?.into())
    }

    /// A call of `name`, whose parameters are pointers (`p`) and ints (`i`).
    fn ms_eh_call(
        &self,
        name: &[u8],
        parameters: &[u8],
        arguments: &[Value],
    ) -> Result<Value, EmissionFailure> {
        let callee = self.lowering_.ms_runtime(name, parameters)?;
        Ok(Value::temp(self.builder_.call(
            self.program_.pointer_type(),
            Value::symbol(callee),
            arguments,
            kNoId,
            0,
            0,
        )?))
    }

    /// The handler is over: what follows belongs to the function again.
    pub(crate) fn ms_leave_handler(&self) -> Result<(), EmissionFailure> {
        self.ms_eh_call(LEAVE, b"", &[])?;
        Ok(())
    }

    /// `throw;`, and `throw object` once `object` is made.
    pub(crate) fn ms_throw_call(
        &self,
        object: Option<(Value, &'u SemanticType)>,
        statement: bool,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        let pointer = self.program_.pointer_type();
        let nested = !statement && self.full_expression_.get();
        let callee = Value::symbol(
            self.lowering_
                .ms_runtime(super::target_model_h::windows_runtime::THROW, b"pp")?,
        );
        if nested {
            self.begin_call(true)?;
        }
        let base = self.arguments_.len();
        match object {
            Some((object, ty)) => {
                let information = self.lowering_.ms_throw_information(ty, location)?;
                self.arguments_.push(object)?;
                let address = self.address_of_symbol(information)?;
                self.arguments_.push(address)?;
            }
            None => {
                for _ in 0..2 {
                    let zero = self.integer(pointer, 0)?;
                    self.arguments_.push(zero.value)?;
                }
            }
        }
        self.emit_call(pointer, callee, base, kNoId, true, false)?;
        if nested {
            self.end_call(true);
        }
        if !statement {
            self.nested_throw_exit()?;
        }
        Ok(())
    }

    /// The value of a call of `std::__GetExceptionInfo`, which the library
    /// declares and no one defines: what `throw` of the argument tells the
    /// runtime. The argument is not evaluated.
    pub(crate) fn ms_exception_information(
        &self,
        function: &'u FunctionEntity,
        location: u32,
    ) -> Result<Option<RValue>, EmissionFailure> {
        let named = function.base.name.borrow();
        if !named.is_some_and(|name| name.spelling_bytes() == b"__GetExceptionInfo")
            || !self.lowering_.analyzer().in_std(&function.base)
        {
            return Ok(None);
        }
        let signature = function.base.r#type.get().must().canonical_type();
        let Some(&thrown) = signature.param_list().first() else {
            return Ok(None);
        };
        let information = self.lowering_.ms_throw_information(thrown, location)?;
        Ok(Some(RValue {
            value: self.address_of_symbol(information)?,
            r#type: self.program_.pointer_type(),
        }))
    }

    /// The object lives in the frame of the `throw`, which stays below the
    /// handler until that is done with it.
    pub(crate) fn ms_throw(
        &self,
        operand: Node<'u, Expr>,
        ty: &'u SemanticType,
        statement: bool,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        let storage = self.lowering_.storage_type(ty)?;
        let mut place: Place = crate::compat::zeroed::zeroed();
        place.storage = Value::slot(self.new_slot(0, storage)?);
        let object = self.address_of(&place)?;
        self.exception_object(operand, ty, object, statement, location)?;
        if statement && !self.full_expression_.get() {
            self.open_region(false, false)?;
        }
        self.ms_throw_call(Some((object, ty)), statement, location)
    }

    /// The handlers of `statement`, each after its test.
    pub(crate) fn ms_handlers(
        &self,
        statement: Option<Node<'u, TryStmt>>,
        attempt: &EhContext<'u>,
    ) -> Result<(), EmissionFailure> {
        let Some(stmt) = statement else {
            return self.ms_refused(
                0,
                c"unsupported for x86_64-pc-windows-msvc: exceptions in coroutines",
            );
        };
        for written in stmt.get().handlers.iter() {
            self.ms_handler(stmt, written, attempt)?;
        }
        Ok(())
    }

    fn ms_handler(
        &self,
        stmt: Node<'u, TryStmt>,
        written: &'u Handler,
        attempt: &EhContext<'u>,
    ) -> Result<(), EmissionFailure> {
        let pointer = self.program_.pointer_type();
        let i32 = Type::scalar(TypeKind::I32);
        let declaration = &written.exception;
        let location = written.body.get().must().base_.location;
        let declared = if declaration.ellipsis {
            None
        } else {
            declaration.r#type.get()
        };
        let variable = declaration
            .declared
            .get()
            .and_then(|binding| binding.entity.handle())
            .map(|entity| entity.cast::<VariableEntity>());
        let mut descriptor = Value::none();
        let mut adjectives = ELLIPSIS;
        let mut storage = pointer;
        if let Some(ty) = declared {
            let reference = ty.is_reference();
            let caught = if reference {
                ty.element_type().must()
            } else {
                ty
            };
            adjectives = if reference { REFERENCE } else { 0 };
            // A pointer's qualifiers of what it points to are the handler's.
            let mut caught = caught.unqualified_type();
            if let Some(pointee) = caught.pointee() {
                let cv = pointee.cv;
                adjectives |= if cv & super::semantic_types_h::kConst != 0 {
                    CONST
                } else {
                    0
                };
                adjectives |= if cv & super::semantic_types_h::kVolatile != 0 {
                    VOLATILE
                } else {
                    0
                };
                caught = self
                    .lowering_
                    .unit_graph()
                    .types
                    .pointer(pointee.unqualified_type())?;
            }
            descriptor = Value::symbol(self.lowering_.ms_type_descriptor(caught)?);
            if !reference {
                storage = self.lowering_.storage_type(ty)?;
            }
        }
        // The runtime copies the object into the variable's slot, or stores
        // its address there, before the handler starts.
        let slot = match (declared, variable) {
            (Some(_), Some(variable)) => {
                let name = match variable.base.name.borrow() {
                    Some(ident) => self.lowering_.intern_bytes(ident.spelling_bytes())?,
                    None => 0,
                };
                Some(self.new_slot(name, storage)?)
            }
            _ => None,
        };
        let address = match slot {
            Some(slot) => {
                let mut place: Place = crate::compat::zeroed::zeroed();
                place.storage = Value::slot(slot);
                self.address_of(&place)?
            }
            None => self.integer(pointer, 0)?.value,
        };
        let descriptor = if descriptor.kind == Value::none().kind {
            self.integer(pointer, 0)?.value
        } else {
            descriptor
        };
        let adjectives = self.integer(i32, u64::from(adjectives))?.value;
        let found = RValue {
            value: self.ms_eh_call(CATCH, b"pip", &[descriptor, adjectives, address])?,
            r#type: pointer,
        };
        let null = self.integer(pointer, 0)?;
        let test = self.compare(ComparePredicate::Ne, pointer, &found, &null)?;
        let body = self.new_block(BlockKind::CatchBody)?;
        let next = self.new_block(BlockKind::CatchNext)?;
        self.branch(&test, body, next)?;
        self.place(body)?;

        self.eh_stack_count_
            .set(self.eh_stack_count_.get().wrapping_add(1));
        let context = EhContext {
            is_try: false,
            catch_unwind_throws: false,
            floor: self.cleanups_.len(),
            statement: Some(stmt),
            dispatch: attempt.dispatch,
            entry: attempt.entry,
            end: attempt.end,
            chain: [0, 0],
            landing: kNoId,
            stack: self.eh_stack_count_.get(),
            chain_stack: 0,
            lexical: 0,
            lexical_stack: 0,
            chain_first: 0,
            chain_count: 0,
            unwinds: false,
            end_throws: false,
            return_exit: 0,
            key: std::ptr::from_ref(written).cast(),
        };
        self.save_chain_memos()?;
        self.eh_contexts_.push(context)?;
        let depth = self.cleanups_.len();
        if let (Some(ty), Some(variable), Some(slot)) = (declared, variable, slot) {
            self.ms_catch_variable(variable, ty, slot)?;
        }
        self.compound(written.body.get().must())?;
        self.leave_scope(depth)?;
        // A handler of a constructor's or destructor's function-try-block
        // ends by rethrowing.
        if !self.terminated_.get()
            && self.rethrow_handlers_.get()
            && self
                .function()
                .must()
                .body
                .borrow()
                .must()
                .try_block
                .get()
                .is_some_and(|try_block| std::ptr::eq(stmt.as_ptr(), try_block.as_ptr()))
        {
            self.throw_statement(None, location)?;
        }
        if !self.terminated_.get() {
            self.ms_leave_handler()?;
            self.jump(attempt.end)?;
        }
        self.eh_contexts_.pop();
        self.restore_chain_memos();
        self.place(next)
    }

    fn ms_catch_variable(
        &self,
        variable: crate::compat::derived::GraphRef<'u, VariableEntity>,
        ty: &'u SemanticType,
        slot: u32,
    ) -> Result<(), EmissionFailure> {
        let mut local = Local {
            slot,
            reference: ty.is_reference(),
            captured: false,
            address: crate::compat::zeroed::zeroed(),
            depth: 0,
        };
        self.local_index_
            .set(variable.as_ptr().cast(), self.locals_.len() as u32)?;
        if !ty.is_reference() && Self::needs_destruction(ty) {
            let mut cleanup: Cleanup<'u> = crate::compat::zeroed::zeroed();
            cleanup.storage = Value::slot(slot);
            cleanup.r#type = Some(ty);
            cleanup.variable = Some(variable.upcast());
            cleanup.unwind = kNoId;
            cleanup.shared_return = kNoId;
            cleanup.conditional = kNoId;
            cleanup.temporary = false;
            self.cleanups_.push(cleanup)?;
        }
        local.depth = self.cleanups_.len();
        self.locals_.push(local)?;
        Ok(())
    }

    /// Where an exception of no handler goes: on into the enclosing scope, as
    /// one thrown there would.
    pub(crate) fn ms_unmatched(&self) -> Result<(), EmissionFailure> {
        let count = self.cleanups_.len();
        if !self.eh_contexts_.is_empty() {
            let entry = self.region_landing(count)?;
            return self.jump(entry);
        }
        if count != 0 {
            let entry = self.unwind_entry(count)?;
            return self.jump(entry);
        }
        self.emit_resume(false)
    }

    pub(crate) fn ms_resume(&self) -> Result<(), EmissionFailure> {
        self.terminate(&super::lowir_builder_cpp::make_instruction(
            Opcode::Resume,
            Type::scalar(TypeKind::Void),
        ))
    }
}
