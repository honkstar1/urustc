//! What selection found for settled applications, whose types name no
//! parameter, region, projection, opaque type or closure. No environment
//! and no use changes these answers, so the crate finds each once (rustc's
//! evaluation and projection caches): the trait goals that hold, and the
//! normal forms of associated types. `typenum`'s integers ask for each
//! hundreds of times.
//!
//! A body names types that are as good as settled to it: the lifetimes they
//! have decide no selection of its, and an opaque type is the bounds it
//! declares ([`Types::is_steady`]). What it finds for those is kept as well,
//! apart from what an instance finds.
//!
//! The answers name interned types and lists, so they are part of the type
//! table: a rollback forgets those that name something it forgets.

use super::Typed;
use super::specialize::EQUALITY_DEPTH;
use super::traits::TraitRef;
use super::ty::{List, TyId, Types};
use crate::names::FxMap;

/// How far the proof of a goal looked at the lifetime conditions of what it
/// used, the least first. A goal's settled types do not show them: `u8: C`
/// may lean on `for<'a> <u8 as A<'a>>::Out: B<'a>`.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Lifetimes {
    /// Not at all: a body's solver, whose types have none, and a proof that
    /// records no requirement.
    Ignored,
    /// As a declaration's proof does.
    Declared,
    /// As the proof of a use does, whose own lifetimes are slots.
    Used,
}

#[derive(Clone, Copy)]
enum Answer {
    /// The goal holds.
    Holds(Lifetimes),
    /// The normal form of an associated type.
    Is(TyId),
    /// Whether the goal may hold ([`Typed::goal_may_hold`]), asked while so
    /// many equalities are judged: 0 if it was not asked, `n + 1`
    /// if it may as far as a search of `n` more levels sees, and `-n - 1` if
    /// such a search refutes it.
    May([i8; EQUALITY_DEPTH as usize + 1]),
}

/// Whose question an answer is to, beside its trait or associated type and
/// its types.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Asked {
    /// Anyone's: the types are settled.
    Settled,
    /// Anyone's, for a normal form that keeps the lifetimes its definition
    /// binds: `type F = fn(&u8) -> &u8` is a `for<'a> fn(&'a u8) -> &'a u8`
    /// there, and names `'static` with its regions erased.
    Keeping,
    /// A body's, about types that are steady to it.
    Body,
    /// The search of candidates that may apply: a body's, an instance's
    /// under assumptions (`!auto_impl_fails`), or an instance's without
    /// assumptions (`auto_holds`).
    May,
    InstanceMay,
    InstanceMayAuto,
}

type Key = (u32, List, Asked);

#[derive(Default, Clone)]
pub struct Settled {
    /// Whether answers are kept: once the crate's impls and predicates are
    /// recorded, and not in a view that lists what each selection interns.
    pub(super) kept: bool,
    /// Whether the crate's instances are formed ([`Typed::form_instances`]).
    pub(super) instances: bool,
    /// By a trait and its goal's types, or an associated type and its trait
    /// application's.
    known: FxMap<Key, Answer>,
    /// The keys, in the order they were added.
    order: Vec<Key>,
}

impl Settled {
    fn add(&mut self, key: Key, answer: Answer) {
        if self.known.insert(key, answer).is_none() {
            self.order.push(key);
        }
    }

    pub(super) fn mark(&self) -> usize {
        self.order.len()
    }

    /// Forgets the answers added since `mark` that name a type or list past
    /// the extents `kinds` and `lists`.
    pub(super) fn rollback(&mut self, mark: usize, kinds: usize, lists: usize) {
        let mut kept = mark;
        for at in mark..self.order.len() {
            let key = self.order[at];
            let stays = match self.known[&key] {
                Answer::Holds(_) | Answer::May(_) => true,
                Answer::Is(value) => (value as usize) < kinds,
            };
            if stays && (key.1.0 as usize) < lists {
                self.order[kept] = key;
                kept += 1;
            } else {
                self.known.remove(&key);
            }
        }
        self.order.truncate(kept);
    }
}

impl Typed {
    /// Says whether the crate's instances are being formed. Every body is
    /// typed then, so that closures are settled, and the lifetimes that are
    /// left are bound in a type itself, as a function item's are.
    pub fn form_instances(&mut self, forming: bool) {
        self.concrete_outputs = forming;
        self.types.settled.instances = forming;
    }

    /// Runs `f` with the settled-instance caches active (all bodies,
    /// closures, opaque bounds and impls are finalized) without changing
    /// [`Self::concrete_outputs`].
    pub fn with_settled_instances<R>(&mut self, f: impl FnOnce(&mut Self) -> R) -> R {
        let outer = std::mem::replace(&mut self.types.settled.instances, true);
        let out = f(self);
        self.types.settled.instances = outer;
        out
    }
}

