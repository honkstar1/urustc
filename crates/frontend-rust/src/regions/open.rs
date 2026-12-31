//! Projections that name inferred regions, whose bounds are known once
//! these are.
//!
//! `T::Out<'?1>: 'a` follows from `where T::Out<'b>: 'static` if `'?1` is
//! `'b`, and from the projection's components if `'?1: 'a` and `T: 'a`.
//! Neither relates the body's regions, so neither is a requirement. The
//! projection has a region of its own ([`Graph::param`]), a rigid one,
//! and the check gives it what holds of the solved regions before it
//! walks (rustc's `check_type_tests` over `VerifyIfEq` and `AnyBound`).

use super::graph::{CheckScratch, Closure, Graph, Rg, STATIC, Scope, is_variable};
use super::rty;
use crate::names::FxMap;
use crate::types::quantified::local_slot;
use crate::types::ty::Region;

/// A bound of a projection, that of one whose regions are `equal` to
/// others.
pub struct Way {
    pub equal: Vec<(Rg, Rg)>,
    pub bound: Rg,
}

impl Way {
    /// A bound whatever the regions are.
    pub fn certain(bound: Rg) -> Way {
        let equal = Vec::new();
        Way { equal, bound }
    }
}

/// What a projection of inferred regions outlives: what one of `ways`
/// gives, and what all of `components` do.
pub struct Open {
    pub ways: Vec<Way>,
    pub components: Vec<Rg>,
}

/// How an assumption's subject met a type: the assumption's own `for<..>`
/// lifetimes there, and the regions that must be equal.
#[derive(Default)]
pub struct Match {
    own: Vec<(u32, Region)>,
    equal: Vec<(Rg, Rg)>,
}

impl Match {
    /// Whether the subject's region `assumed`, `depth` binders down, can
    /// be `r`.
    pub fn region(&mut self, assumed: Region, r: Region, depth: u32) -> bool {
        let Some(slot) = local_slot(assumed, depth) else {
            return self.same(assumed, r);
        };
        match self.own.iter().find(|own| own.0 == slot) {
            Some(&(_, before)) => self.same(before, r),
            // (No lifetime of a binder that the type has inside.)
            None if r.as_bound().is_some_and(|(at, _)| at < depth) => false,
            None => {
                self.own.push((slot, r));
                true
            }
        }
    }

    fn same(&mut self, a: Region, b: Region) -> bool {
        if a == b {
            return true;
        }
        match (rty::rg(a), rty::rg(b)) {
            (Some(a), Some(b)) if is_variable(a) || is_variable(b) => {
                self.equal.push((a, b));
                true
            }
            _ => false,
        }
    }

    /// The assumption's `bound` of the type it met: an own lifetime the
    /// subject does not name is any, `'static` too.
    pub fn way(self, bound: Region) -> Option<Way> {
        let bound = match local_slot(bound, 0) {
            Some(slot) => match self.own.iter().find(|own| own.0 == slot) {
                Some(&(_, met)) => rty::rg(met)?,
                None => STATIC,
            },
            None => rty::rg(bound)?,
        };
        let equal = self.equal;
        Some(Way { equal, bound })
    }
}

/// The rigid regions each projection of inferred ones outlives (graph
/// numbers): one of each inner list, for some outer one.
pub type Given = FxMap<u32, Vec<Vec<Vec<u32>>>>;

impl Graph {
    /// Settles the bounds of the projections of inferred regions, once
    /// `s` lists the requirements.
    pub(super) fn settle(&self, closure: &mut Closure, s: &mut CheckScratch) -> Result<(), ()> {
        if self.open.is_empty() {
            return Ok(());
        }
        let mut values: FxMap<u32, Vec<u32>> = FxMap::default();
        for (own, open) in &self.open {
            let mut given = Vec::new();
            for way in &open.ways {
                let mut holds = true;
                for &(a, b) in &way.equal {
                    let a = self.value(a, &mut values, s)?;
                    let b = self.value(b, &mut values, s)?;
                    holds &= !a.is_empty() && !b.is_empty();
                    holds &= self.covers(&a, &b, closure, s) && self.covers(&b, &a, closure, s);
                }
                if holds {
                    given.push(vec![self.value(way.bound, &mut values, s)?]);
                }
            }
            let components = open.components.iter();
            let components = components.map(|&c| self.value(c, &mut values, s));
            given.push(components.collect::<Result<_, ()>>()?);
            closure.settle(self.number(*own), &given, &mut s.work);
            closure.given.insert(self.number(*own), given);
        }
        Ok(())
    }

