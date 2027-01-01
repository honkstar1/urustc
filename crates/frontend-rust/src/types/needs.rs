//! What a recording of proofs requires of lifetimes, with the auto trait
//! goals whose own requirements are among them.
//!
//! A future holds what its suspensions hold, other futures among that, and a
//! proof of `Send` of one records what it needs of each. Without this list
//! the proofs of `n` functions that await each other behind `Box::pin` would
//! visit each one once for every way to it, though its requirements are
//! already recorded.

use super::declregions::Need;
use super::provisional::AutoGoal;
use crate::names::FxMap;
use std::ops::{Deref, DerefMut, RangeFrom};

/// A goal whose proof is done, its requirements among the first `end`.
#[derive(Clone, Copy, Debug)]
struct Met {
    end: usize,
    /// Whether it holds. It leans on a goal that is still being proved
    /// otherwise ([`super::provisional`]).
    holds: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Needs {
    list: Vec<Need>,
    met: FxMap<AutoGoal, Met>,
    /// Those goals, `end` ascending.
    order: Vec<(usize, AutoGoal)>,
    /// The stack index from which on goals are proved for this recording.
    from: Option<usize>,
}

impl Needs {
    /// A recording that begins below `from` goals under way.
    pub(super) fn below(from: usize) -> Needs {
        Needs {
            from: Some(from),
            ..Needs::default()
        }
    }

    /// Whether the requirements of what the goal at stack index `at` met are
    /// recorded here.
    pub(super) fn covers(&self, at: usize) -> bool {
        self.from.is_some_and(|from| at >= from)
    }

    /// Records that `goal`'s proof is done, its requirements recorded.
    pub(super) fn meet(&mut self, goal: AutoGoal, holds: bool) {
        let end = self.list.len();
        self.met.insert(goal, Met { end, holds });
        self.order.push((end, goal));
    }

    /// Whether the requirements of `goal`'s proof are recorded, and whether
    /// it holds then.
    pub(super) fn known(&self, goal: AutoGoal) -> Option<bool> {
        match self.met.is_empty() {
            true => None,
            false => self.met.get(&goal).map(|met| met.holds),
        }
    }

    /// Drops the requirements from `len` on, with the goals that have one.
    pub(super) fn truncate(&mut self, len: usize) {
        self.list.truncate(len);
        while let Some(&(end, goal)) = self.order.last()
            && end > len
        {
            self.order.pop();
            // (One proved again after it lost some has a later entry.)
            if self.met.get(&goal).is_some_and(|met| met.end == end) {
                self.met.remove(&goal);
            }
        }
    }

    /// Takes the requirements from `range` on.
    pub(super) fn drain(&mut self, range: RangeFrom<usize>) -> std::vec::IntoIter<Need> {
        let taken = self.list.split_off(range.start);
        self.truncate(range.start);
        taken.into_iter()
    }
}

impl From<Vec<Need>> for Needs {
    fn from(list: Vec<Need>) -> Self {
        Needs {
            list,
            ..Needs::default()
        }
    }
}

impl From<Needs> for Vec<Need> {
    fn from(needs: Needs) -> Self {
        needs.list
    }
}

impl Deref for Needs {
    type Target = Vec<Need>;

    fn deref(&self) -> &Vec<Need> {
        &self.list
    }
}

impl DerefMut for Needs {
    fn deref_mut(&mut self) -> &mut Vec<Need> {
        &mut self.list
    }
}

impl IntoIterator for Needs {
    type Item = Need;
    type IntoIter = std::vec::IntoIter<Need>;

    fn into_iter(self) -> Self::IntoIter {
        self.list.into_iter()
    }
}

#[cfg(test)]
mod tests {
    use super::{Need, Needs};
    use crate::types::RNode;
    use crate::types::ty::Region;

    fn need() -> Need {
        let any = RNode::Region(Region::STATIC);
        Need {
            long: any,
            short: any,
            file: 0,
            node: 0,
            message: "",
            deferred: false,
        }
    }

    #[test]
    fn goals_go_with_their_requirements() {
        let mut needs = Needs::below(2);
        assert!(needs.covers(2) && !needs.covers(1) && !Needs::default().covers(0));
        needs.meet((1, 10), true);
        needs.push(need());
        needs.meet((1, 11), false);
        needs.push(need());
        needs.meet((1, 12), true);
        assert_eq!(needs.known((1, 11)), Some(false));
        needs.truncate(1);
        assert_eq!((needs.len(), needs.known((1, 12))), (1, None));
        assert_eq!(needs.known((1, 11)), Some(false));
        // It leaned on a goal that holds now.
        needs.meet((1, 11), true);
        assert_eq!(needs.known((1, 11)), Some(true));
        assert_eq!(needs.drain(0..).count(), 1);
        assert_eq!(needs.known((1, 11)), None);
        // One that requires nothing stays.
        assert_eq!(needs.known((1, 10)), Some(true));
    }

    #[test]
    fn a_later_proof_has_the_later_end() {
        let mut needs = Needs::default();
        needs.meet((1, 10), false);
        needs.push(need());
        needs.meet((1, 10), true);
        needs.truncate(0);
        assert_eq!(needs.known((1, 10)), None);
    }
}
