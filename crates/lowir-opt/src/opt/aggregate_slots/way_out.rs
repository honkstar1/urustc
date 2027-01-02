//! Objects that only the way out of a panic keeps in memory.
//!
//! What a function puts together and hands on by copies needs no memory. But
//! if a call on the way panics, the object has to be dropped, and its address
//! goes to the code that does that. That code never returns to the rest of the
//! function, so it can have an object of its own, copied where the panic
//! arrives. The first object then has loads, stores and copies only, and is
//! taken apart.
use super::*;
use crate::eh_regions_cpp::collect_eh_stacks;

/// How large an object is that gets a copy on the way out. All its fields are
/// kept for that copy while something can panic.
const PARTED_BYTES: u64 = 64;

/// How many objects of a function get a copy in one run of the pass.
const PARTED_SLOTS: usize = 64;

/// The blocks where one object is used after a panic, and those of them, or
/// before them, where a panic arrives from the rest of the function.
struct Uses {
    slot: SlotId,
    used: Vec<BlockId>,
    arrivals: Vec<BlockId>,
    /// Whether an index that varies leads to one of the uses.
    indexed: bool,
}

impl SlotFacts {
    /// Whether nothing but the way out of a panic keeps the object whole.
    fn kept_by_way_out(&self, r#type: Type) -> bool {
        !self.candidate.get()
            && !self.held.get()
            && self.here
            && self.copied_out
            && !self.call_written
            && !self.stores.is_empty()
            && self.stores.len() == self.writes.len()
            && r#type.is_object()
            && storage_bytes(r#type) <= PARTED_BYTES
    }
}

impl AggregateSlots<'_, '_> {
    /// Marks the blocks that run only after a panic. There are none if one of
    /// them leads back into the rest of the function.
    fn find_way_out(&mut self) -> Result<(), BadAlloc> {
        self.function.ensure_cfg_light()?;
        let context = self.function.context();
        let (body, cfg) = (&context.body, &context.cfg);
        if cfg.handler.is_empty() {
            return Ok(());
        }
        let away = &mut self.analysis.away;
        vector::assign(away, body.blocks.len(), true)?;
        let mut work = Vec::new();
        vector::push(&mut work, body.layout[0])?;
        away[body.layout[0] as usize] = false;
        while let Some(block) = work.pop() {
            for &next in cfg.succ.row_slice(block) {
                if std::mem::replace(&mut away[next as usize], false) {
                    vector::push(&mut work, next)?;
                }
            }
        }
        let returns = body.layout.iter().any(|&block| {
            away[block as usize]
                && (cfg.succ.row_slice(block).iter()).any(|&next| !away[next as usize])
        });
        if returns {
            away.clear();
        }
        Ok(())
    }

    /// Gives the way out of a panic its own copy of each object that nothing
    /// else keeps in memory, and takes the object apart.
    pub(super) fn part_way_out(&mut self) -> Result<bool, BadAlloc> {
        self.find_way_out()?;
        if self.analysis.away.is_empty() {
            return Ok(false);
        }
        (self.analysis).analyze(self.function.context(), self.function.body())?;
        let slots = &self.function.body().slots;
        let mut kept = Vec::new();
        for (slot, (facts, of)) in self.analysis.facts.iter().zip(slots).enumerate() {
            if facts.kept_by_way_out(of.r#type) && kept.len() < PARTED_SLOTS {
                let uses = Uses {
                    slot: slot as SlotId,
                    used: Vec::new(),
                    arrivals: Vec::new(),
                    indexed: false,
                };
                vector::push(&mut kept, uses)?;
            }
        }
        if kept.is_empty() || !self.find_arrivals(&mut kept)? {
            return Ok(false);
        }
        for uses in &kept {
            self.copy_for_way_out(uses)?;
        }
        self.analysis.away.clear();
        self.run()?;
        Ok(true)
    }

