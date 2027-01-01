//! Auto trait goals proved while they lean on goals still being proved
//! (`markers/recursive-inputs/`, `sibling-fields/`): auto traits are
//! coinductive, so a goal that repeats one above it holds as long as that
//! one does. Such a proof is reused within its search (rustc's
//! provisional evaluation cache), without which N types whose
//! implementations each ask two markers of the next cost 2^N selections.
//!
//! The goals being proved are a stack; an entry is recorded when its goal
//! leaves the stack leaning on a lower one. When a goal leaves the stack
//! - failed, every entry recorded since it joined is discarded;
//! - proved and leaning on nothing below it, those entries are proved;
//! - proved and leaning on a lower goal, they lean on that goal with it.
//!
//! The entries that lean on one goal are therefore a run at the end, so
//! the runs, not the entries, name the goals they lean on, and each is
//! merged once.
//!
//! A goal that repeats one above it through an ordinary trait's fails here;
//! [`super::fulfill`] then decides the goal the search began with.

use super::traits::TraitRef;
use super::ty::TyId;
use crate::names::{FxMap, FxSet};

/// An auto trait and the type it is asked of.
pub(super) type AutoGoal = (u32, TyId);

#[derive(Clone, Default)]
pub(super) struct Provisional {
    /// The proved goals, in the order they left the stack.
    entries: Vec<AutoGoal>,
    at: FxMap<AutoGoal, u32>,
    /// Each run's first entry and the lowest stack index it leans on.
    runs: Vec<(u32, usize)>,
    /// The type table's rollback generation the entries were made in.
    generation: u32,
    /// Whether a goal of this search repeated one through an ordinary
    /// trait's.
    pub(super) mixed: bool,
    /// Whether an ordinary trait's goal used a proof that leans on a goal
    /// below it.
    pub(super) crossed: bool,
}

impl Provisional {
    /// Forgets the entries a rollback may have renumbered; the count of
    /// those left, which a goal joining the stack keeps.
    pub(super) fn mark(&mut self, generation: u32) -> usize {
        if self.generation != generation {
            self.discard(0);
            self.generation = generation;
        }
        self.entries.len()
    }

    /// The lowest stack index `goal`'s proof leans on.
    pub(super) fn leans_on(&self, goal: AutoGoal, generation: u32) -> Option<usize> {
        if self.entries.is_empty() || self.generation != generation {
            return None;
        }
        let at = *self.at.get(&goal)?;
        let run = self.runs.partition_point(|r| r.0 <= at) - 1;
        Some(self.runs[run].1)
    }

    /// Records `goal`, which left the stack leaning on index `lowest`,
    /// with the entries recorded since `mark`.
    pub(super) fn keep(&mut self, mark: usize, goal: AutoGoal, lowest: usize) {
        let mark = mark.min(self.entries.len());
        while self.runs.last().is_some_and(|r| r.0 as usize >= mark) {
            self.runs.pop();
        }
        self.runs.push((mark as u32, lowest));
        self.at.insert(goal, self.entries.len() as u32);
        self.entries.push(goal);
    }

    /// Forgets the entries recorded since `mark`.
    pub(super) fn discard(&mut self, mark: usize) {
        self.settle(mark, |_| {});
    }

    /// Hands the entries recorded since `mark`, now proved, to `proved`.
    pub(super) fn settle(&mut self, mark: usize, mut proved: impl FnMut(AutoGoal)) {
        while self.entries.len() > mark {
            let goal = self.entries.pop().expect("an entry past the mark");
            self.at.remove(&goal);
            proved(goal);
        }
        while self.runs.last().is_some_and(|r| r.0 as usize >= mark) {
            self.runs.pop();
        }
    }
}

/// The component types that the structural proofs under way met before they
/// asked a goal of its own, each with the stack index of its proof's goal:
/// it holds as long as that goal does, as a goal that repeats one of the
/// stack. Expanding it again below would ask the rest of its components
/// there, one goal deeper for each type of a recursive group (rustc's
/// components are goals themselves).
#[derive(Clone, Default)]
pub(super) struct Components {
    at: FxMap<AutoGoal, u32>,
    order: Vec<AutoGoal>,
}

impl super::extent::Extent for Components {
    fn extent(&self) -> u64 {
        self.order.len() as u64
    }
}

impl Components {
    /// How many there are, which a proof that starts keeps.
    pub(super) fn mark(&self) -> usize {
        self.order.len()
    }

    /// Joins the types `met` by the proof of trait `trait_def` whose goal is
    /// at stack index `goal`, leaving none.
    pub(super) fn join(&mut self, trait_def: u32, met: &mut Vec<TyId>, goal: usize) {
        for ty in met.drain(..) {
            self.at.entry((trait_def, ty)).or_insert_with(|| {
                self.order.push((trait_def, ty));
                goal as u32
            });
        }
    }

