//! Bindings that are a part of the object they were matched in.
//!
//! `if let Some(hit) = f()`, `let v = f()?` and each arm of a `match` on the
//! result of a call move a part of a temporary to a binding. The temporary
//! has no name, so nothing else reads that part or writes it once it is
//! bound: the binding need not be a copy, it is the part. A copy costs more
//! than its loads and stores. It reads in large pieces what the call has just
//! written in small ones, and waits until those are in the cache.
//!
//! The part keeps a copy where
//!
//! - another binding of the same pattern holds some of it (`all @ Some(one)`)
//!   or refers to it, or the pattern's guard sees it;
//! - it is assigned to a variable that may have a value, `(x, _) = f()` in a
//!   loop, which has to outlive the call;
//! - the temporary is destroyed after that, which may read the tag of an
//!   `enum` that the part holds and the binding's owner may have changed;
//! - it is a small object, which a scalar stands for ([`super::compact`]).
//!
//! The local gets the slot of the temporary, if the part starts there, or a
//! number from [`FIRST_PART_SLOT`] on that stands for the part.

use super::Lower;
use super::aggr::Repr;
use super::direct::FIRST_PARAM_SLOT;
use super::func::Frame;
use crate::bodies::{Place, ProjKind, Role, Rvalue, StmtKind};
use crate::drops::Op;
use crate::lowered::{Inst, Operand};
use crate::names::NONE;
use crate::types::ty::TyId;

const PARTS: u32 = 1 << 16;

/// The first slot number that stands for a part of another slot.
pub(super) const FIRST_PART_SLOT: u32 = FIRST_PARAM_SLOT - PARTS;

/// The parts that locals of the current body are.
#[derive(Default)]
pub struct Parts {
    /// The slot of each local that is a part, in order.
    locals: Vec<(u32, u32)>,
    /// The same by the value that reads the part, in order.
    reads: Vec<(u32, u32)>,
    /// The slot that the object of each call is matched in, in order.
    objects: Vec<(u32, u32)>,
    /// The slot and offset that each number from [`FIRST_PART_SLOT`] on
    /// stands for.
    places: Vec<(u32, u32)>,
}

impl Parts {
    /// The slot and offset that number `part` from [`FIRST_PART_SLOT`] on
    /// stands for.
    pub(super) fn place(&self, part: u32) -> (u32, u32) {
        self.places[part as usize]
    }

    pub(super) fn reset(&mut self) {
        self.locals.clear();
        self.reads.clear();
        self.objects.clear();
        self.places.clear();
    }
}

/// A binding that may be a part.
struct Candidate {
    local: u32,
    /// The value that reads the part.
    read: u32,
    /// The value that makes the object.
    object: u32,
    part: Part,
}

/// A place in a temporary.
struct Part {
    temporary: u32,
    /// The fields that lead there. Past a pointer or an index they lead to
    /// what holds it.
    path: Vec<u32>,
    /// Whether they lead to the place itself, which is always as well aligned
    /// as its type.
    exact: bool,
    offset: u64,
}

/// How a value uses a place in a temporary.
struct Use {
    value: u32,
    borrows: bool,
    path: Vec<u32>,
}

/// The slot that `list`, which is in order, has for `key`.
fn find_slot(list: &[(u32, u32)], key: u32) -> Option<u32> {
    let at = list.binary_search_by_key(&key, |&(key, _)| key).ok()?;
    Some(list[at].1)
}

