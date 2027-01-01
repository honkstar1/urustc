//! Stack slots that several large locals share.
//!
//! The storage markers of a typed body say when each local lives. LowIR has
//! none, and once a local's address is passed on, its slot is taken to live to
//! the end of the function. So locals of 128 bytes or more that are borrowed,
//! dropped or passed to a call get their slots here: two that never live at
//! once can have the same one. Smaller locals, and those that are only copied,
//! keep their own, which the optimizer needs to replace them by values.

use super::aggr::Repr;
use super::direct::FIRST_PARAM_SLOT;
use super::func::Frame;
use super::{LResult, Lower};
use crate::bodies::{Block, Place, Role, Rvalue, StmtKind, Term};
use crate::names::NONE;

const MIN_SHARED_BYTES: u64 = 128;
const MAX_SHARED_ALIGN: u32 = 16;
const MAX_TRACKED_LOCALS: usize = 512;
const MAX_FLOW_SWEEPS: usize = 64;
const MAX_CHAIN_STEPS: usize = 256;

fn set_bit(bits: &mut [u64], idx: usize) {
    bits[idx / 64] |= 1u64 << (idx % 64);
}

fn clear_bit(bits: &mut [u64], idx: usize) {
    bits[idx / 64] &= !(1u64 << (idx % 64));
}

fn has_bit(bits: &[u64], idx: usize) -> bool {
    (bits[idx / 64] & (1u64 << (idx % 64))) != 0
}

fn each_bit(bits: &[u64]) -> impl Iterator<Item = usize> {
    bits.iter().enumerate().flat_map(|(w, &word)| {
        let mut left = word;
        std::iter::from_fn(move || {
            let bit = (left != 0).then(|| w * 64 + left.trailing_zeros() as usize)?;
            left &= left - 1;
            Some(bit)
        })
    })
}

/// A large local and the ones that are made for it, which have one slot.
#[derive(Clone, Copy)]
struct Group {
    root: u32,
    size: u64,
    align: u32,
}

/// The groups that may share, largest first, and one bit for each local of
/// each, so that the end of one does not end the others.
struct Tracked {
    groups: Vec<Group>,
    /// The bit of each local, or [`NONE`].
    bit_of: Vec<u32>,
    group_of_bit: Vec<u32>,
    words: usize,
    /// The bits that each value reads only where it is used.
    late: Vec<Vec<u16>>,
}

impl Tracked {
    fn bit(&self, local: u32) -> Option<usize> {
        let bit = *self.bit_of.get(local as usize)?;
        (bit != NONE).then_some(bit as usize)
    }
}

/// Which locals live at the same time.
struct Meeting<'a> {
    tracked: &'a Tracked,
    /// The locals that live here.
    live: Vec<u64>,
    /// For each bit, the ones that live where that local does.
    meets: Vec<u64>,
    /// The groups with a local that is used where it does not live.
    outlived: Vec<bool>,
}

impl Meeting<'_> {
    fn note(&mut self, bit: usize) {
        let row = bit * self.tracked.words;
        for (met, live) in self.meets[row..].iter_mut().zip(&self.live) {
            *met |= live;
        }
    }

    fn change(&mut self, bit: usize, starts: bool) {
        if starts {
            set_bit(&mut self.live, bit);
        }
        self.note(bit);
        if !starts {
            clear_bit(&mut self.live, bit);
        }
    }

    fn used(&mut self, bit: usize) {
        if has_bit(&self.live, bit) {
            self.note(bit);
        } else {
            self.outlived[self.tracked.group_of_bit[bit] as usize] = true;
        }
    }

    /// For each group, the ones with a local that lives at the same time.
    fn groups(&self) -> Vec<u64> {
        let words = self.tracked.groups.len().div_ceil(64);
        let mut met = vec![0u64; self.tracked.groups.len() * words];
        for (bit, &a) in self.tracked.group_of_bit.iter().enumerate() {
            let row = bit * self.tracked.words;
            for other in each_bit(&self.meets[row..row + self.tracked.words]) {
                let b = self.tracked.group_of_bit[other];
                if a != b {
                    set_bit(&mut met[a as usize * words..], b as usize);
                    set_bit(&mut met[b as usize * words..], a as usize);
                }
            }
        }
        met
    }
}

