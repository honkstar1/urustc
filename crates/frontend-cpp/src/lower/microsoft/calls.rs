//! Microsoft's 64-bit calling convention: which parameters and results go in
//! registers, and the class parameters, which the callee destroys.

use super::entity_records_h::ClassEntity;
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::{Cleanup, FunctionLowering};
use super::function_records_h::FunctionEntity;
use super::ir_symbol_model_h::{
    OC_RESULT_ADDRESS, OC_RESULT_AFTER_THIS, OC_SSE256, OC_SSE512, PPM_BY_ADDRESS,
};
use super::lowir_instruction_h::{Value, kNoId};
use super::lowir_program_h::Parameter;
use super::program_lowering_h::UnitLowering;
use super::semantic_types_h::{Type, TypeKind};
use super::symbol_lowering_cpp::SymbolFailure;
use super::target_model_h::is_msvc;
use crate::compat::node::Must as _;

/// The class parameters that a function has to destroy, in their order.
pub(super) type OwnedParameters<'u> = Vec<(Value, &'u Type)>;

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    /// The wide vector registers of the code a call is in.
    pub(super) fn ms_caller_vector_level(&self) -> u8 {
        match self.function_.get() {
            Some(function) => self.lowering_.ms_vector_level(function),
            None => self.lowering_.ms_unit_vector_level(),
        }
    }
}

/// The class of a 256-bit or 512-bit vector result that a function whose wide
/// vector registers are those of `level` returns in one of them. clang splits
/// such a value without that register, which is not done here: the result then
/// stays in memory.
fn ms_vector_class(bytes: u64, level: u8) -> Option<u8> {
    match (bytes, level) {
        (32, 1..) => Some(OC_SSE256.0),
        (64, 2..) => Some(OC_SSE512.0),
        _ => None,
    }
}

/// How the hidden address of a result is passed: before the other arguments,
/// or after `this` for a class that a non-static member returns.
pub(super) fn ms_result_classes(member: bool) -> u8 {
    if member {
        OC_RESULT_AFTER_THIS
    } else {
        OC_RESULT_ADDRESS
    }
}

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    /// Whether an object of the class goes in a register: the copy constructor
    /// is trivial and the size that of an integer. Any other has an address.
    pub(super) fn ms_passed_directly(
        &self,
        entity: &'u ClassEntity,
    ) -> Result<bool, SymbolFailure> {
        if !self.analyzer().trivial_copy_constructor(entity)? {
            return Ok(false);
        }
        let size = crate::compat::cpp_try!(self.size_of(entity.base.r#type.get().must(), 0));
        Ok(matches!(size, 1 | 2 | 4 | 8))
    }

    pub(super) fn ms_returned_directly(
        &self,
        entity: &'u ClassEntity,
    ) -> Result<bool, SymbolFailure> {
        Ok(crate::compat::cpp_try!(self.passed_directly(entity))
            && self.analyzer().trivial_for_msvc(entity)?)
    }

    /// The wide vector registers of code that says nothing itself.
    pub(super) fn ms_unit_vector_level(&self) -> u8 {
        self.analyzer().vector_level_.get()
    }

    /// The wide vector registers of `function`'s code.
    pub(super) fn ms_vector_level(&self, function: &FunctionEntity) -> u8 {
        self.ms_unit_vector_level()
            .max(function.target_vector_level())
    }

    /// The class of a result that is a 256-bit or 512-bit vector which the
    /// MSVC targets return in a vector register; `None` for any other.
    pub(super) fn ms_wide_vector_result(
        &self,
        result: &'u Type,
        level: u8,
    ) -> Result<Option<u8>, SymbolFailure> {
        let vector = result.unqualified_type();
        if !is_msvc(self.program_.target())
            || !self.object_mode_.get()
            || vector.kind != TypeKind::Vector
        {
            return Ok(None);
        }
        let bytes = crate::compat::cpp_try!(self.size_of(vector, 0));
        let lane = crate::compat::cpp_try!(self.size_of(vector.element_type().must(), 0));
        // clang returns the other vectors in memory, as `result_classes` says.
        if !matches!(bytes, 32 | 64) || lane > 8 || vector.bound * lane != bytes {
            return Ok(None);
        }
        let stored = crate::compat::cpp_try!(self.storage_type(result));
        if !stored.is_object() || u64::from(1u32 << stored.align_log2()) != bytes {
            return Ok(None);
        }
        Ok(ms_vector_class(bytes, level))
    }

    /// Whether the target passes a value of the type, which is no class, by
    /// the address of a copy: what is wider than a general register. The
    /// backend does so for `__int128`.
    pub(super) fn ms_scalar_by_address(&self, ty: &'u Type) -> Result<bool, SymbolFailure> {
        Ok(is_msvc(self.program_.target())
            && matches!(
                ty.unqualified_type().kind,
                TypeKind::MemberPointer | TypeKind::Vector
            )
            && crate::compat::cpp_try!(self.size_of(ty, 0)) > 8)
    }

    /// Completes a parameter that is no class and not passed as its type says.
    pub(super) fn ms_scalar_parameter(
        &self,
        ty: &'u Type,
        parameter: &mut Parameter,
    ) -> Result<bool, SymbolFailure> {
        let by_address = crate::compat::cpp_try!(self.ms_scalar_by_address(ty));
        if by_address {
            parameter.r#type = self.program_.pointer_type();
            parameter.metadata.pass = PPM_BY_ADDRESS;
            parameter.metadata.object_bytes = crate::compat::cpp_try!(self.size_of(ty, 0));
        }
        Ok(by_address)
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub(super) fn callee_destroys(&self, ty: &'u Type) -> bool {
        is_msvc(self.program_.target()) && Self::needs_destruction(ty)
    }

    /// Destroys what is left when control reaches the end of the body.
    pub(super) fn leave_parameters(&self) -> Result<(), EmissionFailure> {
        if is_msvc(self.program_.target()) {
            crate::compat::cpp_try!(self.leave_scope(0));
        }
        Ok(())
    }

    /// Makes the parameters objects of the function's outermost scope. The
    /// first one is destroyed first.
    pub(super) fn own_parameters(
        &self,
        owned: &OwnedParameters<'u>,
    ) -> Result<(), EmissionFailure> {
        for &(object, ty) in owned.iter().rev() {
            let mut cleanup: Cleanup<'u> = crate::compat::zeroed::zeroed();
            cleanup.storage = object;
            cleanup.r#type = Some(ty);
            cleanup.unwind = kNoId;
            cleanup.shared_return = kNoId;
            cleanup.conditional = kNoId;
            cleanup.flag = kNoId;
            crate::compat::cpp_try!(self.cleanups_.push(cleanup));
        }
        Ok(())
    }
}
