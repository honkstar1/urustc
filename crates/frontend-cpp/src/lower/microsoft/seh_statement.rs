//! `__try` statements (Microsoft) are lowered as blocks of the function,
//! which `seh_outlining` afterwards moves into functions of their own.
use super::ast_statements_h::SehTryStmt;
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::{ConversionContext, FunctionLowering, LexicalScope};
use super::lowir_instruction_h::{BlockId, Value, kNoId};
use super::lowir_local_kinds_h::BlockKind;
use super::lowir_types_h::{Type as IrType, TypeKind as IrKind};
use super::program_lowering_h::LoweringError;
use super::seh_outlining_cpp::SehRegion;
use crate::compat::node::{Must as _, Node};

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    fn seh_error(
        &self,
        location: u32,
        message: &'static std::ffi::CStr,
    ) -> Result<(), EmissionFailure> {
        Err(crate::compat::cpp_try!(LoweringError::new(location, message)).into())
    }

    /// The region starts with a block that branches to the body and to what
    /// `__except` or `__finally` introduces; `seh_outlining` replaces that
    /// branch with the call of the routine that runs both.
    pub(super) fn seh_statement(&self, stmt: Node<'u, SehTryStmt>) -> Result<(), EmissionFailure> {
        let location = stmt.base_.location;
        let _lexical = crate::compat::cpp_try!(LexicalScope::new(self, true));
        let body = crate::compat::cpp_try!(self.new_block(BlockKind::IfThen));
        let second = crate::compat::cpp_try!(self.new_block(BlockKind::IfElse));
        let depth = self.cleanups_.len();
        let enter = crate::compat::cpp_try!(self.integer(IrType::scalar(IrKind::I1), 1));
        crate::compat::cpp_try!(self.branch(&enter, body, second));
        let guard = self.builder_.insertion_block();
        let Some(other) = stmt.get().handler.get() else {
            return self.seh_error(location, c"__try without __except or __finally");
        };
        let filter = stmt.get().filter.expression.get();
        let end = crate::compat::cpp_try!(self.new_block(BlockKind::IfEnd));
        let handler = match filter {
            Some(_) => crate::compat::cpp_try!(self.new_block(BlockKind::IfThen)),
            None => kNoId,
        };
        let outer_objects = (0..depth).any(|at| !self.cleanups_.at(at).result);
        crate::compat::cpp_try!(self.place(body));
        self.ms_function_
            .seh_active_
            .borrow_mut()
            .push((depth, end));
        let lowered = self.substatement(stmt.get().body.get().must());
        self.ms_function_.seh_active_.borrow_mut().pop();
        crate::compat::cpp_try!(lowered);
        crate::compat::cpp_try!(self.seh_go_on(end));
        crate::compat::cpp_try!(self.place(second));
        if let Some(filter) = filter {
            let _lexical = crate::compat::cpp_try!(LexicalScope::new(self, true));
            crate::compat::cpp_try!(self.seh_filter(filter));
            crate::compat::cpp_try!(self.jump(handler));
            crate::compat::cpp_try!(self.place(handler));
            crate::compat::cpp_try!(self.substatement(other));
        } else {
            crate::compat::cpp_try!(self.substatement(other));
        }
        crate::compat::cpp_try!(self.seh_go_on(end));
        crate::compat::cpp_try!(self.place(end));
        self.ms_function_.seh_.borrow_mut().push(SehRegion {
            guard,
            body,
            second,
            handler,
            end,
            outer_objects,
        });
        self.leave_scope(depth)
    }

    fn seh_go_on(&self, end: BlockId) -> Result<(), EmissionFailure> {
        if !self.terminated_.get() {
            crate::compat::cpp_try!(self.jump(end));
        }
        Ok(())
    }

    /// Evaluates the filter to an `int` and passes it to the marker that
    /// `seh_outlining` makes its function return.
    fn seh_filter(
        &self,
        filter: Node<'u, super::ast_expressions_h::Expr>,
    ) -> Result<(), EmissionFailure> {
        let region =
            crate::compat::cpp_try!(self.begin_full_expression(Some(filter), false, false));
        let value = crate::compat::cpp_try!(self.rvalue(filter));
        let int = IrType::scalar(IrKind::I32);
        let from = filter
            .get()
            .facts
            .get()
            .map(|facts| facts.r#type.get().must());
        let value = crate::compat::cpp_try!(self.convert_integer(
            &value,
            from,
            int,
            ConversionContext::Argument,
            true,
            false,
        ));
        let marker = crate::compat::cpp_try!(self.lowering_.seh_filter_marker());
        crate::compat::cpp_try!(self.builder_.call(
            IrType::scalar(IrKind::Void),
            Value::symbol(marker),
            std::slice::from_ref(&value.value),
            kNoId,
            0,
            0,
        ));
        crate::compat::cpp_try!(self.end_full_expression(region));
        Ok(())
    }

    /// `__leave`.
    pub(super) fn seh_leave(&self, location: u32) -> Result<(), EmissionFailure> {
        let Some(&(depth, end)) = self.ms_function_.seh_active_.borrow().last() else {
            return self.seh_error(location, c"__leave outside a __try block");
        };
        crate::compat::cpp_try!(self.destroy_cleanups(depth, false, usize::MAX));
        self.jump(end)
    }
}
