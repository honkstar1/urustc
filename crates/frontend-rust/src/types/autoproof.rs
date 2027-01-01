//! Structural proofs of auto trait goals: a type that no impl of an auto
//! trait names meets the trait through its component types (rustc's
//! structural candidate), the library's pointer rules deciding pointers
//! and references ([`super::autotraits`]). Auto traits are coinductive:
//! a committed auto condition that repeats a committed ancestor holds,
//! and a chain that never repeats overflows at rustc's recursion limit.

use super::body::Body;
use super::infer::{T, View};
use super::provisional::AutoGoal;
use super::settled::Lifetimes;
use super::solve::{Commit, EXHAUSTED, Outcome, UNPROVED};
use super::traits::TraitRef;
use super::ty::{Region, Subst, TyId, TyKind, Types};
use super::{Cx, TResult};
use crate::names::{FxMap, NONE};
use crate::syntax::NodeId;

/// The component types an auto trait's structural proof expands at most.
pub(super) const AUTO_COMPONENTS: usize = 1 << 16;
/// The conditions of one use, at most, that lie more than [`SPREAD_LEVEL`]
/// others below its goal, or below another at all for a type that is not
/// known.
const SPREAD: u32 = 1 << 14;
const SPREAD_LEVEL: u32 = 8;

/// What an active goal keeps to be taken off ([`Body::leave_goal`]).
pub(super) struct Entered {
    /// The provisional proofs recorded before it.
    mark: usize,
    /// The [`Body::cycles`] it interrupts.
    outer: Option<usize>,
    /// The waits (a leaked opaque type, a closure) counted before it: a
    /// proof that waited is none to record.
    waits: (usize, u32),
}

/// Whether the components of a type of kind `kind` are what a declaration
/// states over its own parameters: an aggregate's fields, a closure's
/// environment and an opaque type's hidden one.
fn states_parts(kind: TyKind) -> bool {
    matches!(
        kind,
        TyKind::Adt { .. } | TyKind::Closure { .. } | TyKind::Opaque { .. }
    )
}

impl Body<'_, '_> {
    /// Whether the committed condition being selected repeats one of its
    /// committed auto trait ancestors (`Some(true)`: a coinductive cycle
    /// holds) or descends past rustc's recursion limit (`Some(false)`: a
    /// chain whose conditions never repeat, as fresh impl lifetimes make
    /// `impl<'a> Unpin for W<'a> where W<'a>: Unpin` overflow). A
    /// committed auto trait condition equal to a committed ancestor
    /// closes a coinductive cycle: it holds (rustc's fulfillment cycle;
    /// `impl Unpin for W where W: Unpin`). Its `key` is its complete
    /// arguments; an `opened` one (a quantified condition's local `Self`,
    /// whose types its proof interns) meets its ancestors structurally,
    /// interning nothing (`impl<T> Unpin for W<T> where for<'a> W<T>:
    /// Unpin` re-selected its condition without end in the semantic
    /// typing).
    pub(super) fn committed_auto_cycle(
        &mut self,
        trait_def: u32,
        targs: &[T],
        (key, opened): (Option<&[TyId]>, bool),
        fresh: bool,
    ) -> Option<Outcome> {
        if !self.cx.out.traits.is_auto(trait_def) {
            return None;
        }
        let ancestor = match key {
            Some(k) => self.auto_ancestor(trait_def, |_, a| a == k, fresh),
            None if opened => self.auto_ancestor(trait_def, |b, a| b.same_goal(a, targs), fresh),
            None => None,
        };
        ancestor.map(|holds| {
            if holds {
                Outcome::Proved
            } else {
                Outcome::Failed
            }
        })
    }

    fn auto_ancestor(
        &mut self,
        trait_def: u32,
        mut same: impl FnMut(&mut Self, &[TyId]) -> bool,
        fresh: bool,
    ) -> Option<bool> {
        let mut group = self.autos.group;
        let mut depth = 0;
        while group != 0 {
            let (parent, def, k, was_fresh) = self.autos.commits.get(&group)?;
            let parent = *parent;
            if !fresh && !*was_fresh && *def == trait_def {
                let k = k.clone();
                if same(self, &k) {
                    return Some(true);
                }
            }
            depth += 1;
            if depth > self.cx.out.types.recursion_limit {
                return Some(false);
            }
            group = parent;
        }
        None
    }

    /// Whether goal arguments `targs`, with no unbound variable, are the
    /// complete `key`'s types, regions aside; it interns nothing.
    fn same_goal(&mut self, key: &[TyId], targs: &[T]) -> bool {
        if key.len() != targs.len() || targs.iter().any(|&t| self.has_vars(t)) {
            return false;
        }
        self.inf.probe();
        let same = key
            .iter()
            .zip(targs)
            .all(|(&k, &t)| self.inf.unify(T::canon(k), t, &self.cx.out.types).is_ok());
        self.inf.rollback();
        same
    }

    /// Marks the auto trait conditions committed impl `imp` pushed from
    /// goal `first` on that name its lifetimes (each pushes one goal, in
    /// order; equalities push none).
    pub(super) fn note_fresh_conditions(&mut self, imp: u32, preds: &[TraitRef], first: usize) {
        let count = self.cx.out.traits.impls[imp as usize].lifetimes;
        if count == 0 {
            return;
        }
        let traits = &self.cx.out.traits;
        let conditions = preds.iter().filter(|p| !traits.is_equality(p.def));
        for (p, at) in conditions.zip(first..self.goals.len()) {
            if traits.is_auto(p.def)
                && super::autotraits::names_impl_lifetime(&self.cx.out.types, *p, count)
            {
                self.autos.fresh_goals.insert(self.goals[at].serial, ());
            }
        }
    }

