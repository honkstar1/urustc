//! Register allocation.
use super::aarch64_abi_h::{Arguments, Bank, classify, memory_value};
use super::aarch64_error_h::AArch64Error;
use super::aarch64_integer_cpp::division_constants;
use super::aarch64_lifetimes_h::{
    LiveRange, PhiCopy, RangeFacts, block_frequencies, live_ranges, scalar_aliases, spill_weights,
};
use super::aarch64_mir_h::kLeafKept;
use super::aarch64_selector_h::{
    CallLayout, CallRegisters, HeldConstant, Selector, Source, kNoRegister,
};
use super::aarch64_unused::unused_instructions;
use super::aarch64_words::Words;
use super::allocation_cpp::Error;
use super::function_ir_cpp::build_cfg_light_with_no_eh;
use super::function_ir_h::{
    Cfg, InstructionWindow, complete_cfg, escaped_slots, for_each_operand_const, may_unwind,
};
use super::ir_symbol_model_h::{GSM_THREAD_LOCAL, PPM_INDIRECT_RESULT};
use super::loops_cpp::find_loops;
use super::loops_h::{Loop, LoopForest};
use super::lowir_instruction_h::{
    BlockId, InstId, Instruction, Value, convert_source_type, kNoId, kTailCall,
};
use super::lowir_program_h::{FunctionBody, Program, Signature, Temp};
use super::lowir_types_h::{
    IF_VOLATILE, Opcode, Type, TypeKind, ValueKind, data_alignment, integer_bits, is_conversion,
    storage_bytes,
};
use super::machine_frame_lifetimes_h::{call_result_copy_slot, parameter_copy_slot};
use super::machine_interval_slots_h::IntervalSlots;
use super::machine_register_pressure_h::PressureTree;
use super::phi_inputs_h::PhiWebs;
use super::shrink_region_h::{ShrinkGraph, ShrinkPlan, ShrinkRegion, framed_blocks, shrink_region};
use crate::compat::byte_string::ByteString;
use crate::compat::indexed::{
    DenseSlice, DenseSliceMut, IndexSpace, MonotonicVec, OptIdx, ValidIdx,
};
use crate::compat::{
    BadAlloc, algorithm::stable_partition, sort::sort, stable_sort::stable_sort, vector,
};

type Segments = [(u32, u32)];
const kPreservedSimd: u32 = 0xff << 8;

#[inline(always)]
fn each_interval<E>(
    range: &LiveRange,
    segments: &Segments,
    mut f: impl FnMut(u32, u32) -> Result<(), E>,
) -> Result<(), E> {
    if range.count == 0 {
        f(range.first, range.last)?;
    } else {
        let start = range.segments as usize;
        let end = start + range.count as usize;
        if let Some(row) = segments.get(start..end) {
            for &(first, last) in row {
                f(first, last)?;
            }
        }
    }
    Ok(())
}

#[inline(always)]
fn for_each_interval(range: &LiveRange, segments: &Segments, mut f: impl FnMut(u32, u32)) {
    if range.count == 0 {
        f(range.first, range.last);
    } else {
        let start = range.segments as usize;
        let end = start + range.count as usize;
        if let Some(row) = segments.get(start..end) {
            for &(first, last) in row {
                f(first, last);
            }
        }
    }
}

#[inline(always)]
fn alias_of<'tmp>(
    tmps: IndexSpace<'tmp>,
    aliases: Option<DenseSlice<'tmp, '_, u32>>,
    id: ValidIdx<'tmp>,
) -> ValidIdx<'tmp> {
    match aliases {
        Some(a) => tmps.get(a[id]).unwrap_or(id),
        None => id,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum RegisterPressure {
    Fits,
    AcrossCalls,
    Saturated,
}

#[inline(always)]
fn is_simd_kind(kind: TypeKind, vector_address: bool) -> bool {
    kind == TypeKind::F32 || kind == TypeKind::F64 || (kind == TypeKind::V128 && !vector_address)
}

fn register_pressure<'tmp>(
    tmps: IndexSpace<'tmp>,
    temps: DenseSlice<'tmp, '_, Temp>,
    (ranges, segments): (&[LiveRange], &Segments),
    calls: &[u32],
    slots: u32,
    preserved: i32,
    bank: Bank,
) -> Result<RegisterPressure, BadAlloc> {
    if segments.is_empty() || ranges.len() <= preserved as u32 as usize {
        return Ok(RegisterPressure::Fits);
    }
    let simd = bank == Bank::Simd;
    let belongs = |range: &LiveRange| {
        if range.first == kNoId {
            return false;
        }
        let Some(id) = tmps.get(range.id) else {
            return false;
        };
        let ty = temps[id].r#type;
        if simd {
            is_simd_kind(ty.kind(), range.vector_address)
        } else {
            ty.is_pointer() || (ty.is_integer() && integer_bits(ty.kind()) <= 64)
        }
    };
    if simd && ranges.iter().filter(|range| belongs(range)).count() as i32 <= preserved {
        return Ok(RegisterPressure::Fits);
    }
    let change_len = slots.wrapping_add(1) as usize;
    let mut change = Vec::new();
    vector::resize(&mut change, change_len, 0i32)?;
    IndexSpace::with(
        change_len,
        |slot_space| -> Result<RegisterPressure, BadAlloc> {
            let mut change_d = slot_space.slice_mut(&mut change);
            for range in ranges {
                if !belongs(range) {
                    continue;
                }
                for_each_interval(range, segments, |first, last| {
                    if let (Some(f), Some(l)) = (slot_space.get(first), slot_space.get(last)) {
                        change_d[f] += 1;
                        change_d[l] -= 1;
                    }
                });
            }
            let mut remaining_calls = calls;
            let mut next_call = remaining_calls.first().copied().unwrap_or(u32::MAX);
            let mut live = 0;
            let mut across_calls = false;
            let capacity = preserved + if simd { 22 } else { 11 };
            for (slot, &delta) in change_d.as_slice().iter().take(slots as usize).enumerate() {
                let slot = slot as u32;
                live += delta;
                if live > capacity {
                    return Ok(RegisterPressure::Saturated);
                }
                if slot == next_call {
                    if live > preserved {
                        if !simd {
                            return Ok(RegisterPressure::AcrossCalls);
                        }
                        across_calls = true;
                    }
                    if let Some((_, rest)) = remaining_calls.split_first() {
                        remaining_calls = rest;
                    }
                    next_call = remaining_calls.first().copied().unwrap_or(u32::MAX);
                }
            }
            Ok(if across_calls {
                RegisterPressure::AcrossCalls
            } else {
                RegisterPressure::Fits
            })
        },
    )
}

fn length_factor(slots: u32) -> f64 {
    const reference_length: f64 = 1024.0;
    (reference_length / f64::from(slots.max(1))).sqrt()
}

fn simd_spill_priority(is_simd: bool, range: &LiveRange, segments: &Segments, weight: u64) -> f64 {
    if range.first == kNoId || !is_simd {
        return weight as f64;
    }
    let mut slots = 0u32;
    for_each_interval(range, segments, |first, last| {
        slots = slots.wrapping_add(last.wrapping_sub(first));
    });
    weight as f64 * length_factor(slots)
}

