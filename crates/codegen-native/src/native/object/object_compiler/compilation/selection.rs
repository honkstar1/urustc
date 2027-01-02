//! Selecting and encoding the functions of one program on several threads.
//!
//! Selection and x86-64 machine-code emission both read only the program and
//! its options, so functions can be selected and encoded side by side into
//! isolated single-function mini images. Splicing into the crate's image and
//! recording unwind/debug metadata stay on the compiling thread in program
//! order, so the object is bit-for-bit identical whatever the thread count.

use super::*;
use crate::code_location_h::CodeLocation;
use crate::compat::threads::Threads;
use crate::emitter_h::EmitStats;
use crate::image_h::MiniOutput;
use crate::in_order::in_order_weighted;

/// What selection takes from the options, from which each thread makes its
/// own selector.
#[derive(Clone, Copy)]
pub(super) struct Selection {
    pub target: Target,
    pub eh_model: EhModel,
    pub position_independent: bool,
    pub optimization_level: i32,
    pub code_options: X86CodeOptions,
}

impl Selection {
    pub fn selector(&self) -> Result<Selector, BadAlloc> {
        let mut selector = crate::compat::cpp_try!(Selector::create());
        let options = &self.code_options;
        let i386 = target_model_h::is_i386(self.target);
        selector.set_target(self.target);
        if i386 {
            selector.set_i386_abi(options.regparm, options.stack_alignment, options.code16gcc);
        }
        selector.set_eh_model(self.eh_model);
        selector.set_position_independent(self.position_independent);
        selector.set_optimization_level(self.optimization_level);
        selector.set_sse2(options.sse2 && !i386);
        selector.set_jump_tables(options.jump_tables && !i386);
        selector.set_kernel_model(options.kernel_model);
        selector.set_probed(options.probed && !i386);
        selector.set_loaded(options.loaded && !i386);
        selector.set_got_calls(options.got_calls && !i386);
        Ok(selector)
    }
}

/// Configuration for per-worker x86-64 emission.
#[derive(Clone, Copy)]
struct WorkerEmitConfig {
    target: Target,
    eh_model: EhModel,
    red_zone: bool,
    emit_options: X86CodeOptions,
    runtime: RuntimeSymbols,
    parallel_encode: bool,
}

struct WorkerState {
    selector: Option<Selector>,
    emitter: FunctionEmitter,
    mini: Image,
    emitter_ready: bool,
}

impl WorkerState {
    fn new() -> Self {
        Self {
            selector: None,
            emitter: FunctionEmitter::new(),
            mini: Image::new(),
            emitter_ready: false,
        }
    }
}

/// The instructions that keep one thread busy much longer than it takes to
/// start, some ten milliseconds.
const THREAD_LOAD: usize = 1024;

/// A function to compile.
struct Pending {
    symbol: u32,
    extra_preserved: u32,
    /// The entry that stands in for its body.
    thunk: Option<(JumpThunk, bool)>,
    /// Whether cold-block splitting is allowed for this function.
    split_cold: bool,
}

/// A function's machine code, once `done` (and optionally pre-encoded).
#[derive(Default)]
struct Selected {
    done: bool,
    encoded: bool,
    mir: Function,
    mini: MiniOutput,
    unwind: UnwindFacts,
    cold_unwind: UnwindFacts,
    locations: Vec<CodeLocation>,
    calls_out: bool,
    omit_fp: bool,
    save_shift: i32,
    hot_local_sym: u32,
    cold_sym: u32,
    cold_start: u64,
    cold_end: u64,
    emit_stats: EmitStats,
}

