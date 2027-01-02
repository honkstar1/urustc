//! Microsoft's convention returns the address of a result in memory, which a
//! function gets as its first parameter and LowIR passes like any other. Just
//! before selection, the returns of such a function name that parameter, so
//! that it lives where the function needs it anyway.
use super::ir_symbol_model_h::{OC_RESULT_ADDRESS, OC_RESULT_AFTER_THIS};
use super::lowir_instruction_h::*;
use super::lowir_program_h::*;
use super::lowir_types_h::*;

fn result_address(program: &Program, signature: &Signature) -> bool {
    signature.result.is_void()
        && (program.parameter_list(signature).first()).is_some_and(|parameter| {
            parameter.r#type.is_pointer()
                && matches!(
                    parameter.metadata.classes,
                    OC_RESULT_ADDRESS | OC_RESULT_AFTER_THIS
                )
        })
}

/// Names the address in each return of `body`, but for one right after a call
/// that got the same address: that call has returned it.
pub fn name_returned_addresses(program: &Program, symbol: SymbolId, body: &mut FunctionBody) {
    let function = &program.functions[program.symbols[symbol as usize].detail as usize];
    if function.signature == kNoId
        || !result_address(program, &program.signatures[function.signature as usize])
    {
        return;
    }
    let address = Value::temp(0);
    for &block in &body.layout {
        let Block { first, last, .. } = body.blocks[block as usize];
        if last == kNoId || body.instructions[last as usize].op != Opcode::Return {
            continue;
        }
        let mut prior = None;
        let mut at = first;
        while at != last {
            let inst = &body.instructions[at as usize];
            prior = Some(inst);
            at = inst.next;
        }
        let returned = prior.is_some_and(|call| {
            call.op == Opcode::Call
                && call.extra_count != 0
                && body.operands[call.extra_first as usize] == address
                && (program.call_signature(call)).is_some_and(|own| result_address(program, own))
        });
        if !returned {
            body.instructions[last as usize].ops[0] = address;
        }
    }
}
