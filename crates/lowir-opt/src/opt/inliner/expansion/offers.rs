//! Whether a visit of the inline wave can change a function.
//!
//! The waves that inline single calls and small bodies leave most functions
//! as they are. Their callees and the constants they pass show that without
//! a graph of their blocks, and without copying their bodies.

use super::*;

/// What a function's callees offer a wave.
#[derive(Default)]
pub(super) struct Offer {
    /// One is cold.
    pub(super) cold: bool,
    /// One can be inlined as it is.
    pub(super) direct: bool,
    /// One may be folded with constants.
    pub(super) folded: bool,
}

impl InlineWaveRunner<'_> {
    /// What the callees of function `f` offer the wave: for all but the waves
    /// that inline single calls and small bodies, one that permits inlining
    /// is enough.
    pub(super) fn callees_offer(&self, f: u32) -> Result<Offer, BadAlloc> {
        let mut offer = Offer::default();
        let once = self.wave_ == InlineWave::Once;
        let caller_flags = self.program_.symbols[self.graph_.functions[f as usize] as usize]
            .metadata
            .facts
            .flags;
        let start = self.graph_.callee_first[f as usize] as usize;
        let end = self.graph_.callee_first[f as usize + 1] as usize;
        for &g in &self.graph_.callees[start..end] {
            let symbol = &self.program_.symbols[self.graph_.functions[g as usize] as usize];
            let facts = &symbol.metadata.facts;
            offer.cold |= facts.flags & SF_COLD.0 != 0;
            if facts.flags & SF_NO_INLINE.0 != 0 {
                continue;
            }
            if !once {
                offer.direct = true;
                continue;
            }
            if g == f || facts.flags & SF_REPLACEABLE.0 != 0 {
                continue;
            }
            self.reaches(g)?;
            let shape = *self.shape(g);
            if shape.r#unsafe {
                continue;
            }
            let signature = &self.program_.signatures
                [self.program_.functions[symbol.detail as usize].signature as usize];
            let small = shape.unpriced == shape.atomics
                && (signature.boundary.arity == CAM_VARIADIC
                    || (shape.cost).wrapping_add(kAtomicCost.wrapping_mul(shape.atomics))
                        <= 6u32.wrapping_add(signature.parameter_count));
            let single = || {
                discardable(self.program_, self.graph_.functions[g as usize])
                    && self.graph_.observed[g as usize] == 0
                    && (!self.budgets_.absorb_single
                        || facts.binding == SBM_INTERNAL && self.graph_.recursive[g as usize] == 0)
            };
            if facts.flags & SF_FORCE_INLINE.0 != 0 || shape.constant_body || small || single() {
                offer.direct = true;
                continue;
            }
            offer.folded |=
                signature.parameter_count > 0 && self.may_fold(g, facts.flags, caller_flags);
        }
        Ok(offer)
    }

    /// Whether a call of `g`, which has `flags`, may become one of a copy with
    /// constants for some of its arguments.
    fn may_fold(&self, g: u32, flags: u8, caller_flags: u8) -> bool {
        let shape = self.shape(g);
        !self.cold_call(caller_flags, flags)
            && !shape.r#unsafe
            && (shape.eh || self.options_.level >= 2)
            && shape.size <= kFoldedReachedCap
            && self.graph_.recursive[g as usize] == 0
            && (!shape.r#loop || flags & (SF_INLINE_HINT.0 | SF_FORCE_INLINE.0) != 0)
    }

    /// Whether `body`, which is function `f`'s, passes a constant to a callee
    /// that may be folded with it.
    pub(super) fn passes_constants(&self, f: u32, body: &FunctionBody) -> bool {
        let caller_flags = self.program_.symbols[self.graph_.functions[f as usize] as usize]
            .metadata
            .facts
            .flags;
        let instructions = InstructionWindow::new(body);
        for &b in &body.layout {
            let mut i = body.blocks[b as usize].first;
            while let Some(inst) = instructions.link(i) {
                i = inst.next;
                if inst.op != Opcode::Call || !inst.ops[0].is(ValueKind::Symbol) {
                    continue;
                }
                let callee = &self.program_.symbols[inst.ops[0].index as usize];
                let flags = callee.metadata.facts.flags;
                let g = self.graph_.function_of(inst.ops[0].index);
                if g == kNoId
                    || g == f
                    || flags & (SF_NO_INLINE.0 | SF_REPLACEABLE.0) != 0
                    || !self.may_fold(g, flags, caller_flags)
                {
                    continue;
                }
                let signature = self.program_.functions[callee.detail as usize].signature;
                let count = self.program_.signatures[signature as usize].parameter_count;
                if inst.extra_count < count {
                    continue;
                }
                let first = inst.extra_first as usize;
                let passed = &body.operands[first..first + count as usize];
                if (passed.iter())
                    .any(|&arg| constant_argument(self.program_, body, arg, &mut Value::none()))
                {
                    return true;
                }
            }
        }
        false
    }

    /// Whether the visit of function `f`, which has `body`, can change it. Of
    /// the waves that inline single calls and small bodies most leave most
    /// functions as they are.
    pub(super) fn may_change(&self, f: u32, body: &FunctionBody) -> Result<bool, BadAlloc> {
        if self.source_required_ || !self.has_sites(f as usize) {
            return Ok(true);
        }
        let offer = self.callees_offer(f)?;
        Ok(offer.direct
            || offer.cold && has_unpredicted_cold_branch(self.program_, body)
            || offer.folded && self.passes_constants(f, body))
    }

    /// Predicts the branches to cold calls in the function at `detail`, in
    /// which nothing is inlined.
    pub(super) fn predict_only(&mut self, detail: usize) -> Result<(), BadAlloc> {
        let body = self.program_.functions[detail].body.get();
        if !body.is_some_and(|body| has_unpredicted_cold_branch(self.program_, body)) {
            return Ok(());
        }
        let owner = mem::take(&mut self.program_.functions[detail].body);
        let mut guard = RestoreRunnerBody {
            runner: self,
            detail,
            owner,
        };
        PROCESS_CFG.with(|cell| {
            let mut scratch = cell.borrow_mut();
            let cfg = get_cfg_slot(&mut scratch, 2);
            let program = &*guard.runner.program_;
            let body = guard.owner.get_mut().expect("the function's body");
            build_cfg_light(program, body, cfg)?;
            predict_cold_calls(program, body, cfg);
            Ok(())
        })
    }
}

/// Whether `body` has a branch without a prediction to a block with a cold
/// call. Without one `predict_cold_calls` leaves the body as it is.
fn has_unpredicted_cold_branch(program: &Program, body: &FunctionBody) -> bool {
    if body.layout.len() <= 1 {
        return false;
    }
    let entry = body.layout[0];
    let instructions = InstructionWindow::new(body);
    let block_has_cold = |b: BlockId| {
        if b == entry {
            return false;
        }
        let mut i = body.blocks[b as usize].first;
        while let Some(inst) = instructions.link(i) {
            if program.cold_call(inst) {
                return true;
            }
            i = inst.next;
        }
        false
    };
    for &b in &body.layout {
        let last = body.blocks[b as usize].last;
        let Some(branch) = instructions.link(last) else {
            continue;
        };
        if branch.op != Opcode::Branch
            || branch.ops[1].index == branch.ops[2].index
            || BranchPrediction(branch.sub) != BranchPrediction::None
        {
            continue;
        }
        if block_has_cold(branch.ops[1].index) || block_has_cold(branch.ops[2].index) {
            return true;
        }
    }
    false
}