/// The blocks that execution can go to from a block with this end.
fn successors(term: Term) -> impl DoubleEndedIterator<Item = usize> {
    let to = match term {
        Term::Jump(to) | Term::FalseEdge { real: to, .. } => [to, NONE, NONE],
        Term::Branch { then, els, .. } => [then, els, NONE],
        Term::Unwind {
            next,
            cleanup,
            resume,
        }
        | Term::Cleanup {
            next,
            cleanup,
            resume,
        } => [next, cleanup, resume],
        Term::Suspend { next, cancel, .. } => [next, cancel, NONE],
        Term::Return(_) | Term::Unreachable | Term::Open | Term::Resume | Term::Cancelled => {
            [NONE; 3]
        }
    };
    let blocks = to.into_iter().filter(|&to| to != NONE);
    blocks.map(|to| to as usize)
}

/// The blocks that execution reaches, each before what only it leads to.
fn reachable(blocks: &[Block]) -> Vec<usize> {
    let mut seen = vec![false; blocks.len()];
    let mut order = Vec::with_capacity(blocks.len());
    let mut stack = vec![0];
    seen[0] = true;
    while let Some(b) = stack.pop() {
        order.push(b);
        for to in successors(blocks[b].term).rev() {
            if !std::mem::replace(&mut seen[to], true) {
                stack.push(to);
            }
        }
    }
    order
}