    /// Finds where each object is used and where a panic arrives before that.
    /// Leaves out an object that cannot be copied there.
    fn find_arrivals(&mut self, kept: &mut Vec<Uses>) -> Result<bool, BadAlloc> {
        self.function.ensure_cfg_light()?;
        let context = self.function.context();
        let (body, cfg) = (&context.body, &context.cfg);
        let away = &self.analysis.away;
        let Some(stacks) = collect_eh_stacks(context.program(), body, cfg)? else {
            return Ok(false);
        };
        for &block in body.layout.iter().filter(|&&block| away[block as usize]) {
            let mut i = body.blocks[block as usize].first;
            while i != kNoId {
                let inst = &body.instructions[i as usize];
                for_each_operand_const(body, inst, |&v| {
                    let mut at = NOWHERE;
                    if self.analysis.address_of(v, &mut at)
                        && let Some(uses) = kept.iter_mut().find(|uses| uses.slot == at.slot)
                    {
                        uses.indexed |= self.analysis.address_extent(v) != 0;
                        if uses.used.last() != Some(&block) {
                            vector::push(&mut uses.used, block)?;
                        }
                    }
                    Ok(())
                })?;
                i = inst.next;
            }
        }
        let mut thrown = stacks.handler_edges;
        thrown.sort_unstable();
        thrown.dedup();
        let mut caught = Vec::new();
        vector::reserve(&mut caught, thrown.len())?;
        caught.extend(thrown.iter().map(|edge| (edge.1, edge.0)));
        caught.sort_unstable();
        let ways = WaysOut {
            cfg,
            away,
            thrown: &thrown,
            caught: &caught,
        };
        let (mut seen, mut work) = (Vec::new(), Vec::new());
        let mut known = Ok(());
        kept.retain_mut(|uses| {
            let found = ways.find_arrivals(uses, &mut seen, &mut work);
            *found.as_ref().unwrap_or_else(|_| {
                known = Err(BadAlloc);
                &false
            })
        });
        known?;
        Ok(!kept.is_empty())
    }

