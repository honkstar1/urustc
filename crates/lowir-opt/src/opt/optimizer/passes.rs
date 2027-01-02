use super::address_sinking_cpp::SINK_ADDRESSES;
use super::bit_recurrences_cpp::FOLD_BIT_RECURRENCES;
use super::bit_recurrences_h::BitTablePool;
use super::call_graph_h::{
    CallGraph, build_call_graph, prune_private_constant_data, prune_unreachable,
};
use super::code_sinking_cpp::PLACE_STEPS;
use super::field_access_cpp::{
    JOIN_FIELD_MOVES, JOIN_FIELD_TESTS, JOIN_VECTOR_FIELD_MOVES, NARROW_FIELD_LOADS,
    NARROW_FIELD_STORES, READ_PACKED_FIELDS,
};
use super::function_ir_h::*;
use super::ir_symbol_model_h::*;
use super::loop_unrolling_cpp::UNROLL_SHORT_LOOPS;
use super::lowir_instruction_h::*;
use super::lowir_program_h::*;
use super::lowir_types_h::*;
use super::optimizer_finishing::{Findings, Finisher, is_open, visit_functions};
use super::passes_h::DetachedContext;
use super::return_tables_cpp::{
    FORM_BYTE_RESULT_TABLES, FORM_PHI_RESULT_TABLES, FORM_RETURN_TABLES, GUARD_SPARSE_SWITCHES,
};
use super::target_model_h::{Target, is_linux64, is_linux64_or_wasm, is_wasm};
use super::test_merging_cpp::{
    JOIN_BRANCH_TESTS, JOIN_BRANCH_TESTS_O3, MERGE_VALUE_TESTS, MERGE_VALUE_TESTS_O3,
};
use super::vector_halves_cpp::stays_as_is;
use super::vector_literals_cpp::LOAD_VECTOR_LITERALS;
use crate::compat::threads::Threads;
use crate::compat::{BadAlloc, vector};
use crate::in_order::map_each;

// C++ function-local context_pool: shared capacities persist across callbacks
// and entry-point invocations. Only initialized at its original first demand.
#[derive(Default)]
struct ContextPool {
    cfg: Cfg,
    passed: Vec<u32>,
    uses: Vec<u32>,
    passed_stamp: u32,
    block_of: Vec<BlockId>,
}
impl Drop for ContextPool {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.block_of));
        drop(std::mem::take(&mut self.uses));
        drop(std::mem::take(&mut self.passed));
        drop(std::mem::take(&mut self.cfg));
    }
}

struct PooledContext<'a, 'ctx> {
    context: &'a mut super::passes_h::FunctionContext<'ctx>,
    pool: &'a mut ContextPool,
}
impl<'a, 'ctx> PooledContext<'a, 'ctx> {
    fn new(
        context: &'a mut super::passes_h::FunctionContext<'ctx>,
        pool: &'a mut ContextPool,
    ) -> Self {
        let mut pooled = Self { context, pool };
        pooled.exchange();
        pooled
    }
    fn exchange(&mut self) {
        std::mem::swap(&mut self.context.cfg, &mut self.pool.cfg);
        vector::swap(&mut self.context.passed, &mut self.pool.passed);
        std::mem::swap(&mut self.context.passed_stamp, &mut self.pool.passed_stamp);
        vector::swap(&mut self.context.uses, &mut self.pool.uses);
        vector::swap(&mut self.context.block_of, &mut self.pool.block_of);
    }
}
impl Drop for PooledContext<'_, '_> {
    fn drop(&mut self) {
        self.exchange();
    }
}

thread_local! {
    static CONTEXT_POOL: std::cell::RefCell<std::mem::ManuallyDrop<Option<ContextPool>>> =
        const { std::cell::RefCell::new(std::mem::ManuallyDrop::new(None)) };
}
// Registered once at first context_pool demand. A verifier can call
// exit(3) while its context has the scratch checked out. The process
// is ending in that case. The active pool cannot be borrowed or dropped.
extern "C" fn drop_context_pool(_: *mut std::ffi::c_void) {
    CONTEXT_POOL.with(|cell| {
        if let Ok(mut guard) = cell.try_borrow_mut() {
            drop(guard.take());
        }
    });
}

#[cfg(test)]
#[test]
fn teardown_during_verifier_exit_leaves_checked_out_context_alone() {
    with_context_pool(|_| drop_context_pool(std::ptr::null_mut()));
    CONTEXT_POOL.with(|cell| assert!(cell.borrow().is_some()));
    drop_context_pool(std::ptr::null_mut());
    CONTEXT_POOL.with(|cell| assert!(cell.borrow().is_none()));
}

#[cold]
#[inline(never)]
fn init_context_pool(slot: &mut Option<ContextPool>) -> &mut ContextPool {
    *slot = Some(ContextPool::default());
    crate::compat::static_destructors::register(drop_context_pool, 0);
    slot.as_mut().unwrap()
}
#[inline(always)]
fn with_context_pool<R>(f: impl FnOnce(&mut ContextPool) -> R) -> R {
    CONTEXT_POOL.with(|cell| {
        let mut guard = cell.borrow_mut();
        let pool = if guard.is_some() {
            guard.as_mut().unwrap()
        } else {
            init_context_pool(&mut guard)
        };
        f(pool)
    })
}

pub fn inline_source_required(program: &mut Program) -> Result<(), BadAlloc> {
    let mut stats = super::optimizer_h::OptimizerStats::default();
    for at in 0..program.order.len() {
        let symbol = program.order[at];
        let declared = program.symbols[symbol as usize];
        if declared.kind == SymbolKind::FunctionDefinition
            && declared.metadata.facts.flags & SF_FORCE_INLINE.0 != 0
            && let Some(body) = program.functions[declared.detail as usize].body.get()
        {
            let mut allocates = false;
            for &block in &body.layout {
                let mut i = body.blocks[block as usize].first;
                while i != kNoId {
                    allocates = allocates || body.instructions[i as usize].op == Opcode::StackAlloc;
                    i = body.instructions[i as usize].next;
                }
            }
            if allocates && body.code_labels.is_empty() {
                with_function_context(
                    program,
                    symbol,
                    &mut stats,
                    0,
                    |context| -> Result<(), BadAlloc> {
                        with_context_pool(|pool| {
                            let pooled = PooledContext::new(context, pool);
                            super::constant_propagation_cpp::propagate_constants(pooled.context)?;
                            let (program, body) = pooled.context.program_and_body_mut();
                            super::fixed_allocations_cpp::materialize_fixed_allocations(
                                program, body,
                            )?;
                            super::fixed_allocations_cpp::scope_dynamic_allocations(body)?;
                            Ok(())
                        })
                    },
                )?;
            }
        }
    }
    let mut simplify = |program: &mut Program,
                        _: &mut OptimizerStats,
                        _: &mut Vec<u32>,
                        _: &mut Vec<u8>,
                        symbol: SymbolId|
     -> Result<(), BadAlloc> {
        if !program.functions[program.symbols[symbol as usize].detail as usize]
            .body
            .get()
            .expect("inline_source_required: a definition's body")
            .code_labels
            .is_empty()
        {
            return Ok(());
        }
        with_function_context(
            program,
            symbol,
            &mut stats,
            0,
            |context| -> Result<(), BadAlloc> {
                with_context_pool(|pool| {
                    let pooled = PooledContext::new(context, pool);
                    if !pooled.context.program().keeps_variables()
                        && pooled.context.program().symbols[symbol as usize]
                            .metadata
                            .facts
                            .flags
                            & SF_FORCE_INLINE.0
                            != 0
                    {
                        let (program, body) = pooled.context.program_and_body_mut();
                        crate::compat::cpp_try!(materialize_storage_arguments(program, body));
                        crate::compat::cpp_try!(super::slot_promotion_cpp::promote_slots(
                            pooled.context
                        ));
                        {
                            let hoisted = super::dead_code_cpp::remove_dead_code(pooled.context);
                            crate::compat::cpp_try!(hoisted)
                        };
                        crate::compat::cpp_try!(super::eh_regions_cpp::strip_dead_regions(
                            pooled.context
                        ));
                    }
                    if pooled.context.program().symbols[symbol as usize]
                        .metadata
                        .facts
                        .flags
                        & SF_FORCE_INLINE.0
                        != 0
                    {
                        super::constant_propagation_cpp::propagate_constants(pooled.context)?;
                    }
                    crate::compat::cpp_try!(super::cfg_cleanup_cpp::cleanup_cfg(pooled.context));
                    Ok(())
                })
            },
        )
    };
    super::inliner_cpp::run_source_inline_wave(program, &mut simplify)
}

use super::optimizer_h::{InlineLimits, OptimizerOptions, OptimizerStats};
use super::passes_h::{FunctionContext, Pass, PassFunction, Settled, with_function_context};
use crate::compat::byte_string::{ByteString, StringError};
use crate::compat::nullable_owned::NullableOwned;
use crate::compat::owned::Owned;
use std::ffi::CStr;

