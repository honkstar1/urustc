//! An inline wave on several threads.
//!
//! The wave visits the callers bottom up, and what it does to one depends
//! on what it did to the functions it calls. So each caller is a task, tried
//! as soon as those it calls are done, and settled in the wave's order
//! ([`crate::in_turn`]). Functions that call each other see the earlier ones
//! done and the later ones as they were. A caller that finds a call of yet
//! another function in what it inlines waits for that one too. The result is
//! that of one thread.
//!
//! Three things a visit reads are shared by the whole wave: how many calls
//! of a function are left, what is left of the unit's budgets, and the
//! folded copies. A thread ahead of the turn counts with the first two as
//! far as it knows them, makes the copies it needs, and notes each answer it
//! relied on. The turn checks the notes. Tasks that ask for the last call of
//! a function wait for its other callers, so an answer is hardly ever wrong;
//! if one is, the threads stop there, the task is made on one, and they
//! start again with what is settled.

use super::fold_cache::{Asked, Known};
use super::*;
use crate::in_turn::{Hand, Job, Needs, Outcome, in_turn_weighted};
use std::cell::{Cell, RefCell};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

/// The instructions that keep one thread busy much longer than it takes to
/// give it its copy of the program.
const THREAD_LOAD: usize = 1024;

/// The tasks tried ahead of the turn, for each thread. Until its turn a
/// function is kept as it was and as it is, so without a bound a long task
/// at the turn could double the program behind it.
const AHEAD_ORDINARY: usize = 8192;
/// Later waves skip cloning unchanged bodies and have fewer functions.
const AHEAD_LATER: usize = 4096;

/// How often the threads may start in one wave. Each start costs only a
/// zero-copy handle to the program's shared tables and what was tried ahead.
const STARTS: usize = 64;

/// The threads of a wave.
pub struct Team<'a> {
    pub threads: Threads,
    /// Makes the callback of one more thread.
    pub simplify: &'a (dyn Fn() -> Box<Simplify<'a>> + Sync),
}

/// What a task took from a budget, and for which contents of it all the
/// answers are the same: from `least` on and `below`.
#[derive(Clone, Copy)]
struct Spent {
    spent: u64,
    least: u64,
    below: u64,
}

impl Spent {
    const NOTHING: Self = Self {
        spent: 0,
        least: 0,
        below: u64::MAX,
    };
}

/// An answer about the calls left of `callee`, given when the task itself
/// had removed `removed` of them.
#[derive(Clone, Copy)]
struct Answer {
    callee: u32,
    question: Left,
    removed: u32,
    holds: bool,
}

/// What a tried task leaves for its turn, beside the body and the shape.
struct Tried {
    answers: Vec<Answer>,
    spent: [Spent; 4],
    removed: Vec<u32>,
    refreshed: bool,
    asked: Vec<Asked>,
}

/// What the threads of a wave share.
struct Wave {
    phase: Arc<Phase>,
    /// By function: its place in the wave's order.
    places: Vec<u32>,
    /// By task: its place.
    tasks: Vec<u32>,
    /// By function: the shape before the wave, and once it is visited.
    before: Vec<Shape>,
    after: Vec<OnceLock<Shape>>,
    /// The calls left by all tasks that are done.
    calls: Vec<AtomicU32>,
    tried: Vec<Mutex<Option<Tried>>>,
    /// By function: its folded copies up to the turn.
    folds: Vec<Mutex<Known>>,
    /// The budgets that the last settled task left.
    budgets: Mutex<[u64; 4]>,
}

pub(super) fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A thread's notes about the task it runs ahead of the turn.
pub(super) struct Ahead {
    wave: Arc<Wave>,
    /// The place of the task, and its caller's shape.
    own: u32,
    shape: Shape,
    answers: RefCell<Vec<Answer>>,
    /// By function: the calls of it that the task has removed.
    pub(super) removed: Vec<u32>,
    budgets: [u64; 4],
    spent: [Cell<Spent>; 4],
    refreshed: bool,
    /// The folded copies the task has asked for.
    pub(super) asked: Vec<Asked>,
    pub(super) asked_index: std::collections::HashMap<(u32, u32, u64), Vec<usize>>,
    pub(super) asked_failures: std::collections::HashMap<u32, (u32, usize)>,
}

