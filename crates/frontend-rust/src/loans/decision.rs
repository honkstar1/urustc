//! Which places a match tests once the guard of an arm has failed.
//!
//! [`crate::bodies`] tests one arm after another, in full. rustc decides with a
//! tree that puts arms which one test tells apart below its outcomes, so an arm
//! need not read again what one before it has read: that matters for a loan
//! which the arm before it has made ahead of its guard. This builds the tree's
//! graph of one match as rustc does, with the false edges by which its borrow
//! checker takes each arm to lead to the next. It serves conflicts only, so
//! that matches without any cost nothing.

use crate::names::NONE;
use crate::types::select::{FieldSel, PatKind, Patterns, ScalarClass};
use crate::types::ty::TyId;
use crate::types::{Typed, ty};
use std::rc::Rc;

/// The most steps of building a tree, whose size is exponential in the
/// or-patterns of one guarded arm.
const MOST_STEPS: u32 = 1 << 16;
/// The most tests below one another.
const MOST_DEPTH: u32 = 1 << 9;

/// A step to a place: the type it starts from, its field or, for a
/// dereference, none, and the least length of a slice pattern, which makes
/// another place of an element.
type Step = (TyId, Option<FieldSel>, u32);

/// What a candidate still has to match.
#[derive(Debug)]
enum Pair {
    Test(Test),
    /// The patterns in the alternatives, and the pairs of each.
    Or {
        alts: Vec<(u32, Pairs)>,
        binds: bool,
    },
}

type Pairs = Vec<Rc<Pair>>;

#[derive(Debug)]
struct Test {
    /// The index of the place's path.
    place: u32,
    case: Case,
    below: Pairs,
}

/// What a tested place has to be.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Case {
    Variant(u32),
    Bool(bool),
    /// An integer or a character.
    Integer(u128),
    Range(u128, u128),
    /// A float or an address.
    Equal(u128),
    Text(u32),
    /// A slice of this many elements, or of no fewer.
    Length(u32, bool),
}

/// The outcome of a test.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Outcome {
    Variant(u32),
    Integer(u128),
    Success,
    Failure,
}

/// An arm's pattern, or an alternative within it.
#[derive(Debug)]
struct Candidate {
    pairs: Pairs,
    guarded: bool,
    /// The pattern.
    pat: u32,
    parent: usize,
    /// The alternatives of an or-pattern that it is expanded to.
    alts: Vec<usize>,
    /// Whether these are one candidate once they have been decided between.
    trivial: bool,
    /// The block its tests start in, which the candidate before it falsely
    /// leads to.
    start: u32,
    /// The block it is bound in, and the one that a failed guard leads to.
    bound: u32,
    otherwise: u32,
}

/// The tree would be too large.
struct TooLarge;

/// A tree under construction.
struct Tree<'a> {
    typed: &'a Typed,
    /// The steps to the places that patterns test.
    paths: Vec<Vec<Step>>,
    candidates: Vec<Candidate>,
    /// Each block's tested place, or [`NONE`], and what follows it.
    blocks: Vec<(u32, Vec<u32>)>,
    steps: u32,
}

/// Whether match `matched` reads the place that pattern node `test` tests
/// after the failed guard of an arm that has made the binding of pattern node
/// `binding`.
pub(super) fn tests_again(typed: &Typed, matched: u32, binding: u32, test: u32) -> bool {
    let p = &typed.patterns;
    let m = p.matches[matched as usize];
    let arms = &p.arms[m.first as usize..m.end as usize];
    let mut tree = Tree {
        typed,
        paths: Vec::new(),
        candidates: Vec::new(),
        blocks: Vec::new(),
        steps: 0,
    };
    let mut roots = Vec::with_capacity(arms.len());
    let (mut tested, mut made) = (NONE, None);
    for arm in arms {
        let mut pairs = Vec::new();
        let place = tree.pairs(arm.pat, test, &mut Vec::new(), &mut pairs);
        if place != NONE {
            tested = place;
        }
        let root = tree.candidate(pairs, arm.guard != NONE, (arm.pat, NONE as usize));
        let mut alts = Vec::new();
        if arm.guard != NONE && alternatives_to(p, arm.pat, binding, &mut alts) {
            made = Some((root, alts));
        }
        roots.push(root);
    }
    let Some((root, alts)) = made.filter(|_| tested != NONE) else {
        return true;
    };
    let start = tree.block();
    if tree.decide(start, &roots, 0).is_err() {
        return true;
    }
    tree.lead_on(&roots);
    let mut next = Vec::new();
    for leaf in tree.leaves(root) {
        if alts.iter().all(|&alt| tree.chose(leaf, alt)) {
            next.push(tree.candidates[leaf].otherwise);
        }
    }
    tree.reaches_test(next, tested)
}