impl Types {
    /// Whether every type of `items` is settled.
    pub fn are_settled(&self, items: &[TyId]) -> bool {
        items.iter().all(|&t| self.is_settled(t))
    }

    /// Whether the goal that trait `def` applies to `items` is known to hold,
    /// by a proof that looked at lifetimes as far as `far`: a settled one, or
    /// a steady one if nothing asks for its lifetimes.
    pub fn is_known(&self, def: u32, items: &[TyId], far: Lifetimes) -> bool {
        let asked = match self.are_settled(items) {
            true => Asked::Settled,
            false if far == Lifetimes::Ignored && self.are_steady(items) => Asked::Body,
            false => return false,
        };
        let answer = (self.find_list(items)).and_then(|l| self.settled.known.get(&(def, l, asked)));
        matches!(answer, Some(&Answer::Holds(known)) if known >= far)
    }

    /// Records that a goal of settled types holds, or one of steady types by
    /// a proof that ignored their lifetimes.
    pub fn set_known(&mut self, def: u32, items: &[TyId], far: Lifetimes) {
        if self.settled.kept && !self.is_known(def, items, far) {
            let list = self.intern_list(items);
            let key = (def, list, self.asked(list));
            self.settled.add(key, Answer::Holds(far));
        }
    }

    /// Whether every type of `items` is steady ([`Types::is_steady`]).
    pub fn are_steady(&self, items: &[TyId]) -> bool {
        items.iter().all(|&t| self.is_steady(t))
    }

    /// Whether what a body finds for the type is kept, if not what anyone
    /// does ([`Types::is_settled`]).
    pub fn is_steady(&self, ty: TyId) -> bool {
        !self.settled.instances && !self.is_open(ty) || self.is_settled(ty)
    }

    fn asked(&self, targs: List) -> Asked {
        match self.are_settled(self.list(targs)) {
            true => Asked::Settled,
            false => Asked::Body,
        }
    }

    fn value_key(&self, def: u32, targs: List, keeping: bool) -> Key {
        match keeping {
            true => (def, targs, Asked::Keeping),
            false => (def, targs, self.asked(targs)),
        }
    }

    /// The normal form found for associated type `def` of the steady
    /// application `targs`, `keeping` its lifetimes or erasing them.
    pub fn known_value(&self, def: u32, targs: List, keeping: bool) -> Option<TyId> {
        match self.settled.known.get(&self.value_key(def, targs, keeping)) {
            Some(&Answer::Is(value)) => Some(value),
            _ => None,
        }
    }

    /// Records the normal form of [`Types::known_value`].
    pub fn set_known_value(&mut self, def: u32, targs: List, keeping: bool, value: TyId) {
        let key = self.value_key(def, targs, keeping);
        self.settled.add(key, Answer::Is(value));
    }

    fn may_key(&self, def: u32, items: List, assumed: bool) -> Key {
        match (self.settled.instances, assumed) {
            (true, true) => (def, items, Asked::InstanceMay),
            (true, false) => (def, items, Asked::InstanceMayAuto),
            (false, _) => (def, items, Asked::May),
        }
    }

    /// Whether the goal that trait `def` applies to the steady `items` may
    /// hold, if a search says so that went `levels` deep or whose answer is
    /// that one's: a deeper search only refutes more. `probes` is how many
    /// equalities are being judged, one through the other. `assumed` is
    /// whether the check runs under an assumption environment.
    pub fn known_may(
        &self,
        def: u32,
        items: &[TyId],
        levels: u32,
        probes: u8,
        assumed: bool,
    ) -> Option<bool> {
        self.known_may_raw(def, items, levels, probes, assumed)
            .map(|a| a > 0)
    }