impl Ahead {
    fn new(wave: Arc<Wave>) -> Self {
        Self {
            removed: vec![0; wave.places.len()],
            wave,
            own: 0,
            shape: Shape::default(),
            answers: RefCell::default(),
            budgets: [0; 4],
            spent: [const { Cell::new(Spent::NOTHING) }; 4],
            refreshed: false,
            asked: Vec::new(),
            asked_index: std::collections::HashMap::new(),
            asked_failures: std::collections::HashMap::new(),
        }
    }

    /// Begins with the caller `f` after a task that removed the calls in
    /// `removed`.
    fn begin(&mut self, f: u32, removed: &[u32]) {
        for &f in removed {
            self.removed[f as usize] = 0;
        }
        self.own = self.place(f);
        self.shape = self.wave.before[f as usize];
        self.answers.get_mut().clear();
        self.budgets = *locked(&self.wave.budgets);
        self.spent = [const { Cell::new(Spent::NOTHING) }; 4];
        self.refreshed = false;
        self.asked.clear();
        self.asked_index.clear();
        self.asked_failures.clear();
    }

    pub(super) fn place(&self, f: u32) -> u32 {
        self.wave.places[f as usize]
    }

    /// The folded copies of `f` up to the turn.
    pub(super) fn known_folds(&self, f: u32) -> MutexGuard<'_, Known> {
        locked(&self.wave.folds[f as usize])
    }

    /// Whether the wave visits `f` before the task's caller.
    pub(super) fn is_past(&self, f: u32) -> bool {
        self.place(f) < self.own
    }

    /// Whether the shape of `f` is known: a caller that comes later has the
    /// one from before the wave.
    pub(super) fn knows(&self, f: u32) -> bool {
        self.place(f) >= self.own || self.wave.after[f as usize].get().is_some()
    }

    pub(super) fn shape(&self, f: u32) -> &Shape {
        let place = self.place(f);
        let before = &self.wave.before[f as usize];
        match place.cmp(&self.own) {
            std::cmp::Ordering::Less => self.wave.after[f as usize].get().unwrap_or(before),
            std::cmp::Ordering::Equal => &self.shape,
            std::cmp::Ordering::Greater => before,
        }
    }

    /// Notes the new shape of the task's caller.
    pub(super) fn refresh(&mut self, shape: Option<Shape>) {
        self.refreshed = true;
        self.shape = shape.unwrap_or(self.shape);
    }

    pub(super) fn calls_left(&self, callee: u32, question: Left) -> bool {
        let removed = self.removed[callee as usize];
        let calls = self.wave.calls[callee as usize].load(Ordering::Relaxed);
        let holds = question.holds(calls.wrapping_sub(removed));
        self.answers.borrow_mut().push(Answer {
            callee,
            question,
            removed,
            holds,
        });
        holds
    }

    pub(super) fn covers(&self, unit: Unit, size: u64) -> bool {
        let cell = &self.spent[unit as usize];
        let mut spent = cell.get();
        let needed = spent.spent.saturating_add(size);
        let covers = needed <= self.budgets[unit as usize];
        if covers {
            spent.least = spent.least.max(needed);
        } else {
            spent.below = spent.below.min(needed);
        }
        cell.set(spent);
        covers
    }

    pub(super) fn spend(&mut self, unit: Unit, size: u64) {
        self.spent[unit as usize].get_mut().spent += size;
    }
}