/// Whether `pat` makes the binding of node `binding`, `alts` then being the
/// alternatives that it is in.
fn alternatives_to(p: &Patterns, pat: u32, binding: u32, alts: &mut Vec<u32>) -> bool {
    let r = p.pats[pat as usize];
    match r.kind {
        PatKind::Wildcard | PatKind::Range(_) | PatKind::Text(_) => false,
        PatKind::Bind { sub, .. } => {
            r.node == binding || sub != NONE && alternatives_to(p, sub, binding, alts)
        }
        PatKind::Deref { pat, .. } => alternatives_to(p, pat, binding, alts),
        PatKind::Product { first, end, .. } | PatKind::Slice { first, end, .. } => p
            .fields_of(first, end)
            .iter()
            .any(|f| alternatives_to(p, f.pat, binding, alts)),
        PatKind::Or { first, end } => p.alts_of(first, end).iter().any(|&alt| {
            alts.push(alt);
            let made = alternatives_to(p, alt, binding, alts);
            if !made {
                alts.pop();
            }
            made
        }),
    }
}

impl Tree<'_> {
    fn block(&mut self) -> u32 {
        self.blocks.push((NONE, Vec::new()));
        self.blocks.len() as u32 - 1
    }

    fn edge(&mut self, from: u32, to: u32) {
        self.blocks[from as usize].1.push(to);
    }

    fn step(&mut self) -> Result<(), TooLarge> {
        self.steps += 1;
        match self.steps <= MOST_STEPS {
            true => Ok(()),
            false => Err(TooLarge),
        }
    }

    fn candidate(&mut self, pairs: Pairs, guarded: bool, (pat, parent): (u32, usize)) -> usize {
        let mut candidate = Candidate {
            pairs,
            guarded,
            pat,
            parent,
            alts: Vec::new(),
            trivial: false,
            start: NONE,
            bound: NONE,
            otherwise: NONE,
        };
        candidate.ors_last();
        self.candidates.push(candidate);
        self.candidates.len() - 1
    }

    /// Pushes what pattern `pat` at `path` has to match; the place that the
    /// pattern of node `test` tests, if it is in there.
    fn pairs(&mut self, pat: u32, test: u32, path: &mut Vec<Step>, out: &mut Pairs) -> u32 {
        let typed = self.typed;
        let p = &typed.patterns;
        let r = p.pats[pat as usize];
        let (case, first, end) = match r.kind {
            PatKind::Wildcard | PatKind::Bind { sub: NONE, .. } => return NONE,
            PatKind::Bind { sub, .. } => return self.pairs(sub, test, path, out),
            PatKind::Deref { pat, .. } => {
                path.push((r.input, None, 0));
                let tested = self.pairs(pat, test, path, out);
                path.pop();
                return tested;
            }
            PatKind::Or { first, end } => {
                let mut tested = NONE;
                let mut alts = Vec::with_capacity((end - first) as usize);
                for &alt in p.alts_of(first, end) {
                    let mut pairs = Vec::new();
                    tested = tested.min(self.pairs(alt, test, path, &mut pairs));
                    alts.push((alt, pairs));
                }
                let binds = p.binds(pat);
                out.push(Rc::new(Pair::Or { alts, binds }));
                return tested;
            }
            PatKind::Range(range) => (self.scalar(r.input, range), 0, 0),
            PatKind::Text(text) => (Some(Case::Text(text)), 0, 0),
            PatKind::Product {
                variant,
                first,
                end,
            } => {
                let several = variant != NONE && {
                    let adt = typed.adts.variants[variant as usize].adt;
                    let adt = &typed.adts.adts[adt as usize];
                    adt.is_enum && adt.count > 1
                };
                (several.then_some(Case::Variant(variant)), first, end)
            }
            // A lone rest takes any slice.
            PatKind::Slice {
                minimum: 0,
                exact: false,
                first,
                end,
            } => (None, first, end),
            PatKind::Slice {
                minimum,
                exact,
                first,
                end,
            } => (Some(Case::Length(minimum, exact)), first, end),
        };
        let minimum = match r.kind {
            PatKind::Slice { minimum, .. } => minimum,
            _ => 0,
        };
        let mut tested = NONE;
        let mut below = Vec::new();
        for field in p.fields_of(first, end) {
            path.push((r.input, Some(field.sel), minimum));
            tested = tested.min(self.pairs(field.pat, test, path, &mut below));
            path.pop();
        }
        let Some(case) = case else {
            out.append(&mut below);
            return tested;
        };
        let known = self.paths.iter().position(|known| known == path);
        let place = known.unwrap_or_else(|| {
            self.paths.push(path.clone());
            self.paths.len() - 1
        }) as u32;
        out.push(Rc::new(Pair::Test(Test { place, case, below })));
        if r.node == test { place } else { tested }
    }

    /// What `range` of a value of type `input` tests, if anything.
    fn scalar(&self, input: TyId, range: u32) -> Option<Case> {
        let class = ScalarClass::of(input, self.typed.types.platform);
        if self.typed.patterns.full_range(class, range) {
            return None;
        }
        let range = self.typed.patterns.ranges[range as usize];
        Some(if range.lo != range.hi {
            Case::Range(range.lo, range.hi)
        } else if input == ty::BOOL {
            Case::Bool(range.lo != 0)
        } else if class.is_some_and(|class| class.nan_rank().is_none()) {
            Case::Integer(range.lo)
        } else {
            Case::Equal(range.lo)
        })
    }

    /// Builds the tree of the candidates `list` from block `start` on; the
    /// block that is reached when none of them matches.
    fn decide(&mut self, mut start: u32, mut list: &[usize], depth: u32) -> Result<u32, TooLarge> {
        if depth > MOST_DEPTH {
            return Err(TooLarge);
        }
        while let Some(&first) = list.first() {
            self.step()?;
            if self.candidates[first].start == NONE {
                self.candidates[first].start = start;
            }
            let done;
            (start, done) = if self.candidates[first].pairs.is_empty() {
                let otherwise = self.block();
                self.candidates[first].bound = start;
                self.candidates[first].otherwise = otherwise;
                (otherwise, 1)
            } else if list.iter().any(|&c| self.candidates[c].starts_with_or()) {
                self.expand(start, list, depth)?
            } else {
                self.test(start, list, depth)?
            };
            list = &list[done..];
        }
        Ok(start)
    }

    /// Expands the or-patterns that candidates of `list` start with, up to one
    /// with more to match, and decides between what they are then.
    fn expand(&mut self, start: u32, list: &[usize], depth: u32) -> Result<(u32, usize), TooLarge> {
        let more = |&c: &usize| {
            let c = &self.candidates[c];
            c.pairs.len() > 1 && c.starts_with_or()
        };
        let end = list.iter().position(more).map_or(list.len(), |at| at + 1);
        let mut expanded = Vec::new();
        for &c in &list[..end] {
            if !self.candidates[c].starts_with_or() {
                expanded.push(c);
                continue;
            }
            let or = self.candidates[c].pairs.remove(0);
            let Pair::Or { alts, binds } = &*or else {
                unreachable!("an or-pattern");
            };
            let guarded = self.candidates[c].guarded;
            for (alt, pairs) in alts {
                self.step()?;
                let alt = self.candidate(pairs.clone(), guarded, (*alt, c));
                self.candidates[c].alts.push(alt);
                expanded.push(alt);
            }
            let first = self.candidates[c].alts[0];
            self.candidates[first].start = self.candidates[c].start;
            self.candidates[c].trivial = !guarded && !binds;
        }
        let rest = self.decide(start, &expanded, depth + 1)?;
        for &c in &list[..end] {
            self.merge(c);
        }
        let last = list[end - 1];
        let pairs = std::mem::take(&mut self.candidates[last].pairs);
        if !pairs.is_empty() {
            let leaves = self.leaves(last);
            let failed = leaves.last().map(|&leaf| self.candidates[leaf].otherwise);
            for leaf in leaves {
                let candidate = &mut self.candidates[leaf];
                candidate.pairs = pairs.clone();
                let (bound, otherwise) = (candidate.bound, candidate.otherwise);
                let otherwise = match candidate.guarded {
                    true => otherwise,
                    false => failed.expect("a leaf"),
                };
                let none = self.decide(bound, &[leaf], depth + 1)?;
                self.edge(none, otherwise);
            }
        }
        Ok((rest, end))
    }

    /// Makes one candidate of the alternatives of an unguarded or-pattern
    /// without bindings.
    fn merge(&mut self, c: usize) {
        let alts = &self.candidates[c].alts;
        let plain = |&alt: &usize| self.candidates[alt].alts.is_empty();
        if !self.candidates[c].trivial || alts.is_empty() || !alts.iter().all(plain) {
            return;
        }
        let bound = self.block();
        for alt in std::mem::take(&mut self.candidates[c].alts) {
            let alt = &self.candidates[alt];
            let (from, start, otherwise) = (alt.bound, alt.start, alt.otherwise);
            self.edge(from, bound);
            let merged = &mut self.candidates[c];
            if merged.start == NONE {
                merged.start = start;
            }
            merged.otherwise = otherwise;
        }
        self.candidates[c].bound = bound;
    }

    /// Makes the first test of the first of `list`, and decides below each
    /// outcome between the candidates before the first that the test doesn't
    /// tell apart.
    fn test(&mut self, start: u32, list: &[usize], depth: u32) -> Result<(u32, usize), TooLarge> {
        let first = Rc::clone(&self.candidates[list[0]].pairs[0]);
        let Pair::Test(test) = &*first else {
            unreachable!("or-patterns are expanded first");
        };
        let mut outcomes: Vec<(Outcome, Vec<usize>)> = Vec::new();
        let mut sorted = 0;
        for &c in list {
            self.step()?;
            let Some(outcome) = self.outcome(test, c, &outcomes) else {
                break;
            };
            match outcomes.iter_mut().find(|(known, _)| *known == outcome) {
                Some((_, candidates)) => candidates.push(c),
                None => outcomes.push((outcome, vec![c])),
            }
            sorted += 1;
        }
        let rest = self.block();
        self.blocks[start as usize].0 = test.place;
        self.edge(start, rest);
        for (_, candidates) in outcomes {
            let branch = self.block();
            self.edge(start, branch);
            let none = self.decide(branch, &candidates, depth + 1)?;
            self.edge(none, rest);
        }
        Ok((rest, sorted))
    }

    /// The only outcome of `test` with which candidate `c` can match, if there
    /// is one, `outcomes` being those of the candidates before it. What the
    /// outcome decides is taken from the candidate.
    fn outcome(
        &mut self,
        test: &Test,
        c: usize,
        outcomes: &[(Outcome, Vec<usize>)],
    ) -> Option<Outcome> {
        let at_place = |pair: &Rc<Pair>| match &**pair {
            Pair::Test(own) if own.place == test.place => Some(own.case),
            _ => None,
        };
        let pairs = &self.candidates[c].pairs;
        let (at, case) = (pairs.iter().enumerate()).find_map(|(i, p)| Some((i, at_place(p)?)))?;
        let (outcome, decided) = match (test.case, case) {
            (Case::Variant(_), Case::Variant(variant)) => (Outcome::Variant(variant), true),
            (Case::Integer(_), Case::Integer(value)) => {
                let covers = |&c: &usize| {
                    let mut cases = self.candidates[c].pairs.iter().filter_map(at_place);
                    cases.any(
                        |case| matches!(case, Case::Range(lo, hi) if lo <= value && value <= hi),
                    )
                };
                let failing = outcomes.iter().find(|(o, _)| *o == Outcome::Failure);
                if failing.is_some_and(|(_, candidates)| candidates.iter().any(covers)) {
                    return None;
                }
                (Outcome::Integer(value), true)
            }
            (Case::Integer(_), Case::Range(lo, hi)) => {
                let within = |(outcome, _): &(Outcome, Vec<usize>)| matches!(*outcome, Outcome::Integer(value) if lo <= value && value <= hi);
                if outcomes.iter().any(within) {
                    return None;
                }
                (Outcome::Failure, false)
            }
            (Case::Bool(_), Case::Bool(true)) => (Outcome::Success, true),
            (Case::Bool(_), Case::Bool(false)) => (Outcome::Failure, true),
            (Case::Range(..), Case::Range(lo, hi)) if test.case != case => {
                let Case::Range(from, to) = test.case else {
                    unreachable!("a range");
                };
                if from <= hi && lo <= to {
                    return None;
                }
                (Outcome::Failure, false)
            }
            (Case::Range(lo, hi), Case::Bool(_) | Case::Integer(_) | Case::Equal(_)) => {
                let value = match case {
                    Case::Bool(value) => u128::from(value),
                    Case::Integer(value) | Case::Equal(value) => value,
                    _ => unreachable!("one value"),
                };
                if lo <= value && value <= hi {
                    return None;
                }
                (Outcome::Failure, false)
            }
            (Case::Range(..), Case::Range(..)) => (Outcome::Success, true),
            (Case::Equal(a), Case::Equal(b)) if a == b => (Outcome::Success, true),
            (Case::Text(a), Case::Text(b)) if self.same_text(a, b) => (Outcome::Success, true),
            (Case::Equal(_), Case::Equal(_)) | (Case::Text(_), Case::Text(_)) => {
                (Outcome::Failure, false)
            }
            (Case::Length(tested, true), Case::Length(length, exact)) => {
                match (tested == length, exact) {
                    (true, true) => (Outcome::Success, true),
                    (false, true) => (Outcome::Failure, false),
                    (_, false) if tested < length => (Outcome::Failure, false),
                    (_, false) => return None,
                }
            }
            (Case::Length(tested, false), Case::Length(length, exact)) => {
                match (tested == length, exact) {
                    (true, false) => (Outcome::Success, true),
                    _ if tested <= length => (Outcome::Success, false),
                    (_, true) => (Outcome::Failure, false),
                    (_, false) => return None,
                }
            }
            _ => return None,
        };
        if decided {
            let candidate = &mut self.candidates[c];
            let pair = candidate.pairs.remove(at);
            if let Pair::Test(test) = &*pair {
                candidate.pairs.extend(test.below.iter().cloned());
            }
            candidate.ors_last();
        }
        Some(outcome)
    }

    fn same_text(&self, a: u32, b: u32) -> bool {
        let p = &self.typed.patterns;
        let bytes = |text: u32| {
            let (start, len) = p.texts[text as usize];
            &p.text_bytes[start as usize..(start + len) as usize]
        };
        bytes(a) == bytes(b)
    }

    /// The candidates that `c` is bound as, in order.
    fn leaves(&self, c: usize) -> Vec<usize> {
        let mut leaves = Vec::new();
        let mut stack = vec![c];
        while let Some(at) = stack.pop() {
            let alts = &self.candidates[at].alts;
            if alts.is_empty() {
                leaves.push(at);
            }
            stack.extend(alts.iter().rev());
        }
        leaves
    }

    /// Whether leaf `leaf` chose alternative `alt`.
    fn chose(&self, mut leaf: usize, alt: u32) -> bool {
        while let Some(candidate) = self.candidates.get(leaf) {
            if candidate.pat == alt {
                return true;
            }
            leaf = candidate.parent;
        }
        false
    }

    /// Adds the edges from the binding of each leaf: to a failed guard, and
    /// both falsely to where the next leaf's tests start.
    fn lead_on(&mut self, roots: &[usize]) {
        let mut next = NONE;
        for &root in roots.iter().rev() {
            for leaf in self.leaves(root).into_iter().rev() {
                let candidate = &self.candidates[leaf];
                let (bound, otherwise) = (candidate.bound, candidate.otherwise);
                let (start, guarded) = (candidate.start, candidate.guarded);
                // What follows may be entered in other ways, which do not lead
                // to the next leaf.
                let failed = self.block();
                self.candidates[leaf].otherwise = failed;
                if next != NONE {
                    self.edge(bound, next);
                    self.edge(failed, next);
                }
                if guarded {
                    self.edge(bound, failed);
                    self.edge(failed, otherwise);
                }
                next = start;
            }
        }
    }

    /// Whether a block from `next` on tests `place`.
    fn reaches_test(&self, mut next: Vec<u32>, place: u32) -> bool {
        let mut seen = vec![false; self.blocks.len()];
        while let Some(block) = next.pop() {
            if std::mem::replace(&mut seen[block as usize], true) {
                continue;
            }
            let (tested, edges) = &self.blocks[block as usize];
            if *tested == place {
                return true;
            }
            next.extend(edges);
        }
        false
    }
}

impl Candidate {
    fn starts_with_or(&self) -> bool {
        matches!(self.pairs.first().map(|p| &**p), Some(Pair::Or { .. }))
    }

    /// Moves the or-patterns behind what a test decides.
    fn ors_last(&mut self) {
        self.pairs.sort_by_key(|p| matches!(**p, Pair::Or { .. }));
    }
}