    fn copy_for_way_out(&mut self, uses: &Uses) -> Result<(), BadAlloc> {
        let body = self.function.body_mut();
        let of = body.slots[uses.slot as usize];
        let own = body.slots.len() as SlotId;
        vector::push(&mut body.slots, Slot { name: 0, ..of })?;
        // An address that was taken before the panic is taken anew.
        let mut taken_here = Vec::new();
        vector::assign(&mut taken_here, body.temps.len(), false)?;
        for &block in &uses.used {
            let mut i = body.blocks[block as usize].first;
            while i != kNoId {
                let inst = &body.instructions[i as usize];
                if let Some(here) = taken_here.get_mut(inst.result as usize) {
                    *here = true;
                }
                i = inst.next;
            }
        }
        for &block in &uses.used {
            let mut before = kNoId;
            let mut i = self.function.body().blocks[block as usize].first;
            while i != kNoId {
                let mut inst = self.function.body().instructions[i as usize];
                let (fixed, extra) = (inst.ops.len(), inst.extra_first as usize);
                for at in 0..fixed + inst.extra_count as usize {
                    let v = match at.checked_sub(fixed) {
                        None => inst.ops[at],
                        Some(k) => self.function.body().operands[extra + k],
                    };
                    let mut address = NOWHERE;
                    if !self.analysis.address_of(v, &mut address) || address.slot != uses.slot {
                        continue;
                    }
                    let v = if v.is(ValueKind::Slot) {
                        Value::slot(own)
                    } else if taken_here[v.index as usize] {
                        continue;
                    } else {
                        let own = Value::slot(own);
                        self.pointer_at(block, &mut before, own, address.offset, inst.location)?
                    };
                    match at.checked_sub(fixed) {
                        None => inst.ops[at] = v,
                        Some(k) => self.function.body_mut().operands[extra + k] = v,
                    }
                }
                self.function.body_mut().instructions[i as usize].ops = inst.ops;
                before = i;
                i = inst.next;
            }
        }
        for &block in &uses.arrivals {
            let body = self.function.body();
            let mut after = kNoId;
            let mut i = body.blocks[block as usize].first;
            while i != kNoId {
                let inst = &body.instructions[i as usize];
                if inst.op != Opcode::Phi
                    && inst.op != Opcode::Exception
                    && !is_eh_instruction(inst.op)
                {
                    break;
                }
                after = i;
                i = inst.next;
            }
            let mut copy = make_instruction(Opcode::CopyObject, Type::scalar(TypeKind::Void));
            copy.ops[0] = self.pointer_at(block, &mut after, Value::slot(uses.slot), 0, 0)?;
            copy.ops[1] = self.pointer_at(block, &mut after, Value::slot(own), 0, 0)?;
            copy.immediate = storage_bytes(of.r#type) as i64;
            copy.sub = of.r#type.align_log2() as u8;
            self.emit(block, after, copy, Type::scalar(TypeKind::Void))?;
        }
        Ok(())
    }
}

/// The blocks that run after a panic, and how they are reached.
struct WaysOut<'a> {
    cfg: &'a Cfg,
    away: &'a [bool],
    /// From a block whose calls may panic to the handler, in order.
    thrown: &'a [(BlockId, BlockId)],
    /// The same the other way around.
    caught: &'a [(BlockId, BlockId)],
}

/// The second blocks of the edges that have `block` first.
fn edges_of(edges: &[(BlockId, BlockId)], block: BlockId) -> impl Iterator<Item = BlockId> {
    let first = edges.partition_point(|edge| edge.0 < block);
    let of = edges[first..]
        .iter()
        .take_while(move |edge| edge.0 == block);
    of.map(|edge| edge.1)
}

impl WaysOut<'_> {
    fn before(&self, block: BlockId) -> impl Iterator<Item = BlockId> {
        let jumps = self.cfg.pred.row_slice(block).iter().copied();
        jumps.chain(edges_of(self.caught, block))
    }

    fn after(&self, block: BlockId) -> impl Iterator<Item = BlockId> {
        let jumps = self.cfg.succ.row_slice(block).iter().copied();
        jumps.chain(edges_of(self.thrown, block))
    }

    /// Finds where a panic arrives before the object is used. Returns whether
    /// it can be copied there.
    fn find_arrivals(
        &self,
        uses: &mut Uses,
        seen: &mut Vec<bool>,
        work: &mut Vec<BlockId>,
    ) -> Result<bool, BadAlloc> {
        if uses.indexed {
            return Ok(false);
        }
        vector::assign(seen, self.away.len(), false)?;
        work.clear();
        for &block in &uses.used {
            seen[block as usize] = true;
            vector::push(work, block)?;
        }
        // A cleanup of an inlined function goes on to one that calls of this
        // function also lead to.
        let mut shared = false;
        while let Some(block) = work.pop() {
            if self.before(block).any(|from| !self.away[from as usize]) {
                shared |= self.before(block).any(|from| self.away[from as usize]);
                vector::push(&mut uses.arrivals, block)?;
                continue;
            }
            for from in self.before(block) {
                if !std::mem::replace(&mut seen[from as usize], true) {
                    vector::push(work, from)?;
                }
            }
        }
        if shared {
            // A copy made there must not follow a use of the first one.
            seen.fill(false);
            for &block in &uses.used {
                vector::push(work, block)?;
            }
            while let Some(block) = work.pop() {
                for to in self.after(block) {
                    if uses.arrivals.contains(&to) {
                        return Ok(false);
                    }
                    if !std::mem::replace(&mut seen[to as usize], true) {
                        vector::push(work, to)?;
                    }
                }
            }
        }
        Ok(!uses.arrivals.is_empty())
    }
}

const NOWHERE: SlotAddress = SlotAddress {
    slot: kNoId,
    offset: 0,
};