impl InlineWaveRunner<'_> {
    pub(super) fn facts(&self, symbol: SymbolId) -> Facts {
        let symbol = symbol as usize;
        let flag = |of: &[u8]| of.get(symbol).is_some_and(|&known| known != 0);
        Facts {
            read_only: self
                .program_
                .read_only_functions
                .get(symbol)
                .is_some_and(|&known| known != 0),
            nounwind: flag(self.nounwind_),
            unrolled: self.unrolled_size_.get(symbol).copied().unwrap_or(0),
        }
    }

    pub(super) fn set_facts(&mut self, symbol: SymbolId, facts: Facts) -> Result<(), BadAlloc> {
        // A vector that is too short says no.
        fn set<T: Copy + Default + PartialEq>(
            of: &mut Vec<T>,
            symbol: usize,
            value: T,
        ) -> Result<(), BadAlloc> {
            if let Some(known) = of.get_mut(symbol) {
                *known = value;
            } else if value != T::default() {
                vector::resize(of, symbol + 1, T::default())?;
                of[symbol] = value;
            }
            Ok(())
        }
        let symbol = symbol as usize;
        let read_only = u8::from(facts.read_only);
        if self
            .program_
            .read_only_functions
            .get(symbol)
            .copied()
            .unwrap_or(0)
            != read_only
        {
            self.program_
                .read_only_functions
                .set_overlaid(symbol, read_only, 0)?;
        }
        set(self.nounwind_, symbol, u8::from(facts.nounwind))?;
        set(self.unrolled_size_, symbol, facts.unrolled)
    }
}

/// The places of the wave's tasks, and which need which.
struct Tasks {
    tasks: Vec<u32>,
    needs: Needs,
    /// The instructions of the callers to visit.
    load: usize,
}

