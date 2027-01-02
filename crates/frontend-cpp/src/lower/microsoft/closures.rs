//! The default constructor closure of Microsoft's ABI: `??_F`, which a unit
//! that exports a default constructor with parameters defines beside it. It
//! takes the object alone and passes the default arguments.

use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::{ArrayBase, FunctionLowering, FunctionLoweringScope, Place};
use super::function_records_h::FunctionEntity;
use super::ir_symbol_model_h::*;
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::{SymbolId, Value};
use super::lowir_program_h::{Parameter, Signature, SymbolKind};
use super::lowir_types_h::{Opcode, Type as IrType, TypeKind as IrKind};
use super::microsoft_mangling_cpp::special::MsSpecialName;
use super::program_lowering_h::*;
use super::symbol_lowering_cpp::SymbolFailure;
use crate::compat::{node::Must as _, vector};

/// Whether `function` is a constructor that can be called without arguments
/// but has parameters.
fn closes_over_defaults(function: &FunctionEntity) -> bool {
    function.constructor.get()
        && !function.templated.get()
        && function.primary.is_null()
        && !function.deleted.get()
        && function
            .default_arguments_slice()
            .and_then(|defaults| defaults.first())
            .is_some_and(|first| !first.is_null())
}

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    /// Queues the closure of `constructor` if this unit exports both. The
    /// caller has made sure that the unit defines the constructor.
    pub(super) fn demand_default_closure(
        &self,
        constructor: &'u FunctionEntity,
    ) -> Result<(), SymbolFailure> {
        if !closes_over_defaults(constructor)
            || !constructor.defined.get()
            || !self.exported_member(constructor)
        {
            return Ok(());
        }
        let name = MsSpecialName::DefaultClosure(constructor);
        let object = crate::compat::cpp_try!(self.ms_special_name(name));
        let mut spelling = crate::compat::cpp_try!(self.function_spelling(constructor));
        crate::compat::cpp_try!(spelling.append(b"__default_closure"));
        let symbol = crate::compat::cpp_try!(self.generated_symbol(&object, &spelling, false));
        if self.program_.symbol(symbol as usize).kind != SymbolKind::Unresolved {
            return Ok(());
        }
        let first = self.program_.parameters_len();
        let this = Parameter {
            metadata: Default::default(),
            name: crate::compat::cpp_try!(self.argument_name(0)),
            r#type: self.program_.pointer_type(),
        };
        crate::compat::cpp_try!(self.program_.push_parameter(this));
        let signature = Signature {
            first_parameter: first as u32,
            parameter_count: 1,
            result: IrType::scalar(IrKind::Void),
            boundary: self.program_.c_boundary(),
        };
        let signature = crate::compat::cpp_try!(self.program_.add_signature(&signature));
        let kind = SymbolKind::FunctionDefinition;
        crate::compat::cpp_try!(self.program_.declare_function(symbol, kind, signature));
        let mut metadata = self.program_.symbol(symbol as usize).metadata;
        metadata.facts.binding = SBM_WEAK;
        metadata.facts.dll = DLL_EXPORT;
        metadata.facts.flags |= SF_OBJECT_ROOT.0;
        metadata.object = crate::compat::cpp_try!(self.intern_bytes(object.as_bytes()));
        self.program_.set_symbol_metadata(symbol as usize, metadata);
        crate::compat::cpp_try!(vector::push(
            &mut self.ms_unit_.closure_queue_.borrow_mut(),
            (constructor, symbol),
        ));
        Ok(())
    }

    pub fn emit_default_closure(
        &self,
        constructor: &'u FunctionEntity,
        symbol: SymbolId,
    ) -> Result<(), EmissionFailure> {
        {
            let body = crate::compat::cpp_try!(FunctionLoweringScope::new(
                self,
                symbol,
                None,
                EntryVariant::Complete,
            ));
            crate::compat::cpp_try!(body.lowering().lower_default_closure(constructor));
        }
        crate::compat::cpp_try!(self.release_definition(symbol));
        Ok(())
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    /// Constructs the object at the parameter as an array of one element.
    fn lower_default_closure(
        &self,
        constructor: &'u FunctionEntity,
    ) -> Result<(), EmissionFailure> {
        let cls = super::vftables_cpp::owner_class(constructor);
        let mut place: Place = crate::compat::zeroed::zeroed();
        place.storage = Value::temp(self.builder_.parameter(0));
        let object = ArrayBase {
            place,
            member: None,
        };
        let element = cls.base.r#type.get().must();
        crate::compat::cpp_try!(self.construct_elements(element, &object, 1, Some(constructor), 0));
        let mut inst = make_instruction(Opcode::Return, IrType::scalar(IrKind::Void));
        inst.ops[0] = Value::none();
        self.terminate(&inst)
    }
}
