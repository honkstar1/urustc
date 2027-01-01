//! Passes that visit each function once, on as many threads as there are:
//! those before the first inline wave and the last ones.

use super::bit_recurrences_h::BitTablePool;
use super::lowir_instruction_h::SymbolId;
use super::lowir_program_h::{Facts, Phase, Program, SymbolKind};
use super::optimizer_h::{OptimizerOptions, OptimizerStats};
use crate::compat::BadAlloc;
use crate::compat::byte_string::StringError;
use crate::compat::threads::Threads;
use crate::in_turn::{Job, Needs, Outcome, in_turn_weighted};

/// The instructions that keep one thread busy much longer than it takes to
/// give it its copy of the program.
const THREAD_LOAD: usize = 1024;

/// The functions tried ahead of the turn, for each thread.
const AHEAD: usize = 2048;

/// How often the threads may start. A function that changes what they share
/// stops them, and each start shares the program's tables by `Arc`.
const STOPS: usize = 64;

/// What the passes read about the program and leave as it is.
pub(super) struct Findings<'a> {
    pub(super) options: &'a OptimizerOptions,
    pub(super) sealed: &'a Vec<u8>,
    /// The globals that the late static initialization changed.
    pub(super) moved: Option<&'a Vec<u8>>,
}

/// What a visit may change besides the function's body.
pub(super) struct Finisher<'a> {
    pub(super) program: &'a mut Program,
    pub(super) stats: &'a mut OptimizerStats,
    pub(super) nounwind: &'a mut Vec<u8>,
    pub(super) unwritten: &'a mut Vec<u8>,
    pub(super) return_table_names: &'a mut u32,
    pub(super) bit_tables: BitTablePool,
}

/// What is done with one function.
pub(super) type Step = fn(&mut Finisher, &Findings, SymbolId) -> Result<(), StringError>;

impl Finisher<'_> {
    /// Visits one function of a phase. False if that has to wait for its
    /// turn; in its turn, if it failed.
    fn visit(
        &mut self,
        step: Step,
        findings: &Findings,
        phase: &Phase,
        place: usize,
        sync_nounwind: bool,
    ) -> bool {
        let symbol = phase.symbol(place);
        let begun = self.program.begin_visit(place as u32);
        let done = begun.is_ok() && step(self, findings, symbol).is_ok();
        let facts = if sync_nounwind {
            Facts {
                nounwind: self.nounwind.get(symbol as usize).copied().unwrap_or(0) != 0,
                ..Facts::default()
            }
        } else {
            Facts::default()
        };
        self.program.end_visit(done, facts)
    }
}

/// Takes a step with each of the functions, in this order.
pub(super) fn visit_functions(
    finisher: Finisher,
    findings: &Findings,
    threads: Threads,
    work: (&[SymbolId], Step),
) -> Result<(), StringError> {
    visit_functions_inner(finisher, findings, threads, work, false)
}

/// Like [`visit_functions`], propagating `nounwind[symbol]` updates back to
/// the shared vector on settle and restarting if a function's nounwind bit
/// flipped (preserving exact single-thread order).
pub(super) fn visit_functions_syncing_nounwind(
    finisher: Finisher,
    findings: &Findings,
    threads: Threads,
    work: (&[SymbolId], Step),
) -> Result<(), StringError> {
    visit_functions_inner(finisher, findings, threads, work, true)
}

fn visit_functions_inner(
    mut finisher: Finisher,
    findings: &Findings,
    threads: Threads,
    (symbols, step): (&[SymbolId], Step),
    sync_nounwind: bool,
) -> Result<(), StringError> {
    let mut finished = 0;
    for _ in 0..STOPS {
        let load = (symbols[finished..].iter())
            .map(|&symbol| finisher.program.body_of(symbol))
            .map(|body| body.map_or(0, |body| body.instructions.len()));
        let threads = threads.for_load(load.sum(), THREAD_LOAD);
        if threads == Threads::ONE || finished == symbols.len() {
            break;
        }
        let Some(phase) = finisher.program.divide(symbols, false)? else {
            break;
        };
        let before = finished;
        (finisher, finished) = visit_side_by_side(
            finisher,
            findings,
            &phase,
            before,
            (threads, step, sync_nounwind),
        )?;
        finisher.program.reunite(phase, finished)?;
        if finished == before {
            // The function failed in its turn, for want of memory.
            return Err(BadAlloc.into());
        }
    }
    for &symbol in &symbols[finished..] {
        step(&mut finisher, findings, symbol)?;
    }
    Ok(())
}

/// Whether the symbol is a function with a body.
pub(super) fn is_open(program: &Program, symbol: SymbolId) -> bool {
    let symbol = &program.symbols[symbol as usize];
    symbol.kind == SymbolKind::FunctionDefinition
        && !program.functions[symbol.detail as usize].body.is_null()
}

