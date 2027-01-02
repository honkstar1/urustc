//! Rounds of a loop in which no test fails.
//!
//! A loop over slices has several ways out: it tests each index, and a failed
//! test leads to a panic. Where the tests compare numbers that count with limits
//! that stay, it is known before the loop how often all of them hold. A copy of
//! the loop without tests can run that many rounds in lanes. The loop itself
//! does the rest, so each way out is still taken where it was.
use super::super::function_ir_h::redirect_successors;
use super::super::loops_cpp::in_loop;
use super::*;

/// The fewest rounds that pay for entering the copy.
const kRounds: i64 = 8;
const kLoopBlocks: usize = 16;
const kLoopInstructions: usize = 96;
const kDepth: u32 = 8;

/// A loop whose blocks follow each other in every round.
struct Cycle {
    /// The one block from which the loop is entered.
    pre: BlockId,
    /// From the header to the latch.
    blocks: Vec<BlockId>,
    code: Vec<InstId>,
    exits: Vec<Exit>,
    phis: Vec<HeaderPhi>,
    /// The phi that counts the rounds of the copy.
    counter: usize,
}

/// A copy without tests and the blocks around it.
#[derive(Clone, Copy)]
pub(super) struct Copy {
    pre: BlockId,
    block: BlockId,
    after: BlockId,
    merge: BlockId,
    vectorized: bool,
}

/// A test that holds as long as the loop goes on.
#[derive(Clone, Copy)]
struct Exit {
    predicate: ComparePredicate,
    r#type: Type,
    ops: [Value; 2],
    /// How far the first operand moves in a round. Without it the answer is the
    /// same in every round.
    by: i64,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    /// Steps by a constant.
    Steps(i64),
    /// Moves with the counter, but its next value is not made from its own.
    Follows(i64),
    /// What an address holds at the start of each round: the address in the
    /// first round, and how far it moves.
    Reads(Value, i64),
    Other,
}

#[derive(Clone, Copy)]
struct HeaderPhi {
    result: TempId,
    r#type: Type,
    start: Value,
    next: Value,
    kind: Kind,
}

/// A sum of values from outside the loop, each times a factor, and a constant.
#[derive(Default)]
struct Sum {
    terms: Vec<(u8, u32, i64)>,
    constant: i64,
}

impl LoopVectorizer<'_, '_> {
    fn def_in(&self, l: &Cycle, v: Value) -> Option<(BlockId, InstId)> {
        let body = self.body();
        if !v.is(ValueKind::Temp) || v.index < body.parameter_count {
            return None;
        }
        let def = body.temps[v.index as usize].def;
        let block = *self.c.block_of.get(def as usize)?;
        l.blocks.contains(&block).then_some((block, def))
    }

