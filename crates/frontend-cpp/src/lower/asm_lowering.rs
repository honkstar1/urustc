use super::asm_model_h::{self as model, AL_MEMORY, AO_NO_MEMORY, AO_READ};
use super::assembly_packet_h::Packet;
use super::ast_expressions_h::Expr;
use super::entity_records_h::VariableEntity;
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::Place;
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::{Literal, Value};
use super::lowir_local_model_h::SlotKind;
use super::lowir_types_h::{Opcode, Type, TypeKind, ValueKind as LowirValueKind};
use super::program_lowering_h::LoweringError;
use super::semantic_types_h::{Type as SemaType, TypeKind as SemaTypeKind, kVolatile};
use super::statement_lowering_cpp::{AsmCapture, AsmEmission};
use super::symbol_lowering_cpp::SymbolFailure;
use super::target_model_h::is_wasm;
use crate::compat::{node::Must as _, vector};

fn stack_pointer_operand(expr: &Expr) -> bool {
    expr.facts
        .get()
        .must()
        .entity
        .get_as::<VariableEntity>()
        .is_some_and(|variable| variable.c_stack_pointer().get())
}

fn references_operand(packet: &Packet, operand: u32) -> bool {
    for piece in &packet.pieces {
        if piece.operand == operand {
            return true;
        }
    }
    false
}

fn value_type(expr: &Expr) -> &SemaType {
    expr.facts.get().must().r#type.get().must()
}

/// Whether the statement emits nothing and only leaves its outputs with
/// unspecified values. An output tied to one register may be there to read
/// that register, and a memory output may hide what the memory holds.
fn only_forgets_outputs(packet: &Packet) -> bool {
    let definition = packet.definition();
    if !packet.text.as_slice().is_empty()
        || definition.memory != model::Memory::None
        || !packet.clobbers.empty()
        || packet.operands.empty()
    {
        return false;
    }
    packet.operands.as_slice().iter().all(|operand| {
        let first = operand.first_alternative as usize;
        let alternatives = &packet.alternatives.as_slice()[first..];
        operand.output != model::kNoId
            && operand.input == model::kNoId
            && operand.flags & AO_NO_MEMORY == 0
            && alternatives[..operand.alternative_count as usize]
                .iter()
                .all(|choice| choice.group_count > 1 && choice.locations & AL_MEMORY == 0)
    })
}

