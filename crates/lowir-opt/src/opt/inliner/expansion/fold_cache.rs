//! Copies of a callee with the constants of a call folded into them.
//!
//! A copy is a body, not a function: while the passes simplify it, it lies
//! in the callee's place. So a thread ahead of the wave's turn can make one
//! as well. Which copies there are, and which callees are not worth another
//! trial, is known only in the turn. The thread notes what it asked for, and
//! the turn asks again in the wave's order ([`InlineWaveRunner::confirm`]).

use super::*;
use crate::lowir_program_h::FunctionBody;

/// A callee's body with constants in place of parameters, simplified.
pub(super) struct Folded {
    /// None if it came out too large to go inline anywhere.
    body: Option<Owned<FunctionBody>>,
    size: u32,
    cost: u32,
    unwinds: bool,
    pub(super) r#loop: bool,
}

impl PartialEq for Folded {
    fn eq(&self, other: &Self) -> bool {
        (self.size, self.cost, self.unwinds, self.r#loop)
            == (other.size, other.cost, other.unwinds, other.r#loop)
            && self.body.as_ref().map(Owned::get) == other.body.as_ref().map(Owned::get)
    }
}

impl Folded {
    pub(super) fn body(&self) -> &FunctionBody {
        self.body.as_ref().expect("a copy that goes inline").get()
    }
}

fn is_usable(folded: Option<&Arc<Folded>>) -> bool {
    folded.is_some_and(|folded| folded.body.is_some())
}

enum Lookup {
    Hit(Option<Arc<Folded>>),
    Skip,
    Miss,
}

/// The constants a call hands to `callee`.
#[derive(PartialEq)]
struct Request {
    callee: u32,
    constants: Vec<FoldedConstant>,
    /// The most instructions a copy may have at any call.
    cap: u32,
}

/// What a thread ahead of the turn took for the wave's answer to a request.
pub(super) struct Asked {
    request: Request,
    /// None if it took the callee for one that has failed too often.
    folded: Option<Arc<Folded>>,
    /// After this failure the task reused a successful earlier answer.
    reused_after: bool,
}

/// Fast deterministic hash for a constant-argument slice.
pub(super) fn hash_constants(constants: &[FoldedConstant]) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for c in constants {
        let words = [
            ((c.parameter as u64) << 32) | (c.global as u64),
            c.low,
            c.high,
        ];
        for w in words {
            h = (h ^ w).wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    h ^ (h >> 32)
}

/// The copies of one callee up to the wave's turn, for the threads ahead.
#[derive(Default)]
pub(super) struct Known {
    /// Whether the callee stays as it is, and the copies with it.
    settled: bool,
    failures: u32,
    copies: Vec<(Vec<FoldedConstant>, Option<Arc<Folded>>)>,
    by_hash: std::collections::HashMap<u64, Vec<usize>>,
    /// Oversized trial entries (`entry.size > kFoldedCap`) kept in recency order
    /// so ahead-of-turn workers mirror `lookup()`'s `Lookup::Skip` suppression.
    oversized: Vec<(Vec<FoldedConstant>, u32)>,
}

impl Known {
    pub(super) fn add(&mut self, constants: &[FoldedConstant], entry: &FoldedEntry, failures: u32) {
        self.failures = failures;
        let idx = self.copies.len();
        self.copies.push((constants.to_vec(), entry.folded.clone()));
        if entry.size > kFoldedCap {
            self.oversized.push((constants.to_vec(), entry.size));
        }
        if self.copies.len() > 8 {
            if self.by_hash.is_empty() {
                for (i, (cs, _)) in self.copies.iter().enumerate() {
                    self.by_hash.entry(hash_constants(cs)).or_default().push(i);
                }
            } else {
                self.by_hash
                    .entry(hash_constants(constants))
                    .or_default()
                    .push(idx);
            }
        }
    }

    pub(super) fn find(&self, constants: &[FoldedConstant]) -> Option<Option<Arc<Folded>>> {
        if !self.settled {
            return None;
        }
        if !self.by_hash.is_empty() {
            let h = hash_constants(constants);
            let bucket = self.by_hash.get(&h)?;
            for &i in bucket {
                if self.copies[i].0 == constants {
                    return Some(self.copies[i].1.clone());
                }
            }
            return None;
        }
        self.copies
            .iter()
            .find(|(cs, _)| cs.as_slice() == constants)
            .map(|(_, folded)| folded.clone())
    }

    fn lookup_known(&self, constants: &[FoldedConstant], cap: u32, level: i32) -> Lookup {
        if !self.settled {
            return Lookup::Miss;
        }
        if let Some(hit) = self.find(constants) {
            return Lookup::Hit(hit);
        }
        if level >= 2 && self.oversized.len() >= 2 {
            let mut oversized = 0u32;
            for (prev, size) in self.oversized.iter().rev() {
                if *size > cap && similar_address_arguments(prev, constants) {
                    if oversized == *size {
                        return Lookup::Skip;
                    }
                    oversized = *size;
                }
            }
        }
        Lookup::Miss
    }

    /// The callee has had its visit.
    pub(super) fn settle(&mut self, changed: bool) {
        self.settled = true;
        if changed {
            self.copies.clear();
            self.by_hash.clear();
            self.oversized.clear();
        }
    }
}

// After two similar trials produce the same oversized instruction count,
// skip another speculative fold. Keep looking for an exact hit first. Only
// an exact match can supply a body, and the wave forgets trials on a change
// to the callee.
fn lookup(
    entries: &[FoldedEntry],
    oversized_head: u32,
    index: &std::collections::HashMap<(u32, u32, u64), Vec<u32>>,
    (g, gen_id, hash): (u32, u32, u64),
    constants: &[FoldedConstant],
    first: usize,
    (cap, level): (u32, i32),
) -> Lookup {
    let current = &constants[first..];
    if let Some(bucket) = index.get(&(g, gen_id, hash)) {
        for &at in bucket.iter().rev() {
            let entry = &entries[at as usize];
            let start = entry.first as usize;
            let previous = &constants[start..start + entry.count as usize];
            if previous == current {
                return Lookup::Hit(entry.folded.clone());
            }
        }
    }
    if level < 2 {
        return Lookup::Miss;
    }
    let mut oversized = 0;
    let mut repeated = false;
    let mut head = oversized_head;
    while head != kNoId {
        let entry = &entries[head as usize];
        if entry.size > cap {
            let start = entry.first as usize;
            let previous = &constants[start..start + entry.count as usize];
            if similar_address_arguments(previous, current) {
                if oversized == entry.size {
                    repeated = true;
                    break;
                }
                oversized = entry.size;
            }
        }
        head = entry.oversized_next;
    }
    if repeated { Lookup::Skip } else { Lookup::Miss }
}

// Calls to diagnostic helpers often vary only in strings and line numbers.
// Group these for the retry budget only. A different flag or a newly known
// argument can remove a whole branch, so give it its own trials.
fn similar_address_arguments(a: &[FoldedConstant], b: &[FoldedConstant]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut changed_address = false;
    for (x, y) in a.iter().zip(b) {
        if x.parameter != y.parameter || (x.global == kNoId) != (y.global == kNoId) {
            return false;
        }
        if x.global != kNoId {
            changed_address |= x.global != y.global;
        } else if x != y && ((x.high == 0 && x.low <= 1) || (y.high == 0 && y.low <= 1)) {
            return false;
        }
    }
    changed_address
}

// Whether a call with these constants runs at most `cap` instructions of the
// body: a branch or a switch on one of them goes one way.
fn reaches_at_most(
    caller: &FunctionBody,
    body: &FunctionBody,
    constants: &[(u32, Value)],
    cap: u32,
) -> Result<bool, BadAlloc> {
    let known = |v: Value, out: &mut Constant| {
        if v.is(ValueKind::Temp) && v.index < body.parameter_count {
            let given = constants.iter().find(|c| c.0 == v.index);
            given.is_some_and(|c| literal_constant(caller, c.1, out))
        } else {
            literal_constant(body, v, out)
        }
    };
    let mut reached = Vec::new();
    crate::compat::cpp_try!(vector::assign(&mut reached, body.blocks.len(), false));
    let mut work = Vec::new();
    crate::compat::cpp_try!(vector::push(&mut work, body.layout[0]));
    reached[body.layout[0] as usize] = true;
    let mut size = 0;
    while let Some(b) = work.pop() {
        let mut i = body.blocks[b as usize].first;
        while let Some(inst) = linked(&body.instructions, i) {
            size += 1;
            i = inst.next;
        }
        if size > cap {
            return Ok(false);
        }
        let last = &body.instructions[body.blocks[b as usize].last as usize];
        let mut one_way = None;
        let mut value = EntryCost::default().literal;
        let tested = last.ops[0];
        if last.op == Opcode::Switch && tested.is(ValueKind::Temp) && known(tested, &mut value) {
            let ty = body.temps[tested.index as usize].r#type;
            let cases = &body.operands[last.extra_first as usize..][..last.extra_count as usize];
            let (mut case, mut same) = (value, value);
            let mut to = last.ops[1].index;
            for pair in cases.as_chunks::<2>().0 {
                if literal_constant(body, pair[0], &mut case)
                    && fold_compare(ComparePredicate::Eq, ty, &value, &case, &mut same)?
                    && same.bits.low != 0
                {
                    to = pair[1].index;
                    break;
                }
            }
            one_way = Some(to);
        } else if last.op == Opcode::Branch && tested.is(ValueKind::Temp) {
            let def = linked(&body.instructions, body.temps[tested.index as usize].def);
            let mut decided = known(tested, &mut value);
            if !decided && let Some(test) = def.filter(|def| def.op == Opcode::Compare) {
                let (mut left, mut right) = (value, value);
                decided = test.r#type.is_integer()
                    && known(test.ops[0], &mut left)
                    && known(test.ops[1], &mut right)
                    && fold_compare(
                        ComparePredicate(test.sub),
                        test.r#type,
                        &left,
                        &right,
                        &mut value,
                    )?;
            }
            let side = if value.bits.low != 0 { 1 } else { 2 };
            one_way = decided.then(|| last.ops[side].index);
        }
        let mut visit = |to: BlockId| {
            if !std::mem::replace(&mut reached[to as usize], true) {
                vector::push(&mut work, to)?;
            }
            Ok::<(), BadAlloc>(())
        };
        match one_way {
            Some(to) => visit(to)?,
            None => for_each_successor_const(body, last, visit)?,
        }
    }
    Ok(true)
}

/// Puts `value` in place of a parameter, except as the callee of a call.
fn replace_parameter(
    body: &mut FunctionBody,
    parameter: u32,
    value: Value,
) -> Result<(), BadAlloc> {
    for k in 0..body.layout.len() {
        let b = body.layout[k];
        let mut i = body.blocks[b as usize].first;
        while i != kNoId {
            let inst = &mut body.instructions[i as usize];
            let op = inst.op;
            let mut position = 0u32;
            for_each_operand_mut(&mut body.operands, inst, |v| {
                let callee_slot = op == Opcode::Call && position == 0;
                position = position.wrapping_add(1);
                if v.is(ValueKind::Temp)
                    && v.index == parameter
                    && !(callee_slot && value.is_literal())
                {
                    *v = value;
                }
                Ok::<(), BadAlloc>(())
            })?;
            i = body.instructions[i as usize].next;
        }
    }
    Ok(())
}

impl InlineWaveRunner<'_> {
    fn remember_fold(
        &mut self,
        g: u32,
        first: usize,
        hash: u64,
        folded: Option<Arc<Folded>>,
    ) -> Result<(), BadAlloc> {
        if !is_usable(folded.as_ref()) {
            self.folded_failures_[g as usize] += 1;
        }
        let size = folded.as_ref().map_or(0, |folded| folded.size);
        let is_oversized = size > kFoldedCap;
        let idx = self.folded_entries_.len() as u32;
        let entry = FoldedEntry {
            callee: g,
            next: self.folded_first_[g as usize],
            oversized_next: if is_oversized {
                self.folded_oversized_first_[g as usize]
            } else {
                kNoId
            },
            hash,
            first: first as u32,
            count: (self.folded_constants_.len() - first) as u32,
            size,
            folded,
        };
        self.folded_first_[g as usize] = idx;
        if is_oversized {
            self.folded_oversized_first_[g as usize] = idx;
        }
        let gen_id = self.folded_gen_[g as usize];
        self.folded_index_
            .entry((g, gen_id, hash))
            .or_default()
            .push(idx);
        vector::push(&mut self.folded_entries_, entry)
    }

    /// Forgets the entries from `kept` on, the last ones made.
    fn forget_folds(&mut self, kept: usize) {
        while self.folded_entries_.len() > kept
            && let Some(entry) = self.folded_entries_.pop()
        {
            let g = entry.callee as usize;
            self.folded_first_[g] = entry.next;
            if entry.size > kFoldedCap {
                self.folded_oversized_first_[g] = entry.oversized_next;
            }
            let gen_id = self.folded_gen_[g];
            if let Some(bucket) = self
                .folded_index_
                .get_mut(&(entry.callee, gen_id, entry.hash))
            {
                bucket.pop();
            }
            self.folded_constants_.truncate(entry.first as usize);
            if !is_usable(entry.folded.as_ref()) {
                self.folded_failures_[g] -= 1;
            }
        }
    }

    pub(super) fn folded_copy(
        &mut self,
        caller_symbol: SymbolId,
        call: &Instruction,
        g: u32,
        handler_code: bool,
    ) -> Result<Option<Arc<Folded>>, BadAlloc> {
        let callee = self.graph_.functions[g as usize];
        let metadata = self.program_.symbols[callee as usize].metadata;
        let detail = self.program_.symbols[callee as usize].detail;
        let caller_detail = self.program_.symbols[caller_symbol as usize].detail as usize;
        let shape = self.shape(g);
        let hint = (metadata.facts.flags & (SF_INLINE_HINT.0 | SF_FORCE_INLINE.0)) != 0;
        if (!shape.eh && self.options_.level < 2)
            || shape.size > kFoldedReachedCap
            || self.graph_.recursive[g as usize] != 0
            || shape.r#unsafe
            || (metadata.facts.flags & (SF_NO_INLINE.0 | SF_REPLACEABLE.0)) != 0
            || (shape.r#loop && (!hint || !self.loop_welcome(shape)))
            || self.folded_budget_ == 0
        {
            return Ok(None);
        }
        let mut constants = Vec::new();
        let parameters = self.program_.signatures
            [self.program_.functions[detail as usize].signature as usize]
            .parameter_count;
        let caller = self.program_.functions[caller_detail].body.get();
        let caller = caller.expect("a call graph function has a body");
        for k in 0..parameters {
            let mut c = Value::none();
            let argument = caller.operands[call.extra_first.wrapping_add(k) as usize];
            if constant_argument(self.program_, caller, argument, &mut c) {
                vector::push(&mut constants, (k, c))?;
            }
        }
        if constants.is_empty() {
            return Ok(None);
        }
        let cap = if hint { kFoldedHintCap } else { kFoldedCap };
        if shape.size > kFoldedCalleeCap
            && !self.leaves_little(caller_detail, callee, &constants, cap)?
        {
            return Ok(None);
        }
        let known = |&(parameter, value): &(u32, Value)| {
            let bits =
                (value.is(ValueKind::Integer)).then(|| caller.literals[value.index as usize]);
            FoldedConstant {
                parameter,
                global: if bits.is_some() { kNoId } else { value.index },
                low: bits.map_or(0, |bits| bits.low),
                high: bits.map_or(0, |bits| bits.high),
            }
        };
        let request = Request {
            callee: g,
            constants: constants.iter().map(known).collect(),
            cap,
        };
        let folded = if self.ahead_.is_none() {
            self.fold_in_turn(&request, call)?
        } else if call.extra_count != parameters && self.program_.waits_for_turn() {
            // Whether a copy fits depends on the arguments past the last
            // parameter, so the first call decides it for the others.
            return Err(BadAlloc);
        } else {
            self.fold_ahead(request, call)?
        };
        let Some(folded) = folded else {
            return Ok(None);
        };
        if folded.body.is_none()
            || u64::from(folded.size) > self.folded_budget_
            || (handler_code && folded.unwinds)
            || !self.fits(caller_detail, call, &folded, cap)
        {
            return Ok(None);
        }
        self.folded_budget_ = self.folded_budget_.wrapping_sub(u64::from(folded.size));
        Ok(Some(folded))
    }

    /// The copy for a request in the wave's turn. All callers share the
    /// copies and the number of failures.
    fn fold_in_turn(
        &mut self,
        request: &Request,
        call: &Instruction,
    ) -> Result<Option<Arc<Folded>>, BadAlloc> {
        self.answer(request, |runner| {
            Ok(Some(Arc::new(runner.fold(request, call)?)))
        })
    }

    /// The wave's answer to a request. What is not known yet, `make` makes;
    /// if it cannot, nothing is remembered.
    fn answer(
        &mut self,
        request: &Request,
        make: impl FnOnce(&mut Self) -> Result<Option<Arc<Folded>>, BadAlloc>,
    ) -> Result<Option<Arc<Folded>>, BadAlloc> {
        let g = request.callee;
        if self.folded_failures_[g as usize] >= kFoldedFailures {
            return Ok(None);
        }
        let first = self.folded_constants_.len();
        self.folded_constants_.extend_from_slice(&request.constants);
        let hash = hash_constants(&request.constants);
        let found = lookup(
            &self.folded_entries_,
            self.folded_oversized_first_[g as usize],
            &self.folded_index_,
            (g, self.folded_gen_[g as usize], hash),
            &self.folded_constants_,
            first,
            (request.cap, self.options_.level),
        );
        let folded = match found {
            Lookup::Hit(folded) => {
                self.folded_constants_.truncate(first);
                return Ok(folded);
            }
            // Charge each distinct skipped key once against the existing
            // limit, without cloning and simplifying the body again.
            Lookup::Skip => None,
            Lookup::Miss => {
                let folded = make(self)?;
                if folded.is_none() {
                    self.folded_constants_.truncate(first);
                    return Ok(None);
                }
                folded
            }
        };
        self.remember_fold(g, first, hash, folded.clone())?;
        Ok(folded)
    }

    /// The copy for a request before the wave's turn, and a note of it.
    fn fold_ahead(
        &mut self,
        request: Request,
        call: &Instruction,
    ) -> Result<Option<Arc<Folded>>, BadAlloc> {
        let ahead = self.ahead_.as_mut().expect("a thread ahead of the turn");
        let h = hash_constants(&request.constants);
        let key = (request.callee, request.cap, h);
        let hit_at = if let Some(bucket) = ahead.asked_index.get(&key) {
            bucket
                .iter()
                .copied()
                .find(|&at| ahead.asked[at].request == request)
        } else {
            None
        };
        if let Some(at) = hit_at {
            let folded = ahead.asked[at].folded.clone();
            // Even a hit needs room under the failure limit. Only the last
            // intervening failure of this callee needs a check in the turn.
            if is_usable(folded.as_ref())
                && let Some(&(_, last_fail)) = ahead.asked_failures.get(&request.callee)
                && last_fail > at
            {
                ahead.asked[last_fail].reused_after = true;
            }
            return Ok(folded);
        }
        let failures = ahead
            .asked_failures
            .get(&request.callee)
            .map_or(0, |&(c, _)| c);
        let known = {
            let known = ahead.known_folds(request.callee);
            if known.failures + failures >= kFoldedFailures {
                Some(None)
            } else {
                match known.lookup_known(&request.constants, request.cap, self.options_.level) {
                    Lookup::Hit(folded) => Some(folded),
                    Lookup::Skip => Some(None),
                    Lookup::Miss => None,
                }
            }
        };
        let folded = match known {
            Some(folded) => folded,
            None => Some(Arc::new(self.fold(&request, call)?)),
        };
        if self.program_.is_refused() {
            return Err(BadAlloc);
        }
        let ahead = self.ahead_.as_mut().expect("a thread ahead of the turn");
        let idx = ahead.asked.len();
        let callee = request.callee;
        if !is_usable(folded.as_ref()) {
            let entry = ahead.asked_failures.entry(callee).or_insert((0, 0));
            entry.0 += 1;
            entry.1 = idx;
        }
        ahead.asked_index.entry(key).or_default().push(idx);
        ahead.asked.push(Asked {
            request,
            folded: folded.clone(),
            reused_after: false,
        });
        Ok(folded)
    }

    /// Asks in the wave's turn for what a thread has `asked` ahead of it.
    /// Whether all answers are the thread's; if not, nothing is asked.
    pub(super) fn confirm(&mut self, asked: &[Asked]) -> bool {
        let kept = self.folded_entries_.len();
        for Asked {
            request,
            folded,
            reused_after,
        } in asked
        {
            let mut missed = false;
            let answer = self.answer(request, |_| {
                missed = folded.is_none();
                Ok(folded.clone())
            });
            let same = match &answer {
                Ok(answer) if is_usable(answer.as_ref()) => *answer == *folded,
                Ok(_) => !missed && !is_usable(folded.as_ref()),
                Err(BadAlloc) => false,
            };
            if !same
                || (*reused_after
                    && self.folded_failures_[request.callee as usize] >= kFoldedFailures)
            {
                self.forget_folds(kept);
                return false;
            }
        }
        true
    }

    pub(super) fn constants_of(&self, entry: &FoldedEntry) -> &[FoldedConstant] {
        &self.folded_constants_[entry.first as usize..][..entry.count as usize]
    }

    /// What the wave knows about the copies of `f`, which may yet change.
    pub(super) fn known_folds(&self, f: usize) -> Known {
        let mut known = Known {
            failures: self.folded_failures_[f],
            ..Known::default()
        };
        let mut at = self.folded_first_[f];
        while let Some(entry) = self.folded_entries_.get(at as usize) {
            known.add(self.constants_of(entry), entry, known.failures);
            at = entry.next;
        }
        known
    }

    /// Folds the constants of a request into a copy of its callee.
    fn fold(&mut self, request: &Request, call: &Instruction) -> Result<Folded, BadAlloc> {
        let callee = self.graph_.functions[request.callee as usize];
        let detail = self.program_.symbols[callee as usize].detail as usize;
        let body = self.program_.body_of(callee);
        let mut body = body.expect("a call graph function has a body").copied()?;
        for constant in &request.constants {
            let value = if constant.global == kNoId {
                let bits = Literal {
                    low: constant.low,
                    high: constant.high,
                };
                integer_value(body.get_mut(), bits)?
            } else {
                Value::symbol(constant.global)
            };
            replace_parameter(body.get_mut(), constant.parameter, value)?;
        }
        // The passes find the copy in the callee's place, and what they note
        // about it is not the callee's.
        let known = self.facts(callee);
        let mut own = NullableOwned::default();
        own.reset(Some(body));
        mem::swap(&mut own, &mut self.program_.functions[detail].body);
        let locals = self.program_.debug.get_mut();
        let locals = locals.and_then(|debug| debug.functions.get_mut(callee as usize));
        let locals = locals.map(mem::take);
        let mut made = (self.simplify_)(
            self.program_,
            self.stats_,
            self.unrolled_size_,
            self.nounwind_,
            callee,
        );
        let mut shape = Shape::default();
        if made.is_ok() {
            match shape_of::<false>(self.program_, callee, self.nounwind_, None) {
                Ok(found) => shape = found,
                Err(error) => made = Err(error),
            }
        }
        mem::swap(&mut own, &mut self.program_.functions[detail].body);
        self.program_.functions.release_if_empty(detail);
        if let Some(locals) = locals
            && let Some(debug) = self.program_.debug.get_mut()
        {
            debug.functions[callee as usize] = locals;
        }
        self.set_facts(callee, known)?;
        made?;
        let cost = match shape.unpriced {
            0 => shape.cost,
            _ => u32::MAX,
        };
        let usable = !shape.eh
            && !shape.r#unsafe
            && (shape.size <= request.cap || self.may_fit(call, cost, request.cap));
        Ok(Folded {
            body: own.take().filter(|_| usable),
            size: shape.size,
            cost,
            unwinds: shape.unwinds,
            r#loop: shape.r#loop,
        })
    }
    // Whether the constants leave so little of a large callee that a copy may
    // pay.
    fn leaves_little(
        &self,
        caller_detail: usize,
        callee: SymbolId,
        constants: &[(u32, Value)],
        cap: u32,
    ) -> Result<bool, BadAlloc> {
        let caller = self.program_.functions[caller_detail].body.get();
        let caller = caller.expect("a call graph function has a body");
        let body = self.program_.body_of(callee);
        let body = body.expect("a call graph function has a body");
        let most = 2 * (cap + slot_cost::MAX_CREDIT);
        reaches_at_most(caller, &body, constants, most)
    }
    // Whether a copy past the cap can fit at some call.
    fn may_fit(&self, call: &Instruction, cost: u32, cap: u32) -> bool {
        self.options_.level >= 3
            && !is_wasm(self.program_.target)
            && cost.saturating_sub(call_site_cost(call)) <= cap + cap / 4 + slot_cost::MAX_CREDIT
    }
    // Whether a copy is worth its place at the call. One past the cap has to
    // save the caller packing its arguments, and is priced as any other
    // callee.
    fn fits(&self, caller_detail: usize, call: &Instruction, folded: &Folded, cap: u32) -> bool {
        if folded.size <= cap {
            return true;
        }
        let caller = self.program_.functions[caller_detail].body.get();
        let caller = caller.expect("a call graph function has a body");
        let spared = call_site_cost(call) + cap + cap / 4;
        let needed = folded.cost.saturating_sub(spared).max(1);
        call.extra_count as usize <= slot_cost::MAX_ARGUMENTS
            && slot_cost::covers_unpacking(caller, call, folded.body(), needed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folded(size: u32, usable: bool) -> Arc<Folded> {
        let body = usable.then(|| FunctionBody::default().copied().unwrap());
        Arc::new(Folded {
            body,
            size,
            cost: size,
            unwinds: false,
            r#loop: false,
        })
    }

    fn args(global: u32, line: u64, flag: u64) -> [FoldedConstant; 3] {
        [
            FoldedConstant {
                parameter: 0,
                global,
                low: 0,
                high: 0,
            },
            FoldedConstant {
                parameter: 1,
                global: kNoId,
                low: line,
                high: 0,
            },
            FoldedConstant {
                parameter: 2,
                global: kNoId,
                low: flag,
                high: 0,
            },
        ]
    }

    #[test]
    fn repeated_oversize_trials_only_suppress_similar_misses() {
        let mut constants = [
            args(3, 10, 0),
            args(4, 20, 0),
            args(5, 30, 0),
            args(6, 40, 0),
        ]
        .concat();
        let entry = |next, oversized_next, first: u32, size| FoldedEntry {
            callee: 0,
            next,
            oversized_next,
            hash: hash_constants(&constants[first as usize..first as usize + 3]),
            first,
            count: 3,
            size,
            folded: Some(folded(size, size <= 80)),
        };
        let entries = [
            entry(kNoId, kNoId, 0, 20),
            entry(0, kNoId, 3, 90),
            entry(1, 1, 6, 90),
        ];
        let mut index = std::collections::HashMap::new();
        for (i, e) in entries.iter().enumerate() {
            index
                .entry((0u32, 0u32, e.hash))
                .or_insert_with(Vec::new)
                .push(i as u32);
        }
        let find = |constants: &[FoldedConstant], oversized_head, level| {
            let h = hash_constants(&constants[9..]);
            lookup(
                &entries,
                oversized_head,
                &index,
                (0, 0, h),
                constants,
                9,
                (80, level),
            )
        };
        assert!(matches!(find(&constants, 1, 3), Lookup::Miss));
        assert!(matches!(find(&constants, 2, 1), Lookup::Miss));
        assert!(matches!(find(&constants, 2, 3), Lookup::Skip));
        constants[9..].copy_from_slice(&args(6, 40, 1));
        assert!(matches!(find(&constants, 2, 3), Lookup::Miss));
        constants[9..].copy_from_slice(&args(3, 10, 0));
        let Lookup::Hit(Some(first)) = find(&constants, 2, 3) else {
            panic!("the first copy is made with these constants");
        };
        assert_eq!((first.size, first.body.is_some()), (20, true));
    }

    #[test]
    fn known_hash_index_matches_linear_scan_past_threshold() {
        let mut known = Known::default();
        known.settle(false);
        for i in 0..48u64 {
            let key = args(i as u32, i * 10, i % 2);
            let entry = FoldedEntry {
                callee: 0,
                next: kNoId,
                oversized_next: kNoId,
                hash: hash_constants(&key),
                first: 0,
                count: 3,
                size: 10 + i as u32,
                folded: Some(folded(10 + i as u32, true)),
            };
            known.add(&key, &entry, 0);
        }
        assert!(!known.by_hash.is_empty());
        for i in 0..48u64 {
            let key = args(i as u32, i * 10, i % 2);
            let found = known
                .find(&key)
                .expect("cached entry")
                .expect("folded body");
            assert_eq!(found.size, 10 + i as u32);
        }
        assert!(known.find(&args(999, 0, 0)).is_none());
        known.settle(true);
        assert!(known.find(&args(0, 0, 0)).is_none());
    }

    #[test]
    fn known_lookup_skips_repeated_oversized_and_resets_on_change() {
        let mut known = Known::default();
        let ok_args = args(3, 10, 0);
        let over1 = args(4, 20, 0);
        let over2 = args(5, 30, 0);
        let probe = args(6, 40, 0);
        let diff_flag = args(6, 40, 1);

        let mk = |size| FoldedEntry {
            callee: 0,
            next: kNoId,
            oversized_next: kNoId,
            hash: 0,
            first: 0,
            count: 3,
            size,
            folded: Some(folded(size, size <= kFoldedCap)),
        };

        known.add(&ok_args, &mk(20), 0);
        known.add(&over1, &mk(kFoldedCap + 10), 1);

        // Unsettled callee never reports a hit or skip.
        assert!(matches!(
            known.lookup_known(&ok_args, kFoldedCap, 3),
            Lookup::Miss
        ));
        assert!(matches!(
            known.lookup_known(&probe, kFoldedCap, 3),
            Lookup::Miss
        ));

        known.settle(false);
        // Only one oversized entry so far -> still Miss for similar args.
        assert!(matches!(
            known.lookup_known(&probe, kFoldedCap, 3),
            Lookup::Miss
        ));
        assert!(matches!(
            known.lookup_known(&ok_args, kFoldedCap, 3),
            Lookup::Hit(Some(_))
        ));

        // Second similar oversized entry with the same size triggers Skip at O2+.
        known.add(&over2, &mk(kFoldedCap + 10), 2);
        assert!(matches!(
            known.lookup_known(&probe, kFoldedCap, 3),
            Lookup::Skip
        ));
        assert!(matches!(
            known.lookup_known(&probe, kFoldedCap, 2),
            Lookup::Skip
        ));
        assert!(matches!(
            known.lookup_known(&probe, kFoldedCap, 1),
            Lookup::Miss
        ));
        assert!(matches!(
            known.lookup_known(&diff_flag, kFoldedCap, 3),
            Lookup::Miss
        ));
        assert!(matches!(
            known.lookup_known(&ok_args, kFoldedCap, 3),
            Lookup::Hit(Some(_))
        ));

        // Changing the callee clears both cached copies and oversized history.
        known.settle(true);
        assert!(matches!(
            known.lookup_known(&probe, kFoldedCap, 3),
            Lookup::Miss
        ));
        assert!(matches!(
            known.lookup_known(&ok_args, kFoldedCap, 3),
            Lookup::Miss
        ));
    }
}
