//! The order of the additions in a loop with several wide rounds.
//!
//! Each round of an unrolled loop adds its lanes to the sum that the round
//! before has left, so its additions wait for each other. Where the order does
//! not matter, the new values of all rounds are added to each other first, and
//! to the running sum once. That takes no more operations and no more registers.
use super::function_ir_h::*;
use super::lowir_instruction_h::*;
use super::lowir_program_h::FunctionBody;
use super::lowir_types_h::*;
use super::passes_h::{FunctionContext, PassFunction};
use crate::compat::{BadAlloc, vector};

pub static ADD_NEW_VALUES_FIRST: PassFunction = PassFunction {
    run: add_new_values_first,
};

/// Whether the lanes of several values give the same in every order.
fn regroups(op: VectorOp) -> bool {
    (VectorOp::Paddb..=VectorOp::Paddq).contains(&op)
        || (VectorOp::Pmaxsb..=VectorOp::Pminud).contains(&op)
        || matches!(op, VectorOp::Pand | VectorOp::Por | VectorOp::Pxor)
}

fn add_new_values_first(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let (mut uses, mut chain) = (Vec::new(), Vec::new());
    let mut changed = false;
    for at in 0..context.body.layout.len() {
        let body = &mut context.body;
        let b = body.layout[at];
        let block = &body.blocks[b as usize];
        let end = &body.instructions[block.last as usize];
        if end.op != Opcode::Branch || !end.ops[1..3].contains(&Value::block(b)) {
            continue;
        }
        let mut i = block.first;
        while body.instructions[i as usize].op == Opcode::Phi {
            let phi = body.instructions[i as usize];
            if phi.r#type.is_vector() && phi.extra_count == 4 {
                if uses.is_empty() {
                    count_uses(body, &mut uses)?;
                }
                if read_chain(body, b, &phi, &uses, &mut chain)? {
                    regroup(body, b, phi.result, &chain)?;
                    changed = true;
                }
            }
            i = phi.next;
        }
    }
    Ok(changed)
}

/// Reads the additions that lead from `phi` to its next value, if nothing else
/// reads a sum between them.
fn read_chain(
    body: &FunctionBody,
    b: BlockId,
    phi: &Instruction,
    uses: &[u32],
    chain: &mut Vec<InstId>,
) -> Result<bool, BadAlloc> {
    chain.clear();
    let next = phi_incoming(body, phi, b);
    let mut sum = Value::temp(phi.result);
    let mut i = phi.next;
    while i != kNoId {
        let inst = &body.instructions[i as usize];
        let first = chain.first().map(|&k| &body.instructions[k as usize]);
        if inst.op == Opcode::Vector
            && (inst.ops[0] == sum) != (inst.ops[1] == sum)
            && regroups(VectorOp(inst.sub))
            && first.is_none_or(|first| first.sub == inst.sub && first.r#type == inst.r#type)
            && uses[sum.index as usize] == 1
        {
            vector::push(chain, i)?;
            sum = Value::temp(inst.result);
            if sum == next {
                return Ok(chain.len() > 1);
            }
        }
        i = inst.next;
    }
    Ok(false)
}

/// Makes the last addition of `chain` the only one that reads `held`. The ones
/// before it add the new values, each pair where its second value is there.
fn regroup(
    body: &mut FunctionBody,
    b: BlockId,
    held: TempId,
    chain: &[InstId],
) -> Result<(), BadAlloc> {
    let (mut parts, mut spare) = (Vec::new(), Vec::new());
    let (&last, before) = chain.split_last().unwrap();
    let mut sum = Value::temp(held);
    let mut left = Value::none();
    for &id in before {
        let inst = &mut body.instructions[id as usize];
        let new = inst.ops[usize::from(inst.ops[0] == sum)];
        sum = Value::temp(inst.result);
        if left.is(ValueKind::None) {
            left = new;
            vector::push(&mut spare, id)?;
        } else {
            inst.ops[..2].copy_from_slice(&[left, new]);
            vector::push(&mut parts, sum)?;
            left = Value::none();
        }
    }
    if !left.is(ValueKind::None) {
        vector::push(&mut parts, left)?;
    }
    let end = &body.instructions[last as usize];
    vector::push(&mut parts, end.ops[usize::from(end.ops[0] == sum)])?;
    while let Some(id) = spare.pop() {
        let previous = previous_in_block(body, b, id);
        unlink_after(body, b, previous, id);
        let (y, x) = (parts.pop().unwrap(), parts.pop().unwrap());
        let inst = &mut body.instructions[id as usize];
        inst.ops[..2].copy_from_slice(&[x, y]);
        vector::push(&mut parts, Value::temp(inst.result))?;
        let previous = previous_in_block(body, b, last);
        insert_after(body, b, previous, id);
    }
    body.instructions[last as usize].ops[..2].copy_from_slice(&[Value::temp(held), parts[0]]);
    Ok(())
}