/// Visits the functions of the phase from place `from` on, until one has
/// changed what the threads share. Returns how many are finished then.
fn visit_side_by_side<'a>(
    finisher: Finisher<'a>,
    findings: &Findings,
    phase: &Phase,
    from: usize,
    (threads, step, sync_nounwind): (Threads, Step, bool),
) -> Result<(Finisher<'a>, usize), StringError> {
    for place in 0..from {
        phase.pass_over(place, Facts::default());
    }
    let copy = finisher.program.copy_for_thread()?;
    let nounwind = finisher.nounwind.clone();
    let unwritten = finisher.unwritten.clone();
    let count = phase.visits() - from;
    let weights: Vec<u32> = (from..phase.visits())
        .map(|place| {
            finisher
                .program
                .body_of(phase.symbol(place))
                .map_or(0, |b| b.instructions.len() as u32)
        })
        .collect();
    let (finisher, finished) = in_turn_weighted(
        threads,
        Needs::none(count),
        weights,
        AHEAD * threads.most(),
        finisher,
        &|hand| {
            // A thread that only settles needs no copy.
            let mut own = None;
            let mut since_drain = 0u32;
            while let Some(job) = hand.next() {
                match job {
                    Job::Try(task) => {
                        let own = own.get_or_insert_with(|| {
                            Some(Copy {
                                program: copy.copy_for_thread().ok()?,
                                stats: OptimizerStats::default(),
                                nounwind: nounwind.clone(),
                                unwritten: unwritten.clone(),
                                return_table_names: 0,
                                bit_tables: BitTablePool::default(),
                            })
                        });
                        let made = (own.as_mut()).is_some_and(|own| {
                            let mut f = own.finisher();
                            let ok = f.visit(step, findings, phase, from + task, sync_nounwind);
                            own.bit_tables = f.bit_tables;
                            ok
                        });
                        let outcome = if made { Outcome::Made } else { Outcome::Waits };
                        hand.tried(task, outcome);
                        since_drain += 1;
                        if since_drain >= 16 {
                            since_drain = 0;
                            phase.drain_retired();
                        }
                    }
                    Job::Settle {
                        mut task,
                        main: mut finisher,
                        mut again,
                    } => loop {
                        let place = from + task;
                        let symbol = phase.symbol(place) as usize;
                        let before_nw = sync_nounwind
                            && finisher.nounwind.get(symbol).copied().unwrap_or(0) != 0;
                        let done =
                            !again || finisher.visit(step, findings, phase, place, sync_nounwind);
                        let mut nw_changed = false;
                        if done {
                            if sync_nounwind {
                                let after_nw = if again {
                                    finisher.nounwind.get(symbol).copied().unwrap_or(0) != 0
                                } else {
                                    let nw = phase
                                        .facts(place)
                                        .expect("facts of a finished visit")
                                        .nounwind;
                                    if finisher.nounwind.len() <= symbol {
                                        let _ = crate::compat::vector::resize(
                                            finisher.nounwind,
                                            finisher.program.symbols.len(),
                                            0u8,
                                        );
                                    }
                                    if let Some(slot) = finisher.nounwind.get_mut(symbol) {
                                        *slot = u8::from(nw);
                                    }
                                    nw
                                };
                                nw_changed = after_nw != before_nw;
                            }
                            phase.settle(place);
                        }
                        let go_on = !finisher.program.differs_from_copies() && !nw_changed;
                        match hand.settled_or_next(task, finisher, done, go_on) {
                            Some(Job::Settle {
                                task: nt,
                                main: nm,
                                again: na,
                            }) => {
                                task = nt;
                                finisher = nm;
                                again = na;
                            }
                            _ => break,
                        }
                    },
                }
            }
        },
    );
    Ok((finisher, from + finished))
}

/// A thread's own copies. The names and tables of its own that a function
/// asks for exist only in the function's turn. A thread keeps its copies,
/// and the passes' reused tables, for whichever functions it gets: what one
/// leaves there must not show in the result of another.
struct Copy {
    program: Program,
    stats: OptimizerStats,
    nounwind: Vec<u8>,
    unwritten: Vec<u8>,
    return_table_names: u32,
    bit_tables: BitTablePool,
}

impl Copy {
    fn finisher(&mut self) -> Finisher<'_> {
        Finisher {
            program: &mut self.program,
            stats: &mut self.stats,
            nounwind: &mut self.nounwind,
            unwritten: &mut self.unwritten,
            return_table_names: &mut self.return_table_names,
            bit_tables: std::mem::take(&mut self.bit_tables),
        }
    }
}