impl InlineWaveRunner<'_> {
    fn tasks(&self, from: usize) -> Tasks {
        let graph = &*self.graph_;
        let order = &graph.bottom_up;
        let mut task_of = vec![kNoId; graph.functions.len()];
        let mut tasks = Vec::new();
        let mut load = 0;
        for (place, &f) in order.iter().enumerate().skip(from) {
            if self.is_visited(f as usize) {
                task_of[f as usize] = tasks.len() as u32;
                tasks.push(place as u32);
                load += self.shapes_[f as usize].size as usize;
            }
        }
        // The callers of a function whose calls are counted, in their order.
        let mut pairs = Vec::new();
        let mut counted = Vec::new();
        for (task, &place) in tasks.iter().enumerate() {
            let task = task as u32;
            let f = order[place as usize] as usize;
            let callees = graph.callee_first[f]..graph.callee_first[f + 1];
            for &g in &graph.callees[callees.start as usize..callees.end as usize] {
                let needed = task_of[g as usize];
                if needed < task {
                    pairs.push((task, needed));
                }
                if self.counts_calls(g) {
                    counted.push((g, task));
                }
            }
        }
        // Whoever may find itself the last caller waits for the others; the
        // late wave also asks whether two calls are left.
        let mut last = vec![[kNoId; 2]; graph.functions.len()];
        for &(g, task) in &counted {
            let last = &mut last[g as usize];
            if last[0] != task {
                *last = [task, last[0]];
            }
        }
        let late = self.wave_ == InlineWave::Late;
        for &(g, task) in &counted {
            let [last, second] = last[g as usize];
            if task != last {
                pairs.push((last, task));
                if late && task != second {
                    pairs.push((second, task));
                }
            }
        }
        pairs.sort_unstable();
        pairs.dedup();
        Tasks {
            needs: Needs::new(tasks.len(), &pairs),
            tasks,
            load,
        }
    }

    /// Whether the number of calls left of `g` can decide anything.
    /// Tiny (`size <= 20`) or `force_inline` callees can be inlined at every
    /// site down to `<= 2` calls, so they keep their ordering edges. Larger
    /// multi-caller callees (`size > 200`, or `size > 20` with many callers)
    /// rarely drop to `<= 2` calls, and `take_over` still verifies every
    /// `calls_left` answer for exactness.
    fn counts_calls(&self, g: u32) -> bool {
        let calls = self.calls_in_[g as usize];
        let symbol = self.graph_.functions[g as usize];
        let flags = self.program_.symbols[symbol as usize].metadata.facts.flags;
        let size = self.shapes_[g as usize].size;
        let min_calls = if self.wave_ == InlineWave::Late { 3 } else { 2 };
        let fanout_cap = if self.wave_ == InlineWave::Late {
            16
        } else {
            32
        };
        if (flags & SF_FORCE_INLINE.0) == 0
            && ((calls >= min_calls && size > 200) || (calls > fanout_cap && size > 20))
        {
            return false;
        }
        if self.wave_ == InlineWave::Late {
            flags & (SF_NO_INLINE.0 | SF_REPLACEABLE.0) == 0
        } else {
            self.graph_.observed[g as usize] == 0 && discardable(self.program_, symbol)
        }
    }

    /// Runs the wave on the team's threads as far as they get, and returns
    /// the place of the first caller that is left to visit.
    pub(super) fn run_side_by_side(&mut self, team: &Team<'_>) -> Result<usize, BadAlloc> {
        let order: Vec<SymbolId> = (self.graph_.bottom_up.iter())
            .map(|&f| self.graph_.functions[f as usize])
            .collect();
        let mut from = 0;
        for _ in 0..STARTS {
            if team.threads == Threads::ONE {
                break;
            }
            let Tasks { tasks, needs, load } = self.tasks(from);
            let threads = team.threads.for_load(load, THREAD_LOAD);
            if threads == Threads::ONE || tasks.is_empty() {
                break;
            }
            let Some(phase) = self.program_.divide(&order, true)? else {
                break;
            };
            let wave = Arc::new(self.share(phase, tasks));
            self.notes_removed_ = true;
            let copy = self.program_.copy_for_thread()?;
            let (settled, failed) = self.run_tasks(team, threads, needs, &wave, &copy);
            self.notes_removed_ = false;
            drop(copy);
            let wave = Arc::try_unwrap(wave);
            let wave = wave.unwrap_or_else(|_| panic!("a thread still has the wave"));
            let stopped = wave.tasks.get(settled).copied();
            from = stopped.map_or(order.len(), |place| place as usize);
            self.program_.reunite(wave.phase, from)?;
            if failed {
                return Err(BadAlloc);
            }
            // What a wrong answer stopped is made now, with right ones.
            if stopped.is_some() {
                self.visit(self.graph_.bottom_up[from] as usize)?;
                from += 1;
            }
        }
        Ok(from)
    }

    /// What the threads share, with every function that is no task's done.
    fn share(&self, phase: Arc<Phase>, tasks: Vec<u32>) -> Wave {
        let graph = &*self.graph_;
        let mut places = vec![0; graph.functions.len()];
        for (place, &f) in graph.bottom_up.iter().enumerate() {
            places[f as usize] = place as u32;
        }
        let after: Vec<OnceLock<Shape>> = self.shapes_.iter().map(|_| OnceLock::new()).collect();
        let mut folds: Vec<Known> = (0..places.len()).map(|f| self.known_folds(f)).collect();
        let mut tasks_left = tasks.iter().copied().peekable();
        for (place, &f) in graph.bottom_up.iter().enumerate() {
            if tasks_left.next_if_eq(&(place as u32)).is_none() {
                let f = f as usize;
                phase.pass_over(place, self.facts(graph.functions[f]));
                let _ = after[f].set(self.shapes_[f]);
                folds[f].settle(false);
            }
        }
        Wave {
            phase,
            places,
            before: self.shapes_.clone(),
            after,
            calls: (self.calls_in_.iter().copied().map(AtomicU32::new)).collect(),
            tried: tasks.iter().map(|_| Mutex::new(None)).collect(),
            folds: folds.into_iter().map(Mutex::new).collect(),
            tasks,
            budgets: Mutex::new(self.budgets()),
        }
    }

    /// Tries and settles the tasks. Returns how many are settled and whether
    /// one failed in its turn.
    fn run_tasks(
        &mut self,
        team: &Team<'_>,
        threads: Threads,
        needs: Needs,
        wave: &Arc<Wave>,
        copy: &Program,
    ) -> (usize, bool) {
        let options = self.options_;
        let original_size = self.original_size_;
        let kind = self.wave_;
        let absorb_single = self.budgets_.absorb_single;
        let graph = Arc::clone(&self.graph_);
        let nounwind = self.nounwind_.clone();
        let unrolled = self.unrolled_size_.clone();
        let failed = AtomicBool::new(false);
        let work = |hand: &Hand<'_, &mut Self>| {
            let settle_one = |task: usize, main: &mut Self, again: bool| {
                let done = main.settle_task(wave, task, again);
                let go_on = !main.program_.differs_from_copies();
                if again && !done {
                    failed.store(true, Ordering::Relaxed);
                }
                (done, go_on)
            };
            // A thread gets its copies with its first task. It keeps them,
            // and the passes' reused tables, for whichever tasks follow:
            // what one leaves there must not show in the result of another.
            let task = loop {
                match hand.next() {
                    None => return,
                    Some(Job::Try(task)) => break task,
                    Some(Job::Settle {
                        mut task,
                        mut main,
                        mut again,
                    }) => loop {
                        let (done, go_on) = settle_one(task, main, again);
                        match hand.settled_or_next(task, main, done, go_on) {
                            Some(Job::Settle {
                                task: nt,
                                main: nm,
                                again: na,
                            }) => {
                                task = nt;
                                main = nm;
                                again = na;
                            }
                            _ => break,
                        }
                    },
                }
            };
            let Ok(mut program) = copy.copy_for_thread() else {
                hand.tried(task, Outcome::Waits);
                return;
            };
            let mut stats = OptimizerStats::default();
            let mut budgets = InlineBudgets {
                absorb_single,
                ..InlineBudgets::default()
            };
            let mut nounwind = nounwind.clone();
            let mut unrolled = unrolled.clone();
            let mut simplify = (team.simplify)();
            let mut own = InlineWaveRunner::new(
                &mut program,
                options,
                &mut stats,
                kind,
                &mut budgets,
                (original_size, &mut unrolled),
                (&mut nounwind, &mut *simplify, false),
            );
            own.graph_ = Arc::clone(&graph);
            own.notes_removed_ = true;
            own.ahead_ = Some(Ahead::new(Arc::clone(wave)));
            own.expect_cuts();
            let mut since_drain = 0u32;
            let mut run_one = |own: &mut InlineWaveRunner<'_>, task: usize| {
                let outcome = own.try_task(wave, task);
                hand.tried(task, outcome);
                since_drain += 1;
                if since_drain >= 16 {
                    since_drain = 0;
                    wave.phase.drain_retired();
                }
            };
            run_one(&mut own, task);
            while let Some(job) = hand.next() {
                match job {
                    Job::Try(task) => run_one(&mut own, task),
                    Job::Settle {
                        mut task,
                        mut main,
                        mut again,
                    } => loop {
                        let (done, go_on) = settle_one(task, main, again);
                        match hand.settled_or_next(task, main, done, go_on) {
                            Some(Job::Settle {
                                task: nt,
                                main: nm,
                                again: na,
                            }) => {
                                task = nt;
                                main = nm;
                                again = na;
                            }
                            _ => break,
                        }
                    },
                }
            }
        };
        let per_thread = if self.wave_ == InlineWave::Ordinary {
            AHEAD_ORDINARY
        } else {
            AHEAD_LATER
        };
        let ahead = per_thread * threads.most();
        let own_weights: Vec<u32> = wave
            .tasks
            .iter()
            .map(|&place| {
                let f = self.graph_.bottom_up[place as usize] as usize;
                self.shapes_[f].size
            })
            .collect();
        let weights = needs.critical_path_weights(&own_weights);
        let (_, settled) = in_turn_weighted(threads, needs, weights, ahead, self, &work);
        (settled, failed.into_inner())
    }

    /// Visits the caller at `place`. Whether later visits can use what it
    /// made of it.
    fn visit_at(&mut self, place: u32) -> bool {
        self.removed_.clear();
        let f = self.graph_.bottom_up[place as usize] as usize;
        if !self.source_required_ && self.wave_ == InlineWave::Once {
            let may_change = match self.program_.peek_visit(place) {
                Ok(body) => self.may_change(f as u32, &body),
                Err(BadAlloc) => return false,
            };
            match may_change {
                Ok(false) => {
                    let found = self.facts(self.graph_.functions[f]);
                    return self.program_.finish_unchanged_visit(found);
                }
                Ok(true) => {}
                Err(BadAlloc) => return false,
            }
        }
        let begun = self.program_.begin_visit(place);
        let made = begun.and_then(|()| self.visit(f)).is_ok();
        let found = self.facts(self.graph_.functions[f]);
        self.program_.end_visit(made, found)
    }

    /// Lets the other threads count with what a visit removed.
    fn publish(&self, wave: &Wave, f: u32, shape: Shape) {
        let _ = wave.after[f as usize].set(shape);
        for &callee in &self.removed_ {
            wave.calls[callee as usize].fetch_sub(1, Ordering::Relaxed);
        }
    }

    /// Runs a task ahead of its turn.
    fn try_task(&mut self, wave: &Wave, task: usize) -> Outcome {
        let place = wave.tasks[task];
        let f = self.graph_.bottom_up[place as usize];
        let symbol = self.graph_.functions[f as usize];
        if let Some(ahead) = &mut self.ahead_ {
            ahead.begin(f, &self.removed_);
        }
        let before = self.facts(symbol);
        let made = self.visit_at(place);
        // Callers that come earlier find the function as it was.
        let kept = self.set_facts(symbol, before).is_ok();
        if !made || !kept {
            // Only an unfinished task is missing.
            let missing = self.program_.missing_visit();
            let missing = missing.and_then(|place| wave.tasks.binary_search(&place).ok());
            return missing.map_or(Outcome::Waits, Outcome::Needs);
        }
        let ahead = self.ahead_.as_mut().expect("a thread ahead of the turn");
        let shape = ahead.shape;
        let tried = Tried {
            answers: ahead.answers.take(),
            spent: ahead.spent.each_ref().map(Cell::get),
            removed: self.removed_.clone(),
            refreshed: ahead.refreshed,
            asked: std::mem::take(&mut ahead.asked),
        };
        *locked(&wave.tried[task]) = Some(tried);
        self.publish(wave, f, shape);
        Outcome::Made
    }

    /// Settles a task in its turn; if it is to be made `again`, by making
    /// it now. False if an answer was wrong or the visit failed.
    fn settle_task(&mut self, wave: &Wave, task: usize, again: bool) -> bool {
        let place = wave.tasks[task];
        let f = self.graph_.bottom_up[place as usize];
        let known = self.folded_entries_.len();
        let done = if again {
            let made = self.visit_at(place);
            if made {
                self.publish(wave, f, self.shapes_[f as usize]);
            }
            made
        } else {
            let tried = locked(&wave.tried[task]).take();
            tried.is_some_and(|tried| self.take_over(wave, place, &tried))
        };
        if done {
            *locked(&wave.budgets) = self.budgets();
            wave.phase.settle(place as usize);
            for entry in &self.folded_entries_[known..] {
                let failures = self.folded_failures_[entry.callee as usize];
                let constants = self.constants_of(entry);
                locked(&wave.folds[entry.callee as usize]).add(constants, entry, failures);
            }
            let changed = self.folded_first_[f as usize] == kNoId;
            locked(&wave.folds[f as usize]).settle(changed);
        }
        done
    }

    /// Makes a tried task's effects those of the wave if its answers hold.
    fn take_over(&mut self, wave: &Wave, place: u32, tried: &Tried) -> bool {
        let right = |answer: &Answer| {
            let calls = self.calls_in_[answer.callee as usize];
            answer.question.holds(calls.wrapping_sub(answer.removed)) == answer.holds
        };
        let budgets = self.budgets();
        let mut spent = tried.spent.iter().zip(budgets);
        if !tried.answers.iter().all(right)
            || !spent.all(|(spent, budget)| spent.least <= budget && budget < spent.below)
            || !self.confirm(&tried.asked)
        {
            return false;
        }
        for (unit, spent) in [Unit::Force, Unit::Growth, Unit::Nest, Unit::Once]
            .into_iter()
            .zip(&tried.spent)
        {
            self.spend(unit, spent.spent);
        }
        for &f in &tried.removed {
            let calls = &mut self.calls_in_[f as usize];
            *calls = calls.wrapping_sub(1);
        }
        let f = self.graph_.bottom_up[place as usize] as usize;
        if tried.refreshed {
            self.folded_first_[f] = kNoId;
            self.folded_oversized_first_[f] = kNoId;
            self.folded_gen_[f] = self.folded_gen_[f].wrapping_add(1);
        }
        if let Some(shape) = wave.after[f].get() {
            self.shapes_[f] = *shape;
        }
        let facts = wave.phase.facts(place as usize);
        let facts = facts.expect("facts of a task that is done");
        self.set_facts(self.graph_.functions[f], facts).is_ok()
    }
}
