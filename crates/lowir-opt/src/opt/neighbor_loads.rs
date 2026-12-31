//! Reads of neighbouring fields side by side.
//!
//! Arm loads two neighbours of memory with one instruction. The code generator
//! makes such a pair out of loads that it finds near each other, if neither
//! needs a register that something in between uses. A register is chosen
//! before that, and it is taken again as soon as its value has been read, so
//! two loads rarely fit unless nothing stands between them. Here the later one
//! moves up to the earlier one. Which field goes with which depends on all that
//! are read: of three or more in a row, the lowest two make the first pair.

use super::function_ir_h::is_pure;
use super::loops_cpp::locate_steps;
use super::lowir_instruction_h::*;
use super::lowir_program_h::FunctionBody;
use super::lowir_types_h::*;
use super::passes_h::{FunctionContext, PassFunction};
use super::target_model_h::is_aarch64;
use crate::compat::{BadAlloc, sort::sort, vector};

pub static GATHER_NEIGHBOR_LOADS: PassFunction = PassFunction {
    run: gather_neighbor_loads,
};

/// How many instructions that do some work a load may move up. Its value needs
/// a register for all of them.
const kReach: u32 = 32;

/// A load of a field at a known distance from `root`.
#[derive(Clone, Copy)]
struct Read {
    root: Value,
    offset: i64,
    bytes: i64,
    vector: bool,
    at: u32,
    /// How much work stands above it in its block.
    work: u32,
}

impl Read {
    /// Those that could make a pair have the same one, but for the offset.
    fn group(&self) -> (ValueKind, u32, bool, i64) {
        (self.root.kind, self.root.index, self.vector, self.bytes)
    }
}

#[derive(Default)]
struct Gatherer {
    /// The block's instructions, and where each of them stands in it.
    order: Vec<InstId>,
    place: Vec<u32>,
    reads: Vec<Read>,
    /// What moves up behind which place.
    moves: Vec<(u32, u32)>,
}

impl Gatherer {
    /// Finds the pairs among the reads since the last write.
    fn pair_reads(&mut self) -> Result<(), BadAlloc> {
        sort(&mut self.reads, |a, b| {
            (a.group(), a.offset, a.at) < (b.group(), b.offset, b.at)
        });
        let mut rest = self.reads.as_slice();
        while let [low, tail @ ..] = rest {
            rest = tail;
            let Some(high) = tail.first() else {
                break;
            };
            let slot = low.offset / low.bytes;
            if high.group() != low.group()
                || high.offset != low.offset + low.bytes
                || low.offset % low.bytes != 0
                || !(-64..=63).contains(&slot)
            {
                continue;
            }
            rest = &tail[1..];
            let (first, second) = (low.at.min(high.at), low.at.max(high.at));
            if second - first > 1 && low.work.abs_diff(high.work) <= kReach {
                vector::push(&mut self.moves, (first, second))?;
            }
        }
        self.reads.clear();
        Ok(())
    }

    fn find(&mut self, body: &FunctionBody, block: BlockId) -> Result<(), BadAlloc> {
        self.order.clear();
        self.moves.clear();
        let mut work = 0;
        let mut id = body.blocks[block as usize].first;
        while id != kNoId {
            let inst = &body.instructions[id as usize];
            if inst.op == Opcode::Load && inst.flags & IF_VOLATILE.0 == 0 {
                let ty = inst.r#type;
                let bytes = storage_bytes(ty) as i64;
                let vector = ty.is_float() || ty.is_vector();
                let whole = ty.is_integer() || ty.is_pointer() || vector;
                if whole && (matches!(bytes, 4 | 8) || bytes == 16 && ty.is_vector()) {
                    let at = locate_steps(body, inst.ops[0]);
                    if at.root.is(ValueKind::Temp) || at.root.is(ValueKind::Slot) {
                        let read = Read {
                            root: at.root,
                            offset: at.offset,
                            bytes,
                            vector,
                            at: self.order.len() as u32,
                            work,
                        };
                        vector::push(&mut self.reads, read)?;
                    }
                }
            } else if !is_pure(inst) {
                self.pair_reads()?;
            }
            // An address is part of the load, and a copy takes no time.
            work += u32::from(!matches!(
                inst.op,
                Opcode::Index | Opcode::Copy | Opcode::Addr
            ));
            vector::push(&mut self.order, id)?;
            id = inst.next;
        }
        self.pair_reads()
    }

    /// Moves the second load of each pair behind the first one, after what
    /// forms its address.
    fn apply(&mut self, body: &mut FunctionBody, block: BlockId) -> Result<(), BadAlloc> {
        sort(&mut self.moves, |a, b| a < b);
        vector::resize(&mut self.place, body.instructions.len(), kNoId)?;
        for (at, &id) in self.order.iter().enumerate() {
            self.place[id as usize] = at as u32;
        }
        let mut placed = Vec::new();
        let mut from = 0;
        for &(first, second) in &self.moves {
            for &id in &self.order[from..=first as usize] {
                if self.place[id as usize] != kNoId {
                    vector::push(&mut placed, id)?;
                }
            }
            from = first as usize + 1;
            let load = self.order[second as usize];
            let start = placed.len();
            vector::push(&mut placed, load)?;
            let mut address = body.instructions[load as usize].ops[0];
            while address.is(ValueKind::Temp) && address.index >= body.parameter_count {
                let def = body.temps[address.index as usize].def;
                let at = self.place.get(def as usize).copied().unwrap_or(kNoId);
                if at == kNoId || at <= first {
                    break;
                }
                vector::push(&mut placed, def)?;
                address = body.instructions[def as usize].ops[0];
            }
            placed[start..].reverse();
            for &id in &placed[start..] {
                self.place[id as usize] = kNoId;
            }
        }
        for &id in &self.order[from..] {
            if self.place[id as usize] != kNoId {
                vector::push(&mut placed, id)?;
            }
        }
        for &id in &self.order {
            self.place[id as usize] = kNoId;
        }
        body.blocks[block as usize].first = placed[0];
        for pair in placed.windows(2) {
            body.instructions[pair[0] as usize].next = pair[1];
        }
        Ok(())
    }
}

fn gather_neighbor_loads(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    if !is_aarch64(context.program().target) {
        return Ok(false);
    }
    let body = &mut *context.body;
    let mut gatherer = Gatherer::default();
    let mut changed = false;
    for k in 0..body.layout.len() {
        let block = body.layout[k];
        gatherer.find(body, block)?;
        if !gatherer.moves.is_empty() {
            gatherer.apply(body, block)?;
            changed = true;
        }
    }
    Ok(changed)
}