    /// The outcome of goal `key` proved before, or asked while it is
    /// being proved.
    pub(super) fn repeated_goal(
        &mut self,
        key: &(u32, Vec<TyId>),
        commit: Option<Commit>,
    ) -> Option<Outcome> {
        if self.auto_known(key, commit) {
            return Some(Outcome::Proved);
        }
        let at = (self.active.iter()).position(|a| a == key && !a.1.is_empty())?;
        // A cycle of auto trait goals is coinductive: it holds (rustc;
        // `struct S(W<S>)` with `impl<T: A> A for W<T>`).
        let traits = &self.cx.out.traits;
        if !self.active[at..].iter().all(|a| traits.is_auto(a.0)) {
            self.autos.provisional.mixed = true;
            return Some(Outcome::Failed);
        }
        self.cycles = Some(self.cycles.map_or(at, |c| c.min(at)));
        Some(Outcome::Proved)
    }

    /// What selection makes of trait `trait_def` over `targs`, `depth`
    /// goals into a search, applying the implementation for real at a
    /// `commit`.
    pub fn select_goal(
        &mut self,
        trait_def: u32,
        targs: &[T],
        depth: u32,
        commit: Option<Commit>,
    ) -> TResult<Outcome> {
        if depth > 0 || !self.active.is_empty() {
            return self.select_active(trait_def, targs, depth, commit);
        }
        let search = &mut self.autos.provisional;
        (search.mixed, search.crossed) = (false, false);
        let outcome = self.select_active(trait_def, targs, depth, commit)?;
        let search = &self.autos.provisional;
        let held = match outcome {
            Outcome::Proved if search.crossed => true,
            Outcome::Failed if search.mixed => false,
            _ => return Ok(outcome),
        };
        Ok(match self.fulfills(trait_def, targs, commit, held)? {
            true => Outcome::Proved,
            false => Outcome::Failed,
        })
    }

    /// How many commits the conditions of impl `imp` that goal `trait_def` of
    /// `self_ty` commits lie below a use's own goal: one more than that goal
    /// does. A chain past the recursion limit overflows (rustc's E0275;
    /// `traits/inductive-overflow/simultaneous`: `impl<T: A> B for T` and
    /// `impl<T: B> A for T` for an integer variable committed conditions
    /// forever, no complete goal repeating). An auto trait's own ancestor
    /// check reports a complete chain first ([`Body::auto_ancestor`]; `cycle-swap`).
    pub(super) fn condition_nesting(
        &mut self,
        node: NodeId,
        (trait_def, imp): (u32, u32),
        self_ty: T,
    ) -> TResult<u32> {
        let parent = self.autos.nesting.get(&self.autos.group);
        let level = parent.map_or(0, |p| p.level) + 1;
        let limit = match self.cx.out.traits.is_auto(trait_def) {
            true => self.cx.out.types.recursion_limit.saturating_add(2),
            false => self.cx.out.types.recursion_limit,
        };
        if level > limit {
            // Conditions on a number of no type yet only repeat.
            let message = match self.view(self_ty) {
                View::Var(_) => UNPROVED,
                _ => EXHAUSTED,
            };
            return Err(self.error(node, message));
        }
        // Each condition can have several of its own (`impl<T, U> Tr for
        // W<(W<T>, W<U>)> where W<T>: Tr, W<U>: Tr` for `W<_>`): their
        // number runs away long before their depth does, for an implementation
        // with thirty conditions at the fourth level.
        if level > SPREAD_LEVEL || level > 1 && self.has_vars(self_ty) {
            let below = self.autos.spread.entry(node).or_insert(0);
            let traits = &self.cx.out.traits;
            let own = traits.preds_of(traits.impls[imp as usize].self_def);
            *below += 1 + own.len() as u32;
            if *below > SPREAD {
                return Err(self.error(node, EXHAUSTED));
            }
        }
        Ok(level)
    }

    /// Whether a use's own goal holds whose search, or that of a condition
    /// of its implementation, met a cycle through an ordinary trait's goal
    /// ([`super::fulfill`]): goal `trait_def` of `targs`, which `held` or
    /// not, unless the condition's records name its use's.
    fn fulfills(
        &mut self,
        trait_def: u32,
        targs: &[T],
        commit: Option<Commit>,
        held: bool,
    ) -> TResult<bool> {
        let condition = commit.filter(|c| !c.top);
        let root = condition.and_then(|_| self.autos.nesting.get(&self.autos.group)?.root);
        let (def, targs) = match &root {
            Some((def, ty)) => (*def, std::slice::from_ref(ty)),
            None => (trait_def, targs),
        };
        let Some(items) = (targs.iter())
            .map(|&t| self.complete(t))
            .collect::<Option<Vec<TyId>>>()
        else {
            return Ok(held);
        };
        if held && items.iter().all(|&t| self.cx.evaluated(t)) {
            return Ok(true);
        }
        let env = self.env();
        let node = commit.map_or(self.root, |c| c.node);
        (self.cx).fulfills(&env, (def, &items, &[]), (self.file, node))
    }