    /// The stack index of the goal whose proof met `goal`.
    pub(super) fn met(&self, goal: AutoGoal) -> Option<usize> {
        match self.order.is_empty() {
            true => None,
            false => self.at.get(&goal).map(|&at| at as usize),
        }
    }

    /// Forgets those joined since `mark`, whose proofs ended.
    pub(super) fn leave(&mut self, mark: usize) {
        for goal in self.order.drain(mark..) {
            self.at.remove(&goal);
        }
    }
}

/// The proved auto trait goals of global types that may rest on an
/// assumption of one: they hold under the same assumptions only. Without
/// them a search under such an assumption proves each goal again wherever
/// it is asked, 2^N times below N types that each ask two markers.
#[derive(Clone, Default)]
pub(super) struct Assumed {
    proved: FxSet<AutoGoal>,
    env: Vec<TraitRef>,
    /// The type table's rollback generation they were proved in.
    generation: u32,
}

impl Assumed {
    /// Whether `goal` is proved under the assumptions `env`.
    pub(super) fn holds(&self, goal: AutoGoal, env: &[TraitRef], generation: u32) -> bool {
        !self.proved.is_empty()
            && self.generation == generation
            && self.proved.contains(&goal)
            && self.env == env
    }

    /// Adds `goals`, proved under the assumptions `env`.
    pub(super) fn add(
        &mut self,
        goals: impl IntoIterator<Item = AutoGoal>,
        env: &[TraitRef],
        generation: u32,
    ) {
        if self.generation != generation || self.env != env {
            self.proved.clear();
            self.env.clear();
            self.env.extend_from_slice(env);
            self.generation = generation;
        }
        self.proved.extend(goals);
    }
}

#[cfg(test)]
mod tests {
    use super::{Assumed, Components, Provisional};
    use crate::types::traits::TraitRef;
    use crate::types::ty::List;

    #[test]
    fn assumed_proofs_end_with_their_assumptions() {
        let clause = |def| TraitRef {
            def,
            args: List::EMPTY,
            targs: List::EMPTY,
        };
        let mut a = Assumed::default();
        a.add([(1, 10)], &[clause(5)], 0);
        assert!(a.holds((1, 10), &[clause(5)], 0));
        assert!(!a.holds((1, 10), &[clause(6)], 0));
        assert!(!a.holds((1, 10), &[clause(5)], 1));
        a.add([(1, 11)], &[clause(6)], 0);
        assert!(!a.holds((1, 10), &[clause(6)], 0));
        assert!(a.holds((1, 11), &[clause(6)], 0));
    }

    #[test]
    fn components_end_with_their_proof() {
        let mut c = Components::default();
        let outer = c.mark();
        c.join(1, &mut vec![10, 11], 0);
        let inner = c.mark();
        c.join(1, &mut vec![11, 12], 2);
        assert_eq!(c.met((1, 11)), Some(0));
        assert_eq!(c.met((1, 12)), Some(2));
        assert_eq!(c.met((2, 11)), None);
        c.leave(inner);
        assert_eq!((c.met((1, 11)), c.met((1, 12))), (Some(0), None));
        c.leave(outer);
        assert_eq!(c.met((1, 10)), None);
    }

    #[test]
    fn runs_merge_and_settle() {
        let mut p = Provisional::default();
        let outer = p.mark(0);
        p.keep(outer, (1, 10), 2);
        let inner = p.mark(0);
        p.keep(inner, (1, 11), 3);
        assert_eq!(p.leans_on((1, 10), 0), Some(2));
        assert_eq!(p.leans_on((1, 11), 0), Some(3));
        // The goal at index 3 leaves leaning on index 1.
        p.keep(inner, (1, 12), 1);
        assert_eq!(p.leans_on((1, 11), 0), Some(1));
        assert_eq!(p.leans_on((1, 10), 0), Some(2));
        // A failure discards what was recorded under it alone.
        p.discard(inner);
        assert_eq!(p.leans_on((1, 11), 0), None);
        assert_eq!(p.leans_on((1, 10), 0), Some(2));
        let mut proved = Vec::new();
        p.settle(outer, |g| proved.push(g));
        assert_eq!(proved, [(1, 10)]);
        assert_eq!(p.leans_on((1, 10), 0), None);
    }

    #[test]
    fn a_rollback_forgets() {
        let mut p = Provisional::default();
        p.keep(0, (1, 10), 0);
        assert_eq!(p.leans_on((1, 10), 1), None);
        assert_eq!(p.mark(1), 0);
        assert_eq!(p.leans_on((1, 10), 1), None);
    }
}