    /// Raw signed level recorded for [`Types::known_may`], when applicable at
    /// `levels` (`> 0` holds/incomplete up to `answer - 1`, `< 0` refuted at
    /// `-answer - 1` or more).
    pub(super) fn known_may_raw(
        &self,
        def: u32,
        items: &[TyId],
        levels: u32,
        probes: u8,
        assumed: bool,
    ) -> Option<i8> {
        let items = self.find_list(items)?;
        match self.settled.known.get(&self.may_key(def, items, assumed)) {
            Some(&Answer::May(answers)) => {
                let (answer, levels) = (answers[usize::from(probes)], levels as i8);
                match answer {
                    1.. if levels < answer => Some(answer),
                    ..=-1 if levels >= -answer - 1 => Some(answer),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// Records the answer of [`Types::known_may`].
    pub fn set_may(
        &mut self,
        def: u32,
        items: &[TyId],
        levels: u32,
        probes: u8,
        assumed: bool,
        may: bool,
    ) {
        let items = self.intern_list(items);
        let key = self.may_key(def, items, assumed);
        let mut answers = match self.settled.known.get(&key) {
            Some(&Answer::May(answers)) => answers,
            _ => [0; EQUALITY_DEPTH as usize + 1],
        };
        let far = levels as i8 + 1;
        answers[usize::from(probes)] = if may { far } else { -far };
        self.settled.add(key, Answer::May(answers));
    }

    /// Whether assumption `a` could decide a goal of settled types: it names
    /// no parameter itself.
    pub fn is_closed_assumption(&self, a: &TraitRef) -> bool {
        (self.list(a.targs).first()).is_some_and(|&t| !self.has_params(t))
    }
}

#[cfg(test)]
mod tests {
    use super::super::ty::{BOOL, U8, U32};
    use super::*;

    #[test]
    fn a_rollback_forgets_what_named_the_forgotten() {
        let mut types = Types::new();
        types.settled.kept = true;
        let ignored = Lifetimes::Ignored;
        types.set_known(7, &[U8], ignored);
        let outer = types.mark();
        let old = types.intern_list(&[U8]);
        types.set_known(8, &[U8], ignored);
        types.set_known_value(9, old, false, U32);
        let pair = types.tuple(&[U8, BOOL]);
        let inner = types.mark();
        types.set_known(7, &[pair], ignored);
        types.set_known_value(10, old, false, pair);
        let triple = types.tuple(&[U8, U8, U8]);
        types.set_known_value(11, old, false, triple);
        types.rollback(inner);
        // The pair is still there, the list of it and the triple are not.
        assert!(!types.is_known(7, &[pair], ignored));
        assert_eq!(types.known_value(10, old, false), Some(pair));
        assert_eq!(types.known_value(11, old, false), None);
        types.rollback(outer);
        assert_eq!(types.known_value(10, old, false), None);
        assert_eq!(types.known_value(9, old, false), Some(U32));
        assert!(types.is_known(7, &[U8], ignored) && types.is_known(8, &[U8], ignored));
        assert!(!types.is_known(9, &[U8], ignored));
    }

    #[test]
    fn a_value_with_lifetimes_is_not_the_erased_one() {
        let mut types = Types::new();
        types.settled.kept = true;
        let of = types.intern_list(&[U8]);
        types.set_known_value(9, of, false, U32);
        assert_eq!(types.known_value(9, of, true), None);
        types.set_known_value(9, of, true, BOOL);
        assert_eq!(types.known_value(9, of, true), Some(BOOL));
        assert_eq!(types.known_value(9, of, false), Some(U32));
    }

    #[test]
    fn a_search_answers_what_it_went_deep_enough_for() {
        let mut types = Types::new();
        let ask = |types: &Types, levels, probes, assumed| {
            types.known_may(7, &[U8], levels, probes, assumed)
        };
        types.set_may(7, &[U8], 3, 0, true, true);
        assert_eq!(ask(&types, 3, 0, true), Some(true));
        assert_eq!(ask(&types, 0, 0, true), Some(true));
        assert_eq!(ask(&types, 4, 0, true), None);
        assert_eq!(ask(&types, 3, 1, true), None);
        types.set_may(7, &[U8], 4, 0, true, false);
        assert_eq!(ask(&types, 4, 0, true), Some(false));
        assert_eq!(ask(&types, 8, 0, true), Some(false));
        assert_eq!(ask(&types, 3, 0, true), None);
        types.settled.instances = true;
        assert_eq!(ask(&types, 4, 0, true), None);
        // Instance-time checks without assumptions stay separate from assumed ones.
        types.set_may(7, &[U8], 4, 0, false, true);
        assert_eq!(ask(&types, 4, 0, false), Some(true));
        assert_eq!(ask(&types, 4, 0, true), None);
    }

    #[test]
    fn a_proof_answers_only_what_it_looked_at() {
        let mut types = Types::new();
        types.settled.kept = true;
        types.set_known(7, &[U8], Lifetimes::Ignored);
        assert!(!types.is_known(7, &[U8], Lifetimes::Declared));
        types.set_known(7, &[U8], Lifetimes::Used);
        types.set_known(7, &[U8], Lifetimes::Ignored);
        assert!(types.is_known(7, &[U8], Lifetimes::Declared));
    }
}