impl ObjectCompiler<'_> {
    /// Rewrites a function for its target just before selection. Only this
    /// step of a function's compilation changes the program.
    pub(super) fn legalize(&mut self, program: &mut Program, symbol: u32) -> Result<(), Error> {
        if target_model_h::is_i386(self.image_.target) {
            crate::compat::cpp_try!(legalize_i386_word_pairs(program, symbol));
            crate::compat::cpp_try!(self.check_i386_function(program, symbol));
        }
        if self.library_copies_ {
            crate::compat::cpp_try!(call_library_for_long_copies(
                program,
                symbol,
                kLibraryCopyBytes,
                u64::MAX,
            ));
        }
        if target_model_h::is_msvc(self.image_.target) {
            name_returned_addresses(program, symbol);
        }
        Ok(())
    }

    /// The registers this function preserves beyond its convention's.
    pub(super) fn extra_preserved(&self, p: &Program, symbol: u32) -> u32 {
        if self.image_.target == Target::MacOS
            && self.eh_model_ == EhModel::Host
            && p.symbols[symbol as usize].metadata.tls_for != kNoId
        {
            kCallerSavedGprs & !((1u32 << RAX) | (1u32 << RDI))
        } else {
            0
        }
    }

    /// Emits every remaining function if there are threads and work for
    /// more than one; otherwise leaves them to the caller.
    pub(super) fn emit_side_by_side(&mut self, program: &mut Program) -> Result<(), Error> {
        let threads = self.selection_.code_options.threads;
        // The statistics count and time one selector's work.
        if threads == Threads::ONE || self.stats_.clocks || self.stats_.census {
            return Ok(());
        }
        let load = self
            .remaining(program)
            .map(|(_, body)| body.instructions.len())
            .sum::<usize>();
        let threads = threads.for_load(load, THREAD_LOAD);
        if threads == Threads::ONE {
            return Ok(());
        }
        let symbols: Vec<u32> = self.remaining(program).map(|(symbol, _)| symbol).collect();
        for &symbol in &symbols {
            crate::compat::cpp_try!(self.legalize(program, symbol));
        }
        let p: &Program = program;
        let can_split_base = self.cold_sections_
            && !target_model_h::is_i386(self.image_.target)
            && !self.kernel_model_
            && !self.function_sections_
            && !self.assembly_text_;
        let mut pending = Vec::with_capacity(symbols.len());
        let mut weights = Vec::with_capacity(symbols.len());
        for symbol in symbols {
            let extra_preserved = self.extra_preserved(p, symbol);
            let thunk = if extra_preserved == 0 {
                crate::compat::cpp_try!(self.jump_thunk(p, symbol))
            } else {
                None
            };
            let split_cold = can_split_base
                && !self.comdat_definition(p, symbol)
                && p.symbols[symbol as usize].metadata.section == 0;
            let detail = p.symbols[symbol as usize].detail as usize;
            let insts = p.functions[detail]
                .body
                .get()
                .map_or(0, |body| body.instructions.len() as u32);
            weights.push(if thunk.is_some() { 0 } else { insts });
            pending.push(Pending {
                symbol,
                extra_preserved,
                thunk,
                split_cold,
            });
        }
        let selection = self.selection_;
        let emit_cfg = WorkerEmitConfig {
            target: self.image_.target,
            eh_model: self.eh_model_,
            red_zone: self.emitter_.red_zone_,
            emit_options: self.emitter_.code_options_,
            runtime: self.runtime_,
            parallel_encode: !target_model_h::is_i386(self.image_.target) && !self.assembly_text_,
        };
        let emitted = in_order_weighted(
            threads,
            pending.len(),
            &weights,
            WorkerState::new,
            |own: &mut WorkerState, index, selected: &mut Selected| {
                let function = &pending[index];
                selected.done = false;
                selected.encoded = false;
                if function.thunk.is_some() {
                    return;
                }
                // An error rests on its thread: the compiling one meets it
                // again when the function's turn comes.
                if own.selector.is_none() {
                    own.selector = selection.selector().ok();
                }
                let Some(selector) = &mut own.selector else {
                    return;
                };
                let (mir, extra) = (&mut selected.mir, function.extra_preserved);
                let ok = selector.select(p, function.symbol, mir, extra).is_ok();
                // Functions whose inline assembly owns a separate module
                // must be selected by the compiling thread's selector so
                // multiple sites of one statement share their module owner.
                let has_inline_module = ok
                    && mir.assembly.get().is_some_and(|asm| {
                        asm.plans
                            .iter()
                            .any(|plan| plan.get().is_some_and(|pl| pl.module.is_some()))
                    });
                if !ok || has_inline_module {
                    return;
                }
                selected.done = true;
                if emit_cfg.parallel_encode && mir.code_labels.is_empty() {
                    own.mini.reset_mini(emit_cfg.target, function.symbol);
                    if !own.emitter_ready {
                        own.emitter.set_eh_model(emit_cfg.eh_model);
                        own.emitter.set_red_zone(emit_cfg.red_zone);
                        own.emitter
                            .set_code_options(&own.mini, emit_cfg.emit_options);
                        own.emitter_ready = true;
                    }
                    own.emitter.set_split_cold_for_fn(function.split_cold);
                    selected.emit_stats = EmitStats::default();
                    let ok = {
                        let mut view = Emitting::begin(
                            &mut own.emitter,
                            mir,
                            &mut own.mini,
                            &emit_cfg.runtime,
                            &mut selected.emit_stats,
                        );
                        view.emit(mir).is_ok()
                    };
                    if ok && own.emitter.inline_modules_.is_empty() {
                        own.mini.swap_mini_output(&mut selected.mini);
                        std::mem::swap(&mut selected.unwind, &mut own.emitter.unwind_);
                        std::mem::swap(&mut selected.cold_unwind, &mut own.emitter.cold_unwind_);
                        std::mem::swap(&mut selected.locations, &mut own.emitter.locations_);
                        selected.calls_out = own.emitter.calls_out_;
                        selected.omit_fp = own.emitter.omit_fp_;
                        selected.save_shift = own.emitter.save_shift_;
                        selected.hot_local_sym = own.emitter.hot_local_sym_;
                        selected.cold_sym = own.emitter.cold_sym_;
                        selected.cold_start = own.emitter.cold_start_;
                        selected.cold_end = own.emitter.cold_end_;
                        selected.encoded = true;
                    }
                }
            },
            |index, selected| self.take_selected(p, &pending[index], selected),
        );
        // The threads read the program up to the last function; the object
        // is written without the bodies.
        for function in &pending {
            let detail = program.symbols[function.symbol as usize].detail as usize;
            program.functions[detail].body.reset(None);
        }
        emitted
    }

    /// Emits a function in its turn, selecting/encoding it here if no thread has.
    fn take_selected(
        &mut self,
        p: &Program,
        function: &Pending,
        selected: &mut Selected,
    ) -> Result<(), Error> {
        let symbol = function.symbol;
        if let Some((thunk, shared)) = function.thunk {
            return self.emit_thunk(symbol, thunk, shared);
        }
        std::mem::swap(&mut self.mir_, &mut selected.mir);
        if selected.encoded {
            let (new_base, hot_local, cold_sym) = crate::compat::cpp_try!(self.image_.splice_mini(
                &selected.mini,
                selected.hot_local_sym,
                selected.cold_sym,
            ));
            std::mem::swap(&mut self.emitter_.unwind_, &mut selected.unwind);
            std::mem::swap(&mut self.emitter_.cold_unwind_, &mut selected.cold_unwind);
            std::mem::swap(&mut self.emitter_.locations_, &mut selected.locations);
            self.emitter_.inline_modules_.clear();
            self.emitter_.asm_.strings_.clear();
            self.emitter_.calls_out_ = selected.calls_out;
            self.emitter_.omit_fp_ = selected.omit_fp;
            self.emitter_.save_shift_ = selected.save_shift;
            self.emitter_.hot_local_sym_ = hot_local;
            self.emitter_.cold_sym_ = cold_sym;
            if cold_sym != kNoId {
                self.emitter_.cold_start_ = new_base.wrapping_add(selected.cold_start);
                self.emitter_.cold_end_ = new_base.wrapping_add(selected.cold_end);
            } else {
                self.emitter_.cold_start_ = 0;
                self.emitter_.cold_end_ = 0;
            }
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.stats_.emit.code_bytes = self
                    .stats_
                    .emit
                    .code_bytes
                    .wrapping_add(selected.emit_stats.code_bytes);
                self.stats_.emit.returns = self
                    .stats_
                    .emit
                    .returns
                    .wrapping_add(selected.emit_stats.returns);
                self.stats_.emit.tail_jumps = self
                    .stats_
                    .emit
                    .tail_jumps
                    .wrapping_add(selected.emit_stats.tail_jumps);
                self.stats_.emit.short_branches = self
                    .stats_
                    .emit
                    .short_branches
                    .wrapping_add(selected.emit_stats.short_branches);
                self.stats_.emit.long_branches = self
                    .stats_
                    .emit
                    .long_branches
                    .wrapping_add(selected.emit_stats.long_branches);
                self.stats_.emit.fixups = self
                    .stats_
                    .emit
                    .fixups
                    .wrapping_add(selected.emit_stats.fixups);
                self.stats_.emit.scratch_carried_reloads = self
                    .stats_
                    .emit
                    .scratch_carried_reloads
                    .wrapping_add(selected.emit_stats.scratch_carried_reloads);
            }
            let res = self.record_function(p, symbol);
            std::mem::swap(&mut self.emitter_.unwind_, &mut selected.unwind);
            std::mem::swap(&mut self.emitter_.cold_unwind_, &mut selected.cold_unwind);
            std::mem::swap(&mut self.emitter_.locations_, &mut selected.locations);
            std::mem::swap(&mut self.mir_, &mut selected.mir);
            return res;
        }
        if !selected.done {
            crate::compat::cpp_try!(self.selector_.as_mut().unwrap().select(
                p,
                symbol,
                &mut self.mir_,
                function.extra_preserved,
            ));
        }
        crate::compat::cpp_try!(self.encode(p, symbol));
        crate::compat::cpp_try!(self.record_function(p, symbol));
        std::mem::swap(&mut self.mir_, &mut selected.mir);
        Ok(())
    }

    /// The functions with bodies not yet emitted, in the program's order.
    fn remaining<'p>(
        &self,
        p: &'p Program,
    ) -> impl Iterator<Item = (u32, &'p FunctionBody)> + use<'_, 'p> {
        p.order.iter().filter_map(|&symbol| {
            let record = &p.symbols[symbol as usize];
            if record.kind != SymbolKind::FunctionDefinition
                || self
                    .emitted_
                    .get(symbol as usize)
                    .is_some_and(|&done| done != 0)
            {
                return None;
            }
            let body = p.functions[record.detail as usize].body.get();
            Some((symbol, body.expect("a definition to emit has a body")))
        })
    }
}
