//! Vectors of 32 bytes in place of two halves.
//!
//! Every x86-64 processor has registers for 16 bytes, so a frontend computes a
//! vector of 32 in two halves. A function with `avx2` metadata may hold both in
//! one register. This pass finds the halves that belong together from where
//! they meet: a mask of all 32 bytes, stores of neighbours, two values that a
//! loop carries. From there it follows the operands. Two instructions that do
//! the same to both halves become one, a *join*. Two operands with nothing in
//! common are put together, a *gather*.
//!
//! A join has to pay for the gathers it needs and for the halves that other
//! instructions still read. The joins that depend on each other are weighed as
//! a group, each instruction by the depth of its loop.
//!
//! Blocks of assembly that clear the upper halves of the registers go when a
//! function gets such vectors.
//!
//! The pass runs last, so no other one has to know the larger type. A function
//! that comes with such vectors is not optimized.

use super::function_ir_h::*;
use super::loops_cpp::{find_loops, locate_offset};
use super::loops_h::{Located, LoopForest};
use super::lowir_assembly_h::clears_upper_halves;
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::*;
use super::lowir_program_h::{Program, SymbolKind, Temp};
use super::lowir_types_h::*;
use super::passes_h::{FunctionContext, PassFunction};
use crate::compat::{BadAlloc, vector};

/// A function with more joins than this keeps the others in halves.
const kMostJoins: usize = 4096;
/// Neighbouring stores wait for each other in a list this long.
const kOpenStores: usize = 8;
const kDeepestLoop: u32 = 5;

/// Where the 32 bytes of an operand come from.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Part {
    Join(u32),
    Gather(u32),
    Zero,
}

/// Two instructions that do the same to the halves.
struct Join {
    halves: [InstId; 2],
    block: BlockId,
    /// The one that the join takes the place of.
    at: InstId,
    /// Its operands: a range of `parts`.
    first: u32,
    count: u32,
    /// The instructions that it saves.
    saves: i64,
    /// The next join of its group, up to the one that stands for all.
    group: u32,
    kept: bool,
    result: Value,
    inst: InstId,
}

struct Gather {
    halves: [Value; 2],
    result: Value,
    /// The next one with the same first temporary.
    next: u32,
}

/// An instruction that stays and has a half of a join as an operand.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Read {
    half: (u32, u32),
    /// The block that needs the half, and whether at its end, for a phi.
    block: BlockId,
    at_end: bool,
    /// Its place among the readers.
    order: u32,
    inst: InstId,
    operand: u32,
}

/// How a gather is computed from joins, once it is known which are kept.
#[derive(Clone, Copy)]
enum Form {
    /// Two halves of joins, named by lane: one `vperm2i128`.
    Exchange([(u32, u32); 2]),
    /// The upper half of the last round of a loop and a half of this one.
    Carried(TempId, (u32, u32)),
    Pair,
}

struct VectorHalves<'a, 'ctx> {
    c: &'a mut FunctionContext<'ctx>,
    joins: Vec<Join>,
    parts: Vec<Part>,
    gathers: Vec<Gather>,
    /// The first gather with each temporary.
    gather_of: Vec<u32>,
    /// The join and the lane that computes each value, `2 * join + lane`.
    half_of: Vec<u32>,
    /// Joins whose operands are still to be found.
    open: Vec<u32>,
    /// The place of each instruction in its block.
    place: Vec<u32>,
    block_of: Vec<BlockId>,
    uses: Vec<u32>,
    weight: Vec<i64>,
    /// Where a mask of both halves is put together, and the mask's join.
    masks: Vec<(InstId, u32)>,
}

fn mask_lanes(op: VectorOp) -> u64 {
    match op {
        VectorOp::Pmovmskb => 16,
        VectorOp::Movmskps => 4,
        VectorOp::Movmskpd => 2,
        _ => 0,
    }
}

/// The operands of a vector operation that are vectors.
fn vector_operands(op: VectorOp) -> u32 {
    match shape_of(op) {
        VectorShape::Zero => 0,
        VectorShape::Unary | VectorShape::UnaryImmediate | VectorShape::Mask => 1,
        VectorShape::Blend | VectorShape::Fused => 3,
        _ => 2,
    }
}

impl<'a, 'ctx> VectorHalves<'a, 'ctx> {
    fn new(c: &'a mut FunctionContext<'ctx>) -> Result<Self, BadAlloc> {
        let mut this = Self {
            c,
            joins: Vec::new(),
            parts: Vec::new(),
            gathers: Vec::new(),
            gather_of: Vec::new(),
            half_of: Vec::new(),
            open: Vec::new(),
            place: Vec::new(),
            block_of: Vec::new(),
            uses: Vec::new(),
            weight: Vec::new(),
            masks: Vec::new(),
        };
        let body = &*this.c.body;
        vector::assign(&mut this.half_of, body.temps.len(), kNoId)?;
        vector::assign(&mut this.gather_of, body.temps.len(), kNoId)?;
        vector::assign(&mut this.place, body.instructions.len(), 0)?;
        map_instruction_blocks(body, &mut this.block_of)?;
        count_uses(body, &mut this.uses)?;
        for &block in &body.layout {
            let mut i = body.blocks[block as usize].first;
            let mut place = 0;
            while i != kNoId {
                this.place[i as usize] = place;
                place += 1;
                i = body.instructions[i as usize].next;
            }
        }
        Ok(this)
    }

    /// How often each block runs, by the loops around it.
    fn weigh_blocks(&mut self) -> Result<(), BadAlloc> {
        self.c.ensure_cfg()?;
        let mut forest = LoopForest::default();
        find_loops(&self.c.body, &self.c.cfg, &mut forest)?;
        let mut depth = Vec::new();
        vector::assign(&mut depth, self.c.body.blocks.len(), 0u32)?;
        for l in &forest.loops {
            for &block in &l.blocks {
                depth[block as usize] += 1;
            }
        }
        vector::assign(&mut self.weight, depth.len(), 0i64)?;
        for (weight, depth) in self.weight.iter_mut().zip(depth) {
            *weight = 1 << (3 * depth.min(kDeepestLoop));
        }
        Ok(())
    }

