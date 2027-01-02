//! Addresses of `dllimport` entities in constant data. Only the loader knows
//! them, so the data has zeros there, and one function of the object fills
//! them in before any other initializer runs.
use super::constant_lowering_cpp::DataItemBytes;
use super::entity_records_h::VariableEntity;
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::{FunctionLowering, FunctionLoweringScope, Place, RValue};
use super::ir_symbol_model_h::{SBM_WEAK, SymbolBindingMode};
use super::lowir_instruction_h::{SymbolId, Value, kNoId};
use super::lowir_program_h::{DataItem, Global};
use super::lowir_types_h::{DataItemKind, GlobalInit, Type, TypeKind};
use super::microsoft_state_cpp::MicrosoftProgramState;
use super::program_lowering_cpp::ProgramFailure;
use super::program_lowering_h::{EntryVariant, UnitLowering};
use crate::compat::node::Must as _;

/// The pointer at `offset` of `variable` that is to hold `import + addend`.
#[derive(Clone, Copy)]
pub(super) struct ImportedSlot {
    variable: SymbolId,
    offset: u64,
    import: SymbolId,
    addend: i64,
}

/// Says for its lifetime whether data may name imported addresses. What it
/// encloses can define other variables, with an answer of their own.
pub(super) struct ImportedScope<'s> {
    state: &'s MicrosoftProgramState,
    allowed: bool,
    named: bool,
}

impl<'s> ImportedScope<'s> {
    pub(super) fn new(state: &'s MicrosoftProgramState, allowed: bool) -> Self {
        Self {
            state,
            allowed: state.imported_allowed_.replace(allowed),
            named: state.imported_named_.replace(false),
        }
    }
}

impl Drop for ImportedScope<'_> {
    fn drop(&mut self) {
        self.state.imported_allowed_.set(self.allowed);
        self.state.imported_named_.set(self.named);
    }
}

impl<'u> UnitLowering<'_, '_, 'u> {
    /// Whether the data of `variable` may name imported addresses. Each object
    /// that has a shared variable may have other initializers for it.
    pub(super) fn takes_imported_slots(
        &self,
        variable: &'u VariableEntity,
        binding: SymbolBindingMode,
    ) -> bool {
        self.program_.abi().is_microsoft()
            && self.object_mode_.get()
            && !self.analyzer().c_source()
            && binding != SBM_WEAK
            && !variable.is_thread_local().get()
            && !variable.is_constexpr.get()
            && !variable.is_constinit().get()
            && !variable.base.r#type.get().must().is_reference()
    }

    /// Takes the imported addresses out of the data of `variable`. Gives
    /// whether it had any.
    pub(super) fn take_imported_slots(&self, variable: SymbolId, global: &mut Global) -> bool {
        if !self.ms_program_.imported_named_.get() {
            return false;
        }
        let slots = &self.ms_program_.imported_slots_;
        let known = slots.borrow().len();
        match global.init {
            GlobalInit::Address if self.imported_address(global.address) => {
                slots.borrow_mut().push(ImportedSlot {
                    variable,
                    offset: 0,
                    import: global.address,
                    addend: global.addend,
                });
                global.init = GlobalInit::Zero;
                global.address = 0;
                global.addend = 0;
            }
            GlobalInit::Data => {
                let pointer_bytes = self.program_.pointer_type().pointer_bytes() as u8;
                let first = global.first_item as usize;
                let mut offset = 0;
                for at in first..first + global.item_count as usize {
                    let item = self.program_.with_data_items_mut(|items| items[at]);
                    let size = DataItemBytes(&item, &mut 1, pointer_bytes);
                    if item.has_address() && self.imported_address(item.address) {
                        slots.borrow_mut().push(ImportedSlot {
                            variable,
                            offset,
                            import: item.address,
                            addend: item.amount,
                        });
                        self.program_.with_data_items_mut(|items| {
                            items[at] = DataItem {
                                kind: DataItemKind::Zero,
                                r#type: Type::scalar(TypeKind::Void),
                                address: 0,
                                amount: size as i64,
                                ..item
                            };
                        });
                    }
                    offset += size;
                }
            }
            _ => {}
        }
        slots.borrow().len() != known
    }

    /// Defines the function that fills the slots in, which the runtime calls
    /// before the initializers that may read them.
    pub(super) fn emit_imported_slots(&self) -> Result<(), ProgramFailure> {
        let slots = std::mem::take(&mut *self.ms_program_.imported_slots_.borrow_mut());
        if slots.is_empty() {
            return Ok(());
        }
        let function = self.internal_procedure(b"__cppgm_imports")?;
        {
            let scope = FunctionLoweringScope::new(self, function, None, EntryVariant::Complete)?;
            let body = scope.lowering();
            for slot in &slots {
                body.fill_imported_slot(slot)?;
            }
            body.finish_initializer()?;
        }
        self.release_definition(function)?;
        self.associated_pointer(b".CRT$XCC", function, kNoId)?;
        Ok(())
    }
}

impl FunctionLowering<'_, '_, '_> {
    fn fill_imported_slot(&self, slot: &ImportedSlot) -> Result<(), EmissionFailure> {
        let r#type = self.program_.pointer_type();
        let mut value = self.address_of_symbol(slot.import)?;
        if slot.addend != 0 {
            value = self.field_address(value, slot.addend as u64)?;
        }
        let mut place: Place = crate::compat::zeroed::zeroed();
        place.storage = Value::symbol(slot.variable);
        if slot.offset != 0 {
            place.storage = self.field_address(self.address_of(&place)?, slot.offset)?;
        }
        self.store(r#type, &RValue { value, r#type }, &place)
    }
}
