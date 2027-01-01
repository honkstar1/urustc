//! The functions that a change of calls gives the passes more to do in.
//!
//! After inlining, parameters that all calls agree on and objects that only
//! some fields are read of become values. Most functions this touches just
//! lose the code that made an argument. They are simplified side by side,
//! each kind in its own phase.

use super::*;
use crate::interprocedural_cpp::{Exposed, specialize_arguments_deferring};
use crate::interprocedural_h::scalarize_private_snapshots_collecting;
use crate::optimizer_finishing::{Step, visit_functions_syncing_nounwind};

/// The functions to simplify, by what became known in them.
#[derive(Default)]
struct Touched {
    dead_code: Vec<SymbolId>,
    slots: Vec<SymbolId>,
    values: Vec<SymbolId>,
}

impl Touched {
    fn add(&mut self, program: &Program, symbol: SymbolId, exposed: Exposed) {
        match exposed {
            Exposed::DeadCode => self.dead_code.push(symbol),
            Exposed::Slots if !has_code_labels(program, symbol) => self.slots.push(symbol),
            _ => self.values.push(symbol),
        }
    }

    fn simplify(
        self,
        program: &mut Program,
        options: &OptimizerOptions,
        stats: &mut OptimizerStats,
        facts: &mut InlineFacts,
        threads: Threads,
    ) -> Result<(), StringError> {
        let steps: [(Vec<SymbolId>, Step, bool); 3] = [
            (self.dead_code, remove_lost_argument_of, false),
            (self.slots, simplify_slots_of, false),
            // This one finds which functions never unwind, and the next
            // function may read that.
            (self.values, simplify_values_of, true),
        ];
        for (symbols, step, finds_nounwind) in steps {
            if symbols.is_empty() {
                continue;
            }
            let finisher = Finisher {
                program,
                stats,
                nounwind: facts.nounwind,
                unwritten: facts.unwritten,
                return_table_names: facts.return_table_names,
                bit_tables: BitTablePool::default(),
            };
            let findings = Findings {
                options,
                sealed: facts.sealed,
                moved: None,
            };
            let visit = if finds_nounwind {
                visit_functions_syncing_nounwind
            } else {
                visit_functions
            };
            visit(finisher, &findings, threads, (&symbols, step))?;
        }
        Ok(())
    }
}

fn remove_lost_argument_of(
    f: &mut Finisher,
    findings: &Findings,
    symbol: SymbolId,
) -> Result<(), StringError> {
    remove_lost_argument(f.program, symbol, f.stats, findings.options)
}

fn simplify_slots_of(
    f: &mut Finisher,
    findings: &Findings,
    symbol: SymbolId,
) -> Result<(), StringError> {
    simplify_snapshot_caller(f.program, symbol, f.stats, findings.options)
}

fn simplify_values_of(
    f: &mut Finisher,
    findings: &Findings,
    symbol: SymbolId,
) -> Result<(), StringError> {
    // Only the inliner asks how much a function grew by unrolling.
    let mut unrolled = Vec::new();
    simplify_function(
        f.program,
        symbol,
        f.stats,
        findings.options,
        (f.nounwind, f.unwritten, findings.sealed),
        f.return_table_names,
        &mut unrolled,
    )
}

/// Passes the fields of an object in place of the object, and drops the
/// parameters that all calls agree on.
pub(super) fn simplify_exposed(
    program: &mut Program,
    options: &OptimizerOptions,
    stats: &mut OptimizerStats,
    mut facts: InlineFacts,
) -> Result<(), StringError> {
    let (level, threads) = (options.level, facts.threads);
    let for_speed = level >= 3 && !options.minimize_size;
    if for_speed && is_linux64(program.target) {
        let (_, edited) = scalarize_private_snapshots_collecting(program, threads)?;
        let mut touched = Touched::default();
        for (symbol, caller_only) in edited {
            let exposed = if caller_only {
                Exposed::Slots
            } else {
                Exposed::Values
            };
            touched.add(program, symbol, exposed);
        }
        touched.simplify(program, options, stats, &mut facts, threads)?;
    }
    if level < 2 {
        return Ok(());
    }
    // The callback carries BadAlloc. Another error is kept beside it.
    let mut callback_error = None;
    let result = specialize_arguments_deferring(
        (for_speed, threads),
        program,
        stats,
        |program, stats, (symbol, exposed)| {
            let mut touched = Touched::default();
            touched.add(program, symbol, exposed);
            (touched.simplify(program, options, stats, &mut facts, Threads::ONE)).map_err(|e| {
                callback_error = Some(e);
                BadAlloc
            })
        },
    );
    let (changed, deferred) = match result {
        Ok(done) => done,
        Err(e) => return Err(callback_error.unwrap_or_else(|| e.into())),
    };
    let mut touched = Touched::default();
    for (symbol, exposed) in deferred {
        touched.add(program, symbol, exposed);
    }
    touched.simplify(program, options, stats, &mut facts, threads)?;
    if changed {
        prune_unreachable(program, stats, false, true, threads)?;
    }
    Ok(())
}