    fn inst(&self, id: InstId) -> &Instruction {
        &self.c.body.instructions[id as usize]
    }

    fn def(&self, v: Value) -> InstId {
        let body = &*self.c.body;
        match v.is(ValueKind::Temp) && v.index >= body.parameter_count {
            true => body.temps[v.index as usize].def,
            false => kNoId,
        }
    }

    fn half(&self, v: Value) -> Option<(u32, u32)> {
        // What the pass itself computes is no half.
        let half = match v.is(ValueKind::Temp) {
            true => self.half_of.get(v.index as usize).copied(),
            false => None,
        };
        half.filter(|&half| half != kNoId)
            .map(|half| (half / 2, half % 2))
    }

    fn kept_half(&self, v: Value) -> Option<(u32, u32)> {
        self.half(v)
            .filter(|&(join, _)| self.joins[join as usize].kept)
    }

    fn is_zero(&self, mut v: Value) -> bool {
        loop {
            let def = self.def(v);
            if def == kNoId || self.inst(def).op != Opcode::Vector {
                return v.is(ValueKind::Integer);
            }
            let inst = self.inst(def);
            let [a, b] = [inst.ops[0], inst.ops[1]];
            v = match VectorOp(inst.sub) {
                op if shape_of(op) == VectorShape::Zero => return true,
                op if shape_of(op) == VectorShape::FromScalar => {
                    return a.is(ValueKind::Integer)
                        && self.c.body.literals[a.index as usize].low == 0;
                }
                // Lanes of one vector in another order.
                VectorOp::Pshufd => a,
                op if op >= VectorOp::Punpcklbw && op <= VectorOp::Punpckhqdq && a == b => a,
                _ => return false,
            };
        }
    }

    // Finding the joins.

    fn part(&mut self, halves: [Value; 2]) -> Result<Part, BadAlloc> {
        if halves.iter().all(|&v| self.is_zero(v)) {
            return Ok(Part::Zero);
        }
        if let [Some((low, 0)), Some((high, 1))] = halves.map(|v| self.half(v))
            && low == high
        {
            return Ok(Part::Join(low));
        }
        if halves[0] != halves[1]
            && halves.iter().all(|&v| self.half(v).is_none())
            && let [low, high] = halves.map(|v| self.def(v))
            && low != kNoId
            && high != kNoId
            && let Some(join) = self.join([low, high])?
        {
            return Ok(Part::Join(join));
        }
        // One of the two is a temporary, or both would be zero.
        let first = halves[usize::from(!halves[0].is(ValueKind::Temp))].index as usize;
        let mut known = self.gather_of[first];
        while known != kNoId {
            let gather = &self.gathers[known as usize];
            if gather.halves == halves {
                return Ok(Part::Gather(known));
            }
            known = gather.next;
        }
        let gather = Gather {
            halves,
            result: Value::none(),
            next: self.gather_of[first],
        };
        self.gather_of[first] = self.gathers.len() as u32;
        vector::push(&mut self.gathers, gather)?;
        Ok(Part::Gather(self.gather_of[first]))
    }

