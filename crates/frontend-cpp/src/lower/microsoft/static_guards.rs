//! Microsoft's guards of local statics: an `int` with the epoch of the
//! initialization, and for a `thread_local` a bit of a thread-local word that
//! the function's variables share.

use super::entity_records_h::VariableEntity;
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::{FunctionLowering, Place};
use super::ir_symbol_model_h::{GSM_THREAD_LOCAL, LLM_C, SBM_STRONG};
use super::lowir_instruction_h::{BlockId, Constant, Literal, Value};
use super::lowir_local_kinds_h::BlockKind;
use super::lowir_program_h::{Global, SymbolKind};
use super::lowir_types_h::{BinaryOp, ComparePredicate, GlobalInit, Type, TypeKind, ValueKind};
use super::microsoft_mangling_cpp::special::MsSpecialName;
use super::program_lowering_h::{GuardCall, ProgramLowering, UnitLowering};
use super::symbol_lowering_cpp::SymbolFailure;
use super::target_model_h::is_msvc;
use crate::compat::byte_string::ByteString;

/// The runtime's functions by `GuardCall`. None of them returns a value.
pub(super) const MS_GUARD_CALLS: [&[u8]; 3] = super::target_model_h::windows_runtime::GUARD_CALLS;

impl ProgramLowering<'_> {
    /// The runtime's `__declspec(thread) int _Init_thread_epoch`.
    pub fn init_thread_epoch(&self) -> Result<u32, SymbolFailure> {
        let symbol = crate::compat::cpp_try!(self.external_symbol(
            super::target_model_h::windows_runtime::GUARD_EPOCH,
            b"__cppgm_runtime_init_thread_epoch",
        ));
        if self.program_.symbol(symbol as usize).kind != SymbolKind::Unresolved {
            return Ok(symbol);
        }
        let global = Global {
            typed: true,
            r#type: Type::scalar(TypeKind::I32),
            init: GlobalInit::None,
            constant: Constant {
                kind: ValueKind::None,
                float_kind: TypeKind::Void,
                bits: Literal { low: 0, high: 0 },
            },
            address: 0,
            addend: 0,
            first_item: 0,
            item_count: 0,
        };
        crate::compat::cpp_try!(self.program_.declare_global(
            symbol,
            SymbolKind::GlobalDeclaration,
            &global,
        ));
        self.program_.set_symbol_linkage(symbol as usize, LLM_C);
        self.program_
            .set_symbol_binding(symbol as usize, SBM_STRONG);
        self.program_
            .set_symbol_storage(symbol as usize, GSM_THREAD_LOCAL);
        let object = crate::compat::cpp_try!(
            self.intern_bytes(super::target_model_h::windows_runtime::GUARD_EPOCH)
        );
        self.program_.set_symbol_object(symbol as usize, object);
        Ok(symbol)
    }
}

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    /// Microsoft's name of a named local static, or of its guard.
    pub(super) fn ms_local_static_name(
        &self,
        variable: &'u VariableEntity,
        guard: bool,
    ) -> Result<Option<ByteString>, SymbolFailure> {
        if !is_msvc(self.program_.target()) || variable.base.name.is_null() {
            return Ok(None);
        }
        Ok(Some(if !guard {
            self.ms_variable_object(variable, variable.base.owner.get())?
        } else if variable.is_thread_local().get() {
            self.ms_special_name(MsSpecialName::ThreadLocalGuard(variable))?
        } else {
            self.ms_special_name(MsSpecialName::ThreadSafeGuard(variable))?
        }))
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    /// Microsoft's thread-safe static: the guard is an `int` which is above
    /// the thread's `_Init_thread_epoch` until the thread has seen the object
    /// made. `_Init_thread_header` leaves -1 in it for the one that makes it.
    pub(super) fn begin_thread_safe_static(
        &self,
        guard: u32,
        ready: BlockId,
        initialize: BlockId,
    ) -> Result<(), EmissionFailure> {
        let i32 = Type::scalar(TypeKind::I32);
        let mut flag: Place = crate::compat::zeroed::zeroed();
        flag.storage = Value::symbol(guard);
        let mut epoch: Place = crate::compat::zeroed::zeroed();
        epoch.storage = Value::symbol(crate::compat::cpp_try!(self.lowering_.init_thread_epoch()));
        let acquire = crate::compat::cpp_try!(self.new_block(BlockKind::LocalStaticCtorRun));
        let seen = crate::compat::cpp_try!(self.load(i32, &flag));
        let newest = crate::compat::cpp_try!(self.load(i32, &epoch));
        let test = crate::compat::cpp_try!(self.compare(ComparePredicate::Gt, i32, &seen, &newest));
        crate::compat::cpp_try!(self.branch(&test, acquire, ready));
        crate::compat::cpp_try!(self.place(acquire));
        crate::compat::cpp_try!(self.guard_call(GuardCall::Acquire, guard));
        let owner = crate::compat::cpp_try!(self.integer(i32, u64::MAX as _));
        let taken = crate::compat::cpp_try!(self.load(i32, &flag));
        let test = crate::compat::cpp_try!(self.compare(ComparePredicate::Eq, i32, &taken, &owner));
        crate::compat::cpp_try!(self.branch(&test, initialize, ready));
        crate::compat::cpp_try!(self.place(initialize));
        Ok(())
    }

    /// Goes on in `initialize`, with the variable's bit of `flag` set, if
    /// this thread has not; else to `ready`.
    pub fn ms_begin_thread_static(
        &self,
        variable: &'u VariableEntity,
        flag: &Place,
        ready: BlockId,
        initialize: BlockId,
    ) -> Result<(), EmissionFailure> {
        let i32 = Type::scalar(TypeKind::I32);
        let mask = u64::from(self.lowering_.ms_thread_guard_mask(variable));
        let mask = crate::compat::cpp_try!(self.integer(i32, mask));
        let zero = crate::compat::cpp_try!(self.integer(i32, 0));
        let word = crate::compat::cpp_try!(self.load(i32, flag));
        let seen = crate::compat::cpp_try!(self.binary(BinaryOp::And, i32, &word, &mask, 0));
        let test = crate::compat::cpp_try!(self.compare(ComparePredicate::Ne, i32, &seen, &zero));
        crate::compat::cpp_try!(self.branch(&test, ready, initialize));
        crate::compat::cpp_try!(self.place(initialize));
        let word = crate::compat::cpp_try!(self.load(i32, flag));
        let set = crate::compat::cpp_try!(self.binary(BinaryOp::Or, i32, &word, &mask, 0));
        crate::compat::cpp_try!(self.store(i32, &set, flag));
        Ok(())
    }
}