    /// The requirements of the regions `of` that do not hold (edge indices).
    pub(super) fn unmet_tests<T>(&self, of: &FxMap<Rg, T>, s: &mut CheckScratch) -> Vec<usize> {
        let mut closure = Closure::new(self);
        let mut values = FxMap::default();
        let mut unmet = Vec::new();
        if self.settle(&mut closure, s).is_err() {
            return unmet;
        }
        for (at, edge) in self.edges.iter().enumerate() {
            if of.contains_key(&edge.long)
                && let Ok(value) = self.value(edge.short, &mut values, s)
                && !self.covers(&[self.number(edge.long)], &value, &mut closure, s)
            {
                unmet.push(at);
            }
        }
        unmet
    }

    /// The rigid regions `rg` outlives by the body's requirements (graph
    /// numbers): itself when it is one.
    fn value(
        &self,
        rg: Rg,
        values: &mut FxMap<u32, Vec<u32>>,
        s: &mut CheckScratch,
    ) -> Result<Vec<u32>, ()> {
        let from = self.number(rg);
        if self.rigid(from) {
            return Ok(vec![from]);
        }
        if let Some(value) = values.get(&from) {
            return Ok(value.clone());
        }
        let value = self.reached(from, s)?;
        values.insert(from, value.clone());
        Ok(value)
    }

    /// The rigid regions the requirements lead to from region `start`.
    fn reached(&self, start: u32, s: &mut CheckScratch) -> Result<Vec<u32>, ()> {
        s.stamp += 1;
        s.queue.clear();
        s.queue.push(start);
        s.seen[start as usize] = s.stamp;
        let (mut out, mut head) = (Vec::new(), 0);
        while head < s.queue.len() {
            let at = s.queue[head] as usize;
            head += 1;
            let (lo, hi) = (s.start[at] as usize, s.start[at + 1] as usize);
            s.work += (hi - lo) as u64 + 1;
            if self.exhausted(s.work) {
                return Err(());
            }
            for k in lo..hi {
                let to = self.number(self.edges[s.adjacent[k] as usize].short);
                if s.seen[to as usize] != s.stamp {
                    s.seen[to as usize] = s.stamp;
                    match self.scope_of(to) {
                        // (A closure's body is no lifetime.)
                        Some(Scope::Local { .. } | Scope::Exterior { .. }) => {}
                        _ if self.rigid(to) => out.push(to),
                        _ => s.queue.push(to),
                    }
                }
            }
        }
        Ok(out)
    }

    /// Whether each of `shorter` is outlived by one of `longer`.
    fn covers(
        &self,
        longer: &[u32],
        shorter: &[u32],
        closure: &mut Closure,
        s: &mut CheckScratch,
    ) -> bool {
        shorter.iter().all(|&to| {
            (longer.iter()).any(|&u| {
                self.allowed(u, to, closure, &mut s.work)
                    || self.implied(u, to, closure, &mut s.work)
            })
        })
    }
}

impl Closure {
    /// Gives projection `own` (a graph number) its row: what one region of
    /// each list gives, for some of `given`.
    fn settle(&mut self, own: u32, given: &[Vec<Vec<u32>>], work: &mut u64) {
        let mut row = vec![0u64; self.words];
        for lists in given {
            let mut all = vec![u64::MAX; self.words];
            for list in lists {
                let mut any = vec![0u64; self.words];
                for &u in list {
                    self.add(u, &mut any, work);
                }
                all.iter_mut().zip(any).for_each(|(all, any)| *all &= any);
            }
            row.iter_mut().zip(all).for_each(|(row, all)| *row |= all);
        }
        if let Some(&at) = self.param_rows.get(&own) {
            self.sets[at as usize] = Some(row);
        }
    }

    /// Adds to `row` what rigid region `u` outlives, itself too.
    fn add(&mut self, u: u32, row: &mut [u64], work: &mut u64) {
        let universals = self.universals as u32;
        let own = match u {
            0 => Some(universals),
            u if (2..2 + universals).contains(&u) => Some(u - 2),
            _ => None,
        };
        if let Some(bit) = own {
            row[bit as usize / 64] |= 1 << (bit % 64);
        }
        let from = match u {
            0 => None,
            _ => own.or_else(|| self.param_rows.get(&u).copied()),
        };
        if let Some(from) = from {
            let given = self.of(from, work);
            row.iter_mut()
                .zip(given)
                .for_each(|(row, given)| *row |= given);
        }
    }
}