    /// Makes one instruction of two, if they do the same to each half.
    fn join(&mut self, halves: [InstId; 2]) -> Result<Option<u32>, BadAlloc> {
        let [low, high] = halves;
        let block = self.block_of[low as usize];
        let v128 = Type::scalar(TypeKind::V128);
        let (a, b) = (self.inst(low), self.inst(high));
        if low == high
            || block == kNoId
            || block != self.block_of[high as usize]
            || a.op != b.op
            || a.r#type != b.r#type
            || self.joins.len() == kMostJoins
        {
            return Ok(None);
        }
        let later = match self.place[low as usize] < self.place[high as usize] {
            true => high,
            false => low,
        };
        let mut saves = 1;
        let mut at = later;
        match a.op {
            Opcode::Phi if a.r#type == v128 && self.same_edges(a, b) => saves = 0,
            Opcode::Load if a.r#type == v128 => match self.joined_load(halves) {
                Some(place) => at = place,
                None => return Ok(None),
            },
            Opcode::Vector if a.sub == b.sub && vector_has_halves(VectorOp(a.sub)) => {
                let op = VectorOp(a.sub);
                let masks = mask_lanes(op) != 0;
                if !is_pure(a) || a.r#type != v128 && !masks || !self.same_immediate(a, b) {
                    return Ok(None);
                }
                // The upper half is computed from the lower one.
                let read = |inst: &Instruction, other: &Instruction| {
                    inst.ops.contains(&Value::temp(other.result))
                };
                if read(a, b) || read(b, a) {
                    return Ok(None);
                }
                if masks {
                    saves = 3;
                }
            }
            _ => return Ok(None),
        }
        self.add_join(halves, at, saves).map(Some)
    }

    fn add_join(&mut self, halves: [InstId; 2], at: InstId, saves: i64) -> Result<u32, BadAlloc> {
        let id = self.joins.len() as u32;
        for (lane, inst) in halves.into_iter().enumerate() {
            let result = self.inst(inst).result;
            // A mask is no half: it is read where the two are put together.
            if result != kNoId && self.inst(inst).r#type.kind() == TypeKind::V128 {
                self.half_of[result as usize] = 2 * id + lane as u32;
            }
        }
        let join = Join {
            halves,
            block: self.block_of[at as usize],
            at,
            first: 0,
            count: 0,
            saves,
            group: id,
            kept: true,
            result: Value::none(),
            inst: kNoId,
        };
        vector::push(&mut self.joins, join)?;
        vector::push(&mut self.open, id)?;
        Ok(id)
    }

    fn same_immediate(&self, a: &Instruction, b: &Instruction) -> bool {
        match shape_of(VectorOp(a.sub)) {
            VectorShape::UnaryImmediate | VectorShape::BinaryImmediate => {
                let literal = |inst: &Instruction| match inst.ops[2].is(ValueKind::Integer) {
                    true => Some(self.c.body.literals[inst.ops[2].index as usize].low),
                    false => None,
                };
                literal(a).is_some() && literal(a) == literal(b)
            }
            _ => true,
        }
    }

    /// Whether two phis list the same blocks in the same order.
    fn same_edges(&self, a: &Instruction, b: &Instruction) -> bool {
        let edge =
            |inst: &Instruction, k: u32| self.c.body.operands[(inst.extra_first + k) as usize];
        let mut edges = (0..a.extra_count).step_by(2);
        a.extra_count == b.extra_count && edges.all(|k| edge(a, k) == edge(b, k))
    }

    /// Whether an access to memory may not move across the instruction.
    fn fixes_memory(&self, inst: &Instruction) -> bool {
        inst.op == Opcode::Call || may_write_memory(self.c.program(), inst)
    }

    /// The place at which one load reads what both read.
    fn joined_load(&self, [low, high]: [InstId; 2]) -> Option<InstId> {
        let body = &*self.c.body;
        let (a, b) = (self.inst(low), self.inst(high));
        if (a.flags | b.flags) & IF_VOLATILE.0 != 0 {
            return None;
        }
        let [from, next] = [a, b].map(|inst| locate_offset(body, inst.ops[0], true));
        if !from.known || !next.known || from.root != next.root || next.offset != from.offset + 16 {
            return None;
        }
        let (first, last) = match self.place[low as usize] < self.place[high as usize] {
            true => (low, high),
            false => (high, low),
        };
        let mut i = first;
        while i != last {
            if self.fixes_memory(self.inst(i)) {
                return None;
            }
            i = self.inst(i).next;
        }
        // The earlier place leaves more room for what reads a half.
        let address = self.def(a.ops[0]);
        let ready = address == kNoId
            || self.block_of[address as usize] != self.block_of[first as usize]
            || self.place[address as usize] < self.place[first as usize];
        Some(if ready { first } else { last })
    }

    /// How well two operands go together.
    fn affinity(&self, low: Value, high: Value) -> u32 {
        if self.is_zero(low) && self.is_zero(high) {
            return 3;
        }
        if let (Some((a, 0)), Some((b, 1))) = (self.half(low), self.half(high)) {
            return if a == b { 3 } else { 1 };
        }
        if low == high {
            return 2;
        }
        let defs = [self.def(low), self.def(high)];
        if defs.contains(&kNoId) || defs.iter().any(|&d| self.block_of[d as usize] == kNoId) {
            return 0;
        }
        let [a, b] = defs.map(|d| self.inst(d));
        if self.block_of[defs[0] as usize] != self.block_of[defs[1] as usize] || a.op != b.op {
            return 0;
        }
        match a.op {
            Opcode::Load => 3 * u32::from(self.joined_load(defs).is_some()),
            Opcode::Vector => 2 * u32::from(a.sub == b.sub),
            Opcode::Phi => 1,
            _ => 0,
        }
    }

    /// Finds the operands of the joins that are open, which may open others.
    fn follow(&mut self) -> Result<(), BadAlloc> {
        while let Some(id) = self.open.pop() {
            let [low, high] = self.joins[id as usize].halves;
            let (a, b) = (*self.inst(low), *self.inst(high));
            let mut pairs = Vec::new();
            match a.op {
                Opcode::Phi => {
                    let operand = |inst: &Instruction, k: u32| {
                        self.c.body.operands[(inst.extra_first + k) as usize]
                    };
                    for k in (1..a.extra_count).step_by(2) {
                        vector::push(&mut pairs, [operand(&a, k), operand(&b, k)])?;
                    }
                }
                Opcode::Store => vector::push(&mut pairs, [a.ops[0], b.ops[0]])?,
                Opcode::Vector => {
                    let op = VectorOp(a.sub);
                    for k in 0..vector_operands(op) as usize {
                        vector::push(&mut pairs, [a.ops[k], b.ops[k]])?;
                    }
                    if pairs.len() == 2 && vector_commutes(op) {
                        let [x, y] = [a.ops[0], a.ops[1]];
                        let straight = self.affinity(x, b.ops[0]) + self.affinity(y, b.ops[1]);
                        let crossed = self.affinity(x, b.ops[1]) + self.affinity(y, b.ops[0]);
                        if crossed > straight {
                            pairs = vec![[x, b.ops[1]], [y, b.ops[0]]];
                        }
                    }
                }
                _ => {}
            }
            let mut parts = Vec::new();
            for &pair in &pairs {
                let part = self.part(pair)?;
                if let Part::Join(other) = part {
                    self.unite(id, other);
                }
                vector::push(&mut parts, part)?;
            }
            let first = self.parts.len() as u32;
            for &part in &parts {
                vector::push(&mut self.parts, part)?;
            }
            let join = &mut self.joins[id as usize];
            (join.first, join.count) = (first, parts.len() as u32);
        }
        Ok(())
    }

    fn leader(&self, mut id: u32) -> u32 {
        while self.joins[id as usize].group != id {
            id = self.joins[id as usize].group;
        }
        id
    }

    fn unite(&mut self, a: u32, b: u32) {
        let (a, b) = (self.leader(a), self.leader(b));
        self.joins[a.max(b) as usize].group = a.min(b);
        // A path of two steps at most keeps the search for a leader short.
        self.joins[a as usize].group = a.min(b);
        self.joins[b as usize].group = a.min(b);
    }

    /// `v`, through conversions that keep a mask.
    fn mask_of(&self, mut v: Value) -> Option<InstId> {
        for _ in 0..4 {
            let def = self.def(v);
            if def == kNoId || self.uses[v.index as usize] != 1 {
                return None;
            }
            let inst = self.inst(def);
            match inst.op {
                Opcode::Copy => v = inst.ops[0],
                Opcode::Convert if ConvertOp(inst.sub) == ConvertOp::ZExt => v = inst.ops[0],
                Opcode::Vector if mask_lanes(VectorOp(inst.sub)) != 0 => return Some(def),
                _ => return None,
            }
        }
        None
    }

    /// `low | high << lanes` of the masks of two halves.
    fn joined_mask(&self, inst: &Instruction) -> Option<[InstId; 2]> {
        if inst.op != Opcode::Binary
            || BinaryOp(inst.sub) != BinaryOp::Or
            || !matches!(integer_bits(inst.r#type.kind()), 32 | 64)
        {
            return None;
        }
        [(0, 1), (1, 0)].into_iter().find_map(|(low, high)| {
            let shift = self.def(inst.ops[high]);
            if shift == kNoId || self.uses[inst.ops[high].index as usize] != 1 {
                return None;
            }
            let shift = self.inst(shift);
            if shift.op != Opcode::Binary
                || BinaryOp(shift.sub) != BinaryOp::Shl
                || !shift.ops[1].is(ValueKind::Integer)
            {
                return None;
            }
            let by = self.c.body.literals[shift.ops[1].index as usize].low;
            let masks = [self.mask_of(inst.ops[low])?, self.mask_of(shift.ops[0])?];
            let [a, b] = masks.map(|m| self.inst(m).sub);
            (a == b && mask_lanes(VectorOp(a)) == by).then_some(masks)
        })
    }

    /// Starts from the places where two halves meet.
    fn find(&mut self) -> Result<(), BadAlloc> {
        let v128 = Type::scalar(TypeKind::V128);
        for at in 0..self.c.body.layout.len() {
            let block = self.c.body.layout[at];
            let mut stores: Vec<InstId> = Vec::new();
            let mut i = self.c.body.blocks[block as usize].first;
            while i != kNoId {
                let inst = *self.inst(i);
                if inst.op == Opcode::Store && inst.r#type == v128 {
                    self.join_store(i, &mut stores)?;
                } else if inst.op == Opcode::Load || self.fixes_memory(&inst) {
                    stores.clear();
                } else if let Some(masks) = self.joined_mask(&inst)
                    && let Some(join) = self.join(masks)?
                {
                    vector::push(&mut self.masks, (i, join))?;
                }
                i = inst.next;
            }
        }
        self.follow()?;
        for at in 0..self.c.body.layout.len() {
            let block = self.c.body.layout[at];
            let mut i = self.c.body.blocks[block as usize].first;
            let mut waiting = kNoId;
            while i != kNoId && self.inst(i).op == Opcode::Phi {
                let inst = *self.inst(i);
                if inst.r#type == v128 && self.half(Value::temp(inst.result)).is_none() {
                    waiting = match waiting {
                        kNoId => i,
                        low => {
                            self.join([low, i])?;
                            self.follow()?;
                            kNoId
                        }
                    };
                }
                i = inst.next;
            }
        }
        Ok(())
    }

    /// Joins store `id` with one of its neighbours, with nothing between them
    /// but other stores of the same object.
    fn join_store(&mut self, id: InstId, stores: &mut Vec<InstId>) -> Result<(), BadAlloc> {
        let inst = *self.inst(id);
        let to = locate_offset(&self.c.body, inst.ops[1], true);
        if inst.flags & IF_VOLATILE.0 != 0 || !to.known {
            stores.clear();
            return Ok(());
        }
        let places =
            |this: &Self, other: InstId| locate_offset(&this.c.body, this.inst(other).ops[1], true);
        let apart = |other: Located| {
            other.root == to.root && other.offset.wrapping_sub(to.offset).unsigned_abs() >= 16
        };
        if !stores.iter().all(|&other| apart(places(self, other))) {
            stores.clear();
        }
        let neighbour = stores
            .iter()
            .position(|&other| places(self, other).offset.abs_diff(to.offset) == 16);
        if let Some(at) = neighbour
            && self.joins.len() < kMostJoins
        {
            let other = stores.remove(at);
            let halves = match places(self, other).offset < to.offset {
                true => [other, id],
                false => [id, other],
            };
            self.add_join(halves, id, 1)?;
            return Ok(());
        }
        if stores.len() == kOpenStores {
            stores.remove(0);
        }
        vector::push(stores, id)
    }

    // Choosing the joins.

    /// The phi of the last round's upper half, when it has no other reader.
    fn carried(&self, v: Value) -> bool {
        let def = self.def(v);
        if def == kNoId || self.uses[v.index as usize] != 1 || self.inst(def).op != Opcode::Phi {
            return false;
        }
        let inst = self.inst(def);
        let incoming = (0..inst.extra_count / 2).map(|k| {
            let at = inst.extra_first + 2 * k;
            self.c.body.operands[at as usize + 1]
        });
        incoming
            .map(|v| self.kept_half(v))
            .any(|half| matches!(half, Some((_, 1))))
    }

    fn form(&self, gather: &Gather) -> Form {
        let [low, high] = gather.halves;
        match [low, high].map(|v| self.kept_half(v)) {
            [Some(a), Some(b)] => Form::Exchange([a, b]),
            [None, Some(b)] if self.carried(low) => Form::Carried(low.index, b),
            _ => Form::Pair,
        }
    }

    /// The instruction after which `v` can be read: `kNoId` for a parameter.
    fn ready(&self, v: Value) -> InstId {
        match self.kept_half(v) {
            Some((join, _)) => self.joins[join as usize].at,
            None => self.def(v),
        }
    }

    /// The later of two instructions, one of which runs before the other.
    fn later(&self, a: InstId, b: InstId) -> InstId {
        if a == kNoId || b == kNoId {
            return if a == kNoId { b } else { a };
        }
        let (x, y) = (self.block_of[a as usize], self.block_of[b as usize]);
        let first = match x == y {
            true => self.place[a as usize] < self.place[b as usize],
            false => self.c.cfg.dominates(x, y),
        };
        if first { b } else { a }
    }

    fn weight_at(&self, inst: InstId) -> i64 {
        let block = match inst {
            kNoId => self.c.body.layout[0],
            inst => self.block_of[inst as usize],
        };
        self.weight[block as usize]
    }

    fn gather_cost(&self, gather: &Gather) -> i64 {
        let [low, high] = gather.halves;
        let at = self.weight_at(self.later(self.ready(low), self.ready(high)));
        let upper = |v: Value| i64::from(matches!(self.kept_half(v), Some((_, 1))));
        match self.form(gather) {
            Form::Exchange(_) => at,
            Form::Carried(phi, _) => {
                let inst = self.inst(self.def(Value::temp(phi)));
                let mut cost = at;
                for k in 0..inst.extra_count / 2 {
                    let v = self.c.body.operands[(inst.extra_first + 2 * k + 1) as usize];
                    if self.kept_half(v).is_none() && !self.is_zero(v) {
                        cost += self.weight_at(self.def(v));
                    }
                }
                cost
            }
            Form::Pair => at * (1 + upper(low) + upper(high)),
        }
    }

    /// The halves that instructions other than the joins read, in the order
    /// of the body.
    fn reads(&self, carried: &[TempId]) -> Result<Vec<Read>, BadAlloc> {
        let body = &*self.c.body;
        let mut gone = Vec::new();
        vector::assign(&mut gone, body.instructions.len(), false)?;
        for join in self.joins.iter().filter(|join| join.kept) {
            for half in join.halves {
                gone[half as usize] = true;
            }
        }
        for &phi in carried {
            gone[self.def(Value::temp(phi)) as usize] = true;
        }
        let mut reads = Vec::new();
        for &block in &body.layout {
            let mut i = body.blocks[block as usize].first;
            while i != kNoId {
                let inst = &body.instructions[i as usize];
                let operands = if gone[i as usize] {
                    0
                } else {
                    3 + inst.extra_count
                };
                for operand in 0..operands {
                    let extra = |k: u32| body.operands[(inst.extra_first + k - 3) as usize];
                    let v = match operand {
                        0..3 => inst.ops[operand as usize],
                        _ => extra(operand),
                    };
                    let Some(half) = self.kept_half(v) else {
                        continue;
                    };
                    let at_end = inst.op == Opcode::Phi;
                    let read = Read {
                        half,
                        block: if at_end {
                            extra(operand - 1).index
                        } else {
                            block
                        },
                        at_end,
                        order: reads.len() as u32,
                        inst: i,
                        operand,
                    };
                    vector::push(&mut reads, read)?;
                }
                i = inst.next;
            }
        }
        Ok(reads)
    }

    /// The gathers that a kept join reads.
    fn gathers_read(&self) -> Result<Vec<(u32, u32)>, BadAlloc> {
        let mut read = Vec::new();
        for (id, join) in self.joins.iter().enumerate() {
            let parts = &self.parts[join.first as usize..(join.first + join.count) as usize];
            for part in parts.iter().filter(|_| join.kept) {
                if let Part::Gather(gather) = part {
                    vector::push(&mut read, (*gather, id as u32))?;
                }
            }
        }
        read.sort_unstable();
        Ok(read)
    }

    fn carried_phis(&self, read: &[(u32, u32)]) -> Result<Vec<TempId>, BadAlloc> {
        let mut phis = Vec::new();
        for &(gather, _) in read {
            if let Form::Carried(phi, _) = self.form(&self.gathers[gather as usize]) {
                vector::push(&mut phis, phi)?;
            }
        }
        Ok(phis)
    }

    /// Gives up the groups that cost more than they save, until all that are
    /// left pay. Says whether any is.
    fn choose(&mut self) -> Result<bool, BadAlloc> {
        loop {
            let read = self.gathers_read()?;
            let carried = self.carried_phis(&read)?;
            let mut gain = Vec::new();
            vector::assign(&mut gain, self.joins.len(), 0i64)?;
            const kImpossible: i64 = i64::MIN / 4;
            for (id, join) in self.joins.iter().enumerate().filter(|(_, join)| join.kept) {
                let group = self.leader(id as u32) as usize;
                gain[group] += join.saves * self.weight[join.block as usize];
                if !self.in_order(join) {
                    gain[group] = kImpossible;
                }
            }
            let mut last = kNoId;
            for &(gather, join) in &read {
                let group = self.leader(join) as usize;
                if gather != last {
                    gain[group] -= self.gather_cost(&self.gathers[gather as usize]);
                }
                last = gather;
            }
            let mut reads = self.reads(&carried)?;
            reads.sort_unstable();
            let mut last = None;
            for read in &reads {
                let from = &self.joins[read.half.0 as usize];
                let group = self.leader(read.half.0) as usize;
                if read.block == from.block
                    && !read.at_end
                    && self.place[read.inst as usize] < self.place[from.at as usize]
                {
                    gain[group] = kImpossible;
                }
                // The lower half of a register needs no instruction.
                if read.half.1 == 1 && last != Some((read.half, read.block)) {
                    let weight = |block: BlockId| self.weight[block as usize];
                    gain[group] -= weight(read.block).min(weight(from.block));
                }
                last = Some((read.half, read.block));
            }
            let mut total = 0;
            let mut changed = false;
            for id in 0..self.joins.len() {
                let group = self.leader(id as u32) as usize;
                if self.joins[id].kept && gain[group] <= 0 {
                    self.joins[id].kept = false;
                    changed = true;
                } else if group == id && self.joins[id].kept {
                    total += gain[id];
                }
            }
            if !changed {
                return Ok(total > self.leaving_cost());
            }
        }
    }

    /// Whether everything that the join reads is computed before it.
    fn in_order(&self, join: &Join) -> bool {
        if self.inst(join.at).op == Opcode::Phi {
            return true;
        }
        let before = |inst: InstId| {
            inst == kNoId
                || self.block_of[inst as usize] != join.block
                || self.place[inst as usize] < self.place[join.at as usize]
        };
        let parts = &self.parts[join.first as usize..(join.first + join.count) as usize];
        parts.iter().all(|part| match *part {
            Part::Zero => true,
            Part::Join(other) => before(self.joins[other as usize].at),
            Part::Gather(gather) => {
                let halves = self.gathers[gather as usize].halves;
                halves.iter().all(|&v| before(self.ready(v)))
            }
        })
    }

    /// The upper halves of the registers are cleared where other code runs.
    fn leaving_cost(&self) -> i64 {
        let body = &*self.c.body;
        let mut cost = 0;
        for &block in &body.layout {
            let last = body.blocks[block as usize].last;
            if last != kNoId && self.inst(last).op == Opcode::Unreachable {
                continue;
            }
            let mut i = body.blocks[block as usize].first;
            while i != kNoId {
                let inst = &body.instructions[i as usize];
                if matches!(inst.op, Opcode::Call | Opcode::Return) {
                    cost += self.weight[block as usize];
                }
                i = inst.next;
            }
        }
        cost
    }

    // Making them.

    /// Appends `inst` with a result of its own and links it after `after`, or
    /// at the front of `block`.
    fn emit(
        &mut self,
        mut inst: Instruction,
        block: BlockId,
        after: InstId,
    ) -> Result<(InstId, Value), BadAlloc> {
        if after != kNoId {
            inst.location = self.inst(after).location;
        }
        let body = &mut *self.c.body;
        let r#type = inst.r#type;
        let id = append_instruction(body, inst)?;
        let result = append_temp(body, r#type, id)?;
        body.instructions[id as usize].result = result;
        insert_after(body, block, after, id);
        Ok((id, Value::temp(result)))
    }

    /// The instruction after which something new can go that reads what `inst`
    /// computes: a phi has to stay among the others.
    fn after_phis(&self, block: BlockId, mut inst: InstId) -> InstId {
        let mut next = match inst {
            kNoId => self.c.body.blocks[block as usize].first,
            inst if self.inst(inst).op != Opcode::Phi => return inst,
            inst => self.inst(inst).next,
        };
        while next != kNoId && self.inst(next).op == Opcode::Phi {
            inst = next;
            next = self.inst(next).next;
        }
        inst
    }

    fn vector(&self, op: VectorOp, operands: &[Value], r#type: TypeKind) -> Instruction {
        let mut inst = make_instruction(Opcode::Vector, Type::scalar(r#type));
        inst.sub = op.0;
        inst.ops[..operands.len()].copy_from_slice(operands);
        inst
    }

    /// Half `lane` of a join as a vector of its own, after `after`.
    fn extract(
        &mut self,
        (join, lane): (u32, u32),
        block: BlockId,
        after: InstId,
    ) -> Result<(InstId, Value), BadAlloc> {
        let op = [VectorOp::Low, VectorOp::High][lane as usize];
        let inst = self.vector(op, &[self.joins[join as usize].result], TypeKind::V128);
        self.emit(inst, block, after)
    }

    /// The place in the new body of what `ready` names in the old one.
    fn new_place(&self, v: Value) -> InstId {
        match self.kept_half(v) {
            Some((join, _)) => self.joins[join as usize].inst,
            None => self.def(v),
        }
    }

    fn block_at(&self, inst: InstId) -> BlockId {
        match inst {
            kNoId => self.c.body.layout[0],
            inst => self.block_of[inst as usize],
        }
    }

    fn pair_of(&mut self, low: Value, high: Value) -> Result<Value, BadAlloc> {
        let at = self.later(self.ready(low), self.ready(high));
        let block = self.block_at(at);
        let place = match at == self.ready(high) {
            true => self.new_place(high),
            false => self.new_place(low),
        };
        let mut after = self.after_phis(block, place);
        let mut halves = [low, high];
        for v in &mut halves {
            if let Some(half) = self.kept_half(*v) {
                (after, *v) = self.extract(half, block, after)?;
            }
        }
        let inst = self.vector(VectorOp::Pair, &halves, TypeKind::V256);
        Ok(self.emit(inst, block, after)?.1)
    }

    /// The 32 bytes of which the last round's upper half is a part.
    fn carry(&mut self, phi: TempId) -> Result<Value, BadAlloc> {
        let id = self.def(Value::temp(phi));
        let old = *self.inst(id);
        let block = self.block_of[id as usize];
        let mut incoming = Vec::new();
        for k in 0..old.extra_count / 2 {
            let at = (old.extra_first + 2 * k) as usize;
            let (from, v) = (self.c.body.operands[at], self.c.body.operands[at + 1]);
            let whole = match self.kept_half(v) {
                Some((join, 1)) => self.joins[join as usize].result,
                _ if self.is_zero(v) => {
                    integer_value(&mut self.c.body, Literal { low: 0, high: 0 })?
                }
                _ => self.pair_of(v, v)?,
            };
            vector::push(&mut incoming, from)?;
            vector::push(&mut incoming, whole)?;
        }
        let inst = self.phi(&incoming)?;
        Ok(self.emit(inst, block, id)?.1)
    }

    fn phi(&mut self, incoming: &[Value]) -> Result<Instruction, BadAlloc> {
        let mut inst = make_instruction(Opcode::Phi, Type::scalar(TypeKind::V256));
        inst.extra_first = self.c.body.operands.len() as u32;
        inst.extra_count = incoming.len() as u32;
        for &v in incoming {
            vector::push(&mut self.c.body.operands, v)?;
        }
        Ok(inst)
    }

    fn gathered(&mut self, id: u32) -> Result<Value, BadAlloc> {
        let gather = &self.gathers[id as usize];
        if gather.result.is(ValueKind::Temp) {
            return Ok(gather.result);
        }
        let [low, high] = gather.halves;
        let (sources, lanes, at) = match self.form(gather) {
            Form::Pair => {
                let result = self.pair_of(low, high)?;
                self.gathers[id as usize].result = result;
                return Ok(result);
            }
            Form::Exchange([a, b]) => {
                let results = [a.0, b.0].map(|join| self.joins[join as usize].result);
                (
                    results,
                    [a.1, b.1],
                    self.later(self.ready(low), self.ready(high)),
                )
            }
            Form::Carried(phi, b) => {
                let whole = self.carry(phi)?;
                let results = [whole, self.joins[b.0 as usize].result];
                (
                    results,
                    [1, b.1],
                    self.later(self.ready(low), self.ready(high)),
                )
            }
        };
        let place = match at == self.ready(high) {
            true => self.new_place(high),
            false => self.new_place(low),
        };
        let block = self.block_at(at);
        let mut inst = self.vector(VectorOp::Vperm2i128, &sources, TypeKind::V256);
        inst.ops[2] = integer_value(
            &mut self.c.body,
            Literal {
                low: u64::from(lanes[0] | (2 + lanes[1]) << 4),
                high: 0,
            },
        )?;
        let after = self.after_phis(block, place);
        let result = self.emit(inst, block, after)?.1;
        self.gathers[id as usize].result = result;
        Ok(result)
    }

    fn make(&mut self) -> Result<(), BadAlloc> {
        // Every join has a result before any operand is filled in: a loop
        // may read one ahead of its place.
        for id in 0..self.joins.len() {
            if !self.joins[id].kept {
                continue;
            }
            let (at, block) = (self.joins[id].at, self.joins[id].block);
            let old = *self.inst(at);
            let low = *self.inst(self.joins[id].halves[0]);
            let mut inst = old;
            inst.next = kNoId;
            inst.result = kNoId;
            if inst.r#type.kind() == TypeKind::V128 {
                inst.r#type = Type::scalar(TypeKind::V256);
            }
            match old.op {
                Opcode::Load => inst.ops[0] = low.ops[0],
                Opcode::Store => {
                    inst.ops[1] = low.ops[1];
                    let new = append_instruction(&mut self.c.body, inst)?;
                    insert_after(&mut self.c.body, block, at, new);
                    self.joins[id].inst = new;
                    continue;
                }
                _ => {}
            }
            let (new, result) = self.emit(inst, block, at)?;
            (self.joins[id].inst, self.joins[id].result) = (new, result);
        }
        for id in 0..self.joins.len() {
            let Join {
                inst, first, count, ..
            } = self.joins[id];
            if !self.joins[id].kept || count == 0 {
                continue;
            }
            let mut values = Vec::new();
            for k in first..first + count {
                let value = match self.parts[k as usize] {
                    Part::Zero => integer_value(&mut self.c.body, Literal { low: 0, high: 0 })?,
                    Part::Join(join) => self.joins[join as usize].result,
                    Part::Gather(gather) => self.gathered(gather)?,
                };
                vector::push(&mut values, value)?;
            }
            if self.inst(inst).op != Opcode::Phi {
                let made = &mut self.c.body.instructions[inst as usize];
                made.ops[..values.len()].copy_from_slice(&values);
                continue;
            }
            let from = *self.inst(self.joins[id].halves[0]);
            let mut incoming = Vec::new();
            for (k, &value) in values.iter().enumerate() {
                let block = self.c.body.operands[from.extra_first as usize + 2 * k];
                vector::push(&mut incoming, block)?;
                vector::push(&mut incoming, value)?;
            }
            let phi = self.phi(&incoming)?;
            let made = &mut self.c.body.instructions[inst as usize];
            (made.extra_first, made.extra_count) = (phi.extra_first, phi.extra_count);
        }
        Ok(())
    }

    /// Gives the instructions that read one half that half.
    fn split(&mut self, carried: &[TempId]) -> Result<(), BadAlloc> {
        let mut reads = self.reads(carried)?;
        // In a deeper loop than the join's, the half is taken outside.
        for read in &mut reads {
            let home = self.joins[read.half.0 as usize].block;
            if self.weight[read.block as usize] > self.weight[home as usize] {
                (read.block, read.at_end) = (home, true);
            }
        }
        reads.sort_unstable();
        let mut last = None;
        let mut value = Value::none();
        for read in reads {
            let place = (read.half, read.block, read.at_end);
            if last != Some(place) {
                let before = match read.at_end {
                    true => self.c.body.blocks[read.block as usize].last,
                    false => read.inst,
                };
                let after = previous_in_block(&self.c.body, read.block, before);
                value = self.extract(read.half, read.block, after)?.1;
                last = Some(place);
            }
            let inst = &mut self.c.body.instructions[read.inst as usize];
            match read.operand {
                0..3 => inst.ops[read.operand as usize] = value,
                k => {
                    let at = inst.extra_first + k - 3;
                    self.c.body.operands[at as usize] = value;
                }
            }
        }
        Ok(())
    }

    /// Reads the joined masks and drops the stores of halves.
    fn finish(&mut self) -> Result<(), BadAlloc> {
        self.test_masks()?;
        for k in 0..self.masks.len() {
            let (id, join) = self.masks[k];
            if !self.joins[join as usize].kept {
                continue;
            }
            let mask = self.joins[join as usize].result;
            let inst = &mut self.c.body.instructions[id as usize];
            inst.ops = [mask, Value::none(), Value::none()];
            inst.flags = 0;
            inst.sub = 0;
            match integer_bits(inst.r#type.kind()) {
                32 => inst.op = Opcode::Copy,
                _ => {
                    inst.op = Opcode::Convert;
                    inst.sub = ConvertOp::ZExt.0;
                    set_convert_source_type(inst, Type::scalar(TypeKind::I32));
                }
            }
        }
        for id in 0..self.joins.len() {
            let join = &self.joins[id];
            if join.kept && self.inst(join.halves[0]).op == Opcode::Store {
                for store in join.halves {
                    let block = self.block_of[store as usize];
                    let before = previous_in_block(&self.c.body, block, store);
                    unlink_after(&mut self.c.body, block, before, store);
                }
            }
        }
        Ok(())
    }

    /// Compares the joined masks themselves with constants, in 32 bits. A mask
    /// with every bit set, of lanes that are compared with zero, is a test of
    /// the vector: nothing else has to compute the mask then.
    fn test_masks(&mut self) -> Result<(), BadAlloc> {
        if !self
            .masks
            .iter()
            .any(|&(_, join)| self.joins[join as usize].kept)
        {
            return Ok(());
        }
        for at in 0..self.c.body.layout.len() {
            let block = self.c.body.layout[at];
            let mut i = self.c.body.blocks[block as usize].first;
            let mut before = kNoId;
            while i != kNoId {
                let inst = *self.inst(i);
                if inst.op == Opcode::Compare
                    && matches!(
                        ComparePredicate(inst.sub),
                        ComparePredicate::Eq | ComparePredicate::Ne
                    )
                    && let Some(mask) = self.compared_mask(&inst)
                {
                    self.test_mask(mask, i, block, before)?;
                }
                before = i;
                i = inst.next;
            }
        }
        Ok(())
    }

    /// The join of the mask that `compare` compares with a constant.
    fn compared_mask(&self, compare: &Instruction) -> Option<u32> {
        let [mask, bits] = [compare.ops[0], compare.ops[1]];
        if !mask.is(ValueKind::Temp) || !bits.is(ValueKind::Integer) {
            return None;
        }
        let small = self.c.body.literals[bits.index as usize].low <= u64::from(u32::MAX);
        let mut masks = self.masks.iter();
        let &(_, join) = masks.find(|&&(or, _)| self.inst(or).result == mask.index)?;
        (small && self.joins[join as usize].kept).then_some(join)
    }

    fn test_mask(
        &mut self,
        join: u32,
        compare: InstId,
        block: BlockId,
        before: InstId,
    ) -> Result<(), BadAlloc> {
        let mask = &self.joins[join as usize];
        let made = *self.inst(mask.inst);
        let old = *self.inst(compare);
        let bits = self.c.body.literals[old.ops[1].index as usize].low;
        let every = u64::MAX >> (64 - 2 * mask_lanes(VectorOp(made.sub)));
        let (mut tested, mut against, mut predicate) = (mask.result, bits, old.sub);
        if bits == every
            && self.uses[old.ops[0].index as usize] == 1
            && let Some(vector) = self.compared_with_zero(made.ops[0])
        {
            let mut test = self.vector(VectorOp::Ptestz, &[vector, vector], TypeKind::I32);
            test.location = old.location;
            tested = self.emit(test, block, before)?.1;
            against = 0;
            predicate = match ComparePredicate(old.sub) {
                ComparePredicate::Eq => ComparePredicate::Ne.0,
                _ => ComparePredicate::Eq.0,
            };
        }
        let bits = Literal {
            low: against,
            high: 0,
        };
        let against = integer_value(&mut self.c.body, bits)?;
        let inst = &mut self.c.body.instructions[compare as usize];
        inst.r#type = Type::scalar(TypeKind::U32);
        inst.sub = predicate;
        inst.ops[..2].copy_from_slice(&[tested, against]);
        Ok(())
    }

    /// The vector whose lanes `v` compares with zero.
    fn compared_with_zero(&self, v: Value) -> Option<Value> {
        let def = self.def(v);
        if def == kNoId || self.inst(def).op != Opcode::Vector {
            return None;
        }
        let inst = self.inst(def);
        let op = VectorOp(inst.sub);
        let equal = op >= VectorOp::Pcmpeqb && op <= VectorOp::Pcmpeqq;
        let zero = |k: usize| inst.ops[k].is(ValueKind::Integer);
        match equal {
            true if zero(1) => Some(inst.ops[0]),
            true if zero(0) => Some(inst.ops[1]),
            _ => None,
        }
    }

    fn run(&mut self) -> Result<bool, BadAlloc> {
        self.find()?;
        if self.joins.is_empty() {
            return Ok(false);
        }
        self.weigh_blocks()?;
        if !self.choose()? {
            return Ok(false);
        }
        let carried = self.carried_phis(&self.gathers_read()?)?;
        self.make()?;
        self.split(&carried)?;
        self.finish()?;
        self.keep_upper_halves();
        Ok(true)
    }

    /// Takes out the blocks that clear the upper halves of all registers. A
    /// frontend puts one behind a block on wide registers, while every other
    /// vector has 16 bytes. Now a vector of 32 may be in use there. Such a
    /// function clears the upper halves itself before it is left.
    fn keep_upper_halves(&mut self) {
        for at in 0..self.c.body.layout.len() {
            let block = self.c.body.layout[at];
            let mut before = kNoId;
            let mut id = self.c.body.blocks[block as usize].first;
            while id != kNoId {
                let next = self.inst(id).next;
                if clears_upper_halves(self.c.program(), self.inst(id)) {
                    unlink_after(&mut self.c.body, block, before, id);
                } else {
                    before = id;
                }
                id = next;
            }
        }
    }
}

/// Whether the function stays as it is: it is marked so, or has vectors of 32
/// bytes already, which no other pass knows.
pub(super) fn stays_as_is(program: &Program, symbol: SymbolId) -> bool {
    let symbol = &program.symbols[symbol as usize];
    let wide = |temp: &Temp| temp.r#type.kind() == TypeKind::V256;
    symbol.metadata.facts.no_optimize
        || symbol.metadata.facts.avx2
            && symbol.kind == SymbolKind::FunctionDefinition
            && program.functions[symbol.detail as usize]
                .body
                .get()
                .is_some_and(|body| body.temps.iter().any(wide))
}

/// Computes vectors of 32 bytes in one register where the halves of them meet.
pub fn join_vector_halves(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    VectorHalves::new(context)?.run()
}

pub(super) static JOIN_VECTOR_HALVES: PassFunction = PassFunction {
    run: join_vector_halves,
};