impl Lower<'_> {
    /// Finds the locals of body `at` that are a part of the object they were
    /// matched in, and gives them their slots.
    pub(super) fn plan_parts(&mut self, frame: Frame, at: usize) {
        let mut parts = std::mem::take(&mut self.f.parts);
        if self.f.direct.on() && self.whole_graph() && !self.in_activation() {
            let mut found = self.part_candidates(frame);
            if !found.is_empty() {
                self.keep_fresh(frame, at, &mut found);
                self.keep_unshared(frame, at, &mut found);
            }
            for candidate in found {
                self.give_part(frame, &candidate, &mut parts);
            }
            parts.objects.sort_unstable();
            parts.reads.sort_unstable();
        }
        self.f.parts = parts;
    }

    fn part_candidates(&self, frame: Frame) -> Vec<Candidate> {
        let mut found = Vec::new();
        for (local, &read) in self.f.direct.source.iter().enumerate() {
            if read == NONE
                || !self.f.used_locals[local]
                || self.f.direct.stores(local as u32) != 1
                || self.is_returned(local)
                || self.made_for(frame, local).is_some()
            {
                continue;
            }
            let l = self.b.locals[frame.locals + local];
            let Rvalue::Read(place) = self.b.values[frame.values + read as usize].rvalue else {
                continue;
            };
            let large = matches!(self.repr(l.ty), Some(Repr::Obj { abi: None, .. }));
            if large
                && l.role == Role::Binding
                && let Some(part) = self.in_temporary(frame, place)
                && part.exact
                && let Some(object) = self.object_of(frame, part.temporary)
            {
                found.push(Candidate {
                    local: local as u32,
                    read,
                    object,
                    part,
                });
            }
        }
        found
    }

    /// The call that makes the object in temporary `t`, which nothing else
    /// holds.
    fn object_of(&self, frame: Frame, mut t: u32) -> Option<u32> {
        let record = |v: u32| self.b.values[frame.values + v as usize];
        let repr = self.repr(record(t).ty);
        loop {
            match record(t).rvalue {
                Rvalue::Constrain(inner)
                    if self.repr(record(inner).ty) == repr && self.f.direct.used_once(inner) =>
                {
                    t = inner;
                }
                Rvalue::Call { .. } => return Some(t),
                _ => return None,
            }
        }
    }

    /// Where in a temporary `place` is, if it is in one.
    fn in_temporary(&self, frame: Frame, mut place: Place) -> Option<Part> {
        let mut path = Vec::new();
        let (mut exact, mut offset) = (true, 0);
        loop {
            match place {
                Place::Temporary(temporary) => {
                    path.reverse();
                    return Some(Part {
                        temporary,
                        path,
                        exact,
                        offset,
                    });
                }
                Place::Projection(p) => {
                    let proj = self.b.projections[frame.projections + p as usize];
                    let base = self.place_ty(frame, proj.base);
                    match proj.kind {
                        ProjKind::Field(field) => {
                            path.push(field);
                            exact &= self.aligns_fields(base);
                            offset += self.typed.layouts.offset(base, field);
                        }
                        _ => {
                            path.clear();
                            exact = false;
                        }
                    }
                    place = proj.base;
                }
                Place::Local(_) | Place::Static(_) => return None,
            }
        }
    }

    /// Whether each field of a value of type `t` has bytes of its own, aligned
    /// for its type.
    fn aligns_fields(&self, t: TyId) -> bool {
        let adts = &self.typed.adts;
        adts.of_ty(&self.typed.types, t).is_none_or(|a| {
            let adt = &adts.adts[a as usize];
            !adt.is_union && adt.repr.packed == 0
        })
    }

    /// Drops the candidates whose object may be made while the local has a
    /// value. That is so in the scope of the local, which begins where the
    /// local becomes live. What only that place leads to comes after it in
    /// the order of the blocks, so a call that comes before it is not in the
    /// scope.
    fn keep_fresh(&self, frame: Frame, at: usize, found: &mut Vec<Candidate>) {
        let [locals, values, ..] = self.b.ranges(at);
        let mut made = vec![false; values.len()];
        let mut made_by = vec![NONE; locals.len()];
        let mut fresh = vec![false; locals.len()];
        for candidate in found.iter() {
            made_by[candidate.local as usize] = candidate.object;
            fresh[candidate.local as usize] = true;
        }
        for &block in &self.f.order {
            let block = self.b.blocks[frame.blocks + block as usize];
            for stmt in &self.b.stmts[block.first as usize..block.end as usize] {
                match stmt.kind {
                    StmtKind::Value(v) => made[v as usize] = true,
                    StmtKind::Live(l) if fresh[l as usize] => {
                        fresh[l as usize] = made[made_by[l as usize] as usize];
                    }
                    _ => {}
                }
            }
        }
        found.retain(|candidate| fresh[candidate.local as usize]);
    }

    /// Drops the candidates whose part something else reads, or whose object
    /// is destroyed.
    fn keep_unshared(&self, frame: Frame, at: usize, found: &mut Vec<Candidate>) {
        let [_, values, _, blocks, projections] = self.b.ranges(at);
        let mut uses: Vec<Vec<Use>> = Vec::new();
        // The number of each temporary's uses, from one.
        let mut number = vec![0u32; values.len()];
        for candidate in found.iter() {
            let number = &mut number[candidate.part.temporary as usize];
            if *number == 0 {
                uses.push(Vec::new());
                *number = uses.len() as u32;
            }
        }
        let mut note = |place: Place, value: u32, borrows: bool| {
            if let Some(part) = self.in_temporary(frame, place)
                && let Some(at) = number[part.temporary as usize].checked_sub(1)
            {
                uses[at as usize].push(Use {
                    value,
                    borrows,
                    path: part.path,
                });
            }
        };
        for (v, value) in self.b.values[values].iter().enumerate() {
            match value.rvalue {
                Rvalue::Read(place) => note(place, v as u32, false),
                Rvalue::Borrow(place) => note(place, v as u32, true),
                _ => {}
            }
        }
        for proj in &self.b.projections[projections] {
            if !matches!(proj.kind, ProjKind::Field(_)) {
                note(proj.base, NONE, true);
            }
        }
        for (at, stmt) in self.b.blocks[blocks]
            .iter()
            .flat_map(|b| (b.first..b.end).map(|at| (at, self.b.stmts[at as usize])))
        {
            match stmt.kind {
                StmtKind::Store { place, .. } => note(place, NONE, true),
                StmtKind::BindView(view) => {
                    note(self.b.view_binds[view as usize].place, NONE, true);
                }
                StmtKind::Drop { place, .. }
                    if !matches!(self.plan.op(self.f.body, at), None | Some(Op::Nothing)) =>
                {
                    note(place, NONE, true);
                }
                _ => {}
            }
        }
        let block = |v: u32| self.f.direct.defs[v as usize].0;
        found.retain(|candidate| {
            let uses = &uses[number[candidate.part.temporary as usize] as usize - 1];
            let path = &candidate.part.path;
            uses.iter().all(|other| {
                let shorter = other.path.len().min(path.len());
                other.value == candidate.read
                    || other.path[..shorter] != path[..shorter]
                    // Another arm binds it.
                    || !other.borrows
                        && other.path == *path
                        && block(other.value) != block(candidate.read)
            })
        });
    }

    /// Gives the local of `candidate` the slot of its object, or a number that
    /// stands for its part of that.
    fn give_part(&mut self, frame: Frame, candidate: &Candidate, parts: &mut Parts) {
        let Ok(offset) = u32::try_from(candidate.part.offset) else {
            return;
        };
        if parts.places.len() == PARTS as usize {
            return;
        }
        let known = parts.objects.iter().find(|&&(v, _)| v == candidate.object);
        let slot = match known {
            Some(&(_, slot)) => slot,
            None => {
                let ty = self.b.values[frame.values + candidate.object as usize].ty;
                let layout = *self.typed.layouts.get(ty);
                let slot = self.obj_slot(layout.size, layout.align);
                parts.objects.push((candidate.object, slot));
                slot
            }
        };
        let slot = if offset == 0 {
            slot
        } else {
            parts.places.push((slot, offset));
            FIRST_PART_SLOT + parts.places.len() as u32 - 1
        };
        parts.locals.push((candidate.local, slot));
        parts.reads.push((candidate.read, slot));
    }

    /// The slot of local `l`, if it is a part of an object.
    pub(super) fn part_slot(&self, l: usize) -> Option<u32> {
        find_slot(&self.f.parts.locals, l as u32)
    }

    /// The part that value `v` reads, if a local is that part.
    pub(super) fn part_read(&self, v: u32) -> Option<u32> {
        find_slot(&self.f.parts.reads, v)
    }

    /// The slot that the object which call `v` results in is matched in.
    pub(super) fn matched_slot(&self, v: u32) -> Option<u32> {
        find_slot(&self.f.parts.objects, v)
    }

    /// Moves the object of call `v`, which is in `slot`, to where it is matched.
    pub(super) fn settle_matched(&mut self, frame: Frame, v: u32, slot: u32) -> u32 {
        let Some(home) = self.matched_slot(v).filter(|&home| home != slot) else {
            return slot;
        };
        let ty = self.b.values[frame.values + v as usize].ty;
        let align = self.typed.layouts.get(ty).align;
        let (src, dst) = (self.copy_slot(slot), self.copy_slot(home));
        self.transfer(ty, src, align, dst, align);
        home
    }

    /// Instruction `inst`, its use of a part as one of the slot that has it.
    pub(super) fn in_part(&mut self, inst: Inst) -> Inst {
        let named = match inst {
            Inst::Load { slot, .. } | Inst::Store { slot, .. } | Inst::SlotAddr { slot, .. } => {
                slot
            }
            Inst::LoadBelow {
                ptr: Operand::Slot(slot),
                ..
            } => slot,
            _ => return inst,
        };
        if !(FIRST_PART_SLOT..FIRST_PARAM_SLOT).contains(&named) {
            return inst;
        }
        let (slot, offset) = self.f.parts.places[(named - FIRST_PART_SLOT) as usize];
        let start = self.temp();
        self.push_inst(Inst::SlotAddr { dst: start, slot });
        let base = Operand::Temp(start);
        let offset = self.p.int(u128::from(offset));
        if let Inst::SlotAddr { dst, .. } = inst {
            return Inst::Element { dst, base, offset };
        }
        let at = self.temp();
        self.push_inst(Inst::Element {
            dst: at,
            base,
            offset,
        });
        let ptr = Operand::Temp(at);
        match inst {
            Inst::Load { dst, ty, .. } => Inst::LoadPtr { dst, ty, ptr },
            Inst::LoadBelow { dst, ty, limit, .. } => Inst::LoadBelow {
                dst,
                ty,
                ptr,
                limit,
            },
            Inst::Store { ty, value, .. } => Inst::StorePtr { ty, value, ptr },
            inst => inst,
        }
    }
}
