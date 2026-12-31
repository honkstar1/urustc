//! Frame slots that share their memory.
//!
//! Two slots of a function can have one place in its frame if no instruction
//! needs both. An address that leaves the function can be read whenever the
//! slot has been reached, so such a slot is taken to live from its first block
//! on. A large slot whose address stays in loads, stores, copies and calls that
//! do not keep it lives from a write to the last read of it.

use super::allocation_cpp::{Error, slot_align, slot_bytes};
use super::call_abi_cpp::{value_align, value_bytes};
use super::ir_symbol_model_h::PALM_EXCLUSIVE_RESULT;
use super::lowir_instruction_h::{Instruction, Value, kNoId};
use super::lowir_program_h::{FunctionBody, Program};
use super::lowir_types_h::{IF_SIGNATURE, IF_VOLATILE, Opcode, ValueKind};
use super::selector_facts_h::*;
use super::selector_state_h::SelectorState;
use crate::compat::{BadAlloc, vector};

const kSharedSlots: usize = 512;
const kMinSequentialSlotBytes: u64 = 128;
const kMixedSlotRoot: u32 = u32::MAX - 1;
const kMaxSlotFlowSweeps: usize = 64;

#[derive(Clone, Copy, PartialEq, Eq)]
enum FrameBuiltinCopy {
    Copy,
    Set,
}

fn frame_builtin_copy(program: &Program, inst: &Instruction) -> Option<FrameBuiltinCopy> {
    if inst.op != Opcode::Call
        || inst.flags & IF_SIGNATURE.0 != 0
        || inst.extra_count < 3
        || !inst.ops[0].is(ValueKind::Symbol)
    {
        return None;
    }
    let sym = inst.ops[0].index;
    if (sym as usize) >= program.symbols.len() {
        return None;
    }
    if program.memcpy_function(sym) || program.memmove_function(sym) {
        Some(FrameBuiltinCopy::Copy)
    } else if program.memset_function(sym) {
        Some(FrameBuiltinCopy::Set)
    } else {
        None
    }
}

/// What a call does with the object that it gets the address of as argument `k`,
/// if it does not keep that address: it reads the object, or it writes this many
/// bytes of it, which is its result.
fn lent_object(program: &Program, call: &Instruction, k: u32) -> Option<Option<u64>> {
    let signature = program.call_signature(call)?;
    if k >= signature.parameter_count {
        return None;
    }
    let known = program.parameters[(signature.first_parameter + k) as usize].metadata;
    let written = (known.alias == PALM_EXCLUSIVE_RESULT).then_some(known.object_bytes);
    known.unkept.then_some(written)
}

fn slot_root_of(v: Value, root: &[u32], off: &[i64]) -> Option<(u32, i64, bool)> {
    if v.is(ValueKind::Slot) {
        Some((v.index, 0, true))
    } else if v.is(ValueKind::Temp) && (v.index as usize) < root.len() {
        let r = root[v.index as usize];
        if r != kNoId && r != kMixedSlotRoot {
            Some((r, off[v.index as usize], false))
        } else {
            None
        }
    } else {
        None
    }
}

fn merge_slot_root(
    temp: u32,
    slot: u32,
    offset: i64,
    root: &mut [u32],
    off: &mut [i64],
    escaped: &mut [u8],
) -> bool {
    let idx = temp as usize;
    let cur = root[idx];
    if cur == kNoId {
        root[idx] = slot;
        off[idx] = offset;
        true
    } else if cur == slot {
        if off[idx] != offset && off[idx] != -1 {
            off[idx] = -1;
            true
        } else {
            false
        }
    } else {
        escaped[slot as usize] = 1;
        if cur != kMixedSlotRoot {
            escaped[cur as usize] = 1;
        }
        root[idx] = kMixedSlotRoot;
        off[idx] = -1;
        cur != kMixedSlotRoot
    }
}

struct FrameSlotRoots {
    root: Vec<u32>,
    off: Vec<i64>,
    escaped: Vec<u8>,
}

#[derive(Clone, Copy)]
pub struct FrameSharingBlock {
    pub id: u32,
    pub reachable: bool,
}

pub struct FrameSharingView<'a> {
    pub blocks: &'a [FrameSharingBlock],
    pub slot_normal: &'a [u8],
    pub slot_blocks: &'a [(u32, u32)],
    pub succs: &'a [u32],
    pub succ_first: &'a [u32],
    pub eh_landing_index: &'a [u32],
    pub eh_sites: &'a [u32],
    pub landing_sites: &'a [(u32, u32)],
}