impl<'p, 'a, 'u, 'id> AsmEmission<'p, 'a, 'u, 'id> {
    #[inline(never)]
    pub(super) fn asm_statement(self) -> Result<(), EmissionFailure> {
        let lowering = self.lowering();
        let stmt = self.statement();
        let packet = stmt.program.get().must().packet.get().must();
        let mut expressions = Vec::new();
        for output in self.outputs() {
            vector::push(&mut expressions, output)?;
        }
        for input in self.inputs() {
            vector::push(&mut expressions, input)?;
        }
        let cleanup_base = lowering.cleanups_.len();
        let mut temporaries = false;
        let mut throwing = false;
        for &expr in &expressions {
            temporaries = temporaries || self.creates_temporaries(expr)?;
            throwing = throwing || self.may_throw(expr)?;
            {
                let stored = lowering.hidden_context_.get() || self.branch_temporaries(expr)?;
                lowering.hidden_context_.set(stored);
            }
        }
        let forced = lowering.forced_temporaries_.get();
        lowering.forced_temporaries_.set(forced || temporaries);
        let region = self.begin_full_expression(expressions.first().copied(), throwing)?;
        lowering.forced_temporaries_.set(forced);
        if region && temporaries {
            lowering.end_tracking()?;
            self.begin_tracking(&expressions)?;
        }
        let mut captures: Vec<AsmCapture<'u, 'id>> = Vec::new();
        vector::resize_default(&mut captures, expressions.len())?;
        let mut types = Vec::new();
        let mut values = Vec::new();
        vector::resize(
            &mut values,
            packet.definition().argument_count as usize,
            Value::none(),
        )?;
        for (i, &expr) in expressions.iter().enumerate() {
            let argument = packet.operands.as_slice()[i];
            let source_type = expr.unqualified_type();
            let array_address = source_type.kind() == SemaTypeKind::Array
                && argument.output == model::kNoId
                && !argument.input_storage;
            let ty = if source_type.kind() == SemaTypeKind::Function || array_address {
                lowering.program_.pointer_type()
            } else {
                self.storage_type(source_type)?
            };
            vector::push(&mut types, ty)?;
            // A repeated local register reuses the already evaluated argument.
            if argument.output == model::kNoId
                && argument.input != model::kNoId
                && values[argument.input as usize].kind != LowirValueKind::None
            {
                continue;
            }
            if stack_pointer_operand(expr.expression()) {
                if references_operand(packet, i as u32)
                    || argument.input_storage
                    || argument.output == model::kNoId
                    || argument.input == model::kNoId
                {
                    return Err(LoweringError::new(
                        expr.expression().location,
                        c"the stack-pointer register requires an unreferenced read/write operand",
                    )?
                    .into());
                }
                let mut discard: Place = crate::compat::zeroed::zeroed();
                discard.storage = Value::slot(lowering.generated_slot(SlotKind::Asm, ty)?);
                values[argument.output as usize] = lowering.address_of(&discard)?;
                values[argument.input as usize] = lowering.stack_pointer_value(ty)?.value;
                continue;
            }
            let mut destination = Value::none();
            if argument.output != model::kNoId && argument.flags & AO_NO_MEMORY != 0 {
                let capture = &mut captures[i];
                let initial =
                    self.capture_output(expr, capture, ty, argument.flags & AO_READ != 0)?;
                let mut result: Place = crate::compat::zeroed::zeroed();
                result.storage = capture.result_slot();
                values[argument.output as usize] = lowering.address_of(&result)?;
                if argument.input != model::kNoId {
                    values[argument.input as usize] = initial.value;
                }
                continue;
            }
            if argument.output != model::kNoId || argument.input_storage {
                destination = self.address(expr)?;
            }
            if argument.output != model::kNoId {
                values[argument.output as usize] = destination;
            }
            if argument.input == model::kNoId {
                continue;
            }
            let addresses = self.addresses();
            let input = argument.input as usize;
            if argument.input_storage {
                values[input] = destination;
            } else if let Some(address) = addresses.pointer_at(i) {
                if !self.constant_address(
                    address,
                    &mut values[input],
                    expr.expression().location,
                )? {
                    return Err(LoweringError::new(
                        expr.expression().location,
                        c"assembly symbol requires a link-time address",
                    )?
                    .into());
                }
                *types.last_mut().must() = lowering.program_.pointer_type();
            } else if !packet.constants.empty() && packet.constants.as_slice()[i].present {
                let bits = packet.constants.as_slice()[i].bits;
                values[input] = lowering
                    .integer_bits(
                        ty,
                        &Literal {
                            low: bits.low,
                            high: bits.high,
                        },
                    )?
                    .value;
            } else if argument.output != model::kNoId {
                let mut place: Place = crate::compat::zeroed::zeroed();
                place.storage = destination;
                place.is_volatile =
                    expr.expression().facts.get().must().r#type.get().must().cv & kVolatile != 0;
                values[input] = lowering.load(ty, &place)?.value;
            } else if array_address {
                values[input] = self.address(expr)?;
            } else {
                values[input] = self.argument(expr)?.value;
            }
        }
        // WebAssembly has no registers to leave such a value in, and says so.
        if !stmt.is_goto
            && !is_wasm(lowering.program_.target())
            && only_forgets_outputs(packet)
            && expressions
                .iter()
                .all(|&expr| value_type(expr.expression()).cv & kVolatile == 0)
        {
            // Zero is as good as any other value, and what the outputs held
            // before, such as the texts of a failed assertion, is not kept.
            for (i, &expr) in expressions.iter().enumerate() {
                let address = values[packet.operands.as_slice()[i].output as usize];
                let expr = expr.expression();
                let ty = value_type(expr).unqualified_type();
                lowering.zero_object(ty, address, expr.location)?;
            }
            self.destroy_temporaries(cleanup_base)?;
            lowering.end_full_expression(region)?;
            return Ok(());
        }
        let exits = if stmt.is_goto {
            lowering.asm_exit_arguments(
                stmt,
                packet.operands.as_slice(),
                &mut types,
                &mut values,
            )?
        } else {
            Value::none()
        };
        let mut inst = make_instruction(Opcode::Asm, Type::scalar(TypeKind::Void));
        let location = lowering.lowering_.debug_location(stmt.base_.location)?;
        inst.immediate = lowering
            .program_
            .add_assembly(&packet.input(), &types, location)
            .map_err(SymbolFailure::from)? as i64;
        let environment = lowering
            .lowering_
            .assembly_environment(stmt.assembly_environment);
        lowering
            .program_
            .set_assembly_environment(inst.immediate as u32, environment);
        inst.extra_count = values.len() as u32;
        inst.extra_first = lowering.builder_.add_operands(&values)?;
        lowering.builder_.append(inst)?;
        for capture in &captures {
            if let Some(completed) = capture.completed() {
                self.finish_output(completed)?;
            }
        }
        self.destroy_temporaries(cleanup_base)?;
        lowering.end_full_expression(region)?;
        if stmt.is_goto {
            lowering.branch_asm_exits(stmt, exits)?;
        }
        Ok(())
    }
}
