use super::ir_symbol_model_h as ir;
use super::lowir_instruction_h::{InstId, kNoId};
use super::lowir_program_h::{FunctionBody, Program, Signature};
use super::lowir_types_h::{Opcode, Type, TypeKind, ValueKind};
use super::target_model_h as target_model;
use crate::compat::{BadAlloc, ordered_map::OrderedMap};
use std::ffi::CStr;
pub fn valid_object_classes(r#type: Type, classes: u8, target: target_model::Target) -> bool {
    use ir::*;
    if classes == 0 {
        return true;
    }
    let bytes = object_vector_bytes(classes);
    if bytes != 0 {
        return matches!(
            target,
            target_model::Target::Linux
                | target_model::Target::MacOS
                | target_model::Target::Windows
                | target_model::Target::WindowsMsvc
        ) && r#type.is_object()
            && r#type.bytes() == u64::from(bytes)
            && r#type.align_log2() == if bytes == 32 { 5 } else { 6 };
    }
    if r#type.kind() == TypeKind::I128 {
        return classes == (OC_STATED.0 | EB_INTEGER.0 | (EB_INTEGER.0 << 2));
    }
    if r#type.kind() == TypeKind::V128 {
        return classes == (OC_STATED.0 | EB_SSE.0 | (EB_SSEUP.0 << 2));
    }
    if !r#type.is_object() || classes & OC_STATED.0 == 0 {
        return false;
    }
    if classes == (OC_STATED.0 | OC_MEMORY.0) {
        return true;
    }
    if classes == (OC_STATED.0 | OC_X87.0) {
        return r#type.bytes() == 16;
    }
    if classes == (OC_STATED.0 | OC_COMPLEX_X87.0) {
        return r#type.bytes() == 32;
    }
    let first = eightbyte_class(classes, 0);
    let second = eightbyte_class(classes, 1);
    classes & !(OC_STATED.0 | 15) == 0
        && r#type.bytes() <= 16
        && first != EB_SSEUP
        && (second != EB_SSEUP || first == EB_SSE)
        && (r#type.bytes() == 0 || r#type.bytes() > 8 || second == EB_NONE)
}
pub fn valid_aggregate_shape(r#type: Type, shape: ir::AggregateShape) -> bool {
    if shape.element.0 as u32 >= ir::kAggregateElementCount || shape.reserved != 0 {
        return false;
    }
    if shape.element == ir::AggregateElement::None {
        return shape.count == 0;
    }
    r#type.is_object() && ((shape.element > ir::AggregateElement::Mixed) == (shape.count != 0))
}
pub fn valid_parameter_shape(
    r#type: Type,
    shape: ir::AggregateShape,
    target: target_model::Target,
) -> bool {
    valid_aggregate_shape(r#type, shape)
        || (target_model::is_aarch64(target)
            && r#type.kind() == TypeKind::I128
            && shape.element == ir::AggregateElement::Mixed
            && shape.count == 0
            && shape.reserved == 0)
        // Two words of a target where one has 32 bits, each passed as one.
        || (target_model::is_wasm(target)
            && target_model::describe(target).layout.pointer_bytes == 4
            && r#type.kind() == TypeKind::I64
            && shape.element == ir::AggregateElement::U32
            && shape.count == 2
            && shape.reserved == 0)
}
pub fn valid_this_return(program: &Program, signature: &Signature) -> bool {
    !signature.boundary.this_return
        || (target_model::cxx_abi(program.target).structor_returns_this
            && signature.result.is_void()
            && signature.parameter_count != 0
            && program.parameters[signature.first_parameter as usize].r#type
                == program.pointer_type()
            && program.parameters[signature.first_parameter as usize]
                .metadata
                .pass
                != ir::PPM_INDIRECT_RESULT)
}
/// What is wrong with the signature of a function that passes its arguments
/// as C does on 64-bit Windows, if it is one: a register holds a scalar or
/// an object of its size there, and everything else has an address. Only a
/// result is a vector, and an `i128` result is an object of a vector's class.
pub fn win64_problem(program: &Program, signature: &Signature) -> Option<&'static CStr> {
    if signature.boundary.convention != ir::CCV_WIN64 {
        return None;
    }
    if target_model::describe(program.target).architecture != target_model::Architecture::X86_64 {
        return Some(c"the win64 convention requires an x86-64 target");
    }
    // Microsoft's target passes and returns `__int128` its own way.
    let msvc = target_model::is_msvc(program.target);
    let fits = |t: Type| match t.kind() {
        TypeKind::I128 if msvc => true,
        TypeKind::Obj => matches!(t.bytes(), 1 | 2 | 4 | 8),
        kind => !matches!(
            kind,
            TypeKind::I128 | TypeKind::F80 | TypeKind::V128 | TypeKind::V256
        ),
    };
    if !program
        .parameter_list(signature)
        .iter()
        .all(|p| fits(p.r#type))
    {
        return Some(c"a win64 parameter has one, two, four or eight bytes");
    }
    let wide = signature.result.kind() == TypeKind::I128 && !msvc;
    if wide || signature.result.kind() == TypeKind::F80 {
        return Some(c"a win64 result is neither i128 nor f80");
    }
    None
}
pub fn validate_argument_facts(
    program: &Program,
    body: &FunctionBody,
    instruction: &mut InstId,
) -> Result<Option<&'static CStr>, BadAlloc> {
    let mut seen = OrderedMap::<(InstId, u32), u8>::new();
    let mut previous = 0;
    for fact in &body.argument_facts {
        *instruction = fact.call;
        if fact.call as usize >= body.instructions.len() || fact.call < previous {
            return Ok(Some(c"invalid or unordered argument fact instruction"));
        }
        previous = fact.call;
        let call = &body.instructions[fact.call as usize];
        if (call.op != Opcode::Call && call.op != Opcode::VaArg)
            || (if call.op == Opcode::Call {
                fact.argument >= call.extra_count
            } else {
                fact.argument != 0
            })
        {
            return Ok(Some(
                c"argument fact does not name a call argument or va_arg result",
            ));
        }
        if fact.r#type() != TypeKind::Void {
            if fact.r#type() >= TypeKind::Obj {
                return Ok(Some(c"argument_type requires a scalar value type"));
            }
            let signature = program.call_signature(call);
            if call.op != Opcode::Call
                || signature.is_none_or(|signature| {
                    signature.boundary.arity != ir::CAM_VARIADIC
                        || fact.argument < signature.parameter_count
                })
            {
                return Ok(Some(
                    c"argument_type requires an unnamed variadic call argument",
                ));
            }
            let value = body.operands[call.extra_first.wrapping_add(fact.argument) as usize];
            let passed = if fact.r#type() == TypeKind::Ptr {
                body.pointer_type()
            } else {
                Type::scalar(fact.r#type())
            };
            if value.is(ValueKind::Temp) || value.is(ValueKind::Slot) {
                let actual = if value.is(ValueKind::Temp) {
                    body.temps[value.index as usize].r#type
                } else {
                    body.slots[value.index as usize].r#type
                };
                if actual != passed && !(actual.is_integer() && passed.is_integer()) {
                    return Ok(Some(
                        c"argument_type does not match its value representation",
                    ));
                }
            } else if (value.is(ValueKind::Float)
                && (!passed.is_float() || value.float_kind != passed.kind()))
                || (value.is(ValueKind::Symbol) && !passed.is_pointer())
                || (value.is(ValueKind::Integer) && !(passed.is_integer() || passed.is_pointer()))
            {
                return Ok(Some(
                    c"argument_type does not match its literal representation",
                ));
            }
        }
        if fact.classes != 0 {
            let mut r#type = call.r#type;
            if call.op == Opcode::Call {
                let signature = program.call_signature(call);
                let value = body.operands[call.extra_first.wrapping_add(fact.argument) as usize];
                if signature.is_none_or(|signature| {
                    signature.boundary.arity != ir::CAM_VARIADIC
                        || fact.argument < signature.parameter_count
                }) || (!value.is(ValueKind::Temp) && !value.is(ValueKind::Slot))
                {
                    return Ok(Some(
                        c"argument classes require an unnamed variadic argument's value",
                    ));
                }
                r#type = if value.is(ValueKind::Temp) {
                    body.temps[value.index as usize].r#type
                } else {
                    body.slots[value.index as usize].r#type
                };
            }
            if !valid_object_classes(r#type, fact.classes, program.target) {
                return Ok(Some(c"invalid argument or va_arg classes"));
            }
        }
        let shape = fact.shape();
        if shape.element != ir::AggregateElement::None {
            let mut r#type = call.r#type;
            if call.op == Opcode::Call {
                let signature = program.call_signature(call);
                if signature.is_none_or(|signature| {
                    signature.boundary.arity != ir::CAM_VARIADIC
                        || fact.argument < signature.parameter_count
                }) {
                    return Ok(Some(
                        c"argument_shape requires an unnamed variadic argument",
                    ));
                }
                let value = body.operands[call.extra_first.wrapping_add(fact.argument) as usize];
                if !value.is(ValueKind::Temp) && !value.is(ValueKind::Slot) {
                    return Ok(Some(c"argument_shape requires an aggregate operand"));
                }
                r#type = if value.is(ValueKind::Temp) {
                    body.temps[value.index as usize].r#type
                } else {
                    body.slots[value.index as usize].r#type
                };
            }
            if !valid_aggregate_shape(r#type, shape) {
                return Ok(Some(c"invalid aggregate argument or va_arg shape"));
            }
        }
        let fields = if fact.classes != 0 { 1 } else { 0 }
            | if fact.r#type() != TypeKind::Void {
                2
            } else {
                0
            }
            | if shape.element != ir::AggregateElement::None {
                4
            } else {
                0
            };
        let key = (fact.call, fact.argument);
        let prior = seen.subscript_default(key)?;
        if fields == 0 || *prior & fields != 0 {
            return Ok(Some(c"empty or duplicate argument fact"));
        }
        *prior |= fields;
    }
    *instruction = kNoId;
    Ok(None)
}