impl Lower<'_> {
    /// Gives large locals that never live at the same time one slot. Returns
    /// the slot of each such local and [`NONE`] for the others, or nothing if
    /// no two can share.
    pub(super) fn plan_large_local_slots(
        &mut self,
        frame: Frame,
        locals: std::ops::Range<usize>,
    ) -> LResult<Vec<u32>> {
        let count = locals.len();
        let [_, _, _, blocks, _] = self.b.ranges(self.f.body);
        if !self.f.direct.on() || self.in_activation() || count < 2 || blocks.is_empty() {
            return Ok(Vec::new());
        }
        let root_of = self.local_roots(frame, count);
        let groups = self.large_groups(frame, locals, &root_of)?;
        if groups.len() < 2 {
            return Ok(Vec::new());
        }
        let mut tracked = track(groups, &root_of);
        if tracked.groups.len() < 2 {
            return Ok(Vec::new());
        }
        self.find_late_reads(frame, &mut tracked);
        let order = reachable(&self.b.blocks[blocks.clone()]);
        let Some(live_in) = self.live_locals(frame, &tracked, (&order, blocks.start)) else {
            return Ok(Vec::new());
        };
        let meeting = self.meeting_locals(frame, &tracked, (&order, blocks.start), &live_in);
        Ok(self.share_group_slots(&meeting, count))
    }

    /// The local whose slot each one has: a `match` result or binding is made
    /// in that of the local it is for. [`NONE`] for one that is a parameter's
    /// or the caller's.
    fn local_roots(&self, frame: Frame, count: usize) -> Vec<u32> {
        let root = |local: usize| {
            let mut at = local;
            for _ in 0..=MAX_CHAIN_STEPS {
                match self.made_for(frame, at) {
                    Some(home) if home >= FIRST_PARAM_SLOT => return NONE,
                    Some(home) => at = home as usize,
                    None => break,
                }
            }
            at as u32
        };
        (0..count).map(root).collect()
    }

    /// The large locals that are borrowed, dropped or used by a call.
    fn large_groups(
        &mut self,
        frame: Frame,
        locals: std::ops::Range<usize>,
        root_of: &[u32],
    ) -> LResult<Vec<Group>> {
        let mut eligible = vec![false; root_of.len()];
        let mut mark = |local: u32| {
            if let Some(&root) = root_of.get(local as usize)
                && root != NONE
            {
                eligible[root as usize] = true;
            }
        };
        for (local, &borrowed) in self.f.borrowed[..root_of.len()].iter().enumerate() {
            if borrowed {
                mark(local as u32);
            }
        }
        let [_, values, ..] = self.b.ranges(self.f.body);
        for (v, value) in self.b.values[values].iter().enumerate() {
            let Rvalue::Call { args, .. } = value.rvalue else {
                continue;
            };
            mark(self.f.direct.home[v]);
            for &arg in self.args_of(args) {
                let rvalue = |v: u32| self.b.values[frame.values + v as usize].rvalue;
                let mut at = rvalue(arg);
                while let Rvalue::Constrain(inner) = at {
                    at = rvalue(inner);
                }
                if let Rvalue::Read(place) | Rvalue::Borrow(place) = at
                    && let Some(local) = self.root_local(frame, place)
                {
                    mark(local);
                }
            }
        }
        let mut groups = Vec::new();
        for (index, at) in locals.enumerate() {
            let local = self.b.locals[at];
            if !eligible[index]
                || !matches!(local.role, Role::Binding | Role::Merge)
                || self.framed_local(index as u32).is_some()
                || !self.f.used_locals[index]
                || self.passes(index)
                || self.is_returned(index)
                || self.part_slot(index).is_some()
            {
                continue;
            }
            if let Repr::Obj { size, align, .. } = self.repr_at(frame, local.ty, local.source)?
                && size >= MIN_SHARED_BYTES
                && align <= MAX_SHARED_ALIGN
            {
                groups.push(Group {
                    root: index as u32,
                    size,
                    align,
                });
            }
        }
        groups.sort_unstable_by_key(|g| (std::cmp::Reverse((g.size, g.align)), g.root));
        Ok(groups)
    }

    /// Finds what each value that is made at its use reads there.
    fn find_late_reads(&self, frame: Frame, tracked: &mut Tracked) {
        let [_, values, ..] = self.b.ranges(self.f.body);
        for v in 0..values.len() {
            let mut found: Vec<u16> = Vec::new();
            let mut work = Vec::new();
            if self.late(v as u32) && !self.f.unused[v] {
                work.push(v as u32);
            }
            while let Some(at) = work.pop() {
                if let Some(place) = self.copied(frame, at, &self.f.direct) {
                    let local = self.root_local(frame, place);
                    if let Some(bit) = local.and_then(|local| tracked.bit(local))
                        && !found.contains(&(bit as u16))
                    {
                        found.push(bit as u16);
                    }
                    continue;
                }
                match self.b.values[frame.values + at as usize].rvalue {
                    Rvalue::Constrain(inner) => work.push(inner),
                    Rvalue::Aggregate { args, .. } => {
                        let args = self.args_of(args).iter().copied();
                        work.extend(args.filter(|&arg| self.late(arg)));
                    }
                    _ => {}
                }
            }
            tracked.late.push(found);
        }
    }

    /// The locals that may live at the start of each block, or `None` if that
    /// takes too long to find.
    fn live_locals(
        &self,
        frame: Frame,
        tracked: &Tracked,
        (order, blocks): (&[usize], usize),
    ) -> Option<Vec<u64>> {
        let words = tracked.words;
        let count = order.iter().max()? + 1;
        let mut live_in = vec![0u64; count * words];
        let mut live = vec![0u64; words];
        for _ in 0..MAX_FLOW_SWEEPS {
            let mut changed = false;
            for &b in order {
                let block = self.b.blocks[blocks + b];
                live.copy_from_slice(&live_in[b * words..(b + 1) * words]);
                for at in block.first..block.end {
                    let kind = self.b.stmts[at as usize].kind;
                    self.each_change(frame, kind, |local, starts| {
                        match (tracked.bit(local), starts) {
                            (Some(bit), true) => set_bit(&mut live, bit),
                            (Some(bit), false) => clear_bit(&mut live, bit),
                            (None, _) => {}
                        }
                    });
                }
                for to in successors(block.term) {
                    for (before, &live) in live_in[to * words..].iter_mut().zip(&live) {
                        changed |= live & !*before != 0;
                        *before |= live;
                    }
                }
            }
            if !changed {
                return Some(live_in);
            }
        }
        None
    }

    /// Follows each block to find the locals that live at the same time.
    fn meeting_locals<'t>(
        &self,
        frame: Frame,
        tracked: &'t Tracked,
        (order, blocks): (&[usize], usize),
        live_in: &[u64],
    ) -> Meeting<'t> {
        let words = tracked.words;
        let mut meeting = Meeting {
            tracked,
            live: vec![0; words],
            meets: vec![0; tracked.group_of_bit.len() * words],
            outlived: vec![false; tracked.groups.len()],
        };
        for &b in order {
            let before = &live_in[b * words..(b + 1) * words];
            meeting.live.copy_from_slice(before);
            for bit in each_bit(before) {
                meeting.note(bit);
            }
            let block = self.b.blocks[blocks + b];
            for at in block.first..block.end {
                let kind = self.b.stmts[at as usize].kind;
                self.each_change(frame, kind, |local, starts| {
                    if let Some(bit) = tracked.bit(local) {
                        meeting.change(bit, starts);
                    }
                });
                self.note_uses(frame, kind, &mut meeting);
            }
            if let Term::Return(value) = block.term {
                self.note_value(value, &mut meeting);
            }
        }
        meeting
    }

    /// Calls `change` for each local that starts to live with this statement
    /// or ends. A value made in a local's slot starts it early.
    fn each_change(&self, frame: Frame, kind: StmtKind, mut change: impl FnMut(u32, bool)) {
        match kind {
            StmtKind::Live(local) => change(local, true),
            StmtKind::Dead(local) => change(local, false),
            StmtKind::EndStorage { first, last } => {
                let mut local = last;
                while local != NONE {
                    change(local, false);
                    if local == first {
                        break;
                    }
                    local = self.b.locals[frame.locals + local as usize].parent;
                }
            }
            StmtKind::Value(v) if !self.f.unused[v as usize] && !self.late(v) => {
                change(self.f.direct.home[v as usize], true);
            }
            _ => {}
        }
    }

    /// Notes the locals that a statement uses.
    fn note_uses(&self, frame: Frame, kind: StmtKind, meeting: &mut Meeting) {
        let v = match kind {
            StmtKind::Value(v) if !self.f.unused[v as usize] && !self.late(v) => v,
            StmtKind::Store { place, value } => {
                self.note_place(frame, place, meeting);
                return self.note_value(value, meeting);
            }
            StmtKind::Drop { place, .. } => return self.note_place(frame, place, meeting),
            StmtKind::Project(p) | StmtKind::Select { proj: p, .. } => {
                return self.note_place(frame, Place::Projection(p), meeting);
            }
            StmtKind::BindView(at) => {
                let place = self.b.view_binds[at as usize].place;
                return self.note_place(frame, place, meeting);
            }
            _ => return,
        };
        match self.b.values[frame.values + v as usize].rvalue {
            Rvalue::Read(place)
            | Rvalue::Borrow(place)
            | Rvalue::IsVariant { place, .. }
            | Rvalue::TextEq { place, .. }
            | Rvalue::Len(place)
            | Rvalue::Validate(place) => self.note_place(frame, place, meeting),
            Rvalue::Constrain(value)
            | Rvalue::Unary { operand: value, .. }
            | Rvalue::Cast { value, .. }
            | Rvalue::Repeat(value) => self.note_value(value, meeting),
            Rvalue::Binary { left, right, .. } => {
                self.note_value(left, meeting);
                self.note_value(right, meeting);
            }
            Rvalue::Aggregate { args, .. } => {
                for &arg in self.args_of(args) {
                    self.note_value(arg, meeting);
                }
            }
            Rvalue::Call { callee, args, .. } => {
                self.note_value(callee, meeting);
                for &arg in self.args_of(args) {
                    self.note_value(arg, meeting);
                }
            }
            Rvalue::Unit
            | Rvalue::Scalar(_)
            | Rvalue::Function(_)
            | Rvalue::Constant(_)
            | Rvalue::Assoc { .. }
            | Rvalue::Reify(_)
            | Rvalue::Asm(_)
            | Rvalue::Text(_)
            | Rvalue::Resumed => {}
        }
    }

    /// Notes the local that `place` is in, and what the temporaries and
    /// indices on the way to it read late.
    fn note_place(&self, frame: Frame, mut place: Place, meeting: &mut Meeting) {
        if let Some(local) = self.root_local(frame, place)
            && let Some(bit) = meeting.tracked.bit(local)
        {
            meeting.used(bit);
        }
        while let Place::Projection(p) = place {
            let proj = self.b.projections[frame.projections + p as usize];
            for value in proj.kind.operands() {
                self.note_value(value, meeting);
            }
            place = proj.base;
        }
        if let Place::Temporary(value) = place {
            self.note_value(value, meeting);
        }
    }

    /// Notes the locals that `value` reads where it is used.
    fn note_value(&self, value: u32, meeting: &mut Meeting) {
        let tracked = meeting.tracked;
        for &bit in &tracked.late[value as usize] {
            meeting.used(bit as usize);
        }
    }

    /// Gives each group the first slot that none of those it meets has.
    fn share_group_slots(&mut self, meeting: &Meeting, locals: usize) -> Vec<u32> {
        let groups = &meeting.tracked.groups;
        let met = meeting.groups();
        let words = groups.len().div_ceil(64);
        // The members of each slot, as bits and as a list.
        let mut slots: Vec<(Vec<u64>, Vec<Group>)> = Vec::new();
        for (g, &group) in groups.iter().enumerate() {
            if meeting.outlived[g] {
                continue;
            }
            let row = &met[g * words..(g + 1) * words];
            let free = |(held, _): &(Vec<u64>, _)| held.iter().zip(row).all(|(a, b)| a & b == 0);
            let at = slots.iter().position(free).unwrap_or(slots.len());
            if at == slots.len() {
                slots.push((vec![0; words], Vec::new()));
            }
            set_bit(&mut slots[at].0, g);
            slots[at].1.push(group);
        }
        slots.retain(|(_, members)| members.len() > 1);
        if slots.is_empty() {
            return Vec::new();
        }
        let mut slot_of = vec![NONE; locals];
        for (_, members) in slots {
            let size = members.iter().map(|m| m.size).max().unwrap_or(0);
            let align = members.iter().map(|m| m.align).max().unwrap_or(1);
            let slot = self.obj_slot(size, align);
            for member in members {
                slot_of[member.root as usize] = slot;
            }
        }
        slot_of
    }
}

/// Gives the locals of each group their bits, for as many groups as fit.
fn track(mut groups: Vec<Group>, root_of: &[u32]) -> Tracked {
    let mut made_for: Vec<Vec<u32>> = vec![Vec::new(); root_of.len()];
    for (local, &root) in root_of.iter().enumerate() {
        if root != NONE && root != local as u32 {
            made_for[root as usize].push(local as u32);
        }
    }
    let mut bit_of = vec![NONE; root_of.len()];
    let mut group_of_bit = Vec::new();
    let mut kept = 0;
    for group in &groups {
        let others = &made_for[group.root as usize];
        if group_of_bit.len() + 1 + others.len() > MAX_TRACKED_LOCALS {
            break;
        }
        for &local in std::iter::once(&group.root).chain(others) {
            bit_of[local as usize] = group_of_bit.len() as u32;
            group_of_bit.push(kept as u32);
        }
        kept += 1;
    }
    groups.truncate(kept);
    Tracked {
        groups,
        bit_of,
        words: group_of_bit.len().div_ceil(64),
        group_of_bit,
        late: Vec::new(),
    }
}