    /// Whether goal `key` is an auto trait's this body proved, or proved
    /// leaning on a goal still active ([`super::provisional`]), which an
    /// ordinary trait may use. A use's own goal and the semantic view
    /// commit their implementation all the same, which their records
    /// name; a condition proved once is not (each nesting of `S<S<..>>`
    /// asks two of the next).
    fn auto_known(&mut self, key: &(u32, Vec<TyId>), commit: Option<Commit>) -> bool {
        let (trait_def, &[ty]) = (key.0, &key.1[..]) else {
            return false;
        };
        if commit.is_some_and(|c| c.top || self.cx.semantics) {
            return false;
        }
        if self
            .auto_local
            .get(&(trait_def, ty))
            .is_some_and(|known| known.0.is_empty())
        {
            return true;
        }
        if commit.is_some() {
            return false;
        }
        let generation = self.cx.out.types.rollbacks();
        let Some(at) = self.autos.provisional.leans_on((trait_def, ty), generation) else {
            return false;
        };
        let traits = &self.cx.out.traits;
        if !self.active[at..].iter().all(|a| traits.is_auto(a.0)) {
            self.autos.provisional.crossed = true;
        }
        self.cycles = Some(self.cycles.map_or(at, |c| c.min(at)));
        true
    }

    /// Joins goal `key` to the active ones.
    pub(super) fn enter_goal(&mut self, key: &(u32, Vec<TyId>)) -> Entered {
        self.active.push(key.clone());
        Entered {
            mark: (self.autos.provisional).mark(self.cx.out.types.rollbacks()),
            outer: self.cycles.take(),
            waits: (self.cx.leaks.found.len(), self.cx.closure_owed.waits),
        }
    }