/// Makes values of the scalar slots of each function that has one of eight bytes,
/// and optimizes nothing else.
pub fn promote_wide_slots(program: &mut Program) -> Result<(), BadAlloc> {
    let mut stats = OptimizerStats::default();
    for at in 0..program.order.len() {
        let symbol = program.order[at];
        let declared = program.symbols[symbol as usize];
        if declared.kind != SymbolKind::FunctionDefinition
            || program.functions[declared.detail as usize]
                .body
                .get()
                .is_none_or(|body| {
                    !body.code_labels.is_empty()
                        || !body
                            .slots
                            .iter()
                            .any(|slot| matches!(slot.r#type.kind(), TypeKind::I64 | TypeKind::F64))
                })
        {
            continue;
        }
        with_function_context(program, symbol, &mut stats, 0, |context| {
            with_context_pool(|pool| {
                let pooled = PooledContext::new(context, pool);
                super::slot_promotion_cpp::promote_slots(pooled.context).map(|_| ())
            })
        })?;
    }
    Ok(())
}

pub fn legalize_i386_word_pairs(program: &mut Program, symbol: SymbolId) -> Result<(), BadAlloc> {
    let mut stats = OptimizerStats::default();
    with_function_context(program, symbol, &mut stats, 0, |context| {
        super::wide_integers_cpp::legalize_i386_in_context(context)
    })
}

/// Hand the fixed copies of `least..below` bytes in one body to the library.
pub fn call_library_for_long_copies(
    program: &mut Program,
    symbol: SymbolId,
    least: u64,
    below: u64,
) -> Result<bool, BadAlloc> {
    super::passes_h::with_function_body(program, symbol, |program, body| {
        let no_builtin = program.symbols[symbol as usize].metadata.facts.no_builtin;
        super::library_copies_cpp::call_library_for_long_copies(
            program, body, least, below, no_builtin,
        )
    })
}

/// Has one body return the address of its result where its convention does.
pub fn name_returned_addresses(program: &mut Program, symbol: SymbolId) {
    super::passes_h::with_function_body(program, symbol, |program, body| {
        super::returned_addresses::name_returned_addresses(program, symbol, body);
    });
}

/// Expand the word carriers of an already selected aggregate body.
pub(super) fn expand_aggregate_wide_result(
    program: &mut Program,
    symbol: SymbolId,
) -> Result<bool, BadAlloc> {
    let mut stats = OptimizerStats::default();
    with_function_context(program, symbol, &mut stats, 2, |context| {
        super::wide_integers_cpp::expand_wide_integers(context)
    })
}

const kScalarRounds: u32 = 4;
// A larger body gets one of these rounds at a time. The later ones visit all
// of it again for about one instruction in a hundred, most of which the round
// after the next change finds as well.
const kRepeatedBody: u64 = 200;
/// A body with more blocks than this gets two such rounds in a row at most.
const kRepeatedBlocks: usize = 512;
// Rounds of jump threading over a body whose loops have just been finished.
const kLateThreadRounds: u32 = 2;
const kHoistRounds: u32 = 4;
const kSelectRounds: u32 = 3;

// cleanup_cfg does not retain/compare its own pass identity in its source file.
static CLEANUP_CFG: PassFunction = PassFunction {
    run: super::cfg_cleanup_cpp::cleanup_cfg,
};
use super::aggregate_slots_cpp::{PART_WAY_OUT, SPLIT_AGGREGATE_SLOTS};
use super::block_lanes_cpp::PACK_BLOCK_LANES;
use super::code_sinking_cpp::SCHEDULE_INTEGER_VALUES;
use super::code_sinking_cpp::SINK_VALUES;
use super::constant_propagation_cpp::PROPAGATE_CONSTANTS;
use super::copy_coalescing_cpp::{COALESCE_COPIES, READ_ORIGINALS};
use super::counter_ranges_cpp::MARK_NO_WRAP_COUNTERS;
use super::counter_widening_cpp::{WIDEN_ACCUMULATORS, WIDEN_COUNTERS};
use super::dead_code_cpp::REMOVE_DEAD_CODE;
use super::decided_paths_cpp::COPY_DECIDED_PATHS;
use super::eh_regions_cpp::{STRIP_DEAD_REGIONS, proves_nounwind, record_nounwind_calls};
use super::guarded_records_cpp::SPLIT_GUARDED_RECORD;
use super::jump_threading_cpp::FOLD_NONZERO_TESTS;
use super::jump_threading_cpp::SPECIALIZE_PHI_COMPARES;
use super::jump_threading_cpp::SPLIT_BRANCH_COMPARES;
use super::jump_threading_cpp::SPLIT_OR_BRANCHES;
use super::jump_threading_cpp::THREAD_JUMPS;
use super::long_latency_cpp::ISSUE_LONG_LATENCY;
use super::loop_interchange_cpp::INTERCHANGE_LOOPS;
use super::loop_literals_cpp::HOLD_LOOP_LITERALS;
use super::loop_load_cache_cpp::{CACHE_LOOP_LOADS, FORWARD_ADJACENT_LOOP_LOADS};
use super::loop_motion_cpp::HOIST_LOOP_INVARIANTS;
use super::loop_passes_cpp::HOIST_LOOP_LOADS;
use super::loop_passes_cpp::REMOVE_LOOPS;
use super::loop_passes_cpp::{COLLAPSE_FILL_LOOPS, VERSION_FILL_LOOPS};
use super::loop_passes_cpp::{UNROLL_LOOPS, UNROLL_VECTOR_LOOPS};
use super::loop_rotation_cpp::MERGE_LOOP_ENTRIES;
use super::loop_rotation_cpp::MERGE_LOOP_LATCHES;
use super::loop_rotation_cpp::SEPARATE_LOOP_NESTS;
use super::loop_rotation_cpp::{ROTATE_LOOPS, ROTATE_LOOPS_O3};
use super::loop_unswitch_cpp::UNSWITCH_LOOPS;
use super::loop_vectorizer_cpp::VECTORIZE_LOOPS;
use super::math_calls_cpp::COMBINE_SIN_COS;
use super::math_calls_cpp::GUARD_LIBRARY_MATH_CALLS;
use super::memory_forwarding_cpp::FORWARD_MEMORY;
use super::select_formation_cpp::{FORM_SELECTS, READ_ARGUMENTS_AHEAD};
use super::slot_promotion_cpp::{PROMOTE_LATE_FLOAT_FIELDS, PROMOTE_SLOTS, SPLIT_FINAL_ADDRESSES};
use super::store_motion_cpp::PROMOTE_LOOP_MEMORY;
use super::strength_reduction_cpp::REDUCE_STRENGTH;
use super::strength_reduction_cpp::SINK_COUNTER_STEPS;
use super::sum_order::ADD_NEW_VALUES_FIRST;
use super::switch_formation_cpp::FORM_SWITCHES;
use super::tail_recursion_cpp::ELIMINATE_TAIL_RECURSION;
use super::unsigned_ranges_cpp::MARK_UNSIGNED_RANGES;
use super::value_simplify_cpp::SIMPLIFY_VALUES;
use super::wide_integers_cpp::{EXPAND_WIDE_INTEGERS, EXPAND_WIDE_INTEGERS_O3, SPLIT_PAIRS};
use super::word_offsets;

/// True if the function has a single block ending in Return, Unreachable, or
/// Resume (hence no branches, no switches, no phis, no loops).
#[inline]
fn body_is_single_acyclic(body: &FunctionBody) -> bool {
    if body.layout.len() != 1 {
        return false;
    }
    let last = body.blocks[body.layout[0] as usize].last;
    body.instructions.get(last as usize).is_some_and(|inst| {
        matches!(
            inst.op,
            Opcode::Return | Opcode::Unreachable | Opcode::Resume
        )
    })
}

/// The functions that keep one thread busy much longer than it takes to start
/// it, if it only counts instructions.
const THREAD_LOAD: usize = 512;

fn count_program(program: &Program, instructions: &mut u64, blocks: &mut u64) {
    *blocks = 0;
    *instructions = 0;
    for function in &program.functions {
        let Some(body) = function.body.get() else {
            continue;
        };
        *instructions = instructions.wrapping_add(instruction_count(body));
        *blocks = blocks.wrapping_add(body.layout.len() as u64);
    }
}

fn record_switch_types(body: &mut FunctionBody) {
    let blocks = &body.blocks;
    let instructions = &mut body.instructions;
    let temps = &body.temps;
    for &b in &body.layout {
        let Some(blk) = blocks.get(b as usize) else {
            continue;
        };
        let Some(term) = instructions.get_mut(blk.last as usize) else {
            continue;
        };
        if term.op == Opcode::Switch && term.r#type.is_void() && term.ops[0].is(ValueKind::Temp) {
            term.r#type = temps[term.ops[0].index as usize].r#type;
        }
    }
}

fn unlinked_definition_used(context: &FunctionContext) -> Result<bool, BadAlloc> {
    {
        let body = &*context.body;
        let mut block_of = Vec::new();
        crate::compat::cpp_try!(map_instruction_blocks(body, &mut block_of));
        let mut found = false;
        for &b in &body.layout {
            let mut i = body.blocks[b as usize].first;
            while i != kNoId && !found {
                crate::compat::cpp_try!(for_each_operand_const(
                    body,
                    &body.instructions[i as usize],
                    |v| {
                        if v.is(ValueKind::Temp) && v.index >= body.parameter_count {
                            let def = body.temps[v.index as usize].def;
                            found = found
                                || def == kNoId
                                || def as usize >= block_of.len()
                                || block_of[def as usize] == kNoId;
                        }
                        Ok::<_, BadAlloc>(())
                    },
                ));
                i = body.instructions[i as usize].next;
            }
        }
        Ok(found)
    }
}

fn write_verify_stderr(parts: &[&[u8]]) {
    for part in parts {
        crate::compat::borrowed_stdio::write_stderr(part);
    }
}

#[inline(always)]
fn verify(context: &mut FunctionContext, pass: &CStr) -> Result<(), StringError> {
    if !context.verify {
        return Ok(());
    }
    verify_active(context, pass)
}

#[cold]
#[inline(never)]
fn verify_program_pass(
    program: &Program,
    pass: &CStr,
    symbol: Option<SymbolId>,
    dump: &[u8],
) -> Result<bool, StringError> {
    let mut diagnostic = super::lowir_validator_h::Diagnostic::default();
    if super::lowir_validator_cpp::validate_constructed_program(program, &mut diagnostic, false)? {
        return Ok(true);
    }
    let description = super::lowir_validator_cpp::describe(program, &diagnostic)?;
    let name = symbol.map_or(b"".as_slice(), |id| {
        program.spelling_bytes(program.symbols[id as usize].name)
    });
    write_verify_stderr(&[
        b"lowiropt verify: invalid after ",
        pass.to_bytes(),
        if symbol.is_some() { b" in @" } else { b"" },
        name,
        b": ",
        description.as_bytes(),
        b"\n",
    ]);
    drop(description);
    if !dump.is_empty() {
        let path = ByteString::from_bytes(dump)?;
        super::lowir_text_writer_cpp::write_program_file(program, &path)?;
        return Ok(false);
    }
    crate::compat::process::exit(3);
}

#[cold]
#[inline(never)]
fn verify_active(context: &mut FunctionContext, pass: &CStr) -> Result<(), StringError> {
    let symbol = context.symbol;
    let dump = context.verify_dump().map(|d| d.to_vec());
    // Temporarily place the active body back into `program.functions[detail].body`
    // so full-program validation and optional dumps inspect the live IR.
    let detail = context.program().symbols[symbol as usize].detail as usize;
    struct RestoreActive<'a> {
        program: &'a mut Program,
        body: &'a mut FunctionBody,
        detail: usize,
        installed: bool,
    }
    impl Drop for RestoreActive<'_> {
        fn drop(&mut self) {
            if self.installed {
                if let Some(slot) = self.program.functions[self.detail].body.get_mut() {
                    std::mem::swap(slot, self.body);
                }
                self.program.functions[self.detail].body = NullableOwned::default();
            }
        }
    }
    let valid = {
        let (program, body) = context.program_and_body_mut();
        let installed = program.functions[detail].body.is_null();
        if installed {
            let owned = crate::compat::cpp_try!(Owned::try_new_with(|| Ok::<_, BadAlloc>(
                std::mem::take(body)
            )));
            program.functions[detail].body.reset(Some(owned));
        }
        let guard = RestoreActive {
            program,
            body,
            detail,
            installed,
        };
        verify_program_pass(
            guard.program,
            pass,
            Some(symbol),
            dump.as_deref().unwrap_or_default(),
        )?
    };
    if valid {
        let Some(ref dump_bytes) = dump else {
            return Ok(());
        };
        if !crate::compat::cpp_try!(unlinked_definition_used(context)) {
            return Ok(());
        }
        let sym_name = context
            .program()
            .spelling_bytes(context.program().symbols[symbol as usize].name);
        write_verify_stderr(&[
            b"lowiropt verify: unlinked definition used after ",
            pass.to_bytes(),
            b" in @",
            sym_name,
            b"\n",
        ]);
        let (program, body) = context.program_and_body_mut();
        let installed = program.functions[detail].body.is_null();
        if installed {
            let owned = crate::compat::cpp_try!(Owned::try_new_with(|| Ok::<_, BadAlloc>(
                std::mem::take(body)
            )));
            program.functions[detail].body.reset(Some(owned));
        }
        let guard = RestoreActive {
            program,
            body,
            detail,
            installed,
        };
        let path = crate::compat::cpp_try!(ByteString::from_bytes(dump_bytes));
        crate::compat::cpp_try!(super::lowir_text_writer_cpp::write_program_file(
            guard.program,
            &path,
        ));
    }
    Ok(())
}

fn verify_kept_analyses(context: &FunctionContext, pass: &CStr) -> Result<(), BadAlloc> {
    let body = &*context.body;
    let mut stale = false;
    if context.block_of_version == context.version
        && context.block_of_size == body.instructions.len()
    {
        let mut fresh = Vec::new();
        crate::compat::cpp_try!(map_instruction_blocks(body, &mut fresh));
        stale = fresh != context.block_of;
    }
    if context.uses_version == context.version && context.uses_size == body.temps.len() {
        let mut fresh = Vec::new();
        crate::compat::cpp_try!(count_uses(body, &mut fresh));
        stale = stale || fresh != context.uses;
    }
    let mut missed = false;
    if !context.eh_found.get() {
        for &block in &body.layout {
            let mut i = body.blocks[block as usize].first;
            while i != kNoId && !missed {
                missed = i < context.eh_read.get()
                    && is_eh_instruction(body.instructions[i as usize].op);
                i = body.instructions[i as usize].next;
            }
        }
    }
    if !stale && !missed {
        return Ok(());
    }
    let program = context.program();
    write_verify_stderr(&[
        b"lowiropt verify: stale ",
        if missed {
            b"EH reading" as &[u8]
        } else {
            b"block map or use counts" as &[u8]
        },
        b" after ",
        pass.to_bytes(),
        b" in @",
        program.spelling_bytes(program.symbols[context.symbol as usize].name),
        b"\n",
    ]);
    crate::compat::process::exit(3)
}

fn take_options<'a>(context: &mut FunctionContext<'a>, options: &'a OptimizerOptions) {
    context.vectorize = options.vectorize;
    context.verify = options.verify_passes;
    let dump = if options.verify_dump.is_empty() {
        None
    } else {
        Some(options.verify_dump.as_bytes())
    };
    context.set_verify_dump(dump);
}

pub(crate) fn run_pass(
    context: &mut FunctionContext,
    pass: Pass,
    name: &CStr,
) -> Result<bool, StringError> {
    if context.program().is_refused() {
        return Err(BadAlloc.into());
    }
    for s in &context.settled {
        if s.pass.is_some_and(|p| std::ptr::eq(p, pass)) && s.version == context.version {
            return Ok(s.reported);
        }
    }
    context.kept_body = None;
    context.running = Some(pass);
    context.left_ordered = false;
    let was_ordered = context.ordered_version == context.version;
    let changed = crate::compat::cpp_try!((pass.run)(context));
    context.running = None;
    if changed {
        word_offsets::sign_offsets(&mut context.body)?;
    }
    crate::compat::cpp_try!(verify(context, name));
    if changed && !context.kept_body.is_some_and(|p| std::ptr::eq(p, pass)) {
        if (std::ptr::eq(pass, &PROPAGATE_CONSTANTS) || std::ptr::eq(pass, &REMOVE_DEAD_CODE))
            && context.block_of_version == context.version
        {
            context.block_of_version = context.block_of_version.wrapping_add(1);
        }
        context.version = context.version.wrapping_add(1);
        if context.left_ordered
            || (was_ordered
                && (std::ptr::eq(pass, &REMOVE_DEAD_CODE)
                    || std::ptr::eq(pass, &PROPAGATE_CONSTANTS)))
        {
            context.ordered_version = context.version;
        }
        if context.verify {
            crate::compat::cpp_try!(verify_kept_analyses(context, name));
        }
        context.promoted |= std::ptr::eq(pass, &PROMOTE_SLOTS);
        settle_after_change(context, pass)?;
        return Ok(true);
    }
    if context.verify {
        crate::compat::cpp_try!(verify_kept_analyses(context, name));
    }
    settle(context, pass, changed)?;
    Ok(changed)
}

// Fields through their own bytes, and what the narrower values simplify to.
fn narrow_fields(context: &mut FunctionContext, branches: bool) -> Result<bool, StringError> {
    let mut changed = false;
    if run_pass(context, &NARROW_FIELD_STORES, c"narrow_field_stores")? {
        run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
        changed = true;
    }
    let loads = if branches
        && !context.body.slots.is_empty()
        && is_linux64_or_wasm(context.program().target)
    {
        &super::field_access_cpp::NARROW_BRANCH_LOADS
    } else {
        &NARROW_FIELD_LOADS
    };
    if run_pass(context, loads, c"narrow_field_loads")? {
        changed = true;
    }
    if changed {
        run_pass(context, &SIMPLIFY_VALUES, c"simplify_values")?;
        run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
        if context.body.layout.len() > 1 && run_pass(context, &FORM_SELECTS, c"form_selects")? {
            run_pass(context, &CLEANUP_CFG, c"cleanup_cfg")?;
        }
    }
    Ok(changed)
}

const kUnrollNest: u32 = 4;
// Each run unrolls a bounded batch of loops, so a body with many sibling
// loops (a string match is one bounded byte compare per candidate) needs
// more runs than a loop nest has levels.
const kUnrollSiblingRuns: u32 = 8;

fn has_code_labels(program: &Program, symbol: SymbolId) -> bool {
    let body = program.functions[program.symbols[symbol as usize].detail as usize]
        .body
        .get();
    !body.expect("a caller has a body").code_labels.is_empty()
}

/// Removes what computed an argument that a call no longer passes.
fn remove_lost_argument(
    program: &mut Program,
    symbol: SymbolId,
    stats: &mut OptimizerStats,
    options: &OptimizerOptions,
) -> Result<(), StringError> {
    let mut owned = DetachedContext::new(program, symbol, stats, options.level);
    with_context_pool(|pool| {
        let pooled = PooledContext::new(&mut owned, pool);
        let context = &mut *pooled.context;
        take_options(context, options);
        verify(context, c"lost arguments")?;
        run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
        context.compact_body()?;
        Ok(())
    })
}