fn raise_crowded_short_ranges<'rng, 'tmp>(
    body: &FunctionBody,
    aliases: Option<DenseSlice<'tmp, '_, u32>>,
    (tmps, temps): (IndexSpace<'tmp>, DenseSlice<'tmp, '_, Temp>),
    (ranges, segments): (DenseSlice<'rng, '_, LiveRange>, &Segments),
    (calls, slots): (&[u32], u32),
    (assignable, preserved): (i32, i32),
    (order, priority): (&[ValidIdx<'rng>], &mut DenseSliceMut<'rng, '_, f64>),
) -> Result<bool, BadAlloc> {
    const short_length: u32 = 16;
    let mut partner_buf = Vec::new();
    vector::resize(&mut partner_buf, tmps.len(), 0u8)?;
    let mut partner = tmps.slice_mut(&mut partner_buf);
    let instructions = InstructionWindow::new(body);
    for &b in &body.layout {
        let Some(blk) = body.blocks.get(b as usize) else {
            continue;
        };
        let mut i = blk.first;
        while let Some(inst) = instructions.link(i) {
            if (inst.op == Opcode::Copy || inst.op == Opcode::Convert)
                && inst.ops[0].is(ValueKind::Temp)
                && let Some(res) = tmps.next_link(inst.result)
            {
                partner[alias_of(tmps, aliases, res)] = 1;
                if let Some(op0) = tmps.get(inst.ops[0].index) {
                    partner[alias_of(tmps, aliases, op0)] = 1;
                }
            }
            i = inst.next;
        }
    }
    let partner = partner.into_shared();
    let mut held = PressureTree::default();
    let mut crossing = PressureTree::default();
    let mut raised = false;
    {
        let mut base = Vec::new();
        vector::resize(&mut base, slots.wrapping_add(1) as usize, 0)?;
        held.build(&base)?;
    }
    {
        let mut base = Vec::new();
        vector::resize(&mut base, slots.wrapping_add(1) as usize, 0)?;
        crossing.build(&base)?;
    }
    for &index in order {
        let range = &ranges[index];
        if range.first == kNoId {
            continue;
        }
        let Some(id) = tmps.get(range.id) else {
            continue;
        };
        let ty = temps[id].r#type;
        if !(ty.is_pointer() || (ty.is_integer() && integer_bits(ty.kind()) <= 64)) {
            continue;
        }
        let mut length = 0u32;
        let (mut most, mut most_crossing) = (0, 0);
        let mut across = false;
        for_each_interval(range, segments, |first, last| {
            length = length.wrapping_add(last.wrapping_sub(first));
            most = most.max(held.max(first, last));
            let call = calls.partition_point(|&call| call < first);
            across |= calls.get(call).is_some_and(|&c| c < last);
        });
        if across {
            for_each_interval(range, segments, |first, last| {
                most_crossing = most_crossing.max(crossing.max(first, last));
            });
        }
        if most < assignable && (!across || most_crossing < preserved) {
            for_each_interval(range, segments, |first, last| {
                held.add(first, last, 1, 0);
                if across {
                    crossing.add(first, last, 1, 0);
                }
            });
        } else if length <= short_length && range.affinity == kNoId && partner[id] == 0 {
            priority[index] *= length_factor(length);
            raised = true;
        }
    }
    Ok(raised)
}

fn prioritize_call_webs<'rng, 'tmp>(
    rngs: IndexSpace<'rng>,
    tmps: IndexSpace<'tmp>,
    temps: DenseSlice<'tmp, '_, Temp>,
    (ranges, segments): (DenseSlice<'rng, '_, LiveRange>, &Segments),
    calls: &[u32],
    webs: &mut PhiWebs,
    (priority, order): (Option<DenseSlice<'rng, '_, f64>>, &mut [ValidIdx<'rng>]),
) -> Result<(), BadAlloc> {
    let mut constrained_buf = Vec::new();
    vector::resize(&mut constrained_buf, rngs.len(), 0u8)?;
    let mut constrained = rngs.slice_mut(&mut constrained_buf);
    for &index in order.iter() {
        let range = &ranges[index];
        if range.affinity == kNoId {
            continue;
        }
        let Some(id) = tmps.get(range.id) else {
            continue;
        };
        let ty = temps[id].r#type;
        if !(ty.kind() == TypeKind::F32
            || ty.kind() == TypeKind::F64
            || ty.is_pointer()
            || (ty.is_integer() && integer_bits(ty.kind()) <= 64))
        {
            continue;
        }
        let mut is_constrained = false;
        for_each_interval(range, segments, |first, last| {
            let call = calls.partition_point(|&call| call < first);
            is_constrained |= calls.get(call).is_some_and(|&c| c < last);
        });
        if is_constrained {
            constrained[index] = 1;
        }
    }
    let constrained = constrained.into_shared();
    let Some(priority) = priority.filter(|p| !p.is_empty()) else {
        stable_partition(order, |&index| constrained[index] != 0);
        return Ok(());
    };
    let mut heaviest_buf = Vec::new();
    vector::resize(&mut heaviest_buf, tmps.len(), 0.0f64)?;
    let mut heaviest = tmps.slice_mut(&mut heaviest_buf);
    let mut key_buf = Vec::new();
    vector::assign_copy(&mut key_buf, priority.as_slice())?;
    let mut key = rngs.slice_mut(&mut key_buf);
    for &index in order.iter() {
        let range = &ranges[index];
        if range.affinity != kNoId
            && constrained[index] == 0
            && let Some(root) = tmps.get(webs.root(range.id))
        {
            let web = &mut heaviest[root];
            *web = web.max(priority[index]);
        }
    }
    let heaviest = heaviest.into_shared();
    for &index in order.iter() {
        if constrained[index] != 0
            && let Some(root) = tmps.get(webs.root(ranges[index].id))
        {
            key[index] = key[index].max(heaviest[root]);
        }
    }
    let key = key.into_shared();
    stable_sort(order, |&a, &b| {
        let (left, right) = (key[a], key[b]);
        if left != right {
            left > right
        } else {
            constrained[a] > constrained[b]
        }
    });
    Ok(())
}

fn find_loop_carried_phis<'tmp>(
    body: &FunctionBody,
    cfg: &Cfg,
    tmps: IndexSpace<'tmp>,
    aliases: Option<DenseSlice<'tmp, '_, u32>>,
) -> Result<(Vec<u8>, u32), BadAlloc> {
    let mut carried = Vec::new();
    let mut phis = 0u32;
    if cfg.rpo_index.is_empty() {
        return Ok((carried, phis));
    }
    IndexSpace::with2(
        body.blocks.len(),
        body.instructions.len(),
        |blks, insts| -> Result<(), BadAlloc> {
            let blocks = blks.slice(&body.blocks);
            let instructions = insts.slice(&body.instructions);
            let rpo_index = blks.slice(&cfg.rpo_index);
            for &b_raw in &body.layout {
                let Some(b) = blks.get(b_raw) else {
                    continue;
                };
                let rpo = rpo_index[b];
                if rpo == kNoId {
                    continue;
                }
                let mut here = 0u32;
                let mut cur = insts.next_link(blocks[b].first);
                while let Some(idx) = cur {
                    let phi = &instructions[idx];
                    if phi.op != Opcode::Phi {
                        break;
                    }
                    cur = insts.next_link(phi.next);
                    if phi.r#type.kind() != TypeKind::F32 && phi.r#type.kind() != TypeKind::F64 {
                        continue;
                    }
                    let start = phi.extra_first as usize;
                    let end = start + phi.extra_count as usize;
                    if let Some(ops) = body.operands.get(start..end) {
                        for pair in ops.as_chunks::<2>().0 {
                            let pred = pair[0].index;
                            let incoming = pair[1];
                            let Some(pred_idx) = blks.get(pred) else {
                                continue;
                            };
                            let from = rpo_index[pred_idx];
                            if !incoming.is(ValueKind::Temp) || from == kNoId || from < rpo {
                                continue;
                            }
                            if carried.len() != tmps.len() {
                                vector::assign(&mut carried, tmps.len(), 0u8)?;
                            }
                            let mut carried_d = tmps.slice_mut(&mut carried);
                            if let Some(res) = tmps.get(phi.result) {
                                here = here.wrapping_add(u32::from(carried_d[res] == 0));
                                carried_d[res] = 1;
                            }
                            if let Some(inc) = tmps.get(incoming.index) {
                                carried_d[alias_of(tmps, aliases, inc)] = 1;
                            }
                        }
                    }
                }
                phis = phis.max(here);
            }
            Ok(())
        },
    )?;
    Ok((carried, phis))
}

fn partition_loop_webs<'rng, 'tmp>(
    tmps: IndexSpace<'tmp>,
    ranges: DenseSlice<'rng, '_, LiveRange>,
    carried: DenseSlice<'tmp, '_, u8>,
    phis: u32,
    weight: &[u64],
    order: &mut [ValidIdx<'rng>],
) {
    let mut top = 0;
    let crowded = !weight.is_empty() && phis > 30;
    if crowded {
        let weight_d = tmps.slice(weight);
        for range in ranges.iter() {
            if range.first != kNoId
                && let Some(id) = tmps.get(range.id)
                && carried[id] != 0
            {
                top = top.max(weight_d[id]);
            }
        }
        stable_partition(order, |&i| {
            tmps.get(ranges[i].id)
                .is_some_and(|id| carried[id] != 0 || weight_d[id] > top)
        });
    } else {
        stable_partition(order, |&i| {
            tmps.get(ranges[i].id).is_some_and(|id| carried[id] != 0)
        });
    }
}

fn guarded_call(body: &FunctionBody, cfg: &Cfg, site: BlockId) -> Result<bool, BadAlloc> {
    let Some(&entry) = body.layout.first() else {
        return Ok(false);
    };
    if cfg.succ.offsets().is_empty()
        || body.layout.len() < 3
        || body.layout.len() > 96
        || site == entry
    {
        return Ok(false);
    }
    IndexSpace::with(body.blocks.len(), |blks| -> Result<bool, BadAlloc> {
        let succ = cfg.succ.bind(blks, blks);
        let blocks = blks.slice(&body.blocks);
        let instructions = InstructionWindow::new(body);
        let (Some(site_idx), Some(entry_idx)) = (blks.get(site), blks.get(entry)) else {
            return Ok(false);
        };
        let mut seen_buf = Vec::new();
        vector::resize(&mut seen_buf, blks.len(), 0u8)?;
        let mut seen = blks.slice_mut(&mut seen_buf);
        let mut pending: Vec<ValidIdx<'_>> = Vec::new();
        vector::insert_copy(&mut pending, succ.row(site_idx))?;
        while let Some(b) = pending.pop() {
            if b == site_idx {
                return Ok(false);
            }
            if seen[b] == 0 {
                seen[b] = 1;
                vector::insert_copy(&mut pending, succ.row(b))?;
            }
        }
        seen.fill(0);
        seen[site_idx] = 1;
        vector::push(&mut pending, entry_idx)?;
        while let Some(b) = pending.pop() {
            if seen[b] != 0 {
                continue;
            }
            seen[b] = 1;
            if instructions
                .link(blocks[b].last)
                .is_some_and(|inst| inst.op == Opcode::Return)
            {
                return Ok(true);
            }
            vector::insert_copy(&mut pending, succ.row(b))?;
        }
        Ok(false)
    })
}

fn live_into(range: &LiveRange, segments: &Segments, positions: &[u32]) -> bool {
    let mut live = false;
    if !positions.is_empty() {
        for_each_interval(range, segments, |a, b| {
            let it = positions.partition_point(|&pos| pos < a);
            live |= positions.get(it).is_some_and(|&p| p <= b);
        });
    }
    live
}

fn block_positions(
    body: &FunctionBody,
    first: &mut Vec<u32>,
    last: &mut Vec<u32>,
) -> Result<(), BadAlloc> {
    vector::assign(first, body.blocks.len(), 0)?;
    vector::assign(last, body.blocks.len(), 0)?;
    let Some(&entry_raw) = body.layout.first() else {
        return Ok(());
    };
    IndexSpace::with(body.blocks.len(), |blks| {
        let blocks = blks.slice(&body.blocks);
        let instructions = InstructionWindow::new(body);
        let mut first_d = blks.slice_mut(first.as_mut_slice());
        let mut last_d = blks.slice_mut(last.as_mut_slice());
        let mut at = 2u32;
        for &b_raw in &body.layout {
            let Some(b) = blks.get(b_raw) else {
                continue;
            };
            first_d[b] = if b_raw == entry_raw { 0 } else { at };
            let mut i = blocks[b].first;
            while let Some(inst) = instructions.link(i) {
                at = at.wrapping_add(2);
                i = inst.next;
            }
            last_d[b] = at.wrapping_add(1);
            at = at.wrapping_add(2);
        }
    });
    Ok(())
}

#[cold]
#[inline(never)]
fn frameless_spans(body: &FunctionBody, cfg: &Cfg) -> Result<Vec<u32>, BadAlloc> {
    let mut spans = Vec::new();
    let n = body.layout.len() as u32 as usize;
    if n < 2 || cfg.succ.offsets().is_empty() {
        return Ok(spans);
    }
    let mut index = Vec::new();
    vector::resize(&mut index, body.blocks.len(), kNoId)?;
    let mut first = Vec::new();
    vector::resize(&mut first, n, 0)?;
    let mut last = Vec::new();
    vector::resize(&mut last, n, 0)?;
    let mut graph = ShrinkGraph::default();
    IndexSpace::with3(
        body.blocks.len(),
        n,
        body.instructions.len(),
        |blks, layout_sp, insts| -> Result<(), BadAlloc> {
            let blocks_d = blks.slice(&body.blocks);
            let insts_d = insts.slice(&body.instructions);
            let succ_d = cfg.succ.bind(blks, blks);
            let mut index_d = blks.slice_mut(&mut index);
            for (k, &b_raw) in layout_sp.iter().zip(&body.layout) {
                if let Some(b) = blks.get(b_raw) {
                    index_d[b] = k.raw();
                }
            }
            let index_d = index_d.into_shared();
            vector::resize_default(&mut graph.succs, n)?;
            vector::assign(&mut graph.needs, n, 0)?;
            vector::assign(&mut graph.tabled, n, 0)?;
            vector::assign(&mut graph.returns, n, 0)?;
            vector::assign(&mut graph.short_return, n, 0)?;
            vector::assign(&mut graph.counts, n, 0)?;
            let mut first_d = layout_sp.slice_mut(&mut first);
            let mut last_d = layout_sp.slice_mut(&mut last);
            let mut succs_d = layout_sp.slice_mut(&mut graph.succs);
            let mut needs_d = layout_sp.slice_mut(&mut graph.needs);
            let mut tabled_d = layout_sp.slice_mut(&mut graph.tabled);
            let mut returns_d = layout_sp.slice_mut(&mut graph.returns);
            let mut short_return_d = layout_sp.slice_mut(&mut graph.short_return);
            let mut counts_d = layout_sp.slice_mut(&mut graph.counts);
            let mut at = 2u32;
            for (k, &b_raw) in layout_sp.iter().zip(&body.layout) {
                let Some(b) = blks.get(b_raw) else {
                    continue;
                };
                first_d[k] = if k.raw() == 0 { 0 } else { at };
                let mut i = blocks_d[b].first;
                while let Some(iid) = insts.next_link(i) {
                    let inst = &insts_d[iid];
                    let mut needs = inst.op == Opcode::Call
                        || inst.r#type.is_float()
                        || inst.r#type.is_vector();
                    let Ok(()) =
                        for_each_operand_const::<std::convert::Infallible>(body, inst, |v| {
                            needs |= v.is(ValueKind::Slot)
                                || v.is(ValueKind::Symbol)
                                || v.is(ValueKind::Float);
                            Ok(())
                        });
                    needs_d[k] |= u8::from(needs);
                    tabled_d[k] |= u8::from(inst.op == Opcode::Switch);
                    returns_d[k] = u8::from(inst.op == Opcode::Return);
                    counts_d[k] = counts_d[k].wrapping_add(1);
                    i = inst.next;
                    at = at.wrapping_add(2);
                }
                last_d[k] = at.wrapping_add(1);
                at = at.wrapping_add(2);
                let row = &mut succs_d[k];
                for &t in succ_d.row(b) {
                    vector::push(row, index_d[t])?;
                }
                short_return_d[k] =
                    u8::from(needs_d[k] == 0 && returns_d[k] != 0 && counts_d[k] <= 4);
            }
            Ok(())
        },
    )?;
    let mut framed = Vec::new();
    framed_blocks(&graph, &mut framed)?;
    let mut region = ShrinkRegion::default();
    if framed.first().copied().unwrap_or(0) != 0
        || !shrink_region(&graph, &framed, ShrinkPlan::Minimal, 0, 0, &mut region)?
    {
        return Ok(spans);
    }
    for ((&reg, &cop), (&f, &l)) in region
        .region
        .iter()
        .zip(&region.copied)
        .zip(first.iter().zip(&last))
    {
        if reg != 0 || cop != 0 {
            vector::push(&mut spans, f)?;
            vector::push(&mut spans, l)?;
        }
    }
    Ok(spans)
}

fn live_within(range: &LiveRange, segments: &Segments, spans: &[u32]) -> bool {
    let mut live = false;
    if !spans.is_empty() {
        debug_assert_eq!(spans.len() % 2, 0);
        for_each_interval(range, segments, |a, b| {
            if !live {
                for span in spans.as_chunks::<2>().0 {
                    if a <= span[1] && span[0] <= b {
                        live = true;
                        break;
                    }
                }
            }
        });
    }
    live
}

fn incoming_registers(
    program: &Program,
    signature: &Signature,
    body: &FunctionBody,
    words: &Words,
    darwin: bool,
    free_x8: &mut bool,
) -> Result<Vec<u32>, Error> {
    let count = body.parameter_count as usize;
    let mut incoming = Vec::new();
    vector::resize(&mut incoming, count, kNoId)?;
    let mut args = Arguments::new(darwin);
    let first_param = signature.first_parameter as usize;
    if let Some(params) = program
        .parameters
        .as_vec()
        .get(first_param..first_param + count)
    {
        for (id, param) in params.iter().enumerate() {
            if param.metadata.pass == PPM_INDIRECT_RESULT {
                // Its address may stay where it arrives, and nothing else
                // goes there.
                if std::mem::replace(free_x8, false) {
                    incoming[id] = 8;
                }
                continue;
            }
            let arg = args.next(param.r#type, param.metadata.shape, false)?;
            if (arg.bank == Bank::General && !memory_value(param.r#type))
                || (arg.bank == Bank::Simd
                    && (param.r#type.kind() == TypeKind::V128 || !memory_value(param.r#type)))
            {
                incoming[id] = arg.first;
            } else if arg.bank == Bank::General
                && let Some(halves) = words.received(id as u32)
            {
                vector::resize(&mut incoming, body.temps.len(), kNoId)?;
                for (word, reg) in halves.into_iter().zip(arg.first..) {
                    if word != kNoId {
                        incoming[word as usize] = reg;
                    }
                }
            }
        }
    }
    Ok(incoming)
}

fn reused_slot_tail(body: &FunctionBody, slots: &[u32], object_words: &[u8], base: u32) -> u32 {
    let mut frame = base;
    for ((&slot, &word), slot_info) in slots.iter().zip(object_words).zip(&body.slots) {
        if word == 0 && slot != kNoId {
            let ty = slot_info.r#type;
            let bytes = storage_bytes(ty).wrapping_add(7) & !7;
            let align = data_alignment(ty);
            frame = frame.max(
                (u64::from(slot)
                    .wrapping_add(bytes)
                    .wrapping_add(u64::from(align.saturating_sub(16)))) as u32,
            );
        }
    }
    frame
}

fn sort_order_by_priority<'rng>(order: &mut [ValidIdx<'rng>], priority: DenseSlice<'rng, '_, f64>) {
    stable_sort(order, |&a, &b| priority[a] > priority[b]);
}

// Groups join non-overlapping phi transfers, forward ones first.
#[derive(Default)]
struct PhiGroups<'tmp, 'rng> {
    split_: Vec<u8>,
    crosses_: Vec<u8>,
    members_: Vec<ValidIdx<'rng>>,
    first_: Vec<u32>,
    root_: Vec<OptIdx<'tmp>>,
}

// A group's root owns the sorted intervals of all its members.
struct Spans<'sp, 'tmp, 'rng, 'a> {
    list: MonotonicVec<'sp, 'a, Vec<(u32, u32)>>,
    index: DenseSliceMut<'tmp, 'a, OptIdx<'sp>>,
    range_of: DenseSlice<'tmp, 'a, OptIdx<'rng>>,
    segments: &'a Segments,
    ranges: DenseSlice<'rng, 'a, LiveRange>,
}

impl<'sp, 'tmp, 'rng> Spans<'sp, 'tmp, 'rng, '_> {
    fn get(&mut self, t: ValidIdx<'tmp>) -> Result<ValidIdx<'sp>, BadAlloc> {
        if let Some(idx) = self.index[t].get() {
            return Ok(idx);
        }
        let idx = self.list.push(Vec::new())?;
        self.index[t] = idx.opt();
        let list = &mut self.list[idx];
        if let Some(range_idx) = self.range_of[t].get() {
            each_interval(&self.ranges[range_idx], self.segments, |a, b| {
                vector::push(list, (a, b))
            })?;
        }
        sort(list, |a, b| a < b);
        Ok(idx)
    }

    fn overlap(&mut self, a: ValidIdx<'tmp>, b: ValidIdx<'tmp>) -> Result<bool, BadAlloc> {
        let x = self.get(a)?;
        let y = self.get(b)?;
        Ok(PhiGroups::overlap(&self.list[x], &self.list[y]))
    }
}

struct RegisterBank<'a> {
    hints_: PressureTree,
    tree_: PressureTree,
    hinted_: bool,
    initialized_: bool,
    hint_from_: [u32; 32],
    hint_to_: [u32; 32],
    busy_: u32,
    until_: [u32; 32],
    caller_: u32,
    slots_: u32,
    queried_: *const LiveRange,
    segments_: &'a Segments,
}

struct GroupRegisters<'tmp, 'rng, 'a> {
    within_: Vec<u8>,
    rare_: Vec<u8>,
    assigned_: Vec<u8>,
    simd_regs_: Vec<u32>,
    regs_: Vec<u32>,
    groups_: PhiGroups<'tmp, 'rng>,
    ranges_: DenseSlice<'rng, 'a, LiveRange>,
}

struct ActiveGroups<'tmp, 'rng, 'a> {
    root: DenseSlice<'tmp, 'a, OptIdx<'tmp>>,
    crosses: DenseSlice<'tmp, 'a, u8>,
    split: Option<DenseSlice<'tmp, 'a, u8>>,
    first_start: DenseSlice<'tmp, 'a, u32>,
    first_end: DenseSlice<'tmp, 'a, u32>,
    members: &'a [ValidIdx<'rng>],
    regs: DenseSliceMut<'tmp, 'a, u32>,
    assigned: DenseSliceMut<'rng, 'a, u8>,
    ranges: DenseSlice<'rng, 'a, LiveRange>,
    simd_regs: &'a mut Vec<u32>,
    rare: &'a mut Vec<u8>,
    within: &'a mut Vec<u8>,
}

impl<'tmp, 'rng, 'a> GroupRegisters<'tmp, 'rng, 'a> {
    fn new(
        body: &FunctionBody,
        (tmps, rngs): (IndexSpace<'tmp>, IndexSpace<'rng>),
        temps: DenseSlice<'tmp, '_, Temp>,
        aliases: Option<DenseSlice<'tmp, '_, u32>>,
        (ranges, segments): (DenseSlice<'rng, 'a, LiveRange>, &Segments),
        copies: &[PhiCopy],
        calls: &[u32],
    ) -> Result<Self, BadAlloc> {
        let mut this = Self {
            ranges_: ranges,
            groups_: PhiGroups::new(
                body,
                (tmps, rngs),
                temps,
                aliases,
                (ranges, segments),
                copies,
                calls,
            )?,
            regs_: Vec::new(),
            assigned_: Vec::new(),
            simd_regs_: Vec::new(),
            rare_: Vec::new(),
            within_: Vec::new(),
        };
        let empty = this.groups_.empty();
        vector::resize(&mut this.regs_, if empty { 0 } else { tmps.len() }, kNoId)?;
        vector::resize(&mut this.assigned_, if empty { 0 } else { rngs.len() }, 0)?;
        Ok(this)
    }

    fn bind<'b>(
        &'b mut self,
        tmps: IndexSpace<'tmp>,
        rngs: IndexSpace<'rng>,
    ) -> Option<ActiveGroups<'tmp, 'rng, 'b>> {
        if self.groups_.empty() {
            return None;
        }
        let (_, first_tail) = self.groups_.first_.split_first()?;
        Some(ActiveGroups {
            root: tmps.slice(&self.groups_.root_),
            crosses: tmps.slice(&self.groups_.crosses_),
            split: (!self.groups_.split_.is_empty()).then(|| tmps.slice(&self.groups_.split_)),
            first_start: tmps.slice(&self.groups_.first_),
            first_end: tmps.slice(first_tail),
            members: &self.groups_.members_,
            regs: tmps.slice_mut(&mut self.regs_),
            assigned: rngs.slice_mut(&mut self.assigned_),
            ranges: self.ranges_,
            simd_regs: &mut self.simd_regs_,
            rare: &mut self.rare_,
            within: &mut self.within_,
        })
    }
}

struct RangeAllocator<'tmp, 'rng, 'a, 'seg> {
    tmps: IndexSpace<'tmp>,
    body: &'a FunctionBody,
    cfg: &'a Cfg,
    segments: &'a Segments,
    calls: &'a [u32],
    costs: CallCosts<'a>,
    facts: &'a RangeFacts,
    webs: &'a mut PhiWebs,
    incoming: &'a [u32],
    outgoing: Option<DenseSlice<'tmp, 'a, CallRegisters>>,
    weight: Option<DenseSlice<'tmp, 'a, u64>>,
    active: Option<ActiveGroups<'tmp, 'rng, 'a>>,
    cold_calls: bool,
    cold_budget: u64,
    call_layouts: &'a mut [CallLayout],
    frame: &'a mut u32,
    rebuilt: &'a mut Vec<u32>,
    result_slot: u32,
    simd_call_spills: &'a mut Vec<u32>,
    simd_call_quads: &'a mut u32,
    argument_spills: &'a mut Vec<u32>,
    general: &'a mut RegisterBank<'seg>,
    general_available: u32,
    /// The registers that no value has at an assembly statement. Its operands
    /// are staged in them.
    assembly_operands: u64,
    preserved_general: u32,
    registers: DenseSliceMut<'tmp, 'a, u32>,
    web_regs: Option<DenseSliceMut<'tmp, 'a, u32>>,
    free_x8: bool,
    /// Whether x8 may hold the address of a result up to the call.
    keeps_x8: bool,
    free_x17: bool,
    free_x18: bool,
    saved: &'a mut u32,
    frameless_known: bool,
    frameless_blocks: &'a mut Vec<u32>,
    simd: &'a mut RegisterBank<'seg>,
    simd_available: u32,
    preserved_simd: u32,
    vectors: DenseSliceMut<'tmp, 'a, u32>,
    simd_web_regs: &'a mut Vec<u32>,
    high_caller_simd: u32,
    saved_fp: &'a mut u32,
}
struct CallConstraints {
    at_call: bool,
    across_call: bool,
    arguments: u32,
    kept: u32,
    /// The registers that no assembly statement needs.
    available: u32,
}

impl<'tmp, 'rng> RangeAllocator<'tmp, 'rng, '_, '_> {
    fn assign_ranges(
        &mut self,
        rngs: IndexSpace<'rng>,
        ranges_d: DenseSlice<'rng, '_, LiveRange>,
        order_d: Option<DenseSlice<'rng, '_, ValidIdx<'rng>>>,
        deferred: &mut crate::compat::indexed::BoundedVec<'rng, '_>,
        (temps, uses): (DenseSlice<'tmp, '_, Temp>, DenseSlice<'tmp, '_, u32>),
        initial_kept: u32,
    ) -> Result<(), Error> {
        let tmps = self.tmps;
        let mut primary = rngs.iter();
        let mut deferred_pos = 0usize;
        loop {
            let (second, index) = if let Some(idx) = primary.next() {
                (
                    false,
                    match order_d {
                        Some(o) => o[idx],
                        None => idx,
                    },
                )
            } else if let Some(&idx) = deferred.as_slice().get(deferred_pos) {
                deferred_pos += 1;
                (true, idx)
            } else {
                break;
            };
            let range = &ranges_d[index];
            if range.first == kNoId {
                continue;
            }
            if !second && let Some(active) = self.active.as_mut() {
                active.start(index);
            }
            let (mut at_call, mut across_call) = (false, false);
            let mut kept = initial_kept;
            if !self.calls.is_empty() {
                for_each_interval(range, self.segments, |a, b| {
                    let call = self.calls.partition_point(|&call| call < a);
                    if let Some(&first_call) = self.calls.get(call)
                        && first_call <= b
                    {
                        at_call = true;
                        across_call |= first_call < b;
                        if kept != 0
                            && let (Some(c_tail), Some(l_tail)) =
                                (self.calls.get(call..), self.call_layouts.get(call..))
                        {
                            for (&c, layout) in c_tail.iter().zip(l_tail) {
                                if c > b {
                                    break;
                                }
                                kept &= layout.preserved_callers;
                                if kept == 0 {
                                    break;
                                }
                            }
                        }
                    }
                });
            }
            let mut at_assembly = false;
            let assemblies = &self.facts.assemblies;
            if !assemblies.is_empty() {
                for_each_interval(range, self.segments, |a, b| {
                    let next = assemblies.partition_point(|&at| at < a);
                    at_assembly |= assemblies.get(next).is_some_and(|&at| at <= b);
                });
            }
            let kept_free = if at_assembly {
                !self.assembly_operands
            } else {
                u64::MAX
            };
            let (general_free, simd_free) = (kept_free as u32, (kept_free >> 32) as u32);
            let Some(id) = tmps.get(range.id) else {
                continue;
            };
            if self
                .rebuilt
                .get(id.usize())
                .is_some_and(|&def| def != kNoId)
            {
                continue;
            }
            let ty = temps[id].r#type;
            if across_call
                && ty.is_pointer()
                && rematerialize_frame_address(
                    self.body,
                    tmps,
                    uses,
                    self.result_slot,
                    self.rebuilt,
                    temps,
                    id,
                )?
            {
                continue;
            }
            let mut arguments = if at_call {
                match self.outgoing {
                    Some(outgoing_d) if !across_call => outgoing_d[id].registers(self.keeps_x8),
                    _ => 0,
                }
            } else {
                0xff
            };
            if range.first == 0 {
                arguments = match self.incoming.get(id.usize()) {
                    // A call may use x8 for its own result.
                    Some(&8) => u32::from(!at_call) << 8,
                    Some(&reg) if reg != kNoId => arguments & (1u32 << reg),
                    _ => 0,
                };
            }
            if ty.is_float() && !memory_value(ty) && !second {
                if !self.assign_float(range, id, (arguments, simd_free), across_call)? {
                    deferred.push(index)?;
                }
                continue;
            }
            if second && (range.first == 0 || at_call) {
                arguments = 0;
            }
            if memory_value(ty) {
                if ty.kind() == TypeKind::V128 && !range.vector_address {
                    let preferred = match tmps.next_link(range.affinity) {
                        Some(aff) => self.vectors[aff],
                        None => kNoId,
                    };
                    let mut reg = kNoId;
                    if !across_call {
                        reg = self.simd.assign(
                            range,
                            ((arguments & self.simd_available) | self.high_caller_simd) & simd_free,
                            preferred,
                            kNoId,
                            0,
                        )?;
                        if reg == kNoId {
                            reg = self.simd.assign(
                                range,
                                self.preserved_simd,
                                preferred,
                                kNoId,
                                0,
                            )?;
                            if reg != kNoId {
                                *self.saved_fp |= 1u32 << reg;
                            }
                        }
                    } else if self.cold_calls
                        && !live_into(range, self.segments, &self.facts.landings)
                    {
                        let worthwhile = if let Some(weight_d) = self.weight {
                            self.costs.rare(range, self.segments, weight_d[id] / 2)
                        } else {
                            uses[id] >= 2 && self.costs.rare(range, self.segments, self.cold_budget)
                        };
                        if worthwhile {
                            reg = self.simd.assign(
                                range,
                                self.high_caller_simd & simd_free,
                                preferred,
                                kNoId,
                                0,
                            )?;
                            if reg != kNoId {
                                protect_simd_at_calls(
                                    self.simd_call_spills,
                                    self.simd_call_quads,
                                    self.frame,
                                    reg,
                                    true,
                                )?;
                                (self.costs).each(
                                    range,
                                    self.segments,
                                    self.call_layouts,
                                    |layout| {
                                        layout.saved_simd |= 1u32 << reg;
                                    },
                                );
                            }
                        }
                    }
                    self.vectors[id] = reg;
                }
                continue;
            }

            self.assign_general(
                range,
                id,
                second,
                CallConstraints {
                    at_call,
                    across_call,
                    arguments,
                    kept,
                    available: self.general_available & general_free,
                },
            )?;
        }
        Ok(())
    }

    fn assign_float(
        &mut self,
        range: &LiveRange,
        id: ValidIdx<'tmp>,
        (arguments, free): (u32, u32),
        across_call: bool,
    ) -> Result<bool, Error> {
        let tmps = self.tmps;
        let preferred = match tmps.next_link(range.affinity) {
            Some(aff) => self.vectors[aff],
            None => kNoId,
        };
        let mut allowed = if across_call {
            self.preserved_simd
        } else {
            ((arguments & self.simd_available) | self.high_caller_simd) & free
        };
        let root = (range.affinity != kNoId)
            .then(|| self.webs.root(range.id))
            .and_then(|r| tmps.get(r));
        let swr = if root.is_some() {
            if self.simd_web_regs.len() != tmps.len() {
                vector::assign(self.simd_web_regs, tmps.len(), kNoId)?;
            }
            Some(tmps.slice_mut(self.simd_web_regs))
        } else {
            None
        };
        let alternate = match (root, swr.as_ref()) {
            (Some(r), Some(swr)) => swr[r],
            _ => kNoId,
        };
        if !across_call && range.first != 0 {
            allowed |= *self.saved_fp
                & ((if preferred < 32 { 1u32 << preferred } else { 0 })
                    | (if alternate < 32 { 1u32 << alternate } else { 0 }));
        }

        let mut choose = |allowed| match self.active.as_mut() {
            Some(active) => {
                active.choose_simd(tmps, self.simd, range, id, allowed, (preferred, alternate))
            }
            None => self.simd.assign(range, allowed, preferred, alternate, 0),
        };
        let mut reg = choose(allowed)?;
        if reg == kNoId && !across_call {
            reg = choose(self.preserved_simd)?;
        }
        if reg == kNoId
            && across_call
            && self.cold_calls
            && !live_into(range, self.segments, &self.facts.landings)
        {
            if self.costs.rare(range, self.segments, self.cold_budget) {
                reg = self.simd.assign(
                    range,
                    self.high_caller_simd & free,
                    preferred,
                    alternate,
                    0,
                )?;
            }
            if reg != kNoId {
                protect_simd_at_calls(
                    self.simd_call_spills,
                    self.simd_call_quads,
                    self.frame,
                    reg,
                    false,
                )?;
                (self.costs).each(range, self.segments, self.call_layouts, |layout| {
                    layout.saved_simd |= 1u32 << reg;
                });
            }
        }
        if reg != kNoId {
            self.vectors[id] = reg;
            let preserved = (1u32 << reg) & kPreservedSimd;
            if let (Some(r), Some(mut swr)) = (root, swr) {
                let slot = &mut swr[r];
                if *slot == kNoId || preserved != 0 {
                    *slot = reg;
                }
            }
            *self.saved_fp |= preserved;

            return Ok(true);
        }
        Ok(false)
    }

    fn assign_general(
        &mut self,
        range: &LiveRange,
        id: ValidIdx<'tmp>,
        second: bool,
        CallConstraints {
            at_call,
            across_call,
            arguments,
            mut kept,
            available,
        }: CallConstraints,
    ) -> Result<(), Error> {
        let tmps = self.tmps;
        if range.first == 0 {
            kept &= !0xff
                | if !second
                    && let Some(&reg) = self.incoming.get(id.usize())
                    && reg < 8
                {
                    1u32 << reg
                } else {
                    0
                };
        }
        let mut caller = if across_call {
            kept
        } else {
            arguments
                | (7 << 12)
                | (if !at_call && self.free_x8 { 1 << 8 } else { 0 })
                | (if self.free_x17 { 1 << 17 } else { 0 })
                | (if self.free_x18 { 1 << 18 } else { 0 })
        };
        let mut crossed = across_call
            && self.cold_calls
            && !live_into(range, self.segments, &self.facts.landings)
            && self.costs.rare(range, self.segments, self.cold_budget);
        let mut crossing = (7 << 12)
            | (if self.free_x17 { 1 << 17 } else { 0 })
            | (if self.free_x18 { 1 << 18 } else { 0 });
        if across_call && let Some(outgoing_d) = self.outgoing {
            let allowed = u32::from(outgoing_d[id].allowed);
            if !second
                && let Some(&reg) = self.incoming.get(id.usize())
                && reg < 8
            {
                crossing |= allowed & (1u32 << reg);
            } else if range.first != 0 && (!second || allowed == 0xff) {
                crossing |= allowed & 0xff;
            }
        }
        crossing &= available;
        if crossed {
            caller |= crossing;
        }
        caller &= available;
        let mut preferred = match tmps.next_link(range.affinity) {
            Some(aff) => self.registers[aff],
            None => kNoId,
        };
        if preferred == kNoId
            && at_call
            && !across_call
            && let Some(outgoing_d) = self.outgoing
            && outgoing_d[id].registers(self.keeps_x8) != 0
        {
            preferred = u32::from(outgoing_d[id].preferred);
        }
        let root = (range.affinity != kNoId)
            .then(|| self.webs.root(range.id))
            .and_then(|r| tmps.get(r));
        let alternate = match (root, self.web_regs.as_ref()) {
            (Some(r), Some(wr)) => wr[r],
            _ => kNoId,
        };
        let parameter = range.id < self.body.parameter_count
            || (self.incoming.get(id.usize())).is_some_and(|&reg| reg != kNoId);
        let mut reg = match self.active.as_mut() {
            Some(active) => active.choose(
                tmps,
                self.general,
                (range, id),
                caller | self.preserved_general,
                (
                    |active, group| -> Result<u32, BadAlloc> {
                        let all = self.preserved_general;
                        if !self.frameless_known {
                            *self.frameless_blocks = frameless_spans(self.body, self.cfg)?;
                            self.frameless_known = true;
                        }
                        if active.member_within(
                            tmps,
                            group,
                            self.segments,
                            self.frameless_blocks,
                        )? {
                            return Ok(0);
                        }
                        Ok(
                            if self.cold_calls
                                && active.rare_calls_only(
                                    tmps,
                                    group,
                                    self.segments,
                                    self.calls,
                                    |range| {
                                        !live_into(range, self.segments, &self.facts.landings)
                                            && self.costs.rare(
                                                range,
                                                self.segments,
                                                self.cold_budget,
                                            )
                                    },
                                )?
                            {
                                all & *self.saved
                            } else {
                                all
                            },
                        )
                    },
                    preferred,
                    alternate,
                ),
                (across_call, parameter),
            )?,
            None => self.general.assign(
                range,
                caller | self.preserved_general,
                preferred,
                alternate,
                0,
            )?,
        };
        if reg == kNoId
            && across_call
            && !crossed
            && self.cold_calls
            && let Some(weight_d) = self.weight
            && !live_into(range, self.segments, &self.facts.landings)
        {
            crossed = self.costs.rare(range, self.segments, weight_d[id] / 2);
            if crossed {
                reg = match self.active.as_mut() {
                    Some(active) => active.choose(
                        tmps,
                        self.general,
                        (range, id),
                        crossing,
                        (|_, _| Ok(0), preferred, alternate),
                        (across_call, parameter),
                    )?,
                    None => self
                        .general
                        .assign(range, crossing, preferred, alternate, 0)?,
                };
            }
        }
        self.registers[id] = reg;
        if across_call && reg < 19 && kept & (1u32 << reg) == 0 {
            if self.argument_spills.len() < 19 {
                vector::resize(self.argument_spills, 19, kNoId)?;
            }
            if let Some(slot) = self.argument_spills.get_mut(reg as usize)
                && *slot == kNoId
            {
                *slot = reserve_frame(self.frame, 8, 8)?;
            }
            if crossed {
                (self.costs).each(range, self.segments, self.call_layouts, |layout| {
                    layout.saved_args |= 1u32 << reg;
                });
            }
        }
        if reg != kNoId && reg >= 19 {
            *self.saved |= 1u32 << reg;
        }
        if let Some(r) = root
            && reg != kNoId
            && let Some(wr) = self.web_regs.as_mut()
        {
            let slot = &mut wr[r];
            if *slot == kNoId || (reg >= 19 && *slot < 19) {
                *slot = reg;
            }
        }

        Ok(())
    }
}

impl Selector<'_> {
    fn can_free_x17(&self) -> bool {
        if self.named_.darwin
            || self.assembly_unavailable_ != 0
            || !self.body_.code_labels.is_empty()
            || self.dynamic_stack_
            || self.variadic_area_ != kNoId
            || self.tls_vectors_ != kNoId
        {
            return false;
        }
        let bad_type = |ty: Type| {
            ty.kind() == TypeKind::I128 || (memory_value(ty) && ty.kind() != TypeKind::V128)
        };
        if bad_type(self.signature_.result) {
            return false;
        }
        let pstart = self.signature_.first_parameter as usize;
        let pend = pstart + self.body_.parameter_count as usize;
        if let Some(params) = self.program_.parameters.as_vec().get(pstart..pend)
            && params.iter().any(|p| bad_type(p.r#type))
        {
            return false;
        }
        if self.body_.temps.iter().any(|t| bad_type(t.r#type))
            || self
                .body_
                .slots
                .iter()
                .any(|s| s.r#type.kind() == TypeKind::I128)
        {
            return false;
        }
        let is_tls = |v: Value| {
            v.is(ValueKind::Symbol)
                && self
                    .program_
                    .symbols
                    .get(v.index as usize)
                    .is_some_and(|s| s.metadata.facts.storage == GSM_THREAD_LOCAL)
        };
        for inst in &self.body_.instructions {
            if matches!(
                inst.op,
                Opcode::AtomicLoad
                    | Opcode::AtomicStore
                    | Opcode::AtomicAddFetch
                    | Opcode::AtomicExchange
                    | Opcode::AtomicCompareExchange
                    | Opcode::AtomicThreadFence
                    | Opcode::AtomicSignalFence
                    | Opcode::CopyObject
                    | Opcode::ZeroInit
                    | Opcode::Switch
                    | Opcode::Asm
                    | Opcode::StackAlloc
                    | Opcode::VaStart
                    | Opcode::VaArg
            ) {
                return false;
            }
            if inst.op == Opcode::Call {
                if inst.sub == kTailCall {
                    return false;
                }
                if let Some(cs) = self.program_.call_signature(inst) {
                    if bad_type(cs.result) {
                        return false;
                    }
                    let cstart = cs.first_parameter as usize;
                    let cend = cstart + cs.parameter_count as usize;
                    if let Some(params) = self.program_.parameters.as_vec().get(cstart..cend)
                        && params.iter().any(|p| bad_type(p.r#type))
                    {
                        return false;
                    }
                }
            }
            if bad_type(inst.r#type)
                || (is_conversion(inst.op) && convert_source_type(inst).kind() == TypeKind::I128)
                || inst.ops.iter().any(|&v| is_tls(v))
            {
                return false;
            }
            let start = inst.extra_first as usize;
            let end = start + inst.extra_count as usize;
            if let Some(extras) = self.body_.operands.get(start..end)
                && extras.iter().any(|&v| is_tls(v))
            {
                return false;
            }
        }
        true
    }

    /// Without optimization every value has a home in the frame.
    fn allocate_homes(&mut self) -> Result<(), Error> {
        self.unused_ = unused_instructions(self.body_)?;
        self.plan_slots(None)?;
        if self.dynamic_stack_ {
            let offset = self.reserve(8, 8)?;
            vector::push(&mut self.preserved_, (28, offset))?;
        }
        for (slot, temp) in self.homes_.iter_mut().zip(&self.body_.temps) {
            if self.unused_.get(temp.def as usize) == Some(&true) {
                continue;
            }
            let ty = temp.r#type;
            *slot = reserve_frame(
                &mut self.frame_,
                storage_bytes(ty).wrapping_add(7) & !7,
                8.max(data_alignment(ty)),
            )?;
        }
        Ok(())
    }

    pub(super) fn allocate(&mut self) -> Result<(), Error> {
        let count = self.body_.temps.len();
        vector::assign(&mut self.registers_, count, kNoId)?;
        vector::assign(&mut self.vectors_, count, kNoId)?;
        vector::assign(&mut self.homes_, count, kNoId)?;
        if self.level_ == 0 {
            return self.allocate_homes();
        }
        let mut calls = Vec::new();
        let mut segments = Vec::new();
        let mut cfg = Cfg::default();
        let mut webs = PhiWebs::default();
        let mut facts = RangeFacts::default();
        self.aliases_ = scalar_aliases(self.body_)?;
        self.words_.add_names(&mut self.aliases_, count)?;
        let mut ranges = live_ranges(
            (self.program_, self.body_),
            self.out_.exceptions.get(),
            (&mut self.uses_, &mut calls, &mut segments),
            &mut cfg,
            (&mut webs, &mut self.entry_regs_, &mut facts),
            (&self.aliases_, &self.words_),
            self.level_ >= 3,
        )?;
        let mut web_regs = Vec::new();
        vector::resize(&mut web_regs, if webs.empty() { 0 } else { count }, kNoId)?;
        stable_sort(&mut ranges, |a, b| a.first < b.first);
        // What is live there needs a register that is kept.
        let mut merged = Vec::new();
        let barriers = if facts.assemblies.is_empty() {
            calls.as_slice()
        } else {
            vector::assign_copy(&mut merged, &calls)?;
            vector::insert_copy(&mut merged, &facts.assemblies)?;
            sort(&mut merged, |a, b| a < b);
            merged.as_slice()
        };
        IndexSpace::with2(count, ranges.len(), |tmps, rngs| -> Result<(), Error> {
            // x9-x11, x15-x17 and v16-v17 are selector scratch.
            let keeps_x8 = !self.named_.darwin && self.out_.exceptions.get().is_none();
            let mut free_x8 = keeps_x8 && !self.result_.indirect;
            let available = !(self.assembly_unavailable_ & !self.assembly_operands_);
            let general_available = available as u32;
            let simd_available = (available >> 32) as u32;
            let preserved_simd = kPreservedSimd & simd_available;
            let preserved_general = self.callee_saved() & general_available;
            let incoming = incoming_registers(
                self.program_,
                self.signature_,
                self.body_,
                &self.words_,
                self.named_.darwin,
                &mut free_x8,
            )?;
            let slots = ((self.body_.instructions.len() + self.body_.layout.len()) as u32)
                .wrapping_mul(2)
                .wrapping_add(3);
            let temps = tmps.slice(&self.body_.temps);
            let ranges_d = rngs.slice(&ranges);
            let outgoing = {
                let aliases_raw = (!self.aliases_.is_empty()).then(|| tmps.slice(&self.aliases_));
                self.call_registers(tmps, aliases_raw)?
            };
            let mut weight = Vec::new();
            let mut better_built = Vec::new();
            let preserved_count = preserved_general.count_ones();
            let free_x17 = self.can_free_x17();
            let assignable = preserved_count
                + 11
                + u32::from(free_x8)
                + u32::from(free_x17)
                + u32::from(self.free_x18_);
            let order = {
                let aliases_raw = (!self.aliases_.is_empty()).then(|| tmps.slice(&self.aliases_));
                allocation_order(
                    (self.program_, self.body_, self.result_slot_, &mut cfg),
                    (&self.aliases_, aliases_raw, &self.words_),
                    (tmps, rngs),
                    (temps, ranges_d, &segments),
                    (barriers, &mut webs, slots),
                    (self.level_ as u32, preserved_count, assignable, &mut weight),
                    (
                        &mut self.block_weights_,
                        &mut self.rebuilt_,
                        &mut better_built,
                    ),
                )?
            };
            let (cold_calls, cold_budget) = self.cold_call_budget(&calls, &mut cfg)?;
            let mut groups = {
                let aliases_raw = (!self.aliases_.is_empty()).then(|| tmps.slice(&self.aliases_));
                GroupRegisters::new(
                    self.body_,
                    (tmps, rngs),
                    temps,
                    aliases_raw,
                    (ranges_d, &segments),
                    &facts.copies,
                    barriers,
                )?
            };
            let frameless_known = self.minimize_size_
                || self.named_.darwin
                || self.out_.exceptions.get().is_some()
                || self.dynamic_stack_
                || !self.body_.code_labels.is_empty()
                || calls.is_empty()
                || self.assembly_unavailable_ != 0;
            let mut frameless_blocks = Vec::new();
            let high_caller_simd = if self.has_fused_multiply_add_ {
                0xfff80000
            } else {
                0xfffc0000
            } & simd_available;
            let mut general = RegisterBank::new(&segments, slots, (1 << 19) - 1);
            let mut simd = RegisterBank::new(&segments, slots, !kPreservedSimd);
            let mut simd_web_regs = Vec::new();
            let mut saved_fp = 0;
            let mut saved = if self.dynamic_stack_ { 1 << 28 } else { 0 };
            let body = self.body_;
            let initial_kept =
                if self.out_.exceptions.get().is_none() && !self.leaf_registers_.is_empty() {
                    kLeafKept
                } else {
                    0
                };
            let free_x18 = self.free_x18_;
            let costs = CallCosts::new(
                if cold_calls { &calls } else { &[] },
                &self.calls_,
                &self.block_weights_,
            )?;
            let result_slot = self.result_slot_;
            let mut deferred_buf = Vec::new();
            let saves_base = self.frame_;
            {
                let uses = tmps.slice(&self.uses_);
                let order_d = (!order.is_empty()).then(|| rngs.slice(&order));
                let mut deferred = rngs.bounded_vec(&mut deferred_buf);
                let outgoing_d = (!outgoing.is_empty()).then(|| tmps.slice(&outgoing));
                let weight_d = (!weight.is_empty()).then(|| tmps.slice(&weight));
                let web_regs_d = (!web_regs.is_empty()).then(|| tmps.slice_mut(&mut web_regs));
                let vectors = tmps.slice_mut(&mut self.vectors_);
                let registers = tmps.slice_mut(&mut self.registers_);
                let active = groups.bind(tmps, rngs);

                let mut allocator = RangeAllocator {
                    tmps,
                    body,
                    cfg: &cfg,
                    segments: &segments,
                    calls: &calls,
                    costs,
                    facts: &facts,
                    webs: &mut webs,
                    incoming: &incoming,
                    outgoing: outgoing_d,
                    weight: weight_d,
                    active,
                    cold_calls,
                    cold_budget,
                    call_layouts: &mut self.calls_,
                    frame: &mut self.frame_,
                    rebuilt: &mut self.rebuilt_,
                    result_slot,
                    simd_call_spills: &mut self.simd_call_spills_,
                    simd_call_quads: &mut self.simd_call_quads_,
                    argument_spills: &mut self.argument_spills_,
                    general: &mut general,
                    general_available,
                    assembly_operands: self.assembly_operands_,
                    preserved_general,
                    registers,
                    web_regs: web_regs_d,
                    free_x8,
                    keeps_x8,
                    free_x17,
                    free_x18,
                    saved: &mut saved,
                    frameless_known,
                    frameless_blocks: &mut frameless_blocks,
                    simd: &mut simd,
                    simd_available,
                    preserved_simd,
                    vectors,
                    simd_web_regs: &mut simd_web_regs,
                    high_caller_simd,
                    saved_fp: &mut saved_fp,
                };
                allocator.assign_ranges(
                    rngs,
                    ranges_d,
                    order_d,
                    &mut deferred,
                    (temps, uses),
                    initial_kept,
                )?;
            }
            if self.level_ >= 3
                && !segments.is_empty()
                && self.body_.code_labels.is_empty()
                && self.assembly_unavailable_ == 0
            {
                hold_division_constants(
                    self.body_,
                    &mut cfg,
                    &mut general,
                    0xff | (7 << 12)
                        | (if free_x8 { 1 << 8 } else { 0 })
                        | (if free_x17 { 1 << 17 } else { 0 })
                        | (if self.free_x18_ { 1 << 18 } else { 0 }),
                    saved & self.callee_saved(),
                    &mut self.held_constants_,
                    &mut self.held_divisions_,
                )?;
            }
            for entry in &mut self.entry_regs_ {
                *entry = general.live_at(*entry);
            }
            self.place_saved_registers(saves_base, saved, saved_fp)?;
            let slot_base = self.frame_;
            self.call_result_homes()?;
            self.plan_slots(Some(&cfg))?;
            self.parameter_homes(&mut cfg)?;
            self.register_objects()?;
            if !self.object_words_.is_empty() {
                self.frame_ =
                    reused_slot_tail(self.body_, &self.slots_, &self.object_words_, slot_base);
            }
            self.spill_homes(&ranges, slot_base, &better_built)?;
            Ok(())
        })
    }

    /// Puts the saved registers at `offset`, right after the return address.
    /// What calls make the function store goes after them.
    fn place_saved_registers(
        &mut self,
        mut offset: u32,
        mut saved: u32,
        mut saved_fp: u32,
    ) -> Result<(), Error> {
        let raw_bytes = (saved.count_ones() + saved_fp.count_ones()) * 8;
        let bytes = if self.simd_call_quads_ != 0 {
            (raw_bytes + 15) & !15
        } else {
            raw_bytes
        };
        reserve_frame(&mut self.frame_, u64::from(bytes), 8)?;
        for slot in self
            .argument_spills_
            .iter_mut()
            .filter(|slot| **slot != kNoId)
        {
            *slot += bytes;
            mark_spill_home(&mut self.spill_homes_, *slot)?;
        }
        for (reg, slot) in self.simd_call_spills_.iter_mut().enumerate() {
            if *slot == kNoId {
                continue;
            }
            *slot += bytes;
            mark_spill_home(&mut self.spill_homes_, *slot)?;
            if (self.simd_call_quads_ >> reg) & 1 != 0 {
                mark_spill_home(&mut self.spill_homes_, *slot + 8)?;
            }
        }
        while saved != 0 {
            vector::push(&mut self.preserved_, (saved.trailing_zeros(), offset))?;
            offset += 8;
            saved &= saved - 1;
        }
        while saved_fp != 0 {
            vector::push(&mut self.preserved_fp_, (saved_fp.trailing_zeros(), offset))?;
            offset += 8;
            saved_fp &= saved_fp - 1;
        }
        Ok(())
    }

    /// The general registers that calls keep: x19–x28, and x29 where it is no
    /// frame pointer. A frame of dynamic size has its base in x28.
    pub(super) fn callee_saved(&self) -> u32 {
        let pointer = self.named_.darwin || self.frame_pointer_ != kNoId;
        ((if self.dynamic_stack_ { 0x1ff } else { 0x3ff }) << 19)
            | (if pointer { 0 } else { 1 << 29 })
    }

    fn cold_call_budget(&mut self, calls: &[u32], cfg: &mut Cfg) -> Result<(bool, u64), Error> {
        let split_calls = self.level_ >= 2
            && !self.named_.darwin
            && !self.dynamic_stack_
            && self.body_.code_labels.is_empty()
            && self.assembly_unavailable_ == 0;
        let single = if split_calls
            && calls.len() == 1
            && let Some(first_call) = self.calls_.first()
        {
            guarded_call(self.body_, cfg, first_call.block)?
        } else {
            false
        };
        if split_calls
            && !single
            && !calls.is_empty()
            && self.body_.layout.len() >= 3
            && self.block_weights_.is_empty()
            && !cfg.succ.offsets().is_empty()
        {
            block_frequencies(self.program_, self.body_, cfg, &mut self.block_weights_)?;
        }
        let cold_calls = split_calls && (single || !self.block_weights_.is_empty());
        let cold_budget = if single {
            u64::MAX
        } else {
            self.body_
                .layout
                .first()
                .and_then(|&entry| self.block_weights_.get(entry as usize))
                .copied()
                .unwrap_or(0)
                / 2
        };

        Ok((cold_calls, cold_budget))
    }

    /// Gives a place in the frame to each value without a register. Scalars
    /// come first, before the objects from `slot_base` on: they are read and
    /// written most, and only near the stack pointer two at a time.
    fn spill_homes(
        &mut self,
        ranges: &[LiveRange],
        slot_base: u32,
        better_built: &[InstId],
    ) -> Result<(), Error> {
        const SCALAR: u32 = 1 << 31;
        let mut scalar_bytes = 0;
        let mut scalar_spills = IntervalSlots::default();
        let mut vector_spills = IntervalSlots::default();
        let body = self.body_;
        let level = self.level_;
        let result_indirect = self.result_.indirect;
        let instructions = InstructionWindow::new(body);
        IndexSpace::with(body.temps.len(), |tmps| -> Result<(), Error> {
            let temps = tmps.slice(&body.temps);
            {
                let registers = tmps.slice(&self.registers_);
                let vectors = tmps.slice(&self.vectors_);
                let uses = tmps.slice(&self.uses_);
                if !better_built.is_empty() {
                    vector::resize(&mut self.rebuilt_, tmps.len(), kNoId)?;
                }
                let mut rebuilt =
                    (!self.rebuilt_.is_empty()).then(|| tmps.slice_mut(&mut self.rebuilt_));
                let call_res = (!self.call_result_slots_.is_empty())
                    .then(|| tmps.slice(&self.call_result_slots_));
                let mut homes = tmps.slice_mut(&mut self.homes_);
                let load_returns_directly = |load: &Instruction| {
                    if level < 3
                        || result_indirect
                        || !load.r#type.is_object()
                        || load.op != Opcode::Load
                        || (load.flags & IF_VOLATILE.0) != 0
                    {
                        return false;
                    }
                    let Some(ret) = instructions.link(load.next) else {
                        return false;
                    };
                    tmps.get(load.result).is_some_and(|r| uses[r] == 1)
                        && ret.op == Opcode::Return
                        && ret.r#type == load.r#type
                        && ret.ops[0] == Value::temp(load.result)
                };
                for range in ranges {
                    if range.first == kNoId {
                        continue;
                    }
                    let Some(id) = tmps.get(range.id) else {
                        continue;
                    };
                    if rebuilt.as_ref().is_some_and(|r| r[id] != kNoId)
                        || registers[id] != kNoId
                        || vectors[id] != kNoId
                        || homes[id] != kNoId
                        || call_res.is_some_and(|c| c[id] != kNoId)
                    {
                        continue;
                    }
                    if let Some(rebuilt) = rebuilt.as_mut()
                        && let Some(&def) = better_built.get(id.usize())
                        && def != kNoId
                    {
                        rebuilt[id] = def;
                        continue;
                    }
                    let temp = &temps[id];
                    let ty = temp.r#type;
                    if ty.is_object()
                        && let Some(def) = instructions.link(temp.def)
                        && load_returns_directly(def)
                    {
                        continue;
                    }
                    homes[id] = if !memory_value(ty) {
                        SCALAR
                            | scalar_spills.assign(range.first, range.last, || {
                                reserve_frame(&mut scalar_bytes, 8, 8)
                            })?
                    } else if ty.kind() == TypeKind::V128 && !range.vector_address {
                        vector_spills.assign(range.first, range.last, || {
                            reserve_frame(
                                &mut self.frame_,
                                storage_bytes(ty).wrapping_add(7) & !7,
                                8.max(data_alignment(ty)),
                            )
                        })?
                    } else {
                        reserve_frame(
                            &mut self.frame_,
                            storage_bytes(ty).wrapping_add(7) & !7,
                            8.max(data_alignment(ty)),
                        )?
                    };
                }
            }
            if scalar_bytes != 0 {
                let moved = (scalar_bytes + 15) & !15;
                reserve_frame(&mut self.frame_, u64::from(moved), 8)?;
                for home in self.homes_.iter_mut().filter(|home| **home != kNoId) {
                    if *home & SCALAR != 0 {
                        *home = slot_base + (*home & !SCALAR);
                        mark_spill_home(&mut self.spill_homes_, *home)?;
                    } else if *home >= slot_base {
                        *home += moved;
                    }
                }
                for slot in self.slots_.iter_mut().filter(|slot| **slot != kNoId) {
                    *slot += moved;
                }
            }
            if !self.aliases_.is_empty() {
                let aliases = tmps.slice(&self.aliases_);
                let mut registers = tmps.slice_mut(&mut self.registers_);
                let mut homes = tmps.slice_mut(&mut self.homes_);
                let mut vectors = tmps.slice_mut(&mut self.vectors_);
                let mut remat =
                    (!self.rebuilt_.is_empty()).then(|| tmps.slice_mut(&mut self.rebuilt_));
                for id in tmps.iter() {
                    let alias_raw = aliases[id];
                    if alias_raw != id.raw()
                        && let Some(alias) = tmps.get(alias_raw)
                    {
                        if let Some(remat) = remat.as_mut() {
                            remat[id] = remat[alias];
                        }
                        registers[id] = registers[alias];
                        homes[id] = homes[alias];
                        if temps[id].r#type.is_vector() {
                            vectors[id] = vectors[alias];
                        }
                    }
                }
            }
            Ok(())
        })
    }
}

#[path = "allocation/live_ranges.rs"]
mod live_ranges;
use live_ranges::{
    CallCosts, allocation_order, hold_division_constants, mark_spill_home, protect_simd_at_calls,
    rematerialize_frame_address, reserve_frame,
};