    /// Takes the last active goal, `proved` or not, off them: what leaned
    /// on it is proved with it, waits for the goal it leans on, or is
    /// discarded.
    /// The goal is recorded when it holds in the whole crate
    /// ([`super::settled`]).
    pub(super) fn leave_goal(&mut self, entered: Entered, proved: bool) {
        let (trait_def, key) = self.active.pop().expect("an active goal");
        let own = self.active.len();
        let leaned = self.cycles.filter(|&c| c < own);
        self.cycles = match (entered.outer, leaned) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        };
        let goal = match key[..] {
            [ty] if self.cx.out.traits.is_auto(trait_def) => Some((trait_def, ty)),
            _ => None,
        };
        // Entries of a table since rolled back are gone.
        let mark = (self.autos.provisional)
            .mark(self.cx.out.types.rollbacks())
            .min(entered.mark);
        match (goal, leaned) {
            (Some(goal), Some(lowest)) if proved => {
                self.autos.provisional.keep(mark, goal, lowest);
            }
            (_, None)
                if proved
                    && (self.cx.leaks.found.len(), self.cx.closure_owed.waits) == entered.waits =>
            {
                let mut settled: Vec<AutoGoal> = goal.into_iter().collect();
                self.autos.provisional.settle(mark, |g| settled.push(g));
                self.settle_goals(settled);
            }
            _ => self.autos.provisional.discard(mark),
        }
        let search = &self.autos.provisional;
        if proved
            && leaned.is_none()
            && !(goal.is_some() || search.mixed || search.crossed)
            && (self.cx.leaks.found.len(), self.cx.closure_owed.waits) == entered.waits
            && !key.is_empty()
            && match self.cx.leaks.found.is_empty() {
                // (A hidden type that is waited for already is not counted.)
                true => self.cx.out.types.are_steady(&key),
                false => self.cx.out.types.are_settled(&key),
            }
            && !self.assumes_closed()
        {
            (self.cx.out.types).set_known(trait_def, &key, Lifetimes::Ignored);
        }
    }

    /// Whether goal `trait_def` over `targs` is known to hold in the whole
    /// crate or in its bodies ([`super::settled`]).
    pub(super) fn is_known_goal(&mut self, trait_def: u32, targs: &[T]) -> bool {
        if !self.cx.out.types.settled.kept {
            return false;
        }
        let mut items = crate::short::Short::<TyId, 4>::new(NONE);
        for &t in targs {
            match self.complete(t) {
                Some(t) if self.cx.out.types.is_steady(t) => items.push(t),
                _ => return false,
            }
        }
        (self.cx.out.types).is_known(trait_def, &items, Lifetimes::Ignored)
    }

    /// Whether the body assumes a trait of a type that names no parameter.
    fn assumes_closed(&mut self) -> bool {
        let env = self.env();
        env.iter()
            .any(|a| self.cx.out.types.is_closed_assumption(a))
    }

    /// Records proved auto trait goals of global types, which hold
    /// wherever this body asks them unless an assumption of a global type
    /// could decide one.
    fn settle_goals(&mut self, goals: Vec<AutoGoal>) {
        let mut assumed: Option<(u32, bool)> = None;
        for (trait_def, ty) in goals {
            if !self.global(T::canon(ty)) {
                continue;
            }
            let held = match assumed {
                Some((def, held)) if def == trait_def => held,
                _ => self.global_assumption(trait_def),
            };
            assumed = Some((trait_def, held));
            if !held {
                self.auto_local.insert((trait_def, ty), Default::default());
            }
        }
    }

    /// Auto trait `trait_def`'s goal on `self_ty`, a type no impl of the
    /// trait names: rustc's structural candidate. Each component type
    /// meets the trait: a tuple's, array's, slice's and pointer's
    /// elements, an aggregate's instantiated fields (each aggregate
    /// expanded once, so a recursive one holds, as auto traits are
    /// coinductive); primitives, numeric variables and function types
    /// hold. A parameter, a rigid projection or an aggregate with its own
    /// impl is a goal of its own; a component still inferred waits.
    pub(super) fn auto_components(
        &mut self,
        trait_def: u32,
        self_ty: T,
        depth: u32,
    ) -> TResult<Outcome> {
        // A complete goal joins the active ones, which its components may
        // repeat.
        let Some(own) = self.complete(self_ty) else {
            let outer = self.cycles.take();
            let outcome = self.auto_walk(trait_def, self_ty, depth, self.active.len());
            self.cycles = match (outer, self.cycles) {
                (Some(a), Some(b)) => Some(a.min(b)),
                (a, b) => a.or(b),
            };
            return outcome;
        };
        let key = (trait_def, vec![own]);
        if let Some(outcome) = self.repeated_goal(&key, None) {
            return Ok(outcome);
        }
        let entered = self.enter_goal(&key);
        let mark = self.autos.components.mark();
        let outcome = self.auto_walk(trait_def, self_ty, depth, self.active.len() - 1);
        self.autos.components.leave(mark);
        self.leave_goal(entered, matches!(outcome, Ok(Outcome::Proved)));
        outcome
    }

    /// [`Body::auto_components`]' walk; the goal's own active index is
    /// `own`, the next one if it is open.
    fn auto_walk(
        &mut self,
        trait_def: u32,
        self_ty: T,
        depth: u32,
        own_goal: usize,
    ) -> TResult<Outcome> {
        let top = self.complete(self_ty);
        // Whether no projection was normalized, so the frontier decides
        // the proof in every environment.
        let mut pure = true;
        let mut frontier: Vec<TyId> = Vec::new();
        let mut outcome = Outcome::Proved;
        let mut seen: FxMap<TyId, ()> = FxMap::default();
        // Those met since the last goal of its own ([`super::provisional::Components`]).
        let mut met: Vec<TyId> = Vec::new();
        // Each component with the nesting it has left before it overflows
        // rustc's recursion limit (E0275), unless an earlier proof settled
        // it: rustc evaluates a global goal (no parameter or region) as
        // one query from depth 0, and selects any other one level at a
        // time, where a component overflows one level deeper.
        // rustc caches the global ones; the nesting its other components
        // reach (`height`) bounds where a later proof may reuse this one.
        let limit = self.cx.out.types.recursion_limit;
        let first = if self.global(self_ty) {
            limit
        } else {
            limit + 1
        };
        // The frontier's goals, each proved once (a cached frontier
        // repeats its components': `A{k}(A{k-1}<T>, B{k-1}<T>)` doubled).
        let mut proved: FxMap<TyId, ()> = FxMap::default();
        let mut height = 0;
        let mut stack = vec![(self_ty, first)];
        let mut kids: Vec<T> = Vec::new();
        // Whether a library rule proved another trait of a pointee: the
        // proof then holds under this body's assumptions only. One that
        // waited on an unsettled opaque type is no proof yet.
        let mut crossed = false;
        let waits = self.cx.leaks.found.len();
        let closure_waits = self.cx.closure_owed.waits;
        // The heads of the types the assumptions say meet the trait (read
        // at the first component that may need them).
        let mut assumed: Option<Vec<u64>> = None;
        while let Some((t, room)) = stack.pop() {
            if room == 0 {
                return Ok(Outcome::Ambiguous);
            }
            let t = self.inf.shallow(t);
            let global = self.global(t);
            if !global {
                height = height.max(first - room);
            }
            kids.clear();
            let Some(c) = t.as_canon() else {
                match self.view(t) {
                    View::Var(var) if self.inf.var_kind(var) != super::infer::VarKind::General => {}
                    View::Tuple(children) => {
                        let count = self.inf.child_count(children, &self.cx.out.types);
                        kids.extend(
                            (0..count).map(|at| self.inf.child(children, &self.cx.out.types, at)),
                        );
                    }
                    View::Array(elem, _)
                    | View::ArrayN(elem, _)
                    | View::Slice(elem)
                    | View::Pattern(elem, _) => kids.push(elem),
                    View::Pointer(mutable, elem) | View::Reference(mutable, _, elem) => {
                        let kind = match self.view(t) {
                            View::Pointer(..) => TyKind::Pointer {
                                mutable,
                                pointee: NONE,
                            },
                            _ => TyKind::Reference {
                                mutable,
                                region: Region::STATIC,
                                referent: NONE,
                            },
                        };
                        match self.builtin_rule(trait_def, kind) {
                            Some(rule) => {
                                let held = self.apply_rule(rule, elem, depth)?;
                                outcome = outcome.and(held);
                                if outcome == Outcome::Failed {
                                    return Ok(outcome);
                                }
                                crossed = true;
                            }
                            None => kids.push(elem),
                        }
                    }
                    // An opaque type's hidden type meets it once its
                    // arguments are decided.
                    View::Rigid if self.inf.is_local_opaque(t) => match self.complete(t) {
                        Some(c) => stack.push((T::canon(c), room)),
                        None => outcome = outcome.and(Outcome::Ambiguous),
                    },
                    View::Never
                    | View::Prim
                    | View::Function { .. }
                    | View::FnItem(..)
                    | View::Rigid
                    | View::Len(_) => {}
                    // A closure's environment fields are its components.
                    View::Closure(id) => {
                        if !self.cx.out.types.closures[id as usize].copy_fields {
                            // Not stated yet: holds for now (a wait).
                            self.cx.closure_owed.waits += 1;
                        } else {
                            match self.complete(t) {
                                Some(c) => stack.push((T::canon(c), room)),
                                None => outcome = outcome.and(Outcome::Ambiguous),
                            }
                        }
                    }
                    View::Adt(..) => match self.complete(t) {
                        Some(c) => stack.push((T::canon(c), room)),
                        None => outcome = outcome.and(Outcome::Ambiguous),
                    },
                    View::Var(_) => outcome = outcome.and(Outcome::Ambiguous),
                }
                // A component an impl may name is a goal of its own.
                if !kids.is_empty() && self.relevant_impl(trait_def, t)? {
                    outcome = outcome.and(self.select_goal(trait_def, &[t], depth + 1, None)?);
                    kids.clear();
                }
                self.auto_push(&mut stack, &kids, false, room);
                continue;
            };
            if seen.insert(c, ()).is_some() {
                continue;
            }
            // One that a proof above met holds as long as that one's goal.
            if let Some(at) = self.open_component(trait_def, c) {
                self.cycles = Some(self.cycles.map_or(at, |low| low.min(at)));
                if proved.insert(c, ()).is_none() {
                    frontier.push(c);
                }
                continue;
            }
            if top.is_some() {
                met.push(c);
            }
            let hit = match self.cx.auto_frontiers.get(&(trait_def, c)) {
                Some(entry) => Some(entry),
                None if !self.auto_local.is_empty() => self.auto_local.get(&(trait_def, c)),
                None => None,
            };
            if let Some((known, h)) = hit {
                if !global && *h >= room {
                    return Ok(Outcome::Ambiguous);
                }
                if !global {
                    height = height.max(first - room + h);
                }
                let known = known.clone();
                if !known.is_empty() {
                    (self.autos.components).join(trait_def, &mut met, own_goal);
                }
                for &g in known.iter() {
                    if proved.insert(g, ()).is_none() {
                        frontier.push(g);
                        let held = self.select_goal(trait_def, &[T::canon(g)], depth + 1, None)?;
                        outcome = outcome.and(held);
                    }
                }
                if outcome == Outcome::Failed {
                    return Ok(outcome);
                }
                continue;
            }
            // Polymorphic recursion grows without bound.
            if seen.len() > AUTO_COMPONENTS {
                return Ok(Outcome::Ambiguous);
            }
            let own = top == Some(c);
            // A component whose head an impl of the trait may name (rustc's
            // relevant impls: `impl A for W<u8>` decides `W<u16>`, `impl<T>
            // A for &T` a reference), a parameter or a rigid projection is a
            // goal of its own; so is a pointer a library implementation
            // of a builtin auto trait decides.
            let kind = self.cx.out.types.kind(c);
            let rigid = matches!(kind, TyKind::Param { .. } | TyKind::Projection { .. });
            let rule = self.builtin_rule(trait_def, kind);
            if own && let Some(rule) = rule {
                crossed = true;
                let pointee = T::canon(super::autotraits::pointee(kind));
                (self.autos.components).join(trait_def, &mut met, own_goal);
                let held = self.apply_rule(rule, pointee, depth)?;
                outcome = outcome.and(held);
                if outcome == Outcome::Failed {
                    return Ok(outcome);
                }
                continue;
            }
            if !own
                && (rigid
                    || rule.is_some()
                    || self.relevant_impl(trait_def, T::canon(c))?
                    || self.assumed_head(&mut assumed, trait_def, c))
            {
                // (It is the goal that proves it.)
                met.retain(|&m| m != c);
                (self.autos.components).join(trait_def, &mut met, own_goal);
                if proved.insert(c, ()).is_none() {
                    frontier.push(c);
                    let held = self.select_goal(trait_def, &[T::canon(c)], depth + 1, None)?;
                    outcome = outcome.and(held);
                }
                if outcome == Outcome::Failed {
                    return Ok(outcome);
                }
                continue;
            }
            if let TyKind::Closure { id, args, targs } = self.cx.out.types.kind(c) {
                let parts = self.cx.closure_components(id, args, targs);
                kids.extend(parts.into_iter().map(T::canon));
            }
            let types = &self.cx.out.types;
            match types.kind(c) {
                TyKind::Tuple(list) => kids.extend(types.list(list).iter().map(|&x| T::canon(x))),
                TyKind::Array { elem, .. }
                | TyKind::ArrayN { elem, .. }
                | TyKind::Slice(elem)
                | TyKind::Pattern { base: elem, .. } => kids.push(T::canon(elem)),
                TyKind::Pointer { pointee, .. } => kids.push(T::canon(pointee)),
                TyKind::Reference { referent, .. } => kids.push(T::canon(referent)),
                TyKind::Adt { def, targs, .. } if def == self.cx.out.records.phantom_data => {
                    kids.extend(types.list(targs).iter().map(|&x| T::canon(x)));
                }
                TyKind::Adt { def, targs, .. } => {
                    let Some(&at) = self.cx.out.records.of_def.get(&def) else {
                        continue;
                    };
                    let args: Vec<TyId> = self.cx.out.types.list(targs).to_vec();
                    let a = self.cx.out.records.adts[at as usize];
                    for v in a.first..a.first + a.count {
                        let fields: Vec<TyId> = self
                            .cx
                            .out
                            .records
                            .variant_fields(v)
                            .iter()
                            .map(|f| f.ty)
                            .collect();
                        for f in fields {
                            let f = self.cx.out.types.subst(
                                f,
                                Subst {
                                    regions: None,
                                    types: &args,
                                },
                            );
                            kids.push(T::canon(f));
                        }
                    }
                }
                TyKind::Param { .. } | TyKind::Projection { .. } => return Ok(Outcome::Failed),
                // An opaque type meets it as its hidden type does.
                TyKind::Opaque { id, args, targs } => {
                    match self.cx.leaked_hidden(trait_def, id, (args, targs)) {
                        super::autotraits::Leaked::Hidden(hidden) => kids.push(T::canon(hidden)),
                        super::autotraits::Leaked::Fails => return Ok(Outcome::Failed),
                        super::autotraits::Leaked::Holds => {}
                    }
                }
                TyKind::Dynamic { .. } if !self.cx.out.object_meets_auto(trait_def, c) => {
                    return Ok(Outcome::Failed);
                }
                _ => {}
            }
            if states_parts(kind) && self.decide_parts(&mut kids) {
                pure = false;
            }
            self.auto_push(&mut stack, &kids, global, room);
            if outcome == Outcome::Failed {
                return Ok(outcome);
            }
        }
        // A proof without a frontier proves each global component it
        // visited; any other is recorded for its own type alone. One that
        // normalized a projection holds under the body's assumptions only
        // (each goal re-walked it: `need(x)` N times on a type of N
        // projected fields was quadratic).
        // A proved frontier of global goals decides its global components
        // too, unless an assumption or an unfinished goal (a coinductive
        // cycle's) could (rustc's evaluation cache keeps every completed
        // global goal: deeper chains reuse them).
        let finished = self.cycles.is_none_or(|c| c >= own_goal);
        let settled = frontier.is_empty()
            || (outcome == Outcome::Proved
                && finished
                && frontier.iter().all(|&g| self.global(T::canon(g)))
                && !self.global_assumption(trait_def));
        if crossed
            || self.cx.leaks.found.len() > waits
            || self.cx.closure_owed.waits != closure_waits
        {
            return Ok(outcome);
        }
        let cache = if pure {
            &mut self.cx.auto_frontiers
        } else {
            &mut self.auto_local
        };
        if settled {
            let types = &self.cx.out.types;
            let global = seen
                .into_keys()
                .filter(|&c| !types.has_params(c) && !types.has_regions(c));
            cache.extend(global.map(|c| ((trait_def, c), (Box::default(), 0))));
        }
        if let Some(c) = top {
            cache
                .entry((trait_def, c))
                .or_insert((frontier.into_boxed_slice(), height));
        }
        Ok(outcome)
    }

    /// Puts components `kids`, which a declaration states over its own
    /// parameters, in their normal form under the body's assumptions, and
    /// returns whether one named a projection. The result of a closure
    /// whose signature is still open (`Peekable<Map<I, F>>`) is a wait.
    fn decide_parts(&mut self, kids: &mut Vec<T>) -> bool {
        let mut named = false;
        kids.retain_mut(|kid| {
            let Some(f) = kid.as_canon() else {
                return true;
            };
            if !self.cx.out.types.has_projections(f) {
                return true;
            }
            named = true;
            let env = self.env();
            let f = self.cx.normalize_assuming(f, &env);
            *kid = T::canon(f);
            let waits = super::projnorm::projects_unstated(&self.cx.out.types, f);
            self.cx.closure_owed.waits += u32::from(waits);
            !waits
        });
        named
    }

    /// The index of the active goal whose structural proof met `ty`, if only
    /// auto traits' goals lie above it.
    fn open_component(&self, trait_def: u32, ty: TyId) -> Option<usize> {
        let at = self.autos.components.met((trait_def, ty))?;
        let traits = &self.cx.out.traits;
        let autos = self.active[at..].iter().all(|a| traits.is_auto(a.0));
        autos.then_some(at)
    }

    /// The library implementation of builtin auto trait `trait_def` for
    /// a pointer or reference of `kind`, if one decides it.
    fn builtin_rule(&self, trait_def: u32, kind: TyKind) -> Option<super::autotraits::Rule> {
        let index = self.cx.builtin_auto(trait_def)?;
        super::autotraits::library_rule(index, kind)
    }

    /// The outcome of library rule `rule` for a pointer to `pointee`.
    fn apply_rule(
        &mut self,
        rule: super::autotraits::Rule,
        pointee: T,
        depth: u32,
    ) -> TResult<Outcome> {
        use super::autotraits::Rule;
        match rule {
            Rule::Fails => Ok(Outcome::Failed),
            Rule::Holds => Ok(Outcome::Proved),
            Rule::Pointee(index) => {
                let def = self.cx.auto_def(index);
                self.select_goal(def, &[pointee], depth + 1, None)
            }
        }
    }

    /// Schedules a structural proof's component `kids` of a parent with
    /// `room` levels left, to be visited in order, depth first, as rustc
    /// evaluates them; a global component of a non-global parent is a
    /// query of its own.
    fn auto_push(&mut self, stack: &mut Vec<(T, u32)>, kids: &[T], parent_global: bool, room: u32) {
        let limit = self.cx.out.types.recursion_limit;
        for &k in kids.iter().rev() {
            let fresh = !parent_global && self.global(k);
            stack.push((k, if fresh { limit } else { room - 1 }));
        }
    }

    /// Whether an assumption of auto trait `trait_def` names a type of
    /// component `c`'s head: such a component is a goal of its own, which
    /// the assumption may decide (rustc's where-clause candidate: `where
    /// W<T>: Send` proves `(W<T>,): Send`). `heads` caches the
    /// assumptions' heads for the walk.
    fn assumed_head(&mut self, heads: &mut Option<Vec<u64>>, trait_def: u32, c: TyId) -> bool {
        let heads = heads.get_or_insert_with(|| {
            let env = self.env();
            let types = &self.cx.out.types;
            env.iter()
                .filter(|a| a.def == trait_def)
                .filter_map(|a| {
                    types
                        .list(a.targs)
                        .first()
                        .and_then(|&s| super::traits::head_key(types, s))
                })
                .collect()
        });
        !heads.is_empty()
            && super::traits::head_key(&self.cx.out.types, c).is_some_and(|k| heads.contains(&k))
    }

    /// Whether auto trait `trait_def` has an impl that may name `t`'s
    /// head (rustc's relevant impls, which rule out its structural
    /// candidate): a blanket one, or one of that head.
    pub(super) fn relevant_impl(&mut self, trait_def: u32, t: T) -> TResult<bool> {
        let head = self.view_head(t);
        self.cx.ready_trait_for(trait_def, head)?;
        Ok(self.cx.out.traits.relevant(trait_def, head))
    }

    /// Whether the body assumes `trait_def` of a global type.
    fn global_assumption(&mut self, trait_def: u32) -> bool {
        let env = self.env();
        let types = &self.cx.out.types;
        env.iter().any(|a| {
            a.def == trait_def
                && types
                    .list(a.targs)
                    .first()
                    .is_some_and(|&t| !types.has_params(t) && !types.has_regions(t))
        })
    }

    /// Whether `t` is complete and names no parameter or region (rustc's
    /// global predicates).
    fn global(&mut self, t: T) -> bool {
        let t = self.inf.shallow(t);
        let types = &self.cx.out.types;
        t.as_canon()
            .is_some_and(|c| !types.has_params(c) && !types.has_regions(c))
    }
}

