//! Passes that run once near the end, each with what it needs after it.
use super::super::joined_compares::JOIN_COMPARES;
use super::super::loop_passes_cpp::END_COUNTERS;
use super::super::neighbor_loads::GATHER_NEIGHBOR_LOADS;
use super::super::passed_positions::COUNT_FROM_NEXT_POSITION;
use super::super::shared_latches::SHARE_LATCHES;
use super::super::shared_literals::SHARE_LITERALS;
use super::super::sign_tests::TEST_SIGNS;
use super::super::target_model_h::{is_aarch64, is_wasm, is_x86_64};
use super::super::vector_halves_cpp::JOIN_VECTOR_HALVES;
use super::super::vector_tests::{DROP_UNREAD_SLOTS, TEST_COMMON_BITS, TEST_VECTORS};
use super::super::word_halves::NAME_HALVES;
use super::*;

/// A pair of 32-bit words in one `i64`, as two values where pointers have 32
/// bits.
pub(super) fn split_pairs(context: &mut FunctionContext) -> Result<bool, StringError> {
    let split = is_wasm(context.program().target)
        && context.body.pointer_type().pointer_bytes() == 4
        && run_pass(context, &SPLIT_PAIRS, c"split_pairs")?;
    if split {
        run_pass(context, &PROMOTE_SLOTS, c"promote_slots")?;
        scalar_rounds(context)?;
    }
    Ok(split)
}

/// Folds what reads a constant that was found in memory after the last
/// simplification.
pub(super) fn fold_loaded_constants(context: &mut FunctionContext) -> Result<bool, StringError> {
    let folded = context.constants_loaded
        && has_constant_result(&context.body)
        && run_pass(context, &SIMPLIFY_VALUES, c"simplify_values")?;
    if folded {
        run_pass(context, &CLEANUP_CFG, c"cleanup_cfg")?;
        run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
    }
    Ok(folded)
}

/// Whether an instruction or a branch depends on nothing but constants.
fn has_constant_result(body: &FunctionBody) -> bool {
    body.layout.iter().any(|&block| {
        let mut i = body.blocks[block as usize].first;
        while i != kNoId {
            let inst = &body.instructions[i as usize];
            let inputs = match inst.op {
                Opcode::Binary | Opcode::Compare => 2,
                Opcode::Copy
                | Opcode::Convert
                | Opcode::Unary
                | Opcode::Select
                | Opcode::Branch
                | Opcode::Switch => 1,
                _ => 0,
            };
            if inputs != 0 && inst.ops[..inputs].iter().all(Value::is_literal) {
                return true;
            }
            i = inst.next;
        }
        false
    })
}

/// Vectors for equal steps on neighbouring values in straight-line code.
pub(super) fn pack_lanes(
    context: &mut FunctionContext,
    had_loops: bool,
) -> Result<bool, StringError> {
    if !run_pass(context, &PACK_BLOCK_LANES, c"pack_block_lanes")? {
        return Ok(false);
    }
    run_pass(context, &SIMPLIFY_VALUES, c"simplify_values")?;
    run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
    // What one group of lanes wrote whole, the next one may read whole.
    if !context.body.slots.is_empty() && run_pass(context, &FORWARD_MEMORY, c"forward_memory")? {
        run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
    }
    if had_loops {
        run_pass(context, &HOIST_LOOP_INVARIANTS, c"hoist_loop_invariants")?;
    }
    Ok(true)
}

/// Computes what a counter is after its loop from what it was before, for
/// engines of WebAssembly.
pub(super) fn end_counters(context: &mut FunctionContext) -> Result<bool, StringError> {
    let ended =
        is_wasm(context.program().target) && run_pass(context, &END_COUNTERS, c"end_counters")?;
    if ended {
        run_pass(context, &SIMPLIFY_VALUES, c"simplify_values")?;
        run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
    }
    Ok(ended)
}

/// Lets the reads after a loop's step count from the next position.
pub(super) fn count_from_next(context: &mut FunctionContext) -> Result<bool, StringError> {
    let counted = run_pass(
        context,
        &COUNT_FROM_NEXT_POSITION,
        c"count_from_next_position",
    )?;
    if counted {
        run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
    }
    Ok(counted)
}

/// Vectors of 32 bytes, in the functions that may use AVX2, and tests of whole
/// vectors. No pass after these looks into them.
pub(super) fn join_vector_halves(context: &mut FunctionContext) -> Result<bool, StringError> {
    let facts = &context.program().symbols[context.symbol as usize]
        .metadata
        .facts;
    if !facts.avx2 || !is_x86_64(context.program().target) {
        return Ok(false);
    }
    let joined = run_pass(context, &JOIN_VECTOR_HALVES, c"join_vector_halves")?;
    let tested = run_pass(context, &TEST_VECTORS, c"test_vectors")?;
    if joined || tested {
        run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
    }
    if tested && run_pass(context, &DROP_UNREAD_SLOTS, c"drop_unread_slots")? {
        run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
    }
    let common = run_pass(context, &TEST_COMMON_BITS, c"test_common_bits")?;
    if common {
        run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
    }
    Ok(joined || tested || common)
}

/// Comparisons with constants that need no register if one looks at the sign.
pub(super) fn test_signs(context: &mut FunctionContext) -> Result<bool, StringError> {
    let tested = run_pass(context, &TEST_SIGNS, c"test_signs")?;
    if tested {
        run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
    }
    Ok(tested)
}

/// What Arm keeps in a register or in the flags. No pass after this one moves
/// an instruction between two that belong together.
pub(super) fn fit_arm_registers(context: &mut FunctionContext) -> Result<bool, StringError> {
    if !is_aarch64(context.program().target) {
        return Ok(false);
    }
    let latches = run_pass(context, &SHARE_LATCHES, c"share_latches")?;
    let loads =
        context.level >= 2 && run_pass(context, &GATHER_NEIGHBOR_LOADS, c"gather_neighbor_loads")?;
    let literals = run_pass(context, &SHARE_LITERALS, c"share_literals")?;
    let compares = run_pass(context, &JOIN_COMPARES, c"join_compares")?;
    let halves = context.level >= 2 && run_pass(context, &NAME_HALVES, c"name_halves")?;
    Ok(latches || loads || literals || compares || halves)
}