/// The instructions whose result may be the address of a slot, or `None` if
/// the frame may be reached in another way.
fn deriving(
    program: &Program,
    view: &FrameSharingView<'_>,
    body: &FunctionBody,
) -> Result<Option<Vec<u32>>, Error> {
    let mut found = Vec::new();
    for block in view.blocks.iter().filter(|block| block.reachable) {
        let mut i = body.blocks[block.id as usize].first;
        while i != kNoId {
            let inst = &body.instructions[i as usize];
            let derives = match inst.op {
                Opcode::Asm
                | Opcode::StackAlloc
                | Opcode::FrameAddress
                | Opcode::VaStart
                | Opcode::VaArg => return Ok(None),
                Opcode::Addr => inst.ops[0].is(ValueKind::Slot),
                Opcode::Copy => inst.r#type.is_pointer(),
                Opcode::Index => true,
                Opcode::Call => frame_builtin_copy(program, inst).is_some(),
                _ => false,
            };
            if derives && inst.result != kNoId {
                vector::push(&mut found, i)?;
            }
            i = inst.next;
        }
    }
    Ok(Some(found))
}

/// The slot and the offset in it that a [`deriving`] instruction gives the
/// address of, with -1 for one that is not known.
fn derived_address(
    body: &FunctionBody,
    inst: &Instruction,
    root: &[u32],
    off: &[i64],
) -> Result<Option<(u32, i64)>, Error> {
    let from = match inst.op {
        Opcode::Addr => return Ok(Some((inst.ops[0].index, 0))),
        // It returns where it copies to.
        Opcode::Call => body.operands[inst.extra_first as usize],
        _ => inst.ops[0],
    };
    let Some((slot, offset, false)) = slot_root_of(from, root, off) else {
        return Ok(None);
    };
    if inst.op != Opcode::Index {
        return Ok(Some((slot, offset)));
    }
    let mut next = None;
    if offset >= 0 && inst.ops[1].is(ValueKind::Integer) {
        let index = body.literals[inst.ops[1].index as usize];
        if index.high == 0 {
            let element = value_bytes(inst.r#type)? as i128;
            next = i128::from(index.low as i64)
                .checked_mul(element)
                .and_then(|delta| delta.checked_add(i128::from(offset)))
                .and_then(|sum| i64::try_from(sum).ok())
                .filter(|&sum| sum >= 0);
        }
    }
    Ok(Some((slot, next.unwrap_or(-1))))
}

fn trace_nonescaping_slots(
    program: &Program,
    view: &FrameSharingView<'_>,
    body: &FunctionBody,
) -> Result<FrameSlotRoots, Error> {
    let slot_count = body.slots.len();
    let mut root = Vec::new();
    let mut off = Vec::new();
    let mut escaped = Vec::new();
    vector::assign(&mut root, body.temps.len(), kNoId)?;
    vector::assign(&mut off, body.temps.len(), -1i64)?;
    vector::assign(&mut escaped, slot_count, 0u8)?;
    for s in 0..slot_count {
        if view.slot_normal[s] == 0
            || value_bytes(body.slots[s].r#type)? == 0
            || slot_bytes(body.slots[s].r#type)? < kMinSequentialSlotBytes
        {
            escaped[s] = 1;
        }
    }
    // Without a large slot there is nothing to trace.
    if !escaped.contains(&0) {
        return Ok(FrameSlotRoots { root, off, escaped });
    }
    let Some(deriving) = deriving(program, view, body)? else {
        escaped.fill(1);
        return Ok(FrameSlotRoots { root, off, escaped });
    };
    let mut grew = true;
    let mut rounds = 0u32;
    while grew {
        if rounds >= 8 {
            escaped.fill(1);
            return Ok(FrameSlotRoots { root, off, escaped });
        }
        rounds += 1;
        grew = false;
        for &i in &deriving {
            let inst = &body.instructions[i as usize];
            if let Some((slot, offset)) = derived_address(body, inst, &root, &off)? {
                let (root, off) = (&mut root, &mut off);
                grew |= merge_slot_root(inst.result, slot, offset, root, off, &mut escaped);
            }
        }
    }
    let mut kept = escaped.iter().filter(|&&escaped| escaped == 0).count();
    for block in view.blocks {
        if !block.reachable {
            continue;
        }
        let mut i = body.blocks[block.id as usize].first;
        while i != kNoId && kept != 0 {
            let inst = &body.instructions[i as usize];
            let volatile = inst.flags & IF_VOLATILE.0 != 0;
            let mut check = |v: Value, at: u32| {
                let Some((s, _o, direct)) = slot_root_of(v, &root, &off) else {
                    return;
                };
                let ok = match inst.op {
                    _ if volatile => false,
                    Opcode::Addr => at == 0 && direct,
                    Opcode::Copy => at == 0 && !direct && inst.r#type.is_pointer(),
                    Opcode::Index => at == 0 && !direct,
                    Opcode::Load => at == 0,
                    Opcode::Store => at == 1,
                    Opcode::CopyObject => at == 0 || at == 1,
                    Opcode::ZeroInit => at == 0,
                    Opcode::Call if at >= 3 && !direct => {
                        let k = at - 3;
                        match frame_builtin_copy(program, inst) {
                            Some(FrameBuiltinCopy::Copy) => k == 0 || k == 1,
                            Some(FrameBuiltinCopy::Set) => k == 0,
                            None => lent_object(program, inst, k).is_some(),
                        }
                    }
                    _ => false,
                };
                if !ok && std::mem::replace(&mut escaped[s as usize], 1) == 0 {
                    kept -= 1;
                }
            };
            for (k, &op) in inst.ops.iter().enumerate() {
                check(op, k as u32);
            }
            for k in 0..inst.extra_count {
                check(
                    body.operands[inst.extra_first.wrapping_add(k) as usize],
                    k + 3,
                );
            }
            i = inst.next;
        }
    }
    Ok(FrameSlotRoots { root, off, escaped })
}

#[derive(Clone, Copy)]
struct FrameSlotAccess {
    cand: u16,
    read: bool,
    full_write: bool,
}

#[inline]
fn frame_bit_set(bits: &mut [u64], idx: usize) {
    bits[idx / 64] |= 1u64 << (idx % 64);
}

#[inline]
fn frame_bit_clear(bits: &mut [u64], idx: usize) {
    bits[idx / 64] &= !(1u64 << (idx % 64));
}

#[inline]
fn frame_bit_has(bits: &[u64], idx: usize) -> bool {
    (bits[idx / 64] & (1u64 << (idx % 64))) != 0
}

/// The block of each landing pad.
fn landing_blocks(view: &FrameSharingView<'_>) -> Result<Vec<u32>, BadAlloc> {
    let mut landing_block = Vec::new();
    for (b, &index) in view.eh_landing_index.iter().enumerate() {
        if index == kNoId {
            continue;
        }
        if landing_block.len() <= index as usize {
            vector::resize(&mut landing_block, index as usize + 1, kNoId)?;
        }
        landing_block[index as usize] = b as u32;
    }
    Ok(landing_block)
}

/// The block that an instruction with this exception site goes to.
fn landing_of(op: Opcode, site: u32, landing_block: &[u32]) -> u32 {
    let index = site.wrapping_sub(1);
    if matches!(op, Opcode::Call | Opcode::Asm) && (index as usize) < landing_block.len() {
        landing_block[index as usize]
    } else if matches!(op, Opcode::Resume | Opcode::Jump) && site != kResumeTerminal {
        index
    } else {
        kNoId
    }
}

/// The edges from calls to landing pads, in the order of the blocks.
fn landing_edges(
    view: &FrameSharingView<'_>,
    body: &FunctionBody,
    landing_block: &[u32],
) -> Result<Vec<(u32, u32)>, BadAlloc> {
    let mut edges = Vec::new();
    for &(block, i) in view.landing_sites {
        let site = view.eh_sites[i as usize];
        let to = landing_of(body.instructions[i as usize].op, site, landing_block);
        if to != kNoId && edges.last() != Some(&(block, to)) {
            vector::push(&mut edges, (block, to))?;
        }
    }
    Ok(edges)
}

/// The slots that may share, one bit each, and what is known of them.
struct Sharing<'a> {
    program: &'a Program,
    view: &'a FrameSharingView<'a>,
    body: &'a FunctionBody,
    roots: FrameSlotRoots,
    /// The slots by their size, largest first, and each slot's place there.
    candidates: Vec<u32>,
    position: Vec<u32>,
    blocks: usize,
    words: usize,
    /// The candidates whose address leaves the function.
    escaped: Vec<u64>,
    /// Those with an alignment that the frame does not have by itself. They are
    /// in an area of their own, so they share among themselves.
    aligned: Vec<u64>,
    /// Whether one of the slots keeps its address.
    has_nonescaping: bool,
    /// The landing pads by their index and the edges to them, by block.
    landing_block: Vec<u32>,
    entered: Vec<(u32, u32)>,
}

/// The instructions that use slots which keep their address, block by block.
#[derive(Default)]
struct Events {
    accesses: Vec<FrameSlotAccess>,
    /// The first access, how many, and the landing pad.
    spans: Vec<(u32, u16, u32)>,
    /// Each block's range of `spans`.
    blocks: Vec<(u32, u32)>,
}

impl Events {
    fn of(&self, ev: u32) -> (&[FrameSlotAccess], u32) {
        let (first, count, landing) = self.spans[ev as usize];
        let first = first as usize;
        (&self.accesses[first..first + count as usize], landing)
    }
}

/// Takes `live` from after an instruction to before it.
fn step_back(slice: &[FrameSlotAccess], live: &mut [u64]) {
    for &acc in slice {
        if acc.full_write && !slice.iter().any(|a| a.cand == acc.cand && a.read) {
            frame_bit_clear(live, acc.cand as usize);
        }
    }
    for &acc in slice {
        if acc.read {
            frame_bit_set(live, acc.cand as usize);
        }
    }
}

/// Adds `from` to `to` and returns whether that had anything new.
fn add_bits(to: &mut [u64], from: &[u64]) -> bool {
    let mut changed = false;
    for (to, &from) in to.iter_mut().zip(from) {
        changed |= from & !*to != 0;
        *to |= from;
    }
    changed
}

/// Adds what `a` and `b` share to `to`.
fn add_common(to: &mut [u64], a: &[u64], b: &[u64]) {
    for ((to, &a), &b) in to.iter_mut().zip(a).zip(b) {
        *to |= a & b;
    }
}

fn each_bit(bits: &[u64], mut f: impl FnMut(usize)) {
    for (w, &word) in bits.iter().enumerate() {
        let mut left = word;
        while left != 0 {
            f(w * 64 + left.trailing_zeros() as usize);
            left &= left - 1;
        }
    }
}

fn rows(count: usize) -> Result<Vec<u64>, BadAlloc> {
    let mut bits = Vec::new();
    vector::assign(&mut bits, count, 0u64)?;
    Ok(bits)
}

impl<'a> Sharing<'a> {
    /// The slots worth a look, or `None` if there are not two.
    fn new(
        program: &'a Program,
        view: &'a FrameSharingView<'a>,
        body: &'a FunctionBody,
        landings: bool,
    ) -> Result<Option<Self>, Error> {
        let blocks = view.blocks.len();
        let roots = trace_nonescaping_slots(program, view, body)?;
        let mut in_entry = Vec::new();
        vector::assign(&mut in_entry, body.slots.len(), 0u8)?;
        for &named in view.slot_blocks {
            if named.1 == 0 {
                in_entry[named.0 as usize] = 1;
            }
        }
        // By size, and then as declared.
        let mut order = Vec::new();
        let mut has_nonescaping = false;
        for (s, slot) in body.slots.iter().enumerate() {
            if view.slot_normal[s] == 0 {
                continue;
            }
            let kept = roots.escaped[s] == 0;
            if kept || (blocks >= 3 && in_entry[s] == 0) {
                has_nonescaping |= kept;
                let size = slot_bytes(slot.r#type)?;
                vector::push(&mut order, (std::cmp::Reverse(size), s as u32))?;
            }
        }
        if order.len() < 2 {
            return Ok(None);
        }
        order.sort_unstable();
        order.truncate(kSharedSlots);
        let words = order.len().div_ceil(64);
        let mut sharing = Self {
            program,
            view,
            body,
            candidates: Vec::new(),
            position: Vec::new(),
            blocks,
            words,
            escaped: rows(words)?,
            aligned: rows(words)?,
            has_nonescaping,
            landing_block: Vec::new(),
            entered: Vec::new(),
            roots,
        };
        vector::assign(&mut sharing.position, body.slots.len(), kNoId)?;
        for (c, &(_, s)) in order.iter().enumerate() {
            vector::push(&mut sharing.candidates, s)?;
            sharing.position[s as usize] = c as u32;
            if sharing.roots.escaped[s as usize] != 0 {
                frame_bit_set(&mut sharing.escaped, c);
            }
            if value_align(body.slots[s as usize].r#type)? > 16 {
                frame_bit_set(&mut sharing.aligned, c);
            }
        }
        if landings {
            sharing.landing_block = landing_blocks(view)?;
            sharing.entered = landing_edges(view, body, &sharing.landing_block)?;
        }
        Ok(Some(sharing))
    }

    /// The bits of block `b`.
    fn row(&self, b: usize) -> std::ops::Range<usize> {
        b * self.words..(b + 1) * self.words
    }

    /// The escaping slots that each block names.
    fn named(&self) -> Result<Vec<u64>, BadAlloc> {
        let mut named = rows(self.blocks * self.words)?;
        for &(slot, block) in self.view.slot_blocks {
            let c = self.position[slot as usize];
            if c != kNoId && frame_bit_has(&self.escaped, c as usize) {
                frame_bit_set(&mut named[self.row(block as usize)], c as usize);
            }
        }
        Ok(named)
    }

    /// The uses of slots that keep their address; adds each to `reached`, the
    /// slots that a block starts to use.
    fn events(&self, reached: &mut [u64]) -> Result<Events, Error> {
        let mut events = Events::default();
        vector::reserve(&mut events.blocks, self.blocks)?;
        for (b, block) in self.view.blocks.iter().enumerate() {
            let start = events.spans.len() as u32;
            let mut i = if block.reachable {
                self.body.blocks[block.id as usize].first
            } else {
                kNoId
            };
            while i != kNoId {
                let first = events.accesses.len();
                self.record(i, &mut events.accesses)?;
                for acc in &events.accesses[first..] {
                    frame_bit_set(&mut reached[self.row(b)], acc.cand as usize);
                }
                let landing = self.landing(i);
                let count = events.accesses.len() - first;
                if count > 0 || landing != kNoId {
                    vector::push(&mut events.spans, (first as u32, count as u16, landing))?;
                }
                i = self.body.instructions[i as usize].next;
            }
            vector::push(&mut events.blocks, (start, events.spans.len() as u32))?;
        }
        Ok(events)
    }

    /// What instruction `i` reads and writes.
    fn record(&self, i: u32, accesses: &mut Vec<FrameSlotAccess>) -> Result<(), Error> {
        let body = self.body;
        let inst = &body.instructions[i as usize];
        let mut access = |v: Value, written: Option<u64>| -> Result<(), Error> {
            let Some((s, offset, _)) = slot_root_of(v, &self.roots.root, &self.roots.off) else {
                return Ok(());
            };
            let c = self.position[s as usize];
            if c == kNoId || frame_bit_has(&self.escaped, c as usize) {
                return Ok(());
            }
            let size = value_bytes(body.slots[s as usize].r#type)? as u64;
            let access = FrameSlotAccess {
                cand: c as u16,
                read: written.is_none(),
                full_write: offset == 0 && written.is_some_and(|n| n >= size),
            };
            Ok(vector::push(accesses, access)?)
        };
        // An unknown size is a write of some of it.
        let immediate = Some(inst.immediate.max(0) as u64);
        match inst.op {
            Opcode::Load => access(inst.ops[0], None),
            Opcode::Store => access(inst.ops[1], Some(value_bytes(inst.r#type)? as u64)),
            Opcode::CopyObject => {
                access(inst.ops[0], None)?;
                access(inst.ops[1], immediate)
            }
            Opcode::ZeroInit => access(inst.ops[0], immediate),
            Opcode::Call => {
                let argument = |k: u32| body.operands[inst.extra_first.wrapping_add(k) as usize];
                let Some(kind) = frame_builtin_copy(self.program, inst) else {
                    for k in 0..inst.extra_count {
                        let object = argument(k);
                        if slot_root_of(object, &self.roots.root, &self.roots.off).is_some()
                            && let Some(written) = lent_object(self.program, inst, k)
                        {
                            access(object, written)?;
                        }
                    }
                    return Ok(());
                };
                let mut length = 0;
                if argument(2).is(ValueKind::Integer) {
                    let literal = body.literals[argument(2).index as usize];
                    length = if literal.high == 0 { literal.low } else { 0 };
                }
                if kind == FrameBuiltinCopy::Copy {
                    access(argument(1), None)?;
                }
                access(argument(0), Some(length))
            }
            _ => Ok(()),
        }
    }

    /// The landing pad that instruction `i` can go to.
    fn landing(&self, i: u32) -> u32 {
        let op = self.body.instructions[i as usize].op;
        if self.landing_block.is_empty() && self.entered.is_empty()
            || !matches!(
                op,
                Opcode::Call | Opcode::Asm | Opcode::Resume | Opcode::Jump
            )
        {
            return kNoId;
        }
        let Some(&site) = self.view.eh_sites.get(i as usize) else {
            return kNoId;
        };
        let to = landing_of(op, site, &self.landing_block);
        if (to as usize) < self.blocks {
            to
        } else {
            kNoId
        }
    }

    /// The slots that may have been used at the start and at the end of each
    /// block, along ordinary edges and those to landing pads.
    fn reached(&self, used: &[u64]) -> Result<(Vec<u64>, Vec<u64>), BadAlloc> {
        let mut before = rows(self.blocks * self.words)?;
        let mut after = Vec::new();
        vector::assign_copy(&mut after, used)?;
        // The blocks that have something new to hand on.
        let mut pending = self.using(used)?;
        for _ in 0..kMaxSlotFlowSweeps {
            let mut changed = false;
            let mut edges = self.entered.iter().peekable();
            for b in 0..self.blocks {
                while edges.next_if(|edge| (edge.0 as usize) < b).is_some() {}
                if !std::mem::replace(&mut pending[b], false) || !self.view.blocks[b].reachable {
                    continue;
                }
                changed |= add_bits(&mut after[self.row(b)], &before[self.row(b)]);
                let out = &after[self.row(b)];
                let ends = self.view.succ_first[b]..self.view.succ_first[b + 1];
                let next = ends.map(|k| self.view.succs[k as usize]);
                let pads = std::iter::from_fn(|| edges.next_if(|edge| edge.0 as usize == b));
                for to in next.chain(pads.map(|edge| edge.1)) {
                    if add_bits(&mut before[self.row(to as usize)], out) {
                        pending[to as usize] = true;
                        changed = true;
                    }
                }
            }
            if !changed {
                return Ok((before, after));
            }
        }
        before.fill(u64::MAX);
        after.fill(u64::MAX);
        Ok((before, after))
    }

    /// What the slots that each block names meet if every one escapes: all
    /// that some path has reached at its end.
    fn meets_reached(&self, named: &[u64]) -> Result<Vec<u64>, BadAlloc> {
        let words = self.words;
        let mut reached = Vec::new();
        vector::assign_copy(&mut reached, named)?;
        let mut pending = self.using(named)?;
        let mut again = true;
        while again {
            again = false;
            let mut edges = self.entered.iter().peekable();
            for b in 0..self.blocks {
                while edges.next_if(|edge| (edge.0 as usize) < b).is_some() {}
                if !std::mem::replace(&mut pending[b], false) {
                    continue;
                }
                let next = self.view.succ_first[b]..self.view.succ_first[b + 1];
                let next = next.map(|k| self.view.succs[k as usize]);
                let pads = std::iter::from_fn(|| edges.next_if(|edge| edge.0 as usize == b));
                for to in next.chain(pads.map(|edge| edge.1)) {
                    let mut grew = false;
                    for w in 0..words {
                        let from = reached[b * words + w];
                        let to = &mut reached[to as usize * words + w];
                        grew |= from & !*to != 0;
                        *to |= from;
                    }
                    if grew {
                        pending[to as usize] = true;
                        again |= to as usize <= b;
                    }
                }
            }
        }
        let mut meets = rows(self.candidates.len() * words)?;
        for b in 0..self.blocks {
            each_bit(&named[self.row(b)], |c| {
                add_bits(&mut meets[self.row(c)], &reached[self.row(b)]);
            });
        }
        Ok(meets)
    }

    /// The blocks whose row in `used` has a slot.
    fn using(&self, used: &[u64]) -> Result<Vec<bool>, BadAlloc> {
        let mut using = Vec::new();
        vector::reserve(&mut using, self.blocks)?;
        using.extend((used.chunks_exact(self.words)).map(|row| row.iter().any(|&w| w != 0)));
        Ok(using)
    }

    /// The slots whose value is still read, at the start and at the end of each
    /// block. One that escapes always is.
    fn live(&self, events: &Events) -> Result<(Vec<u64>, Vec<u64>), BadAlloc> {
        let mut before = rows(self.blocks * self.words)?;
        for b in 0..self.blocks {
            before[self.row(b)].copy_from_slice(&self.escaped);
        }
        let mut after = Vec::new();
        vector::assign_copy(&mut after, &before)?;
        let mut live = rows(self.words)?;
        for _ in 0..kMaxSlotFlowSweeps {
            let mut changed = false;
            for b in (0..self.blocks).rev() {
                if !self.view.blocks[b].reachable {
                    continue;
                }
                let ends = self.view.succ_first[b]..self.view.succ_first[b + 1];
                for k in ends {
                    let to = self.view.succs[k as usize] as usize;
                    changed |= add_bits(&mut after[self.row(b)], &before[self.row(to)]);
                }
                live.copy_from_slice(&after[self.row(b)]);
                let (first, end) = events.blocks[b];
                for ev in (first..end).rev() {
                    let (slice, landing) = events.of(ev);
                    step_back(slice, &mut live);
                    if landing != kNoId {
                        add_bits(&mut live, &before[self.row(landing as usize)]);
                    }
                }
                changed |= add_bits(&mut before[self.row(b)], &live);
            }
            if !changed {
                return Ok((before, after));
            }
        }
        before.fill(u64::MAX);
        after.fill(u64::MAX);
        Ok((before, after))
    }

    /// For each slot, the ones that hold something while it is used.
    fn meets(
        &self,
        named: &[u64],
        events: &Events,
        (reached_in, reached_out): (&[u64], &[u64]),
        (live_in, live_out): (&[u64], &[u64]),
    ) -> Result<Vec<u64>, BadAlloc> {
        let mut meets = rows(self.candidates.len() * self.words)?;
        let mut held = rows(self.words)?;
        let mut live = rows(self.words)?;
        let mut starts = Vec::new();
        for b in (0..self.blocks).filter(|&b| self.view.blocks[b].reachable) {
            let base = b * self.words;
            for (w, held) in held.iter_mut().enumerate() {
                let live = live_in[base + w] | live_out[base + w];
                *held = (reached_out[base + w] & live) | named[base + w];
            }
            each_bit(&named[self.row(b)], |c| {
                add_bits(&mut meets[self.row(c)], &held);
            });
            if events.blocks[b].0 != events.blocks[b].1 {
                held.copy_from_slice(&reached_in[self.row(b)]);
                add_bits(&mut held, &named[self.row(b)]);
                live.copy_from_slice(&live_out[self.row(b)]);
                self.meets_within(
                    events,
                    events.blocks[b],
                    (&mut held, &mut live, live_in),
                    &mut starts,
                    &mut meets,
                )?;
            }
        }
        Ok(meets)
    }

    /// Adds what the uses in one block meet, from its last to its first.
    fn meets_within(
        &self,
        events: &Events,
        (first, end): (u32, u32),
        (reached, live, live_in): (&mut [u64], &mut [u64], &[u64]),
        // The slots whose first use is in this block, with that use.
        starts: &mut Vec<(u32, u16)>,
        meets: &mut [u64],
    ) -> Result<(), BadAlloc> {
        for ev in first..end {
            for acc in events.of(ev).0 {
                if !frame_bit_has(reached, acc.cand as usize) {
                    frame_bit_set(reached, acc.cand as usize);
                    vector::push(starts, (ev, acc.cand))?;
                }
            }
        }
        for ev in (first..end).rev() {
            let (slice, landing) = events.of(ev);
            let pad = (landing != kNoId).then(|| &live_in[self.row(landing as usize)]);
            if let Some(pad) = pad {
                add_bits(live, pad);
            }
            for acc in slice {
                let row = &mut meets[self.row(acc.cand as usize)];
                add_common(row, reached, live);
                // The operands of one instruction are needed together.
                for peer in slice {
                    frame_bit_set(row, peer.cand as usize);
                }
            }
            step_back(slice, live);
            if let Some(pad) = pad {
                add_bits(live, pad);
            }
            while let Some((_, c)) = starts.pop_if(|start| start.0 == ev) {
                frame_bit_clear(reached, c as usize);
            }
            for acc in slice.iter().filter(|acc| acc.read) {
                add_common(&mut meets[self.row(acc.cand as usize)], reached, live);
            }
        }
        Ok(())
    }

    /// Gives each slot the first group with none that it meets, and returns
    /// the groups of the slots and their number.
    fn groups(&self, meets: &[u64]) -> Result<(Vec<u32>, usize), BadAlloc> {
        let count = self.candidates.len();
        let mut met = Vec::new();
        vector::assign_copy(&mut met, meets)?;
        for c in 0..count {
            for w in 0..self.words {
                let mut left = meets[c * self.words + w];
                while left != 0 {
                    let other = w * 64 + left.trailing_zeros() as usize;
                    if other < count {
                        frame_bit_set(&mut met[self.row(other)], c);
                    }
                    left &= left - 1;
                }
            }
        }
        let mut members = Vec::new();
        let mut joined = Vec::new();
        for c in 0..count {
            let own = frame_bit_has(&self.aligned, c);
            for (met, aligned) in met[self.row(c)].iter_mut().zip(&self.aligned) {
                *met |= if own { !aligned } else { *aligned };
            }
            let met = &met[self.row(c)];
            let groups = members.len() / self.words;
            let free = |&g: &usize| {
                let group: &[u64] = &members[self.row(g)];
                group.iter().zip(met).all(|(a, b)| a & b == 0)
            };
            let g = (0..groups).find(free).unwrap_or(groups);
            if g == groups {
                vector::resize(&mut members, (groups + 1) * self.words, 0u64)?;
            }
            frame_bit_set(&mut members[self.row(g)], c);
            vector::push(&mut joined, g as u32)?;
        }
        Ok((joined, members.len() / self.words))
    }
}

/// Finds slots that can share memory. `owner` gets the slot whose place each
/// one has, `bytes` and `align` what the owner needs for all of them; they stay
/// as they are if no two slots can share.
pub fn share_frame_slots_view(
    program: &Program,
    view: &FrameSharingView<'_>,
    body: &FunctionBody,
    landings: bool,
    owner: &mut Vec<u32>,
    bytes: &mut Vec<u64>,
    align: &mut Vec<u32>,
) -> Result<(), Error> {
    if view.blocks.is_empty() || body.slots.len() < 2 {
        return Ok(());
    }
    let Some(sharing) = Sharing::new(program, view, body, landings)? else {
        return Ok(());
    };
    let named = sharing.named()?;
    let meets = if sharing.has_nonescaping {
        let mut used = Vec::new();
        vector::assign_copy(&mut used, &named)?;
        let events = sharing.events(&mut used)?;
        let (reached_in, reached_out) = sharing.reached(&used)?;
        let (live_in, live_out) = sharing.live(&events)?;
        sharing.meets(
            &named,
            &events,
            (&reached_in, &reached_out),
            (&live_in, &live_out),
        )?
    } else {
        sharing.meets_reached(&named)?
    };
    let (joined, groups) = sharing.groups(&meets)?;
    let candidates = &sharing.candidates;
    if groups == candidates.len() {
        return Ok(());
    }
    let mut first = Vec::new();
    vector::assign(&mut first, groups, kNoId)?;
    for (&g, &s) in joined.iter().zip(candidates) {
        first[g as usize] = first[g as usize].min(s);
    }
    vector::resize(owner, body.slots.len(), 0)?;
    for (s, owner) in owner.iter_mut().enumerate() {
        *owner = s as u32;
    }
    vector::assign(bytes, body.slots.len(), 0u64)?;
    vector::assign(align, body.slots.len(), 0u32)?;
    for (&g, &s) in joined.iter().zip(candidates) {
        let lead = first[g as usize] as usize;
        let ty = body.slots[s as usize].r#type;
        owner[s as usize] = lead as u32;
        bytes[lead] = bytes[lead].max(slot_bytes(ty)?);
        align[lead] = align[lead].max(slot_align(ty)?);
    }
    Ok(())
}

/// Finds slots that can share memory using x86 selector state.
pub fn share_frame_slots(
    program: &Program,
    state: &SelectorState,
    body: &FunctionBody,
    landings: bool,
    owner: &mut Vec<u32>,
    bytes: &mut Vec<u64>,
    align: &mut Vec<u32>,
) -> Result<(), Error> {
    if state.blocks_.is_empty() || body.slots.len() < 2 {
        return Ok(());
    }
    let mut blocks = Vec::new();
    vector::reserve(&mut blocks, state.blocks_.len())?;
    for block in &state.blocks_ {
        vector::push(
            &mut blocks,
            FrameSharingBlock {
                id: block.id,
                reachable: block.reachable,
            },
        )?;
    }
    let mut slot_normal = Vec::new();
    vector::reserve(&mut slot_normal, state.slot_state_.len())?;
    for &st in &state.slot_state_ {
        vector::push(&mut slot_normal, u8::from(st == SS_NORMAL))?;
    }
    let view = FrameSharingView {
        blocks: &blocks,
        slot_normal: &slot_normal,
        slot_blocks: &state.slot_blocks_,
        succs: &state.succs_,
        succ_first: &state.succ_first_,
        eh_landing_index: &state.eh_.eh_landing_index_,
        eh_sites: &state.eh_.eh_sites_,
        landing_sites: &state.landing_sites_,
    };
    share_frame_slots_view(program, &view, body, landings, owner, bytes, align)
}