// Only the arguments of existing calls changed. Promote the fields
// that no longer escape and fold the new reads back to their stores.
fn simplify_snapshot_caller(
    program: &mut Program,
    symbol: SymbolId,
    stats: &mut OptimizerStats,
    options: &OptimizerOptions,
) -> Result<(), StringError> {
    let mut owned = DetachedContext::new(program, symbol, stats, options.level);
    with_context_pool(|pool| {
        let pooled = PooledContext::new(&mut owned, pool);
        let context = &mut *pooled.context;
        take_options(context, options);
        verify(context, c"snapshot arguments")?;
        run_pass(context, &SIMPLIFY_VALUES, c"simplify_values")?;
        run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
        run_pass(context, &SPLIT_AGGREGATE_SLOTS, c"split_aggregate_slots")?;
        run_pass(context, &PROMOTE_SLOTS, c"promote_slots")?;
        run_pass(context, &FORWARD_MEMORY, c"forward_memory")?;
        run_pass(context, &SIMPLIFY_VALUES, c"simplify_values")?;
        run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
        context.compact_body()?;
        Ok(())
    })
}

fn simplify_function(
    program: &mut Program,
    symbol: SymbolId,
    stats: &mut OptimizerStats,
    options: &OptimizerOptions,
    (nounwind, unwritten, sealed): (&mut Vec<u8>, &mut Vec<u8>, &Vec<u8>),
    return_table_names: &mut u32,
    unrolled: &mut Vec<u32>,
) -> Result<(), StringError> {
    if stays_as_is(program, symbol) {
        return Ok(());
    }
    let level = options.level;
    let mut owned_context = DetachedContext::new(program, symbol, stats, level);
    let addressed = !owned_context.body.code_labels.is_empty();
    with_context_pool(|pool| {
        let pooled = PooledContext::new(&mut owned_context, pool);
        let context = &mut *pooled.context;
        context.set_nounwind(Some(nounwind));
        context.set_unwritten(Some(unwritten));
        context.set_sealed(Some(sealed));
        context.set_return_table_names(Some(return_table_names));
        take_options(context, options);
        crate::compat::cpp_try!(verify(context, c"inlining"));
        record_switch_types(&mut context.body);
        context.switches_ahead = !addressed;
        if addressed {
            context.level = 1;
            for _round in 0..kScalarRounds {
                context.level = level;
                let mut changed =
                    run_pass(context, &SPLIT_AGGREGATE_SLOTS, c"split_aggregate_slots")?;
                context.level = if level >= 2 { 2 } else { 1 };
                changed = run_pass(context, &PROMOTE_SLOTS, c"promote_slots")? || changed;
                changed =
                    run_pass(context, &PROPAGATE_CONSTANTS, c"propagate_constants")? || changed;
                changed = run_pass(context, &SIMPLIFY_VALUES, c"simplify_values")? || changed;
                changed = run_pass(context, &FORWARD_MEMORY, c"forward_memory")? || changed;
                changed = run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")? || changed;
                changed = run_pass(context, &CLEANUP_CFG, c"cleanup_cfg")? || changed;
                if !changed {
                    break;
                }
            }
            context.compact_body()?;
            return Ok(());
        }
        // Scalar slots first: the lowering keeps locals in slots, so scalar
        // rounds see their values once promoted. An object slot splits best
        // after a round has simplified the copies that fill it, so a body with
        // one has its round first. A split exposes fields whose copies may
        // split another slot, and a promotion addresses that only flowed
        // through a slot (once a round has propagated them or removed the uses
        // that kept it): another attempt follows each round while slots remain.
        // At least one round of scalar passes runs; a later one only after
        // another change.
        if context.body.slots.is_empty() {
            crate::compat::cpp_try!(scalar_rounds(context));
        } else {
            let mut object_slots = false;
            for slot in &context.body.slots {
                object_slots = object_slots || slot.r#type.is_object();
            }
            if object_slots {
                // Before a word over two fields is forwarded from their stores.
                if level >= 3 {
                    run_pass(context, &READ_PACKED_FIELDS, c"read_packed_fields")?;
                }
                crate::compat::cpp_try!(scalar_rounds(context));
            }
            for round in (if object_slots { 1 } else { 0 })..4 {
                let mut changed = level >= 3
                    && object_slots
                    && run_pass(context, &READ_PACKED_FIELDS, c"read_packed_fields")?;
                // Before a copy of an object is split into words, which the first
                // round does. An object that stays whole is read through its
                // copies from O2, so that constant fields reach their readers.
                changed = level >= 2
                    && object_slots
                    && (level >= 3
                        || super::aggregate_slots_cpp::keeps_unsplit_object(&context.body))
                    && round == 1
                    && run_pass(context, &READ_ORIGINALS, c"read_originals")?
                    || changed;
                changed = crate::compat::cpp_try!(run_pass(
                    context,
                    &SPLIT_AGGREGATE_SLOTS,
                    c"split_aggregate_slots",
                )) || changed;
                if changed {
                    crate::compat::cpp_try!(run_pass(
                        context,
                        &REMOVE_DEAD_CODE,
                        c"remove_dead_code",
                    ));
                }
                changed =
                    crate::compat::cpp_try!(run_pass(context, &PROMOTE_SLOTS, c"promote_slots",))
                        || changed;
                if !changed && round != 0 {
                    break;
                }
                crate::compat::cpp_try!(scalar_rounds(context));
                if context.body.slots.is_empty() {
                    break;
                }
            }
        }
        let mut again = !context.no_eh()
            && crate::compat::cpp_try!(run_pass(
                context,
                &STRIP_DEAD_REGIONS,
                c"strip_dead_regions",
            ));
        if again {
            crate::compat::cpp_try!(run_pass(context, &CLEANUP_CFG, c"cleanup_cfg"));
        }
        again = crate::compat::cpp_try!(run_pass(context, &COALESCE_COPIES, c"coalesce_copies",))
            || again;
        if again {
            // A slot a forwarded copy left with field accesses only splits now.
            if !context.body.slots.is_empty()
                && crate::compat::cpp_try!(run_pass(
                    context,
                    &SPLIT_AGGREGATE_SLOTS,
                    c"split_aggregate_slots",
                ))
            {
                crate::compat::cpp_try!(run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code",));
            }
            if !context.body.slots.is_empty() {
                crate::compat::cpp_try!(run_pass(context, &PROMOTE_SLOTS, c"promote_slots",));
            }
            crate::compat::cpp_try!(scalar_rounds(context));
        }
        if level >= 2
            && crate::compat::cpp_try!(run_pass(
                context,
                &ELIMINATE_TAIL_RECURSION,
                c"eliminate_tail_recursion",
            ))
        {
            crate::compat::cpp_try!(scalar_rounds(context));
        }
        let single_acyclic = body_is_single_acyclic(&context.body);
        again = !single_acyclic
            && crate::compat::cpp_try!(run_pass(context, &REMOVE_LOOPS, c"remove_loops"));
        let rolled = super::function_ir_cpp::instruction_count(&context.body);
        let mut unrolling = false;
        let runs = if level >= 3 {
            kUnrollSiblingRuns
        } else {
            kUnrollNest
        };
        if !single_acyclic {
            for nest in 0..runs {
                if options.minimize_size
                    || !crate::compat::cpp_try!(run_pass(context, &UNROLL_LOOPS, c"unroll_loops"))
                {
                    break;
                }
                again = true;
                unrolling = true;
                if nest + 1 == runs {
                    break;
                }
                // The next run needs the trip counts that this one exposed.
                crate::compat::cpp_try!(scalar_rounds_of(context, kScalarRounds));
                again = false;
            }
        }
        if !single_acyclic
            && context.body.layout.len() > 2
            && crate::compat::cpp_try!(run_pass(context, &FORM_SWITCHES, c"form_switches"))
        {
            again = true;
        }
        context.switches_ahead = false;
        if again {
            crate::compat::cpp_try!(scalar_rounds(context));
        }
        if unrolling {
            // Unrolling a byte copy can expose a word load in an outer
            // loop. Make it visible to loop memory promotion and widening.
            if level >= 3
                && context.body.slots.iter().any(|slot| {
                    slot.r#type.is_integer() && matches!(storage_bytes(slot.r#type), 2 | 4 | 8)
                })
                && run_pass(context, &NARROW_FIELD_STORES, c"narrow_field_stores")?
            {
                run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
            }
            let now = super::function_ir_cpp::instruction_count(&context.body);
            if unrolled.len() <= symbol as usize {
                crate::compat::cpp_try!(vector::resize(
                    unrolled,
                    context.program().symbols.len(),
                    0u32
                ));
            }
            if now > rolled {
                unrolled[symbol as usize] =
                    unrolled[symbol as usize].wrapping_add((now - rolled) as u32);
            }
        }
        let sym_len = context.program().symbols.len();
        if let Some(nw) = context.nounwind_mut()
            && nw.len() <= symbol as usize
        {
            crate::compat::cpp_try!(vector::resize(nw, sym_len, 0u8)); // a folded copy made after the start
        }
        let proven = proves_nounwind(context, false);
        if let Some(nw) = context.nounwind_mut() {
            nw[symbol as usize] = proven as u8;
        }
        finish_simplifying(context, level)?;
        crate::compat::cpp_try!(context.compact_body());
        Ok(())
    })
}

/// The passes that follow when the scalar rounds find nothing more.
fn finish_simplifying(context: &mut FunctionContext, level: i32) -> Result<(), StringError> {
    let name_returned = if level >= 3 {
        &NAME_RETURNED_SLOT_O3
    } else {
        &NAME_RETURNED_SLOT
    };
    if level >= 2
        && !context.body.slots.is_empty()
        && crate::compat::cpp_try!(run_pass(context, name_returned, c"name_returned_slot",))
    {
        crate::compat::cpp_try!(scalar_rounds(context));
    }
    let single_acyclic = body_is_single_acyclic(&context.body);
    if level >= 1 {
        if !single_acyclic {
            crate::compat::cpp_try!(run_pass(context, &SPLIT_OR_BRANCHES, c"split_or_branches",));
            crate::compat::cpp_try!(run_pass(
                context,
                &SPECIALIZE_PHI_COMPARES,
                c"specialize_phi_compares",
            ));
        }
        crate::compat::cpp_try!(run_pass(
            context,
            &SPLIT_BRANCH_COMPARES,
            c"split_branch_compares",
        ));
    }
    if !single_acyclic {
        if run_pass(context, &FORM_PHI_RESULT_TABLES, c"form_phi_result_tables")? {
            scalar_rounds(context)?;
        }
        if run_pass(context, &FORM_RETURN_TABLES, c"form_return_tables")? {
            scalar_rounds(context)?;
        }
        if level >= 2
            && context.body.layout.len() >= 3
            && run_pass(context, &READ_ARGUMENTS_AHEAD, c"read_arguments_ahead")?
        {
            run_pass(context, &CLEANUP_CFG, c"cleanup_cfg")?;
        }
    }
    Ok(())
}

fn has_loop(context: &mut FunctionContext) -> Result<bool, StringError> {
    {
        let cfg = crate::compat::cpp_try!(context.ensure_cfg_light());
        if let &[b] = cfg.rpo.as_slice() {
            // A sole reachable block can only have a back edge to itself.
            return Ok(cfg.succ.offsets()[b as usize] != cfg.succ.offsets()[b as usize + 1]);
        }
        let mut order = Vec::new();
        crate::compat::cpp_try!(vector::resize(&mut order, cfg.block_count as usize, 0u32,));
        for r in 0..cfg.rpo.len() {
            order[cfg.rpo[r] as usize] = r as u32;
        }
        for &b in &cfg.rpo {
            for k in cfg.succ.offsets()[b as usize]..cfg.succ.offsets()[b as usize + 1] {
                if order[cfg.succ.targets()[k as usize] as usize] <= order[b as usize] {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }
}

fn copies_code(context: &FunctionContext) -> bool {
    ((&context.program().symbols)[context.symbol as usize]
        .metadata
        .facts
        .flags
        & SF_COLD.0)
        == 0
}

// Trace the same four source pointer/copy steps, without following a new graph.
fn addressed_slot(body: &FunctionBody, mut v: Value) -> u32 {
    for _depth in 0..4 {
        if !v.is(ValueKind::Temp) || v.index as usize >= body.temps.len() {
            break;
        }
        let def = body.temps[v.index as usize].def;
        if def == kNoId {
            return kNoId;
        }
        let inst = &body.instructions[def as usize];
        if inst.op == Opcode::Addr {
            return if inst.ops[0].is(ValueKind::Slot) {
                inst.ops[0].index
            } else {
                kNoId
            };
        }
        if inst.op != Opcode::Index && !(inst.op == Opcode::Copy && inst.r#type.is_pointer()) {
            return kNoId;
        }
        v = inst.ops[0];
    }
    if v.is(ValueKind::Slot) {
        v.index
    } else {
        kNoId
    }
}

fn has_local_vector_self_pointer(body: &FunctionBody) -> Result<bool, BadAlloc> {
    const kVectorAggregateBytes: u64 = 256;
    const VECTOR_STORE: u8 = 1;
    const SELF_POINTER_STORE: u8 = 2;
    let mut stores = Vec::new();
    let instructions = InstructionWindow::new(body);
    for &b in &body.layout {
        let mut i = body.blocks[b as usize].first;
        while let Some(inst) = instructions.link(i) {
            i = inst.next;
            if inst.op != Opcode::Store
                || inst.flags & IF_VOLATILE.0 != 0
                || (!inst.r#type.is_vector() && !inst.r#type.is_pointer())
            {
                continue;
            }
            let slot = addressed_slot(body, inst.ops[1]);
            if slot == kNoId
                || !body.slots[slot as usize].r#type.is_object()
                || storage_bytes(body.slots[slot as usize].r#type) > kVectorAggregateBytes
            {
                continue;
            }
            if stores.is_empty() {
                vector::resize(&mut stores, body.slots.len(), 0)?;
            }
            if inst.r#type.is_vector() {
                stores[slot as usize] |= VECTOR_STORE;
            } else if addressed_slot(body, inst.ops[0]) == slot {
                stores[slot as usize] |= SELF_POINTER_STORE;
            }
            if stores[slot as usize] == VECTOR_STORE | SELF_POINTER_STORE {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

fn promote_loop_fields(
    context: &mut FunctionContext,
    loops_changed: bool,
) -> Result<bool, StringError> {
    {
        let body = &*context.body;
        let slots = &body.slots;
        if slots.is_empty() {
            return Ok(false);
        }
        let revisit = has_local_vector_self_pointer(body)?;
        let scalar = loops_changed
            && slots
                .iter()
                .any(|slot| slot.r#type.is_object() && storage_bytes(slot.r#type) <= 128);
        if !revisit && !scalar {
            return Ok(false);
        }
        let forwarded = revisit && run_pass(context, &FORWARD_MEMORY, c"forward_memory")?;
        if forwarded {
            run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
        }
        let first_new_field = context.body.slots.len() as SlotId;
        if !run_pass(context, &SPLIT_AGGREGATE_SLOTS, c"split_aggregate_slots")? {
            return Ok(forwarded);
        }
        run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
        context.conditional_float_fields_from = first_new_field;
        run_pass(context, &PROMOTE_SLOTS, c"promote_slots")?;
        context.conditional_float_fields_from = kNoId;
        scalar_rounds(context)?;
        Ok(true)
    }
}

fn calls_known_memory(context: &FunctionContext) -> Result<bool, BadAlloc> {
    let program = context.program();
    let body = &*context.body;
    let mut uses = Vec::<u8>::new();
    let mut note = |slot: u32, usage: u8| -> Result<bool, BadAlloc> {
        if slot == kNoId || slot as usize >= body.slots.len() {
            return Ok(false);
        }
        vector::resize(&mut uses, body.slots.len(), 0)?;
        uses[slot as usize] |= usage;
        Ok(uses[slot as usize] == 3)
    };
    let instructions = InstructionWindow::new(body);
    for &b in &body.layout {
        let mut i = body.blocks[b as usize].first;
        while let Some(inst) = instructions.link(i) {
            if (inst.op == Opcode::Load || inst.op == Opcode::CopyObject)
                && note(addressed_slot(body, inst.ops[0]), 2)?
            {
                return Ok(true);
            }
            if inst.op == Opcode::Call && inst.ops[0].is(ValueKind::Symbol) {
                let s = inst.ops[0].index as usize;
                if program.is_read_only(s as SymbolId)
                    || (s < program.function_writes.len() && program.function_writes[s].bytes != 0)
                {
                    return Ok(true);
                }
                if s < program.unkept_parameters.len() && program.unkept_parameters[s] != 0 {
                    for k in 0..inst.extra_count {
                        if unkept_argument(program, inst, k)
                            && note(
                                addressed_slot(
                                    body,
                                    body.operands[inst.extra_first.wrapping_add(k) as usize],
                                ),
                                1,
                            )?
                        {
                            return Ok(true);
                        }
                    }
                }
            }
            // (The body is borrowed shared: inst is still instruction i.)
            i = inst.next;
        }
    }
    Ok(false)
}

fn hoist_loops(context: &mut FunctionContext) -> Result<bool, StringError> {
    {
        let mut changed =
            crate::compat::cpp_try!(run_pass(context, &HOIST_LOOP_LOADS, c"hoist_loop_loads",));
        for _round in 0..kHoistRounds {
            if !(crate::compat::cpp_try!(run_pass(
                context,
                &HOIST_LOOP_INVARIANTS,
                c"hoist_loop_invariants",
            ))) {
                break;
            }
            changed = true;
            if !crate::compat::cpp_try!(run_pass(context, &HOIST_LOOP_LOADS, c"hoist_loop_loads",))
            {
                break;
            }
        }
        Ok(changed)
    }
}

fn finish_loops(
    context: &mut FunctionContext,
    options: &OptimizerOptions,
) -> Result<bool, StringError> {
    {
        let mut changed = false;
        let level = options.level;
        if level >= 3
            && !options.minimize_size
            && super::slot_promotion_cpp::has_final_address_candidate(context)
            && run_pass(context, &SPLIT_FINAL_ADDRESSES, c"split_final_addresses")?
        {
            run_pass(context, &PROMOTE_SLOTS, c"promote_slots")?;
            changed = true;
        }
        if level >= 3 && run_pass(context, &SEPARATE_LOOP_NESTS, c"separate_loop_nests")? {
            run_pass(context, &SIMPLIFY_VALUES, c"simplify_values")?;
            changed = true;
        }
        changed =
            crate::compat::cpp_try!(run_pass(context, &HOIST_LOOP_LOADS, c"hoist_loop_loads",))
                || changed;
        changed = crate::compat::cpp_try!(hoist_loops(context)) || changed;
        let copies = !options.minimize_size && copies_code(context);
        let fill_pass = if copies {
            &VERSION_FILL_LOOPS
        } else {
            &COLLAPSE_FILL_LOOPS
        };
        if crate::compat::cpp_try!(run_pass(context, fill_pass, c"version_fill_loops",)) {
            crate::compat::cpp_try!(run_pass(context, &SIMPLIFY_VALUES, c"simplify_values",));
            crate::compat::cpp_try!(run_pass(context, &CLEANUP_CFG, c"cleanup_cfg"));
            crate::compat::cpp_try!(run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code",));
            changed = true;
        }
        if level >= 3
            && crate::compat::cpp_try!(run_pass(
                context,
                &MERGE_LOOP_LATCHES,
                c"merge_loop_latches",
            ))
        {
            crate::compat::cpp_try!(run_pass(context, &REMOVE_LOOPS, c"remove_loops"));
            crate::compat::cpp_try!(run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code",));
            changed = true;
        }
        // (Last: the counters' facts hold for the instructions as they stand.)
        changed = crate::compat::cpp_try!(run_pass(
            context,
            &MARK_NO_WRAP_COUNTERS,
            c"mark_no_wrap_counters",
        )) || changed;
        // O3: rotated loops, what each pass loads anew and what the latch just
        // read meeting at the new header, where the preheader may load it once.
        if level >= 3
            && crate::compat::cpp_try!(run_pass(
                context,
                &MERGE_LOOP_ENTRIES,
                c"merge_loop_entries",
            ))
        {
            crate::compat::cpp_try!(run_pass(context, &SIMPLIFY_VALUES, c"simplify_values",));
        }
        // A cold function's loops still run when it does: they take the plain
        // rotation, a copy of a short test, and none of the larger copies.
        let rotate = if copies {
            &ROTATE_LOOPS_O3
        } else {
            &ROTATE_LOOPS
        };
        if level >= 3
            && !options.minimize_size
            && crate::compat::cpp_try!(run_pass(context, rotate, c"rotate_loops"))
        {
            crate::compat::cpp_try!(run_pass(context, &PROMOTE_SLOTS, c"promote_slots"));
            // (Latches now test what their headers read. A guard of literals goes.)
            crate::compat::cpp_try!(run_pass(
                context,
                &FOLD_NONZERO_TESTS,
                c"fold_nonzero_tests",
            ));
            crate::compat::cpp_try!(run_pass(context, &SIMPLIFY_VALUES, c"simplify_values",));
            crate::compat::cpp_try!(run_pass(context, &CLEANUP_CFG, c"cleanup_cfg"));
            if run_pass(context, &FORWARD_MEMORY, c"forward_memory")? {
                run_pass(context, &SIMPLIFY_VALUES, c"simplify_values")?;
            }
            crate::compat::cpp_try!(run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code",));
            if run_pass(context, &SEPARATE_LOOP_NESTS, c"separate_loop_nests")? {
                run_pass(context, &SIMPLIFY_VALUES, c"simplify_values")?;
            }
            crate::compat::cpp_try!(hoist_loops(context));
            changed = true;
        }
        // O3: a loop per value of a test it need not repeat, then what each copy's
        // straight code leaves.
        if level >= 3
            && copies
            && crate::compat::cpp_try!(run_pass(context, &UNSWITCH_LOOPS, c"unswitch_loops",))
        {
            crate::compat::cpp_try!(run_pass(context, &PROMOTE_SLOTS, c"promote_slots"));
            crate::compat::cpp_try!(run_pass(context, &CLEANUP_CFG, c"cleanup_cfg"));
            crate::compat::cpp_try!(run_pass(context, &SIMPLIFY_VALUES, c"simplify_values",));
            if run_pass(context, &FORWARD_MEMORY, c"forward_memory")? {
                run_pass(context, &SIMPLIFY_VALUES, c"simplify_values")?;
            }
            crate::compat::cpp_try!(run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code",));
            crate::compat::cpp_try!(run_pass(context, &CLEANUP_CFG, c"cleanup_cfg"));
            crate::compat::cpp_try!(run_pass(
                context,
                &HOIST_LOOP_INVARIANTS,
                c"hoist_loop_invariants",
            ));
            crate::compat::cpp_try!(hoist_loops(context));
            changed = true;
        }
        // O3: what each pass of a loop stores stays in a register; the exit's
        // store then reaches the loop around it.
        if level >= 3
            && crate::compat::cpp_try!(run_pass(
                context,
                &PROMOTE_LOOP_MEMORY,
                c"promote_loop_memory",
            ))
        {
            crate::compat::cpp_try!(run_pass(context, &PROMOTE_SLOTS, c"promote_slots"));
            crate::compat::cpp_try!(run_pass(context, &FORWARD_MEMORY, c"forward_memory"));
            run_pass(context, &SIMPLIFY_VALUES, c"simplify_values")?;
            crate::compat::cpp_try!(run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code",));
            crate::compat::cpp_try!(run_pass(context, &CLEANUP_CFG, c"cleanup_cfg"));
            changed = true;
        }
        // O3: swapped nests, then what their new inner loops leave behind.
        if level >= 3
            && crate::compat::cpp_try!(run_pass(context, &INTERCHANGE_LOOPS, c"interchange_loops",))
        {
            // (A load's address may be arithmetic the swap made invariant.)
            crate::compat::cpp_try!(run_pass(
                context,
                &HOIST_LOOP_INVARIANTS,
                c"hoist_loop_invariants",
            ));
            crate::compat::cpp_try!(hoist_loops(context));
            changed = true;
        }
        if level >= 3
            && crate::compat::cpp_try!(run_pass(context, &CACHE_LOOP_LOADS, c"cache_loop_loads",))
        {
            crate::compat::cpp_try!(run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code",));
            crate::compat::cpp_try!(run_pass(context, &SIMPLIFY_VALUES, c"simplify_values",));
            changed = true;
        }
        // O3: loops in lanes, then what their guards and exits leave.
        if level >= 3 {
            changed = crate::compat::cpp_try!(run_pass(
                context,
                &MARK_UNSIGNED_RANGES,
                c"mark_unsigned_ranges"
            )) || changed;
        }
        context.split_integer_reductions =
            options.split_integer_reductions && !options.minimize_size;
        let mut reshaped = false;
        let mut lanes = false;
        if level >= 3
            && copies
            && options.vectorize
            && crate::compat::cpp_try!(run_pass(context, &VECTORIZE_LOOPS, c"vectorize_loops",))
        {
            crate::compat::cpp_try!(run_pass(context, &SIMPLIFY_VALUES, c"simplify_values",));
            crate::compat::cpp_try!(run_pass(context, &CLEANUP_CFG, c"cleanup_cfg"));
            crate::compat::cpp_try!(run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code",));
            if super::passes_h::unrolls_vector_loops(context.program()) {
                for _round in 0..2 {
                    if !crate::compat::cpp_try!(run_pass(
                        context,
                        &UNROLL_VECTOR_LOOPS,
                        c"unroll_vector_loops"
                    )) {
                        break;
                    }
                    crate::compat::cpp_try!(run_pass(
                        context,
                        &SIMPLIFY_VALUES,
                        c"simplify_values"
                    ));
                    crate::compat::cpp_try!(run_pass(context, &CLEANUP_CFG, c"cleanup_cfg"));
                    crate::compat::cpp_try!(run_pass(
                        context,
                        &REMOVE_DEAD_CODE,
                        c"remove_dead_code"
                    ));
                }
            }
            run_pass(context, &HOIST_LOOP_INVARIANTS, c"hoist_loop_invariants")?;
            lanes = !is_wasm(context.program().target);
            reshaped = true;
            changed = true;
        }
        // O2: products of a counter, after everything that reads a loop's shape.
        if crate::compat::cpp_try!(run_pass(context, &REDUCE_STRENGTH, c"reduce_strength")) {
            crate::compat::cpp_try!(run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code",));
            changed = true;
        }
        if copies
            && crate::compat::cpp_try!(run_pass(
                context,
                &UNROLL_SHORT_LOOPS,
                c"unroll_short_loops"
            ))
        {
            if crate::compat::cpp_try!(run_pass(context, &SIMPLIFY_VALUES, c"simplify_values")) {
                crate::compat::cpp_try!(run_pass(context, &CLEANUP_CFG, c"cleanup_cfg"));
            }
            crate::compat::cpp_try!(run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code"));
            reshaped = level >= 3;
            changed = true;
        }
        if lanes {
            run_pass(context, &ADD_NEW_VALUES_FIRST, c"add_new_values_first")?;
        }
        // O3: an inner loop over a small array is now straight code, and what a
        // round of the outer loop stores there the next one loads.
        if reshaped && run_pass(context, &PROMOTE_LOOP_MEMORY, c"promote_loop_memory")? {
            run_pass(context, &PROMOTE_SLOTS, c"promote_slots")?;
            run_pass(context, &FORWARD_MEMORY, c"forward_memory")?;
            run_pass(context, &SIMPLIFY_VALUES, c"simplify_values")?;
            run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
            run_pass(context, &CLEANUP_CFG, c"cleanup_cfg")?;
        }
        if crate::compat::cpp_try!(run_pass(context, &WIDEN_COUNTERS, c"widen_counters")) {
            if level >= 3 {
                crate::compat::cpp_try!(run_pass(context, &SIMPLIFY_VALUES, c"simplify_values"));
            }
            crate::compat::cpp_try!(run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code",));
            changed = true;
        }
        if crate::compat::cpp_try!(run_pass(
            context,
            &SINK_COUNTER_STEPS,
            c"sink_counter_steps",
        )) {
            changed = true;
        }
        Ok(changed)
    }
}

fn names_symbol(body: &FunctionBody, marked: &[u8]) -> bool {
    for &b in &body.layout {
        let mut i = body.blocks[b as usize].first;
        while i != kNoId {
            let mut found = false;
            for_each_operand_const(body, &body.instructions[i as usize], |v| {
                found = found
                    || (v.is(ValueKind::Symbol)
                        && (v.index as usize) < marked.len()
                        && marked[v.index as usize] != 0);
                Ok::<_, std::convert::Infallible>(())
            })
            .unwrap();
            if found {
                return true;
            }
            i = body.instructions[i as usize].next;
        }
    }
    false
}

/// Takes apart the objects that only the way out of a panic keeps in memory.
/// The values of their fields go straight to where the object was copied, so
/// no round over the whole function has to follow.
fn part_way_out(context: &mut FunctionContext) -> Result<bool, StringError> {
    if context.no_eh()
        || !(context.body.slots.iter()).any(|slot| slot.r#type.is_object())
        || !run_pass(context, &PART_WAY_OUT, c"part_way_out")?
    {
        return Ok(false);
    }
    run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
    run_pass(context, &PROMOTE_SLOTS, c"promote_slots")?;
    Ok(true)
}

fn form_late_selects(context: &mut FunctionContext) -> Result<bool, StringError> {
    {
        // A single block cannot have distinct arms to merge.
        if context.body.layout.len() == 1 {
            return Ok(false);
        }
        let first_new = context.body.instructions.len();
        let mut changed = false;
        for _round in 0..kSelectRounds {
            let before = context.body.instructions.len();
            if !run_pass(context, &FORM_SELECTS, c"form_selects")? {
                break;
            }
            run_pass(context, &CLEANUP_CFG, c"cleanup_cfg")?;
            // Inlined reference returns can become selects of slot addresses
            // only here. Expose the values before considering the outer choice.
            if context.level >= 2
                && !context.body.slots.is_empty()
                && context.body.instructions[before..].iter().any(|inst| {
                    inst.op == Opcode::Select
                        && inst.r#type.is_pointer()
                        && inst.ops[1..].iter().all(|v| {
                            v.is(ValueKind::Temp)
                                && v.index >= context.body.parameter_count
                                && context
                                    .body
                                    .instructions
                                    .get(context.body.temps[v.index as usize].def as usize)
                                    .is_some_and(|def| {
                                        def.op == Opcode::Addr && def.ops[0].is(ValueKind::Slot)
                                    })
                        })
                })
                && run_pass(context, &FORWARD_MEMORY, c"forward_memory")?
            {
                run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
                run_pass(context, &PROMOTE_SLOTS, c"promote_slots")?;
                run_pass(context, &SIMPLIFY_VALUES, c"simplify_values")?;
                run_pass(context, &CLEANUP_CFG, c"cleanup_cfg")?;
            }
            changed = true;
        }
        if changed
            && (&context.body.instructions)[first_new..]
                .iter()
                .any(|inst| {
                    inst.op == Opcode::Select
                        && inst.r#type.is_integer()
                        && ((inst.ops[1].is(ValueKind::Integer)
                            && (inst.ops[2].is(ValueKind::Integer) || inst.ops[2] == inst.ops[0]))
                            || super::value_simplify_cpp::tagged_payload(&context.body, inst)
                                .is_some()
                            || super::value_simplify_cpp::rounded_quotient(&context.body, inst)
                                .is_some())
                })
            && run_pass(context, &SIMPLIFY_VALUES, c"simplify_values")?
        {
            run_pass(context, &CLEANUP_CFG, c"cleanup_cfg")?;
            run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
        }
        Ok(changed)
    }
}

/// The last passes over a function.
fn finish_function(
    finisher: &mut Finisher,
    findings: &Findings,
    symbol: SymbolId,
) -> Result<(), StringError> {
    let Finisher {
        program,
        stats,
        nounwind,
        unwritten,
        return_table_names,
        bit_tables,
    } = finisher;
    let Findings {
        options,
        sealed,
        moved,
    } = *findings;
    {
        let detail = program.symbols[symbol as usize].detail;
        let addressed = !program.functions[detail as usize]
            .body
            .get()
            .expect("finish_function: a definition's body")
            .code_labels
            .is_empty();
        if addressed && (options.level < 3 || options.minimize_size) || stays_as_is(program, symbol)
        {
            return Ok(());
        }
        let mut owned_context = DetachedContext::new(program, symbol, stats, options.level);
        with_context_pool(|pool| {
            let pooled = PooledContext::new(&mut owned_context, pool);
            let context = &mut *pooled.context;
            context.set_nounwind(Some(nounwind));
            context.set_unwritten(Some(unwritten));
            context.set_sealed(Some(sealed));
            context.set_bit_tables(if options.level >= 3 {
                Some(bit_tables)
            } else {
                None
            });
            context.set_return_table_names(Some(return_table_names));
            context.float_selects = options.level >= 3;
            context.finishing = true;
            take_options(context, options);
            // Rotation itself excludes loops containing an indirect entry.
            if addressed {
                let rotate = if options.level >= 3 && !options.minimize_size {
                    &ROTATE_LOOPS_O3
                } else {
                    &ROTATE_LOOPS
                };
                if copies_code(context) && run_pass(context, rotate, c"rotate_loops")? {
                    run_pass(context, &PROMOTE_SLOTS, c"promote_slots")?;
                }
                return Ok(());
            }
            // What a call's newly proved memory footprint no longer hides, and the
            // loads of globals the late static initialization gave data (and the
            // addresses of the stores it removed).
            let known = calls_known_memory(context)?;
            let mut changed = known
                && crate::compat::cpp_try!(run_pass(context, &FORWARD_MEMORY, c"forward_memory",));
            if known
                && options.level >= 3
                && !context.body.slots.is_empty()
                && is_linux64_or_wasm(context.program().target)
            {
                changed = run_pass(
                    context,
                    &super::copy_coalescing_cpp::FORWARD_RESULTS,
                    c"forward_results",
                )? || changed;
            }
            if let Some(moved) = moved
                && names_symbol(&context.body, moved)
            {
                crate::compat::cpp_try!(run_pass(context, &SIMPLIFY_VALUES, c"simplify_values",));
                changed = true;
            }
            finish_optimization_passes(context, options, changed)
        })
    }
}

fn finish_loop_optimizations(
    context: &mut FunctionContext,
    options: &OptimizerOptions,
    mut changed: bool,
) -> Result<(bool, bool), StringError> {
    let had_loops = if body_is_single_acyclic(&context.body) {
        false
    } else {
        crate::compat::cpp_try!(has_loop(context))
    };
    let loops_changed = had_loops && finish_loops(context, options)?;
    if had_loops && options.level >= 3 {
        changed = promote_loop_fields(context, loops_changed)? || changed;
    }
    if loops_changed {
        form_late_selects(context)?;
        changed = true;
    }
    if loops_changed && options.level >= 3 && !options.minimize_size {
        // Rotation copies a loop's first test in front of the loop, where
        // the values entering it are often known, and the exits of a
        // rotated or unrolled loop meet tests of what they carry out. The
        // loops have their final shape now, so those edges thread.
        for _round in 0..kLateThreadRounds {
            if !run_pass(context, &THREAD_JUMPS, c"thread_jumps")? {
                break;
            }
            run_pass(context, &CLEANUP_CFG, c"cleanup_cfg")?;
            // (A test of what enters on the one edge left can have an outcome.)
            if run_pass(context, &SIMPLIFY_VALUES, c"simplify_values")? {
                run_pass(context, &CLEANUP_CFG, c"cleanup_cfg")?;
            }
            run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
        }
    }
    if had_loops
        && options.level >= 3
        && run_pass(
            context,
            &PROMOTE_LATE_FLOAT_FIELDS,
            c"promote_late_float_fields",
        )?
    {
        scalar_rounds(context)?;
        changed = true;
    }
    if options.level >= 3
        && run_pass(
            context,
            &super::phi_equivalence_cpp::SPLIT_LATE_PHIS,
            c"split_late_phis",
        )?
    {
        scalar_rounds(context)?;
        changed = true;
    }
    if options.level >= 3
        && !options.minimize_size
        && !body_is_single_acyclic(&context.body)
        && copies_code(context)
        && run_pass(context, &COPY_DECIDED_PATHS, c"copy_decided_paths")?
    {
        scalar_rounds_of(context, 1)?;
        changed = true;
    }
    if options.level >= 3 && run_pass(context, &FOLD_BIT_RECURRENCES, c"fold_bit_recurrences")? {
        let sym_len = context.program().symbols.len();
        if let Some(nw) = context.nounwind_mut() {
            vector::resize(nw, sym_len, 0)?;
        }
        if let Some(uw) = context.unwritten_mut() {
            vector::resize(uw, sym_len, 0)?;
        }
        scalar_rounds(context)?;
        run_pass(context, &HOIST_LOOP_INVARIANTS, c"hoist_loop_invariants")?;
        changed = true;
    }
    if options.level >= 3
        && had_loops
        && !options.minimize_size
        && run_pass(
            context,
            &FORM_BYTE_RESULT_TABLES,
            c"form_byte_result_tables",
        )?
    {
        let sym_len = context.program().symbols.len();
        if let Some(nw) = context.nounwind_mut() {
            vector::resize(nw, sym_len, 0)?;
        }
        if let Some(uw) = context.unwritten_mut() {
            vector::resize(uw, sym_len, 0)?;
        }
        run_pass(context, &CLEANUP_CFG, c"cleanup_cfg")?;
        run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
        run_pass(context, &SIMPLIFY_VALUES, c"simplify_values")?;
        run_pass(context, &HOIST_LOOP_INVARIANTS, c"hoist_loop_invariants")?;
        changed = true;
    }
    let split = if options.vectorize {
        &super::field_access_cpp::SPLIT_LANE_WORDS
    } else {
        &super::field_access_cpp::SPLIT_WORDS
    };
    if options.level >= 3 && !options.minimize_size && run_pass(context, split, c"split_words")? {
        run_pass(context, &SIMPLIFY_VALUES, c"simplify_values")?;
        run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
        changed = true;
    }
    if options.level >= 3 && options.vectorize {
        changed = pack_lanes(context, had_loops)? || changed;
    }

    Ok((had_loops, changed))
}
fn resize_symbol_facts(context: &mut FunctionContext) -> Result<(), StringError> {
    let sym_len = context.program().symbols.len();
    if let Some(nw) = context.nounwind_mut() {
        vector::resize(nw, sym_len, 0)?;
    }
    if let Some(uw) = context.unwritten_mut() {
        vector::resize(uw, sym_len, 0)?;
    }

    Ok(())
}
fn finish_late_slot_cleanup(context: &mut FunctionContext<'_>) -> Result<bool, StringError> {
    let mut changed = false;
    if context.body.slots.len() >= 2
        && run_pass(
            context,
            &super::slot_promotion_cpp::SHARE_NONESCAPING_SLOTS,
            c"share_nonescaping_slots",
        )?
    {
        changed = true;
    }
    // Sharing can expose a second move into the caller's result.
    if !context.body.slots.is_empty()
        && exclusive_result_bytes(context.program(), context.symbol) != 0
    {
        for _ in 0..2 {
            if !run_pass(context, &NAME_RETURNED_SLOT_O3, c"name_returned_slot")? {
                break;
            }
            run_pass(context, &SIMPLIFY_VALUES, c"simplify_values")?;
            run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
            changed = true;
        }
    }
    Ok(changed)
}

fn join_checked_moves(
    context: &mut FunctionContext,
    options: &OptimizerOptions,
) -> Result<bool, StringError> {
    if options.minimize_size || !super::library_copies_cpp::has_snapshot_slot(&context.body) {
        return Ok(false);
    }
    let changed = run_pass(
        context,
        &super::library_copies_cpp::JOIN_CHECKED_MOVES,
        c"join_checked_moves",
    )?;
    if changed {
        // The address of the slot has no use left.
        run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
    }
    Ok(changed)
}

fn join_tests(
    context: &mut FunctionContext,
    options: &OptimizerOptions,
) -> Result<bool, StringError> {
    if body_is_single_acyclic(&context.body) {
        return Ok(false);
    }
    let join = if options.level >= 3 && !options.minimize_size {
        &JOIN_BRANCH_TESTS_O3
    } else {
        &JOIN_BRANCH_TESTS
    };
    if !run_pass(context, join, c"join_branch_tests")? {
        return Ok(false);
    }
    run_pass(context, &CLEANUP_CFG, c"cleanup_cfg")?;
    run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
    Ok(true)
}

fn finish_optimization_passes(
    context: &mut FunctionContext<'_>,
    options: &OptimizerOptions,
    mut changed: bool,
) -> Result<(), StringError> {
    if changed {
        crate::compat::cpp_try!(run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code",));
    }
    changed = (options.has_gnu_sincos
        && crate::compat::cpp_try!(run_pass(context, &COMBINE_SIN_COS, c"combine_sin_cos",)))
        || changed;
    changed = (options.level >= 2
        && !options.minimize_size
        && crate::compat::cpp_try!(run_pass(
            context,
            &GUARD_LIBRARY_MATH_CALLS,
            c"guard_library_math_calls",
        )))
        || changed;
    // i128 values as halves once the inliner has sized its callees whole
    // (a variable shift is a dozen i64 instructions): the halves' slots
    // promoted and a round over what that exposes.
    let expand = if options.level >= 3 && is_linux64(context.program().target) {
        &EXPAND_WIDE_INTEGERS_O3
    } else {
        &EXPAND_WIDE_INTEGERS
    };
    if crate::compat::cpp_try!(run_pass(context, expand, c"expand_wide_integers",)) {
        // An object that was written as one value has two fields now.
        if options.level >= 2
            && (context.body.slots.iter()).any(|slot| slot.r#type.is_object())
            && run_pass(context, &SPLIT_AGGREGATE_SLOTS, c"split_aggregate_slots")?
        {
            run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
        }
        crate::compat::cpp_try!(run_pass(context, &PROMOTE_SLOTS, c"promote_slots"));
        crate::compat::cpp_try!(scalar_rounds(context));
        changed = true;
    }
    changed = options.level >= 2 && part_way_out(context)? || changed;
    changed = options.level >= 2 && split_pairs(context)? || changed;
    // The last forwarding above can leave constants to fold.
    changed = fold_loaded_constants(context)? || changed;
    // Combine tests before forming selects or splitting the shared
    // word loads into separate field loads.
    if options.level >= 3
        && context.body.layout.len() > 1
        && run_pass(context, &JOIN_FIELD_TESTS, c"join_field_tests")?
    {
        run_pass(context, &CLEANUP_CFG, c"cleanup_cfg")?;
        run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
        changed = true;
    }
    if options.level >= 3
        && run_pass(
            context,
            &super::strength_reduction_cpp::LOWER_WIDE_INDEXES,
            c"lower_wide_indexes",
        )?
    {
        run_pass(context, &SIMPLIFY_VALUES, c"simplify_values")?;
        changed = true;
    }
    changed = form_late_selects(context)? || changed;
    if context.selects_fold {
        context.selects_fold = false;
        crate::compat::cpp_try!(run_pass(context, &SIMPLIFY_VALUES, c"simplify_values"));
        crate::compat::cpp_try!(run_pass(context, &CLEANUP_CFG, c"cleanup_cfg"));
        crate::compat::cpp_try!(run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code"));
    }
    let merge_tests = if options.level >= 3 && !options.minimize_size {
        &MERGE_VALUE_TESTS_O3
    } else {
        &MERGE_VALUE_TESTS
    };
    for _round in 0..kSelectRounds {
        if options.level < 2 || !run_pass(context, merge_tests, c"merge_value_tests")? {
            break;
        }
        run_pass(context, &CLEANUP_CFG, c"cleanup_cfg")?;
        run_pass(context, &SIMPLIFY_VALUES, c"simplify_values")?;
        run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
        changed = true;
    }
    let (had_loops, loops_updated) = finish_loop_optimizations(context, options, changed)?;
    changed = loops_updated;
    changed = crate::compat::cpp_try!(narrow_fields(
        context,
        options.level >= 3 && !options.minimize_size
    )) || changed;
    if options.level >= 3
        && !options.minimize_size
        && crate::compat::cpp_try!(run_pass(
            context,
            &SPLIT_GUARDED_RECORD,
            c"split_guarded_record"
        ))
    {
        crate::compat::cpp_try!(run_pass(context, &FORWARD_MEMORY, c"forward_memory"));
        crate::compat::cpp_try!(run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code"));
        changed = true;
    }
    let join_moves = if options.level >= 3 && options.vectorize {
        &JOIN_VECTOR_FIELD_MOVES
    } else {
        &JOIN_FIELD_MOVES
    };
    if options.level >= 2
        && crate::compat::cpp_try!(run_pass(context, join_moves, c"join_field_moves"))
    {
        crate::compat::cpp_try!(run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code"));
        changed = true;
    }
    if options.level >= 3
        && !context.body.slots.is_empty()
        && is_linux64_or_wasm(context.program().target)
        && run_pass(
            context,
            &super::copy_coalescing_cpp::FORWARD_ENTRY_COPY,
            c"forward_entry_copy",
        )?
    {
        run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
        changed = true;
    }
    // Sinking leaves an address on each of the two edges that joined tests
    // would share, but it also empties the block between other tests.
    changed = options.level >= 3 && join_tests(context, options)? || changed;
    changed = run_pass(context, &super::bit_tests::TEST_LOW_BITS, c"test_low_bits")? || changed;
    let target = context.program().target;
    let sink = if options.level >= 3 && (target == Target::Linux || is_wasm(target)) {
        &super::code_sinking_cpp::SINK_BRANCH_VALUES
    } else {
        &SINK_VALUES
    };
    changed = run_pass(context, sink, c"sink_values")? || changed;
    changed = crate::compat::cpp_try!(run_pass(
        context,
        &SCHEDULE_INTEGER_VALUES,
        c"schedule_integer_values",
    )) || changed;
    changed = crate::compat::cpp_try!(run_pass(context, &PLACE_STEPS, c"place_steps")) || changed;
    if had_loops
        && crate::compat::cpp_try!(run_pass(
            context,
            &WIDEN_ACCUMULATORS,
            c"widen_accumulators"
        ))
    {
        crate::compat::cpp_try!(run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code"));
        changed = true;
    }
    let hold_literals = if options.level >= 3 {
        &super::loop_literals_cpp::HOLD_LOOP_LITERALS_O3
    } else {
        &HOLD_LOOP_LITERALS
    };
    changed = crate::compat::cpp_try!(run_pass(context, hold_literals, c"hold_loop_literals",))
        || changed;
    changed = crate::compat::cpp_try!(run_pass(
        context,
        &ISSUE_LONG_LATENCY,
        c"issue_long_latency",
    )) || changed;
    if options.level >= 3 && super::target_model_h::is_x86_64(context.program().target) {
        changed = run_pass(
            context,
            &super::rare_reloads::LOAD_AGAIN_WHERE_RARE,
            c"load_again_where_rare",
        )? || changed;
    }
    changed = run_pass(context, &SINK_ADDRESSES, c"sink_addresses")? || changed;
    if had_loops
        && options.level >= 3
        && run_pass(
            context,
            &FORWARD_ADJACENT_LOOP_LOADS,
            c"forward_adjacent_loop_loads",
        )?
    {
        run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
        changed = true;
    }
    if run_pass(context, &LOAD_VECTOR_LITERALS, c"load_vector_literals")? {
        resize_symbol_facts(context)?;
        run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
        changed = true;
    }
    changed = options.level >= 2 && join_tests(context, options)? || changed;
    changed = add_code_for_speed(context, options)? || changed;
    if options.level >= 3
        && context.body.layout.len() >= 3
        && run_pass(
            context,
            &super::cfg_cleanup_cpp::MERGE_COLD_TRAPS,
            c"merge_cold_traps",
        )?
    {
        run_pass(context, &CLEANUP_CFG, c"cleanup_cfg")?;
        changed = true;
    }
    changed = join_checked_moves(context, options)? || changed;
    if options.level >= 3 && finish_late_slot_cleanup(context)? {
        // Two slots in a row can have become one.
        join_checked_moves(context, options)?;
        changed = true;
    }
    if options.level >= 3
        && context.body.layout.len() >= 3
        && run_pass(context, &super::cfg_cleanup_cpp::TAIL_MERGE, c"tail_merge")?
    {
        run_pass(context, &CLEANUP_CFG, c"cleanup_cfg")?;
        changed = true;
    }
    if had_loops && options.level >= 3 && !options.minimize_size {
        changed = end_counters(context)? || changed;
    }
    if had_loops
        && options.level >= 3
        && run_pass(
            context,
            &super::strength_reduction_cpp::SINK_HEADER_STEPS,
            c"sink_header_steps",
        )?
    {
        changed = true;
    }
    changed = join_vector_halves(context)? || changed;
    if had_loops && options.level >= 2 {
        changed = count_from_next(context)? || changed;
    }
    if options.level >= 2 {
        changed = test_signs(context)? || changed;
        changed = fit_arm_registers(context)? || changed;
    }
    if !changed {
        return Ok(());
    }
    crate::compat::cpp_try!(run_pass(
        context,
        &SPLIT_BRANCH_COMPARES,
        c"split_branch_compares",
    ));
    crate::compat::cpp_try!(context.compact_body());
    Ok(())
}

/// Late passes that make a function larger so that its common ways are short.
fn add_code_for_speed(
    context: &mut FunctionContext,
    options: &OptimizerOptions,
) -> Result<bool, StringError> {
    if options.level < 3
        || options.minimize_size
        || !copies_code(context)
        || !is_linux64_or_wasm(context.program().target)
    {
        return Ok(false);
    }
    let mut changed = false;
    if run_pass(
        context,
        &super::copy_coalescing_cpp::SPLIT_RESULT_STORES,
        c"split_result_stores",
    )? {
        run_pass(context, &CLEANUP_CFG, c"cleanup_cfg")?;
        changed = true;
    }
    if !body_is_single_acyclic(&context.body)
        && run_pass(context, &GUARD_SPARSE_SWITCHES, c"guard_sparse_switches")?
    {
        resize_symbol_facts(context)?;
        changed = true;
    }
    Ok(changed)
}

/// The scalar passes, repeated while they change a small body.
fn scalar_rounds(context: &mut FunctionContext) -> Result<(), StringError> {
    let large = super::function_ir_cpp::instruction_count(&context.body) > kRepeatedBody;
    scalar_rounds_of(context, if large { 1 } else { kScalarRounds })
}

fn scalar_rounds_of(context: &mut FunctionContext, rounds: u32) -> Result<(), StringError> {
    {
        // A one-block body has no control flow to propagate along or clean.
        if context.body.layout.len() == 1 {
            for _round in 0..kScalarRounds {
                let mut changed = crate::compat::cpp_try!(run_pass(
                    context,
                    &SIMPLIFY_VALUES,
                    c"simplify_values",
                ));
                changed =
                    crate::compat::cpp_try!(run_pass(context, &FORWARD_MEMORY, c"forward_memory",))
                        || changed;
                changed = crate::compat::cpp_try!(run_pass(
                    context,
                    &REMOVE_DEAD_CODE,
                    c"remove_dead_code",
                )) || changed;
                if !changed {
                    break;
                }
            }
            // Code after a noreturn call still goes.
            if crate::compat::cpp_try!(run_pass(context, &CLEANUP_CFG, c"cleanup_cfg"))
                && context.body.layout.len() == 1
            {
                crate::compat::cpp_try!(run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code",));
            }
            if context.body.layout.len() == 1 {
                return Ok(());
            }
        }
        crate::compat::cpp_try!(run_pass(
            context,
            &super::null_edges_cpp::PREDICT_CONSTANT_EDGES,
            c"predict_constant_edges"
        ));
        // Each slot split or loop rewrite starts another set of rounds.
        // On large graphs keep a first pass and a follow-up for the
        // opportunities it exposes before moving on to the next stage.
        for round in 0..rounds {
            if round >= 2 && context.level >= 3 && context.body.layout.len() > kRepeatedBlocks {
                break;
            }
            let mut changed = crate::compat::cpp_try!(run_pass(
                context,
                &PROPAGATE_CONSTANTS,
                c"propagate_constants",
            ));
            changed =
                crate::compat::cpp_try!(run_pass(context, &CLEANUP_CFG, c"cleanup_cfg")) || changed;
            changed =
                crate::compat::cpp_try!(run_pass(context, &SIMPLIFY_VALUES, c"simplify_values",))
                    || changed;
            changed =
                crate::compat::cpp_try!(run_pass(context, &FORWARD_MEMORY, c"forward_memory",))
                    || changed;
            changed =
                crate::compat::cpp_try!(run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code",))
                    || changed;
            changed = crate::compat::cpp_try!(run_pass(context, &THREAD_JUMPS, c"thread_jumps"))
                || changed;
            changed = crate::compat::cpp_try!(run_pass(
                context,
                &super::null_edges_cpp::DROP_NULL_EDGES,
                c"drop_null_edges"
            )) || changed;
            changed =
                crate::compat::cpp_try!(run_pass(context, &CLEANUP_CFG, c"cleanup_cfg")) || changed;
            if !changed {
                break;
            }
        }
        if context.ordered_version != context.version {
            if crate::compat::cpp_try!(super::cfg_cleanup_cpp::restore_definition_order(context,)) {
                context.version = context.version.wrapping_add(1);
            } else {
                context.ordered_version = context.version;
            }
        }
        crate::compat::cpp_try!(verify(context, c"restore_definition_order"));
        Ok(())
    }
}

fn finish_constant_probes(
    program: &mut Program,
    stats: &mut OptimizerStats,
    options: &OptimizerOptions,
) -> Result<bool, StringError> {
    let mut changed = false;
    // Copy order entries and instruction links so that no table entry or
    // instruction borrow spans literal insertion, a pass or compaction.
    for index in 0..program.order.len() {
        let symbol = program.order[index];
        let record = program.symbols[symbol as usize];
        if record.kind != SymbolKind::FunctionDefinition {
            continue;
        }
        let Some(body) = program.functions[record.detail as usize].body.get_mut() else {
            continue;
        };
        let mut found = false;
        for block_index in 0..body.layout.len() {
            let block = body.layout[block_index];
            let mut i = body.blocks[block as usize].first;
            while i != kNoId {
                let inst = &mut body.instructions[i as usize];
                if inst.op == Opcode::Unary && inst.sub == UnaryOp::IsConstant.0 {
                    inst.op = Opcode::Const;
                    inst.sub = 0;
                    let bits = Literal {
                        low: u64::from(inst.ops[0].is(ValueKind::Integer)),
                        high: 0,
                    };
                    let value = literal_value(body, ValueKind::Integer, TypeKind::Void, bits)?;
                    body.instructions[i as usize].ops[0] = value;
                    found = true;
                }
                i = body.instructions[i as usize].next;
            }
        }
        if !found {
            continue;
        }
        {
            let mut owned_context = DetachedContext::new(program, symbol, stats, options.level);
            with_context_pool(|pool| -> Result<(), StringError> {
                let pooled = PooledContext::new(&mut owned_context, pool);
                let context = &mut *pooled.context;
                take_options(context, options);
                if context.body.code_labels.is_empty() {
                    scalar_rounds(context)?;
                } else {
                    run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
                }
                context.compact_body()?;
                Ok(())
            })?;
        }
        changed = true;
    }
    Ok(changed)
}

static NAME_RETURNED_SLOT: PassFunction = PassFunction {
    run: super::copy_coalescing_cpp::name_returned_slot,
};
static NAME_RETURNED_SLOT_O3: PassFunction = PassFunction {
    run: super::copy_coalescing_cpp::name_returned_slot_o3,
};

pub fn parse_inline_limit(
    text: &ByteString,
    limits: &mut InlineLimits,
) -> Result<bool, StringError> {
    let Some(equals) = text.as_bytes().iter().position(|&c| c == b'=') else {
        return Ok(false);
    };
    if equals + 1 >= text.len() {
        return Ok(false);
    }
    let name = crate::compat::cpp_try!(ByteString::from_bytes(&text.as_bytes()[..equals]));
    let value = crate::compat::cpp_try!(ByteString::from_bytes(&text.as_bytes()[equals + 1..]));
    for &c in value.as_bytes() {
        if !c.is_ascii_digit() {
            return Ok(false);
        }
    }
    let parsed = crate::number_conversion::unsigned_long(&value);
    if parsed == 0 || parsed > 0xffffffff {
        return Ok(false);
    }
    let n = parsed as u32;
    if name.as_bytes() == b"caller-budget" {
        limits.caller_budget = n;
    } else if name.as_bytes() == b"once-cap" {
        limits.once_cap = n;
    } else if name.as_bytes() == b"once-caller-budget" {
        limits.once_caller_budget = n;
    } else if name.as_bytes() == b"hint-late-cap" {
        limits.hint_late_cap = n;
    } else if name.as_bytes() == b"allowance" {
        limits.allowance = n;
    } else if name.as_bytes() == b"hint-allowance" {
        limits.hint_allowance = n;
    } else if name.as_bytes() == b"partial-cap" {
        limits.partial_cap = n;
    } else if name.as_bytes() == b"partial-hint-cap" {
        limits.partial_hint_cap = n;
    } else {
        return Ok(false);
    }
    Ok(true)
}

// std::function stores this reference-capturing lambda on the heap.
// Rust closures are stack values, so retain its original fallible owner,
// with the identities it captures, and its lifetime explicitly. The callbacks
// borrow the same owners directly (or take them from the wave's arguments).
#[repr(C)]
struct SimplifyCaptures([usize; 8]);

fn finish_exception_effects(
    program: &mut Program,
    stats: &mut OptimizerStats,
    options: &OptimizerOptions,
    threads: Threads,
) -> Result<(), StringError> {
    let mut graph = CallGraph::default();
    build_call_graph(program, &mut graph, false, threads)?;
    let mut nounwind = Vec::new();
    vector::assign(&mut nounwind, program.symbols.len(), 0u8)?;
    for &f in &graph.bottom_up {
        let id = graph.functions[f as usize];
        let symbol = &program.symbols[id as usize];
        if symbol.metadata.facts.binding == SBM_WEAK
            || !program.functions[symbol.detail as usize]
                .body
                .get()
                .expect("finish_exception_effects: a graph definition's body")
                .code_labels
                .is_empty()
        {
            continue;
        }
        {
            let mut owned_context = DetachedContext::new(program, id, stats, options.level);
            with_context_pool(|pool| -> Result<(), StringError> {
                let pooled = PooledContext::new(&mut owned_context, pool);
                let context = &mut *pooled.context;
                context.set_nounwind(Some(&mut nounwind));
                take_options(context, options);
                if run_pass(context, &STRIP_DEAD_REGIONS, c"strip_dead_regions")? {
                    run_pass(context, &CLEANUP_CFG, c"cleanup_cfg")?;
                    run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
                    context.compact_body()?;
                }
                let proven = proves_nounwind(context, true);
                if let Some(nw) = context.nounwind_mut() {
                    nw[id as usize] = u8::from(proven);
                }
                Ok(())
            })?;
        }
    }
    record_nounwind_calls(program, &graph.functions, &nounwind)?;
    Ok(())
}

/// Lets the ways out of a function share what they have in common.
fn merge_exits(
    finisher: &mut Finisher,
    findings: &Findings,
    symbol: SymbolId,
) -> Result<(), StringError> {
    let options = findings.options;
    let (program, stats) = (&mut *finisher.program, &mut *finisher.stats);
    let mut owned_context = DetachedContext::new(program, symbol, stats, options.level);
    with_context_pool(|pool| {
        let pooled = PooledContext::new(&mut owned_context, pool);
        let context = &mut *pooled.context;
        take_options(context, options);
        let (merged, created_slot) = super::cfg_cleanup_cpp::tail_merge_pre_inline(context)?;
        if merged {
            run_pass(context, &CLEANUP_CFG, c"cleanup_cfg")?;
        }
        if created_slot {
            run_pass(context, &PROMOTE_SLOTS, c"promote_slots")?;
            run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
        }
        Ok(())
    })
}

/// Turns the definitions of imported functions back into declarations, as they
/// were only there for their bodies to be inlined. Returns whether any was left.
fn drop_imported_bodies(program: &mut Program) -> bool {
    let mut dropped = false;
    for &id in program.order.iter() {
        let symbol = &mut program.symbols[id as usize];
        if symbol.metadata.facts.dll == DLL_IMPORT && symbol.kind == SymbolKind::FunctionDefinition
        {
            program.functions[symbol.detail as usize].body.reset(None);
            symbol.kind = SymbolKind::FunctionDeclaration;
            // The other image has to define it; a weak name could stay null.
            symbol.metadata.facts.binding = SBM_DEFAULT;
            dropped = true;
        }
    }
    dropped
}

fn inline_program(
    program: &mut Program,
    options: &OptimizerOptions,
    stats: &mut OptimizerStats,
    budgets: &mut super::inliner_h::InlineBudgets,
    (original, unrolled): (&mut Vec<u32>, &mut Vec<u32>),
    facts: InlineFacts<'_>,
) -> Result<(), StringError> {
    let level = options.level;
    let InlineFacts {
        nounwind,
        unwritten,
        sealed,
        return_table_names,
        threads,
    } = facts;
    if level >= 3 {
        crate::compat::cpp_try!(super::interprocedural_cpp::propagate_cold_functions(
            program, threads
        ));
        // Collapse duplicate early-exit drop ladders (e.g. repeated `?` /
        // destructor chains) before the first inline wave expands leaf
        // destructors (`Vec::drop` / `free`) into every exit path.
        let has_exits = |body: BodyRef<'_>| body.layout.len() >= 4 && body.code_labels.is_empty();
        let eligible = |&symbol: &SymbolId| {
            is_open(program, symbol) && program.body_of(symbol).is_some_and(has_exits)
        };
        let symbols: Vec<SymbolId> = program.order.iter().copied().filter(eligible).collect();
        let finisher = Finisher {
            program,
            stats,
            nounwind,
            unwritten,
            return_table_names,
            bit_tables: BitTablePool::default(),
        };
        let findings = Findings {
            options,
            sealed,
            moved: None,
        };
        visit_functions(finisher, &findings, threads, (&symbols, merge_exits))?;
    }
    simplify_inline_wave(
        program,
        options,
        stats,
        super::inliner_h::InlineWave::Ordinary,
        budgets,
        (original, unrolled),
        InlineFacts {
            nounwind,
            unwritten,
            sealed,
            return_table_names,
            threads,
        },
    )?;
    prune_unreachable(program, stats, false, true, threads)?;
    if drop_imported_bodies(program) {
        prune_unreachable(program, stats, false, true, threads)?;
    }
    if level >= 2 && !options.minimize_size {
        crate::compat::cpp_try!(
            super::virtual_calls_cpp::speculate_virtual_calls_on_threads(program, stats, threads)
        );
    }
    if level >= 2
        && !options.minimize_size
        && crate::compat::cpp_try!(super::interprocedural_cpp::copy_for_callees(
            program, stats, threads
        ))
    {
        crate::compat::cpp_try!(vector::resize(original, program.symbols.len(), 0u32,));
        crate::compat::cpp_try!(vector::resize(nounwind, program.symbols.len(), 0u8,));
    }
    simplify_inline_wave(
        program,
        options,
        stats,
        super::inliner_h::InlineWave::Once,
        budgets,
        (original, unrolled),
        InlineFacts {
            nounwind,
            unwritten,
            sealed,
            return_table_names,
            threads,
        },
    )?;
    prune_unreachable(program, stats, false, true, threads)?;
    if level >= 3 && !options.minimize_size && is_linux64_or_wasm(program.target) {
        super::interprocedural_h::share_query_misses(
            program,
            |p, s, body| compact_body(p.debug.get_mut(), s, body),
            |p, s| {
                simplify_function(
                    p,
                    s,
                    stats,
                    options,
                    (nounwind, unwritten, sealed),
                    return_table_names,
                    unrolled,
                )
            },
        )?;
    }
    simplify_inline_wave(
        program,
        options,
        stats,
        super::inliner_h::InlineWave::Late,
        budgets,
        (original, unrolled),
        InlineFacts {
            nounwind,
            unwritten,
            sealed,
            return_table_names,
            threads,
        },
    )?;
    if level >= 3 && !options.minimize_size && !super::target_model_h::is_wasm(program.target) {
        // Every size and profitability decision is made. A private
        // function that still has one call can move into it: the
        // merged caller is not copied again and the original goes
        // away, whatever the two sizes are.
        prune_unreachable(program, stats, false, true, threads)?;
        budgets.absorb_single = true;
        simplify_inline_wave(
            program,
            options,
            stats,
            super::inliner_h::InlineWave::Once,
            budgets,
            (original, unrolled),
            InlineFacts {
                nounwind,
                unwritten,
                sealed,
                return_table_names,
                threads,
            },
        )?;
    }

    Ok(())
}
pub fn optimize_program(
    program: &mut Program,
    options: &OptimizerOptions,
    stats_out: Option<&mut OptimizerStats>,
) -> Result<(), StringError> {
    mark_object_roots(program);
    let mut local = OptimizerStats::default();
    // The statistics count one thread's work, and a verified pass finds the
    // whole program.
    let threads = if stats_out.is_some() || options.verify_passes {
        Threads::ONE
    } else {
        options.threads
    };
    let counted = stats_out.is_some();
    let stats = stats_out.unwrap_or(&mut local);
    let start = crate::compat::host_metrics::steady_now();
    if counted {
        count_program(program, &mut stats.instructions_in, &mut stats.blocks_in);
    }
    if options.level > 0 {
        let (mut original, input_size) =
            prepare_program_optimization(program, options, stats, threads)?;
        let level = options.level;
        let mut nounwind = Vec::new();
        crate::compat::cpp_try!(vector::resize(&mut nounwind, program.symbols.len(), 0u8));
        let mut unwritten = Vec::new();
        let mut moved = Vec::new();
        let mut sealed = Vec::new();
        // (The block keeps the source's destruction order of the locals below.)
        {
            crate::compat::cpp_try!(super::static_init_cpp::initialize_statically_on_threads(
                program,
                &mut unwritten,
                None,
                threads,
            ));
            crate::compat::cpp_try!(super::function_ir_cpp::find_sealed_globals_on_threads(
                program,
                &mut sealed,
                threads,
            ));
            let mut return_table_names = 0u32;
            let mut unrolled = Vec::<u32>::new();
            let _simplify = crate::compat::cpp_try!(Owned::try_new_with(|| {
                Ok::<_, BadAlloc>(SimplifyCaptures([0; 8]))
            }));
            let mut budgets = initial_inline_budgets(input_size);
            inline_program(
                program,
                options,
                stats,
                &mut budgets,
                (&mut original, &mut unrolled),
                InlineFacts {
                    nounwind: &mut nounwind,
                    unwritten: &mut unwritten,
                    sealed: &sealed,
                    return_table_names: &mut return_table_names,
                    threads,
                },
            )?;
            // The callbacks carry BadAlloc. Another error is kept beside it.
            let mut callback_error = None;
            if level >= 2 {
                let elide = |p: &mut Program,
                             st: &mut OptimizerStats,
                             s: SymbolId|
                 -> Result<(), BadAlloc> {
                    simplify_function(
                        p,
                        s,
                        st,
                        options,
                        (&mut nounwind, &mut unwritten, &sealed),
                        &mut return_table_names,
                        &mut unrolled,
                    )
                    .map_err(|e| {
                        callback_error = Some(e);
                        BadAlloc
                    })
                };
                let changed = super::private_allocations_cpp::elide_private_allocations(
                    program, stats, elide,
                );
                let changed = match changed {
                    Ok(v) => v,
                    Err(e) => return Err(callback_error.unwrap_or(e)),
                };
                if changed {
                    vector::resize(&mut original, program.symbols.len(), 0u32)?;
                    vector::resize(&mut nounwind, program.symbols.len(), 0u8)?;
                    prune_unreachable(program, stats, false, true, threads)?;
                }
            }
            if level >= 2 {
                super::interprocedural_cpp::forward_calls_on_threads(program, stats, threads)?;
            }
            prune_unreachable(program, stats, false, true, threads)?;
            simplify_exposed(
                program,
                options,
                stats,
                InlineFacts {
                    nounwind: &mut nounwind,
                    unwritten: &mut unwritten,
                    sealed: &sealed,
                    return_table_names: &mut return_table_names,
                    threads,
                },
            )?;
            if level >= 3 {
                crate::compat::cpp_try!(super::interprocedural_cpp::propagate_cold_functions(
                    program, threads
                ));
            }
            if level >= 2 {
                crate::compat::cpp_try!(super::interprocedural_cpp::infer_function_memory_with(
                    program,
                    level >= 3,
                    threads,
                ));
            }
            let moved_late = level >= 2
                && crate::compat::cpp_try!(
                    super::static_init_cpp::initialize_statically_on_threads(
                        program,
                        &mut unwritten,
                        Some(&mut moved),
                        threads,
                    )
                );
            if level >= 2 {
                crate::compat::cpp_try!(super::function_ir_cpp::find_sealed_globals_on_threads(
                    program,
                    &mut sealed,
                    threads,
                ));
            }
            if level >= 2 {
                let finisher = Finisher {
                    program,
                    stats,
                    nounwind: &mut nounwind,
                    unwritten: &mut unwritten,
                    return_table_names: &mut return_table_names,
                    bit_tables: BitTablePool::default(),
                };
                let findings = Findings {
                    options,
                    sealed: &sealed,
                    moved: moved_late.then_some(&moved),
                };
                let symbols: Vec<SymbolId> = (0..finisher.program.symbols.len() as u32)
                    .filter(|&symbol| is_open(finisher.program, symbol))
                    .collect();
                visit_functions(finisher, &findings, threads, (&symbols, finish_function))?;
            }
            if options.minimize_size && super::target_model_h::is_wasm(program.target) {
                finish_exception_effects(program, stats, options, threads)?;
            }
        }
    }
    finish_program_optimization(program, options, stats, threads)?;
    if counted {
        count_program(program, &mut stats.instructions_out, &mut stats.blocks_out);
    }
    let elapsed =
        crate::compat::host_metrics::steady_now().wrapping_sub(start) as f64 / 1_000_000.0;
    #[cfg(not(feature = "telemetry-off"))]
    {
        stats.optimize_ms = elapsed;
    }
    #[cfg(feature = "telemetry-off")]
    {
        stats.optimize_ms.assign(elapsed);
    }
    Ok(())
}

fn initial_inline_budgets(input_size: u64) -> super::inliner_h::InlineBudgets {
    let mut budgets = super::inliner_h::InlineBudgets::default();
    budgets.force_unit = input_size.max(10240);
    budgets.growth_unit = 2u64.wrapping_mul(budgets.force_unit);
    budgets.once_unit = 2u64.wrapping_mul(budgets.force_unit);
    budgets.nest_unit = 2u64.wrapping_mul(budgets.force_unit);

    budgets
}

fn mark_object_roots(program: &mut Program) {
    for binding in &program.function_bindings {
        if !binding.imported && (binding.symbol as usize) < program.symbols.len() {
            program.symbols[binding.symbol as usize]
                .metadata
                .facts
                .flags |= SF_OBJECT_ROOT.0;
        }
    }
}

struct InlineFacts<'a> {
    nounwind: &'a mut Vec<u8>,
    unwritten: &'a mut Vec<u8>,
    sealed: &'a Vec<u8>,
    return_table_names: &'a mut u32,
    threads: Threads,
}
fn simplify_inline_wave(
    program: &mut Program,
    options: &OptimizerOptions,
    stats: &mut OptimizerStats,
    stage: super::inliner_h::InlineWave,
    budgets: &mut super::inliner_h::InlineBudgets,
    (original, unrolled): (&[u32], &mut Vec<u32>),
    facts: InlineFacts<'_>,
) -> Result<(), StringError> {
    let sealed = facts.sealed;
    // A thread's own copies: what a function would add to them waits for
    // its turn.
    let unwritten = if facts.threads == Threads::ONE {
        Vec::new()
    } else {
        facts.unwritten.clone()
    };
    let simplify = || -> Box<super::inliner_h::Simplify<'_>> {
        let mut unwritten = unwritten.clone();
        Box::new(move |p, st, ur, nw, s| {
            let facts = (nw, &mut unwritten, sealed);
            simplify_function(p, s, st, options, facts, &mut 0, ur).map_err(|_| BadAlloc)
        })
    };
    let team = super::inliner_h::Team {
        threads: facts.threads,
        simplify: &simplify,
    };
    // An error's message, which can go from thread to thread.
    let mut message = None;
    let mut wave = |p: &mut Program,
                    st: &mut OptimizerStats,
                    ur: &mut Vec<u32>,
                    nw: &mut Vec<u8>,
                    s: SymbolId|
     -> Result<(), BadAlloc> {
        simplify_function(
            p,
            s,
            st,
            options,
            (nw, facts.unwritten, sealed),
            facts.return_table_names,
            ur,
        )
        .map_err(|e| {
            if let StringError::Length(e) = e {
                message = Some(e.what().to_bytes().to_vec());
            }
            BadAlloc
        })
    };
    let result = super::inliner_cpp::run_inline_wave(
        program,
        options,
        stats,
        stage,
        budgets,
        (original, unrolled),
        (facts.nounwind, &mut wave),
        Some(&team),
    );
    match (result, message) {
        (Ok(()), _) => Ok(()),
        (Err(_), Some(message)) => Err(StringError::Length(crate::compat::RuntimeError::new(
            &message,
        )?)),
        (Err(e), None) => Err(e.into()),
    }
}

fn prepare_program_optimization(
    program: &mut Program,
    options: &OptimizerOptions,
    stats: &mut OptimizerStats,
    threads: Threads,
) -> Result<(Vec<u32>, u64), StringError> {
    super::object_aliases_cpp::canonicalize_object_aliases(program)?;
    crate::compat::cpp_try!(normalize_word_offsets(program, threads));
    if options.merge_functions {
        super::function_merging::merge_identical_functions(program, stats, threads)?;
        if options.verify_passes {
            verify_program_pass(
                program,
                c"merge-functions",
                None,
                options.verify_dump.as_bytes(),
            )?;
        }
    }
    // Reuse the per-function census for the post-merge inline budget.
    let mut input_size = 0u64;
    program.read_only_functions.clear();
    program.function_writes.clear();
    program.unkept_parameters.clear();
    crate::compat::cpp_try!(find_allocation_functions(program));
    let count = program.symbols.len();
    let threads = threads.for_load(program.functions.len(), THREAD_LOAD);
    let sizes = map_each(threads, count, |s| {
        let open = is_open(program, s as SymbolId);
        let body = open.then(|| program.body_of(s as SymbolId)).flatten();
        Ok::<_, BadAlloc>(body.map(|body| instruction_count(&body)))
    })?;
    let mut original = Vec::new();
    vector::resize(&mut original, count, 0u32)?;
    for (s, size) in sizes.into_iter().enumerate() {
        if let Some(size) = size {
            input_size = input_size.wrapping_add(size);
            original[s] = size as u32;
            #[cfg(not(feature = "telemetry-off"))]
            {
                stats.functions = stats.functions.wrapping_add(1);
            }
            #[cfg(feature = "telemetry-off")]
            {
                stats.functions.pre_increment();
            }
        }
    }
    crate::compat::cpp_try!(
        super::aggregate_boundaries_cpp::scalarize_aggregate_boundaries_on_threads(
            program, threads
        )
    );
    crate::compat::cpp_try!(materialize_storage_arguments_program(program, threads));

    Ok((original, input_size))
}

fn finish_o1_function(
    finisher: &mut Finisher,
    findings: &Findings,
    symbol: SymbolId,
) -> Result<(), StringError> {
    let options = findings.options;
    let (program, stats) = (&mut *finisher.program, &mut *finisher.stats);
    let mut owned_context = DetachedContext::new(program, symbol, stats, options.level);
    with_context_pool(|pool| -> Result<(), StringError> {
        let pooled = PooledContext::new(&mut owned_context, pool);
        let context = &mut *pooled.context;
        take_options(context, options);
        let mut changed = false;
        for _round in 0..kSelectRounds {
            if !crate::compat::cpp_try!(run_pass(context, &FORM_SELECTS, c"form_selects")) {
                break;
            }
            crate::compat::cpp_try!(run_pass(context, &CLEANUP_CFG, c"cleanup_cfg"));
            changed = true;
        }
        if changed {
            crate::compat::cpp_try!(scalar_rounds(context));
        }
        changed = (crate::compat::cpp_try!(has_loop(context))
            && crate::compat::cpp_try!(run_pass(
                context,
                &SINK_COUNTER_STEPS,
                c"sink_counter_steps"
            )))
            || changed;
        changed = crate::compat::cpp_try!(narrow_fields(context, false)) || changed;
        // Level one finishes here. Only higher levels reach finish_function.
        changed = join_checked_moves(context, options)? || changed;
        if changed {
            crate::compat::cpp_try!(context.compact_body());
        }
        Ok(())
    })
}

fn finish_program_optimization(
    program: &mut Program,
    options: &OptimizerOptions,
    stats: &mut OptimizerStats,
    threads: Threads,
) -> Result<(), StringError> {
    if options.level == 1 {
        let symbols: Vec<SymbolId> = program
            .order
            .iter()
            .copied()
            .filter(|&symbol| {
                is_open(program, symbol)
                    && program
                        .body_of(symbol)
                        .is_some_and(|body| body.code_labels.is_empty())
                    && !stays_as_is(program, symbol)
            })
            .collect();
        let mut nounwind = Vec::new();
        let mut unwritten = Vec::new();
        let sealed = Vec::new();
        let mut return_table_names = 0u32;
        let finisher = Finisher {
            program,
            stats,
            nounwind: &mut nounwind,
            unwritten: &mut unwritten,
            return_table_names: &mut return_table_names,
            bit_tables: BitTablePool::default(),
        };
        let findings = Findings {
            options,
            sealed: &sealed,
            moved: None,
        };
        visit_functions(finisher, &findings, threads, (&symbols, finish_o1_function))?;
    }
    let probes_resolved = program.deferred_constant_probes
        && options.level >= 1
        && finish_constant_probes(program, stats, options)?;
    let c_reachability = options.prune_private_c_data
        && options.level >= 1
        && program.target == super::target_model_h::Target::AArch64Linux;
    let globals_pruned = !c_reachability
        && options.prune_private_c_data
        && options.level >= 1
        && prune_private_constant_data(program)?;
    if probes_resolved || globals_pruned || c_reachability {
        prune_unreachable(program, stats, c_reachability, true, threads)?;
    }
    // The first fold compared the functions as they were written. Copies of
    // one generic function for types of one layout differ there in the
    // callees they name, and are the same code once those are inlined and
    // the bodies simplified: fold what optimization left identical.
    if options.merge_functions && options.level >= 2 {
        super::function_merging::merge_identical_functions(program, stats, threads)?;
        if options.verify_passes {
            verify_program_pass(
                program,
                c"merge-optimized-functions",
                None,
                options.verify_dump.as_bytes(),
            )?;
        }
    }
    Ok(())
}

pub fn describe_stats(s: &OptimizerStats) -> Result<ByteString, StringError> {
    let out = crate::compat::stream::DiagnosticStream::new();
    #[cfg(not(feature = "telemetry-off"))]
    let mut out = out;
    #[cfg(not(feature = "telemetry-off"))]
    {
        out.insert(b"pa33_opt_stats functions=");
        out.insert_size(s.functions as usize);
        out.insert(b" instructions_in=");
        out.insert_size(s.instructions_in as usize);
        out.insert(b" instructions_out=");
        out.insert_size(s.instructions_out as usize);
        out.insert(b" blocks_in=");
        out.insert_size(s.blocks_in as usize);
        out.insert(b" blocks_out=");
        out.insert_size(s.blocks_out as usize);
        out.insert(b" folded=");
        out.insert_size(s.folded as usize);
        out.insert(b" propagated=");
        out.insert_size(s.propagated as usize);
        out.insert(b" reused=");
        out.insert_size(s.reused as usize);
        out.insert(b" dead=");
        out.insert_size(s.dead as usize);
        out.insert(b" branches_folded=");
        out.insert_size(s.branches_folded as usize);
        out.insert(b" blocks_removed=");
        out.insert_size(s.blocks_removed as usize);
        out.insert(b" blocks_merged=");
        out.insert_size(s.blocks_merged as usize);
        out.insert(b" slots_promoted=");
        out.insert_size(s.slots_promoted as usize);
        out.insert(b" phis_inserted=");
        out.insert_size(s.phis_inserted as usize);
        out.insert(b" calls_inlined=");
        out.insert_size(s.calls_inlined as usize);
        out.insert(b" calls_forwarded=");
        out.insert_size(s.calls_forwarded as usize);
        out.insert(b" inlined_instructions=");
        out.insert_size(s.inlined_instructions as usize);
        out.insert(b" functions_pruned=");
        out.insert_size(s.functions_pruned as usize);
        out.insert(b" functions_merged=");
        out.insert_size(s.functions_merged as usize);
        out.insert(b" instructions_merged=");
        out.insert_size(s.instructions_merged as usize);
        out.insert(b" duplicates_observed=");
        out.insert_size(s.duplicates_observed as usize);
        out.insert(b" duplicates_retained_binding=");
        out.insert_size(s.duplicates_retained_binding as usize);
        out.insert(b" loads_reused=");
        out.insert_size(s.loads_reused as usize);
        out.insert(b" stores_removed=");
        out.insert_size(s.stores_removed as usize);
        out.insert(b" loops_removed=");
        out.insert_size(s.loops_removed as usize);
        out.insert(b" loops_unrolled=");
        out.insert_size(s.loops_unrolled as usize);
        out.insert(b" bit_recurrences_folded=");
        out.insert_size(s.bit_recurrences_folded as usize);
        out.insert(b" bit_table_bytes=");
        out.insert_size(s.bit_table_bytes as usize);
        out.insert(b" invariants_hoisted=");
        out.insert_size(s.invariants_hoisted as usize);
        out.insert(b" stores_sunk=");
        out.insert_size(s.stores_sunk as usize);
        out.insert(b" loops_vectorized=");
        out.insert_size(s.loops_vectorized as usize);
        out.insert(b" loops_interchanged=");
        out.insert_size(s.loops_interchanged as usize);
        out.insert(b" loops_unswitched=");
        out.insert_size(s.loops_unswitched as usize);
        out.insert(b" counters_shifted=");
        out.insert_size(s.counters_shifted as usize);
        out.insert(b" counters_widened=");
        out.insert_size(s.counters_widened as usize);
        out.insert(b" multiplies_reduced=");
        out.insert_size(s.multiplies_reduced as usize);
        out.insert(b" tail_calls_removed=");
        out.insert_size(s.tail_calls_removed as usize);
        out.insert(b" math_calls_shared=");
        out.insert_size(s.math_calls_shared as usize);
        out.insert(b" specialized=");
        out.insert_size(s.specialized as usize);
        out.insert(b" calls_speculated=");
        out.insert_size(s.calls_speculated as usize);
        out.insert(b" optimize_ms=");
        let mut buffer = [0u8; 64];
        out.insert(crate::compat::host_metrics::default_float(
            s.optimize_ms,
            &mut buffer,
        ));
    }
    #[cfg(feature = "telemetry-off")]
    let _ = s;
    out.str()
}

#[path = "exposed.rs"]
mod exposed;
use exposed::simplify_exposed;
#[path = "late_passes.rs"]
mod late_passes;
use late_passes::{
    count_from_next, end_counters, fit_arm_registers, fold_loaded_constants, join_vector_halves,
    pack_lanes, split_pairs, test_signs,
};
#[path = "prepare.rs"]
mod prepare;
pub use prepare::{materialize_call_arguments, materialize_storage_arguments};
use prepare::{materialize_storage_arguments_program, normalize_word_offsets};
#[path = "settled.rs"]
mod settled;
use settled::{settle, settle_after_change};