impl Cx<'_> {
    /// Whether auto trait `trait_def` has an impl that may name `ty`'s
    /// head (rustc's relevant impls): a blanket one, or one of that head.
    pub(super) fn relevant_auto_impl(&mut self, trait_def: u32, ty: TyId) -> TResult<bool> {
        let head = super::traits::head_key(&self.out.types, ty);
        self.ready_trait_for(trait_def, head)?;
        Ok(self.out.traits.relevant(trait_def, head))
    }

    /// Auto trait `trait_def` of `ty`, a type no relevant impl names:
    /// rustc's structural candidate (the body solver's
    /// `auto_components`). Each component meets it: elements, referents,
    /// pointees and an aggregate's fields under its regions and types,
    /// so a component's impl requires what it says of them (`impl A for
    /// W<'static>` makes `S<'a>(W<'a>)` need `'a: 'static`); one an impl
    /// may name, a parameter or a projection is a goal of its own.
    pub(super) fn auto_proves(
        &mut self,
        env: &[TraitRef],
        trait_def: u32,
        ty: TyId,
        depth: u32,
        file: u32,
        node: NodeId,
    ) -> TResult<bool> {
        let outer = self.proofs.cycles.take();
        let mark = self.proofs.components.mark();
        let held = self.auto_walk(env, trait_def, ty, depth, file, node);
        self.proofs.components.leave(mark);
        self.proofs.cycles = match (outer, self.proofs.cycles) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        };
        held
    }

    /// [`Body::open_component`] of the declarations' proofs, unless a
    /// goal's own conditions are asked.
    fn open_component(&self, trait_def: u32, ty: TyId) -> Option<usize> {
        let at = self.proofs.components.met((trait_def, ty))?;
        let traits = &self.out.traits;
        let autos = self.proofs.stack[at..].iter().all(|g| traits.is_auto(g.0));
        // What a future above needs is recorded where it was met.
        let recorded =
            (self.proofs.needs.as_ref()).is_some_and(|n| n.covers(at) && !self.semantics);
        (autos && self.proofs.step.is_none() && (recorded || !self.asks_captures(ty))).then_some(at)
    }

    /// [`Cx::auto_proves`]' walk. A component overflows rustc's
    /// recursion limit as the body solver's does: a global goal is one
    /// query, so a global component of another one starts afresh. A
    /// proof that holds settles its global components for later ones
    /// (`struct G{i}(W<S{i}>)` over a chain of N aggregates is linear).
    fn auto_walk(
        &mut self,
        env: &[TraitRef],
        trait_def: u32,
        ty: TyId,
        depth: u32,
        file: u32,
        node: NodeId,
    ) -> TResult<bool> {
        let keep = self.proofs.needs.is_some();
        let global = |types: &Types, t: TyId| {
            !types.has_params(t) && !types.has_regions(t) && !types.has_projections(t)
        };
        self.forget_rolled();
        let limit = self.out.types.recursion_limit;
        let first = if global(&self.out.types, ty) {
            limit
        } else {
            limit + 1
        };
        let mut seen: FxMap<TyId, ()> = FxMap::default();
        // Those met since the last goal of its own ([`super::provisional::Components`]).
        let mut met: Vec<TyId> = Vec::new();
        let own = self.proofs.stack.len() - 1;
        let mut stack = vec![(ty, first)];
        let mut kids: Vec<TyId> = Vec::new();
        let waits = self.leaks.found.len();
        let closure_waits = self.closure_owed.waits;
        // The heads of the types the assumptions say meet the trait: a
        // component of such a head is a goal of its own, which an
        // assumption may decide (`where W<T>: Send` proves `(W<T>,)`).
        let assumed: Vec<u64> = {
            let types = &self.out.types;
            env.iter()
                .filter(|a| a.def == trait_def)
                .filter_map(|a| {
                    types
                        .list(a.targs)
                        .first()
                        .and_then(|&s| super::traits::head_key(types, s))
                })
                .collect()
        };
        while let Some((t, room)) = stack.pop() {
            if room == 0 || seen.len() > AUTO_COMPONENTS {
                return Ok(false);
            }
            if seen.insert(t, ()).is_some()
                || self.proofs.step.is_none()
                    && ((self.proofs.needs.as_ref())
                        .is_some_and(|n| n.known((trait_def, t)) == Some(true))
                        || self.settled_auto(env, trait_def, t) && !self.asks_captures(t))
            {
                continue;
            }
            // One that a proof above met holds as long as that one's goal.
            if let Some(at) = self.open_component(trait_def, t) {
                self.proofs.cycles = Some(self.proofs.cycles.map_or(at, |low| low.min(at)));
                continue;
            }
            let kind = self.out.types.kind(t);
            // No impl names a pattern type: it has its base's traits.
            if let TyKind::Pattern { base, .. } = kind {
                stack.push((base, room));
                continue;
            }
            let rigid = matches!(kind, TyKind::Param { .. } | TyKind::Projection { .. });
            // A pointer a library implementation of a builtin auto trait
            // decides is a goal of its own, decided by that rule.
            let rule = self
                .builtin_auto(trait_def)
                .and_then(|i| super::autotraits::library_rule(i, kind));
            let named = !assumed.is_empty()
                && super::traits::head_key(&self.out.types, t)
                    .is_some_and(|k| assumed.contains(&k));
            if t != ty
                && (rigid || rule.is_some() || named || self.relevant_auto_impl(trait_def, t)?)
            {
                (self.proofs.components).join(trait_def, &mut met, own);
                if !self.proves(env, trait_def, &[t], &[], depth + 1, file, node)? {
                    return Ok(false);
                }
                continue;
            }
            met.push(t);
            if let Some(rule) = rule {
                use super::autotraits::Rule;
                let held = match rule {
                    Rule::Fails => false,
                    Rule::Holds => true,
                    Rule::Pointee(index) => {
                        let pointee = super::autotraits::pointee(kind);
                        let other = self.auto_def(index);
                        (self.proofs.components).join(trait_def, &mut met, own);
                        self.proves(env, other, &[pointee], &[], depth + 1, file, node)?
                    }
                };
                if !held {
                    return Ok(false);
                }
                continue;
            }
            kids.clear();
            if let TyKind::Closure { id, args, targs } = self.out.types.kind(t) {
                self.need_captures(trait_def, t, id);
                kids = self.closure_components(id, args, targs);
            }
            let types = &self.out.types;
            match types.kind(t) {
                TyKind::Tuple(list) => kids.extend_from_slice(types.list(list)),
                TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } | TyKind::Slice(elem) => {
                    kids.push(elem)
                }
                TyKind::Pointer { pointee: e, .. } | TyKind::Reference { referent: e, .. } => {
                    kids.push(e)
                }
                TyKind::Adt { def, targs, .. } if def == self.out.records.phantom_data => {
                    kids.extend_from_slice(types.list(targs));
                }
                TyKind::Adt { def, args, targs } => {
                    let Some(&at) = self.out.records.of_def.get(&def) else {
                        continue;
                    };
                    let regions: Vec<Region> = types
                        .list(args)
                        .iter()
                        .map(|&r| Region::from_raw(r))
                        .collect();
                    let targs: Vec<TyId> = types.list(targs).to_vec();
                    let a = self.out.records.adts[at as usize];
                    for v in a.first..a.first + a.count {
                        kids.extend(self.out.records.variant_fields(v).iter().map(|f| f.ty));
                    }
                    for f in kids.iter_mut() {
                        *f = self.out.types.subst(
                            *f,
                            Subst {
                                regions: Some(&regions),
                                types: &targs,
                            },
                        );
                    }
                }
                TyKind::Param { .. } | TyKind::Projection { .. } => return Ok(false),
                // An opaque type meets it as its hidden type does.
                TyKind::Opaque { id, args, targs } => {
                    match self.leaked_hidden(trait_def, id, (args, targs)) {
                        super::autotraits::Leaked::Hidden(hidden) => kids.push(hidden),
                        super::autotraits::Leaked::Fails => return Ok(false),
                        super::autotraits::Leaked::Holds => {}
                    }
                }
                TyKind::Dynamic { .. } if !self.out.object_meets_auto(trait_def, t) => {
                    return Ok(false);
                }
                _ => {}
            }
            if states_parts(kind) {
                for f in kids.iter_mut() {
                    if self.out.types.has_projections(*f) {
                        *f = match keep {
                            true => self.normalize_keeping(*f, env),
                            false => self.normalize_assuming(*f, env),
                        };
                    }
                }
            }
            if self.records_parts(trait_def, &kids) {
                continue;
            }
            let types = &self.out.types;
            let parent = global(types, t);
            for &k in kids.iter().rev() {
                let fresh = !parent && global(types, k);
                stack.push((k, if fresh { limit } else { room - 1 }));
            }
        }
        // Held under no unfinished goal.
        if self.proofs.cycles.is_none_or(|c| c >= own)
            && self.proofs.step.is_none()
            && self.leaks.found.len() == waits
            && self.closure_owed.waits == closure_waits
        {
            let types = &self.out.types;
            let settled = (seen.into_keys().filter(|&t| global(types, t)))
                .map(|t| (trait_def, t))
                .collect();
            self.settle_autos(env, settled);
        }
        Ok(true)
    }
}