    /// Reads the loop as one way from its header back to it.
    fn read_cycle(&self, r#loop: u32, pre: BlockId) -> Result<Option<Cycle>, BadAlloc> {
        let found = &self.forest.loops[r#loop as usize];
        let body = self.body();
        let mut l = Cycle {
            pre,
            blocks: Vec::new(),
            code: Vec::new(),
            exits: Vec::new(),
            phis: Vec::new(),
            counter: usize::MAX,
        };
        let mut tests = Vec::new();
        let mut b = found.header;
        loop {
            vector::push(&mut l.blocks, b)?;
            let last = body.blocks[b as usize].last;
            let mut i = body.blocks[b as usize].first;
            while i != last {
                let inst = &body.instructions[i as usize];
                let fits = match inst.op {
                    Opcode::Phi => b == found.header && inst.extra_count == 4,
                    Opcode::Load | Opcode::Store => inst.flags & IF_VOLATILE.0 == 0,
                    Opcode::Binary
                    | Opcode::Unary
                    | Opcode::Compare
                    | Opcode::Select
                    | Opcode::Convert
                    | Opcode::Copy
                    | Opcode::Index => true,
                    _ => false,
                };
                if !fits
                    || inst.r#type.is_vector()
                    || (inst.r#type.is_object() && inst.op != Opcode::Index)
                    || l.code.len() == kLoopInstructions
                {
                    return Ok(None);
                }
                if inst.op != Opcode::Phi {
                    vector::push(&mut l.code, i)?;
                }
                i = inst.next;
            }
            let end = &body.instructions[last as usize];
            b = match end.op {
                Opcode::Jump => end.ops[0].index,
                Opcode::Branch => {
                    let inside = [1, 2].map(|k| in_loop(&self.forest, r#loop, end.ops[k].index));
                    if inside[0] == inside[1] {
                        return Ok(None);
                    }
                    vector::push(&mut tests, (end.ops[0], inside[0]))?;
                    end.ops[if inside[0] { 1 } else { 2 }].index
                }
                _ => return Ok(None),
            };
            if b == found.header {
                break;
            }
            if l.blocks.len() == found.blocks.len() {
                return Ok(None);
            }
        }
        if l.blocks.len() != found.blocks.len() || tests.len() < 2 || !self.read_header(&mut l)? {
            return Ok(None);
        }
        for (tested, stays) in tests {
            let Some(exit) = self.read_test(&l, tested, stays) else {
                return Ok(None);
            };
            vector::push(&mut l.exits, exit)?;
        }
        Ok(self.lanes_in_sight(&l).then_some(l))
    }

    fn read_header(&self, l: &mut Cycle) -> Result<bool, BadAlloc> {
        let body = self.body();
        let latch = *l.blocks.last().unwrap();
        let mut i = body.blocks[l.blocks[0] as usize].first;
        while body.instructions[i as usize].op == Opcode::Phi {
            let phi = &body.instructions[i as usize];
            let own = Value::temp(phi.result);
            let next = phi_incoming(body, phi, latch);
            let mut kind = Kind::Other;
            if let Some((_, def)) = self.def_in(l, next) {
                let step = &body.instructions[def as usize];
                let whole = storage_bytes(phi.r#type) == 8 && !phi.r#type.is_float();
                if whole && step.ops[0] == own && step.ops[1].is(ValueKind::Integer) {
                    let by = body.literals[step.ops[1].index as usize].low as i64;
                    match (step.op, BinaryOp(step.sub)) {
                        (Opcode::Index, _) => {
                            kind = Kind::Steps(by.wrapping_mul(storage_bytes(step.r#type) as i64));
                        }
                        (Opcode::Binary, BinaryOp::Add) => kind = Kind::Steps(by),
                        (Opcode::Binary, BinaryOp::Sub) => kind = Kind::Steps(by.wrapping_neg()),
                        _ => {}
                    }
                }
            }
            vector::push(
                &mut l.phis,
                HeaderPhi {
                    result: phi.result,
                    r#type: phi.r#type,
                    start: phi_incoming(body, phi, l.pre),
                    next,
                    kind,
                },
            )?;
            i = phi.next;
        }
        let counts = |phi: &HeaderPhi| match phi.kind {
            Kind::Steps(by) if phi.r#type.is_integer() => by == 1,
            _ => false,
        };
        let Some(counter) = l.phis.iter().position(counts) else {
            return Ok(false);
        };
        l.counter = counter;
        for k in 0..l.phis.len() {
            let phi = l.phis[k];
            if phi.kind != Kind::Other {
                continue;
            }
            if let Some((address, by)) = self.read_ahead(l, &phi)? {
                l.phis[k].kind = Kind::Reads(address, by);
            } else if storage_bytes(phi.r#type) == 8
                && !phi.r#type.is_float()
                && let Some(by) = self.motion(l, phi.next, kDepth)
                && self.starts_so(l, phi.start, phi.next, by)?
            {
                l.phis[k].kind = Kind::Follows(by);
            }
        }
        Ok(true)
    }

    /// Whether `start` is one step before what `next` is in the first round.
    fn starts_so(&self, l: &Cycle, start: Value, next: Value, by: i64) -> Result<bool, BadAlloc> {
        let (mut first, mut second) = (Sum::default(), Sum::default());
        if !self.sum(l, start, 1, kDepth, &mut first)?
            || !self.sum(l, next, 1, kDepth, &mut second)?
        {
            return Ok(false);
        }
        first.terms.sort_unstable();
        second.terms.sort_unstable();
        Ok(first.terms == second.terms && first.constant.wrapping_add(by) == second.constant)
    }

    /// Adds `times` what `v` is in the first round to `out`.
    fn sum(
        &self,
        l: &Cycle,
        v: Value,
        times: i64,
        depth: u32,
        out: &mut Sum,
    ) -> Result<bool, BadAlloc> {
        let body = self.body();
        let literal = |v: Value| body.literals[v.index as usize].low as i64;
        if v.is(ValueKind::Integer) {
            out.constant = out.constant.wrapping_add(literal(v).wrapping_mul(times));
            return Ok(true);
        }
        let inside = self.def_in(l, v).is_some();
        if let Some(phi) = (l.phis.iter()).find(|phi| inside && v == Value::temp(phi.result)) {
            let steps = matches!(phi.kind, Kind::Steps(_));
            return Ok(steps && depth != 0 && self.sum(l, phi.start, times, depth - 1, out)?);
        }
        if v.is(ValueKind::Temp) && v.index >= body.parameter_count && depth != 0 {
            let inst = &body.instructions[body.temps[v.index as usize].def as usize];
            let [a, b, _] = inst.ops;
            let size = storage_bytes(inst.r#type) as i64;
            let word = size == 8 && inst.r#type.is_integer();
            match (inst.op, BinaryOp(inst.sub)) {
                (Opcode::Copy, _) => return self.sum(l, a, times, depth - 1, out),
                (Opcode::Index, _) => {
                    return Ok(self.sum(l, a, times, depth - 1, out)?
                        && self.sum(l, b, times.wrapping_mul(size), depth - 1, out)?);
                }
                (Opcode::Binary, BinaryOp::Add) if word => {
                    return Ok(self.sum(l, a, times, depth - 1, out)?
                        && self.sum(l, b, times, depth - 1, out)?);
                }
                (Opcode::Binary, BinaryOp::Mul) if word && b.is(ValueKind::Integer) => {
                    return self.sum(l, a, times.wrapping_mul(literal(b)), depth - 1, out);
                }
                _ => {}
            }
        }
        vector::push(&mut out.terms, (v.kind.0, v.index, times))?;
        Ok(!inside)
    }

    /// The address that `phi` has the contents of at the start of each round,
    /// if the round before and the way into the loop have just loaded them.
    fn read_ahead(&self, l: &Cycle, phi: &HeaderPhi) -> Result<Option<(Value, i64)>, BadAlloc> {
        let Some((start, next)) = self.just_read(l, phi) else {
            return Ok(None);
        };
        let Some(by) = self.motion(l, next, kDepth) else {
            return Ok(None);
        };
        Ok((self.starts_so(l, start, next, by)?).then_some((start, by)))
    }

    /// The addresses of the loads that `phi` gets its values from, if nothing
    /// is written between them and the start of a round.
    fn just_read(&self, l: &Cycle, phi: &HeaderPhi) -> Option<(Value, Value)> {
        let body = self.body();
        let (_, next) = self.def_in(l, phi.next)?;
        let load = body.instructions[next as usize];
        let start = phi.start;
        if load.op != Opcode::Load
            || !start.is(ValueKind::Temp)
            || start.index < body.parameter_count
        {
            return None;
        }
        let first = body.temps[start.index as usize].def;
        let entry = &body.instructions[first as usize];
        if entry.op != Opcode::Load
            || entry.r#type != load.r#type
            || entry.flags & IF_VOLATILE.0 != 0
        {
            return None;
        }
        let late = l.code.iter().skip_while(|&&i| i != next);
        if late
            .into_iter()
            .any(|&i| body.instructions[i as usize].op == Opcode::Store)
        {
            return None;
        }
        // From the first load on, one way leads to the loop.
        let from = *self.c.block_of.get(first as usize)?;
        let mut b = l.pre;
        for _ in 0..4 {
            let mut i = if b == from {
                entry.next
            } else {
                body.blocks[b as usize].first
            };
            while i != kNoId {
                let inst = &body.instructions[i as usize];
                if !matches!(
                    inst.op,
                    Opcode::Phi
                        | Opcode::Load
                        | Opcode::Binary
                        | Opcode::Unary
                        | Opcode::Compare
                        | Opcode::Select
                        | Opcode::Convert
                        | Opcode::Copy
                        | Opcode::Index
                        | Opcode::Addr
                        | Opcode::Jump
                        | Opcode::Branch
                ) {
                    return None;
                }
                i = inst.next;
            }
            if b == from {
                return Some((entry.ops[0], load.ops[0]));
            }
            let pred = &self.c.cfg.pred;
            let (low, high) = (pred.offsets()[b as usize], pred.offsets()[b as usize + 1]);
            if high != low + 1 {
                return None;
            }
            b = pred.targets()[low as usize];
        }
        None
    }

    /// How far `v` moves in a round, if that is always the same.
    fn motion(&self, l: &Cycle, v: Value, depth: u32) -> Option<i64> {
        let body = self.body();
        let Some((_, def)) = self.def_in(l, v) else {
            return Some(0);
        };
        let depth = depth.checked_sub(1)?;
        let inst = &body.instructions[def as usize];
        let wide = storage_bytes(inst.r#type) == 8 && !inst.r#type.is_float();
        let literal = |v: Value| {
            (v.is(ValueKind::Integer)).then(|| body.literals[v.index as usize].low as i64)
        };
        match inst.op {
            Opcode::Phi => match (l.phis.iter()).find(|phi| phi.result == inst.result)?.kind {
                Kind::Steps(by) | Kind::Follows(by) => Some(by),
                Kind::Reads(..) | Kind::Other => None,
            },
            Opcode::Copy if wide => self.motion(l, inst.ops[0], depth),
            Opcode::Index => {
                let base = self.motion(l, inst.ops[0], depth)?;
                let by = self.motion(l, inst.ops[1], depth)?;
                base.checked_add(by.checked_mul(storage_bytes(inst.r#type) as i64)?)
            }
            Opcode::Binary if wide && inst.r#type.is_integer() => {
                let a = self.motion(l, inst.ops[0], depth)?;
                match BinaryOp(inst.sub) {
                    BinaryOp::Add => a.checked_add(self.motion(l, inst.ops[1], depth)?),
                    BinaryOp::Sub => a.checked_sub(self.motion(l, inst.ops[1], depth)?),
                    BinaryOp::Mul => a.checked_mul(literal(inst.ops[1])?),
                    BinaryOp::Shl => {
                        let by = literal(inst.ops[1]).filter(|by| (0..32).contains(by))?;
                        a.checked_mul(1 << by)
                    }
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// Reads a test that holds where the loop goes on.
    fn read_test(&self, l: &Cycle, tested: Value, stays: bool) -> Option<Exit> {
        let body = self.body();
        let word = Type::scalar(TypeKind::I64);
        let mut exit = Exit {
            predicate: ComparePredicate::Ne,
            r#type: word,
            ops: [tested, Value::none()],
            by: 0,
        };
        if tested.is(ValueKind::Temp) {
            exit.r#type = body.temps[tested.index as usize].r#type;
        }
        if tested.is(ValueKind::Temp) && tested.index >= body.parameter_count {
            let inst = &body.instructions[body.temps[tested.index as usize].def as usize];
            if inst.op == Opcode::Compare {
                exit.predicate = ComparePredicate(inst.sub);
                exit.r#type = inst.r#type;
                exit.ops = [inst.ops[0], inst.ops[1]];
            }
        }
        if !stays {
            exit.predicate = negated(exit.predicate);
        }
        if exit.r#type.is_float() {
            return None;
        }
        let fixed = |v: Value| v.is(ValueKind::None) || self.def_in(l, v).is_none();
        if fixed(exit.ops[0]) && fixed(exit.ops[1]) {
            return Some(exit);
        }
        if storage_bytes(exit.r#type) != 8 {
            return None;
        }
        if fixed(exit.ops[0]) {
            exit.ops.swap(0, 1);
            exit.predicate = swapped_operands(exit.predicate);
        }
        if !fixed(exit.ops[1]) {
            return None;
        }
        exit.by = self.motion(l, exit.ops[0], kDepth)?;
        let up = exit.by > 0;
        let counts = exit.by != i64::MIN && exit.by.unsigned_abs().is_power_of_two();
        let fits = match exit.predicate {
            ComparePredicate::Ne => true,
            ComparePredicate::Lt
            | ComparePredicate::Le
            | ComparePredicate::Ult
            | ComparePredicate::Ule => up,
            ComparePredicate::Gt
            | ComparePredicate::Ge
            | ComparePredicate::Ugt
            | ComparePredicate::Uge => !up,
            _ => false,
        };
        (counts && fits).then_some(exit)
    }

    /// Whether all accesses go from one element to the next or stay, and every
    /// value that the rounds hand on is a counter or a result put together.
    fn lanes_in_sight(&self, l: &Cycle) -> bool {
        let body = self.body();
        let mut moves = false;
        for &i in &l.code {
            let inst = &body.instructions[i as usize];
            let store = inst.op == Opcode::Store;
            if !store && inst.op != Opcode::Load {
                continue;
            }
            let bytes = lane_bytes(inst.r#type) as i64;
            let Some(by) = self.motion(l, inst.ops[usize::from(store)], kDepth) else {
                return false;
            };
            if bytes == 0 || (by.abs() != bytes && (store || by != 0)) {
                return false;
            }
            moves |= by != 0;
        }
        moves
            && l.phis
                .iter()
                .all(|phi| match (phi.kind, self.def_in(l, phi.next)) {
                    (Kind::Other, Some((_, def))) => {
                        let step = &body.instructions[def as usize];
                        let own = Value::temp(phi.result);
                        let alone = l.phis.iter().filter(|other| other.next == phi.next);
                        step.op == Opcode::Binary
                            && step.ops[..2].contains(&own)
                            && alone.count() == 1
                    }
                    (kind, _) => kind != Kind::Other,
                })
    }

    /// What `v` is in the first round.
    fn first(&mut self, l: &Cycle, v: Value) -> Result<Value, BadAlloc> {
        let Some((_, def)) = self.def_in(l, v) else {
            return Ok(v);
        };
        let mut inst = self.body().instructions[def as usize];
        if inst.op == Opcode::Phi {
            let phi = l.phis.iter().find(|phi| phi.result == inst.result);
            return Ok(phi.unwrap().start);
        }
        let r#type = self.body().temps[inst.result as usize].r#type;
        for v in &mut inst.ops {
            if v.is(ValueKind::Temp) {
                *v = self.first(l, *v)?;
            }
        }
        // The loop may leave before it computes this.
        inst.speculate();
        self.emit(inst, r#type)
    }

    fn select(&mut self, c: Value, x: Value, y: Value) -> Result<Value, BadAlloc> {
        let word = Type::scalar(TypeKind::I64);
        let mut inst = make_instruction(Opcode::Select, word);
        inst.ops = [c, x, y];
        self.emit(inst, word)
    }

    fn word(&mut self, v: Value) -> Result<Value, BadAlloc> {
        let word = Type::scalar(TypeKind::I64);
        if !v.is(ValueKind::Temp) || !self.body().temps[v.index as usize].r#type.is_pointer() {
            return Ok(v);
        }
        let mut copy = make_instruction(Opcode::Copy, word);
        copy.ops[0] = v;
        self.emit(copy, word)
    }

    /// How many rounds the test of `exit` holds in.
    fn rounds(&mut self, l: &Cycle, exit: &Exit) -> Result<Value, BadAlloc> {
        let word = Type::scalar(TypeKind::I64);
        let first = self.first(l, exit.ops[0])?;
        let limit = match exit.ops[1].kind {
            ValueKind::None => self.literal(0)?,
            _ => exit.ops[1],
        };
        let (from, to) = (self.word(first)?, self.word(limit)?);
        let (high, low) = if exit.by > 0 { (to, from) } else { (from, to) };
        let mut count = self.binary(BinaryOp::Sub, word, high, low, word)?;
        let shift = exit.by.unsigned_abs().trailing_zeros();
        let strict = matches!(
            exit.predicate,
            ComparePredicate::Lt
                | ComparePredicate::Gt
                | ComparePredicate::Ult
                | ComparePredicate::Ugt
        );
        let equal = exit.predicate == ComparePredicate::Ne;
        let one = self.literal(1)?;
        if strict && shift != 0 {
            count = self.binary(BinaryOp::Sub, word, count, one, word)?;
        }
        if shift != 0 {
            let by = self.literal(i64::from(shift))?;
            count = self.binary(BinaryOp::UShr, word, count, by, word)?;
        }
        if equal {
            return Ok(count);
        }
        if !strict || shift != 0 {
            count = self.binary(BinaryOp::Add, word, count, one, word)?;
        }
        let holds = self.compare(exit.predicate, exit.r#type, first, limit)?;
        let none = self.literal(0)?;
        self.select(holds, count, none)
    }

    /// What has gone by `by` in each round from `start` on, when the counter
    /// has reached `counted`.
    fn follow(
        &mut self,
        l: &Cycle,
        start: Value,
        r#type: Type,
        by: i64,
        counted: Value,
    ) -> Result<Value, BadAlloc> {
        if by == 0 {
            return Ok(start);
        }
        let word = Type::scalar(TypeKind::I64);
        let begin = l.phis[l.counter].start;
        let zero =
            begin.is(ValueKind::Integer) && self.body().literals[begin.index as usize].low == 0;
        let mut offset = if zero {
            counted
        } else {
            self.binary(BinaryOp::Sub, word, counted, begin, word)?
        };
        if by != 1 {
            let by = self.literal(by)?;
            offset = self.binary(BinaryOp::Mul, word, offset, by, word)?;
        }
        if r#type.is_pointer() {
            let mut inst = make_instruction(Opcode::Index, Type::scalar(TypeKind::U8));
            inst.ops[0] = start;
            inst.ops[1] = offset;
            return self.emit(inst, r#type);
        }
        self.binary(BinaryOp::Add, word, start, offset, r#type)
    }

    /// The value of `phi`, unless it has to be handed on.
    fn known(
        &mut self,
        l: &Cycle,
        phi: &HeaderPhi,
        counted: Value,
    ) -> Result<Option<Value>, BadAlloc> {
        Ok(Some(match phi.kind {
            Kind::Follows(by) => self.follow(l, phi.start, phi.r#type, by, counted)?,
            Kind::Reads(start, by) => {
                let pointer = Type::scalar(TypeKind::Ptr);
                let mut load = make_instruction(Opcode::Load, phi.r#type);
                load.ops[0] = self.follow(l, start, pointer, by, counted)?;
                self.emit(load, phi.r#type)?
            }
            Kind::Steps(_) | Kind::Other => return Ok(None),
        }))
    }

    fn jump(&mut self, to: BlockId) -> Result<(), BadAlloc> {
        let mut jump = make_instruction(Opcode::Jump, Type::scalar(TypeKind::Void));
        jump.ops[0] = Value::block(to);
        self.finish_block(jump)
    }

    fn branch(&mut self, c: Value, yes: BlockId, no: BlockId) -> Result<(), BadAlloc> {
        let mut branch = make_instruction(Opcode::Branch, Type::scalar(TypeKind::Void));
        branch.ops = [c, Value::block(yes), Value::block(no)];
        self.finish_block(branch)
    }

    /// Makes copies without tests of all loops that can have one.
    pub(super) fn run_rounds_without_tests(&mut self) -> Result<bool, BadAlloc> {
        let mut changed = false;
        vector::resize(&mut self.done, self.c.body.blocks.len(), 0)?;
        for k in 0..self.forest.loops.len() as u32 {
            changed |= self.run_checked_rounds(k)?;
        }
        if changed {
            self.c.invalidate_cfg();
            self.c.ensure_cfg()?;
            find_loops(&self.c.body, &self.c.cfg, &mut self.forest)?;
            map_instruction_blocks(&self.c.body, &mut self.c.block_of)?;
            self.c.invalidate_block_of();
        }
        Ok(changed)
    }

    /// Runs the rounds in which no test fails in a copy without tests.
    pub(super) fn run_checked_rounds(&mut self, r#loop: u32) -> Result<bool, BadAlloc> {
        let found = &self.forest.loops[r#loop as usize];
        let header = found.header;
        if !(2..=kLoopBlocks).contains(&found.blocks.len())
            || found.latches.len() != 1
            || self.done[header as usize] != 0
            || self.forest.innermost[header as usize] != r#loop
        {
            return Ok(false);
        }
        let (latch, pred) = (found.latches[0], &self.c.cfg.pred);
        let preds =
            pred.offsets()[header as usize] as usize..pred.offsets()[header as usize + 1] as usize;
        let &[a, b] = &pred.targets()[preds] else {
            return Ok(false);
        };
        let outside = if a == latch { b } else { a };
        let Some(mut l) = self.read_cycle(r#loop, outside)? else {
            return Ok(false);
        };
        if self.forest.loops[r#loop as usize].preheader == kNoId {
            if !make_loop_preheader(&mut self.c.body, &self.c.cfg, &self.forest, r#loop)? {
                return Ok(false);
            }
            l.pre = self.c.body.blocks.len() as u32 - 1;
        }
        let word = Type::scalar(TypeKind::I64);
        let old_end = self.body().blocks[l.pre as usize].last;
        let before = previous_in_block(self.body(), l.pre, old_end);
        self.at(l.pre, before);
        let mut enter = Value::none();
        let mut count = Value::none();
        for exit in &l.exits {
            if exit.by == 0 {
                let limit = match exit.ops[1].kind {
                    ValueKind::None => self.literal(0)?,
                    _ => exit.ops[1],
                };
                let holds = self.compare(exit.predicate, exit.r#type, exit.ops[0], limit)?;
                enter = match enter.kind {
                    ValueKind::None => holds,
                    _ => self.binary(BinaryOp::And, word, enter, holds, word)?,
                };
                continue;
            }
            let rounds = self.rounds(&l, exit)?;
            count = if count.is(ValueKind::None) {
                rounds
            } else {
                let less = self.compare(ComparePredicate::Ult, word, rounds, count)?;
                self.select(less, rounds, count)?
            };
        }
        let fewest = self.literal(kRounds)?;
        let enough = self.compare(ComparePredicate::Uge, word, count, fewest)?;
        enter = match enter.kind {
            ValueKind::None => enough,
            _ => self.binary(BinaryOp::And, word, enter, enough, word)?,
        };
        let counter = l.phis[l.counter];
        let begin = self.word(counter.start)?;
        let end = self.binary(BinaryOp::Add, word, begin, count, word)?;
        let (copy, after, merge) = {
            let body = &mut *self.c.body;
            (
                append_block(body, BlockKind::LoopPreheader)?,
                append_block(body, BlockKind::LoopPreheader)?,
                append_block(body, BlockKind::LoopPreheader)?,
            )
        };
        self.branch(enter, copy, merge)?;
        // The old jump to the header is left out.
        let tail = self.tail;
        let body = &mut *self.c.body;
        body.instructions[tail as usize].next = kNoId;
        body.blocks[l.pre as usize].last = tail;

        self.copy_rounds(&l, copy, after, end)?;
        self.hand_on(&l, copy, after, merge)?;
        let body = &mut *self.c.body;
        let mut layout = Vec::new();
        for &b in &body.layout {
            if b == header {
                vector::insert_copy(&mut layout, &[copy, after, merge])?;
            }
            vector::push(&mut layout, b)?;
        }
        body.layout = layout;
        vector::push(
            &mut self.copies_without_tests,
            Copy {
                pre: l.pre,
                block: copy,
                after,
                merge,
                vectorized: false,
            },
        )?;
        vector::resize(&mut self.done, self.c.body.blocks.len(), 0)?;
        self.done[header as usize] = 1;
        Ok(true)
    }

    pub(super) fn mark_vectorized(&mut self, block: BlockId) {
        for copy in &mut self.copies_without_tests {
            copy.vectorized |= copy.block == block;
        }
    }

    /// Takes the copies out again. The loop can go on after any round, so it
    /// does what is left after the lanes, and all where there are none.
    pub(super) fn finish_copies(&mut self) -> Result<(), BadAlloc> {
        let copies = std::mem::take(&mut self.copies_without_tests);
        for copy in &copies {
            if copy.vectorized {
                self.leave_out_rest(copy)?;
            } else {
                let body = &mut *self.c.body;
                let enter = body.blocks[copy.pre as usize].last;
                let enter = &mut body.instructions[enter as usize];
                enter.op = Opcode::Jump;
                enter.ops = [Value::block(copy.merge), Value::none(), Value::none()];
                remove_phi_incoming(body, copy.merge, copy.after);
            }
            self.c
                .body
                .layout
                .retain(|&b| b != copy.block && (copy.vectorized || b != copy.after));
        }
        if !copies.is_empty() {
            self.c.invalidate_cfg();
        }
        Ok(())
    }

    /// Leads the rounds that the lanes leave over past the copy.
    fn leave_out_rest(&mut self, copy: &Copy) -> Result<(), BadAlloc> {
        let body = &mut *self.c.body;
        let mut rest = kNoId;
        // What each value for the next round is where the copy begins.
        let mut values = Vec::new();
        let mut i = body.blocks[copy.block as usize].first;
        while body.instructions[i as usize].op == Opcode::Phi {
            let phi = body.instructions[i as usize];
            let row = &body.operands[phi.extra_first as usize..][..4];
            let own = if row[0].index == copy.block { 0 } else { 2 };
            rest = row[2 - own].index;
            vector::push(&mut values, (row[own + 1], row[3 - own]))?;
            i = phi.next;
        }
        let replace = |v: &mut Value| {
            if let Some((_, start)) = values.iter().find(|(next, _)| next == v) {
                *v = *start;
            }
        };
        for b in [copy.after, copy.merge] {
            rename_phi_incoming(body, b, copy.block, rest);
            let mut i = body.blocks[b as usize].first;
            while i != kNoId {
                let inst = &mut body.instructions[i as usize];
                let extra =
                    inst.extra_first as usize..(inst.extra_first + inst.extra_count) as usize;
                inst.ops.iter_mut().for_each(replace);
                body.operands[extra].iter_mut().for_each(replace);
                i = body.instructions[i as usize].next;
            }
        }
        let jump = body.blocks[rest as usize].last;
        redirect_successors(body, jump, copy.block, copy.after);
        Ok(())
    }

    /// Writes one round without its tests to `copy`.
    fn copy_rounds(
        &mut self,
        l: &Cycle,
        copy: BlockId,
        after: BlockId,
        end: Value,
    ) -> Result<(), BadAlloc> {
        // What the stores and the values for the next round are made of.
        let temps = self.body().temps.len();
        let mut needed = Vec::new();
        vector::assign(&mut needed, temps, false)?;
        let mut need = |v: &Value| {
            if v.is(ValueKind::Temp) {
                needed[v.index as usize] = true;
            }
        };
        for phi in &l.phis {
            if matches!(phi.kind, Kind::Steps(_) | Kind::Other) {
                need(&phi.next);
            }
        }
        let mut kept = Vec::new();
        for &i in l.code.iter().rev() {
            let inst = &self.c.body.instructions[i as usize];
            if inst.op == Opcode::Store || needed[inst.result as usize] {
                vector::push(&mut kept, i)?;
                for v in &inst.ops {
                    if v.is(ValueKind::Temp) {
                        needed[v.index as usize] = true;
                    }
                }
            }
        }
        vector::assign(&mut self.scalars, temps, Value::none())?;
        self.at(copy, kNoId);
        for phi in &l.phis {
            if !matches!(phi.kind, Kind::Steps(_) | Kind::Other) {
                continue;
            }
            let mut inst = make_instruction(Opcode::Phi, phi.r#type);
            let pairs = [Value::block(l.pre), phi.start, Value::block(copy), phi.next];
            inst.extra_first = append_operands(&mut self.c.body, &pairs, 4)?;
            inst.extra_count = 4;
            self.scalars[phi.result as usize] = self.emit(inst, phi.r#type)?;
        }
        let counted = self.scalars[l.phis[l.counter].result as usize];
        for phi in &l.phis {
            if !needed[phi.result as usize] {
                continue;
            }
            if let Some(known) = self.known(l, phi, counted)? {
                self.scalars[phi.result as usize] = known;
            }
        }
        for &i in kept.iter().rev() {
            let mut inst = self.body().instructions[i as usize];
            for v in &mut inst.ops {
                *v = self.copied(*v);
            }
            if inst.op == Opcode::Store {
                self.emit_void(&inst)?;
                continue;
            }
            let r#type = self.body().temps[inst.result as usize].r#type;
            let result = inst.result as usize;
            self.scalars[result] = self.emit(inst, r#type)?;
        }
        // The phis take what the copy made for the next round.
        let mut i = self.body().blocks[copy as usize].first;
        while self.body().instructions[i as usize].op == Opcode::Phi {
            let at = self.body().instructions[i as usize].extra_first as usize + 3;
            let next = self.copied(self.body().operands[at]);
            self.c.body.operands[at] = next;
            i = self.body().instructions[i as usize].next;
        }
        let word = Type::scalar(TypeKind::I64);
        let next = self.copied(l.phis[l.counter].next);
        let more = self.compare(ComparePredicate::Ne, word, next, end)?;
        self.branch(more, copy, after)
    }

    fn copied(&self, v: Value) -> Value {
        if !v.is(ValueKind::Temp) {
            return v;
        }
        match self.scalars.get(v.index as usize) {
            Some(copied) if !copied.is(ValueKind::None) => *copied,
            _ => v,
        }
    }

    /// Lets the loop begin where the copy stopped.
    fn hand_on(
        &mut self,
        l: &Cycle,
        copy: BlockId,
        after: BlockId,
        merge: BlockId,
    ) -> Result<(), BadAlloc> {
        self.at(after, kNoId);
        let counted = self.copied(l.phis[l.counter].next);
        let mut reached = Vec::new();
        for phi in &l.phis {
            let known = self.known(l, phi, counted)?;
            let value = known.unwrap_or_else(|| self.copied(phi.next));
            vector::push(&mut reached, value)?;
        }
        self.jump(merge)?;
        debug_assert_ne!(copy, merge);
        self.at(merge, kNoId);
        let mut i = self.body().blocks[l.blocks[0] as usize].first;
        for (phi, &value) in l.phis.iter().zip(&reached) {
            let mut inst = make_instruction(Opcode::Phi, phi.r#type);
            let pairs = [Value::block(l.pre), phi.start, Value::block(after), value];
            inst.extra_first = append_operands(&mut self.c.body, &pairs, 4)?;
            inst.extra_count = 4;
            let start = self.emit(inst, phi.r#type)?;
            let body = &mut *self.c.body;
            let own = body.instructions[i as usize];
            let row = &mut body.operands[own.extra_first as usize..][..4];
            let entry = if row[0].index == l.pre { 0 } else { 2 };
            row[entry] = Value::block(merge);
            row[entry + 1] = start;
            i = own.next;
        }
        self.jump(l.blocks[0])
    }
}
