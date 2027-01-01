//! Normal forms of the associated types that aggregates' lifetime clauses
//! name (lowir only).
//!
//! A clause on an associated type of an aggregate's parameters (`struct
//! Splice<'a, I: Iterator> where I::Item: 'a`, or what a field `&'a I::Item`
//! has rustc infer) reaches the region check as that projection under the
//! instance's arguments: `<Bytes<'x> as Iterator>::Item: 'a` asks for
//! `'x: 'a`, where rustc normalizes the instantiated clause to `u8: 'a`. As
//! for an aggregate's fields ([`super::fieldnorm`]), once a body's types
//! resolve, the clauses of each aggregate type in it are instantiated with
//! numbered slots and normalized keeping regions, and the region check reads
//! them there ([`super::Typed::clause_norms`]).

use super::Cx;
use super::body::Body;
use super::infer::T;
use super::traits::TraitRef;
use super::ty::{List, Region, Subst, TyId, TyKind};
use super::useneeds::Labels;
use super::{Subject, quantified::fill_static};
use crate::names::{FxMap, NONE};

/// The subjects of one aggregate type's lifetime clauses in a body.
#[derive(Clone, Debug)]
pub struct ClauseNorm {
    /// The aggregate type, regions erased.
    pub of: TyId,
    /// `(subject, type)` for each subject whose normal form differs: as the
    /// declaration states it, and the form, whose regions are the
    /// instance's slots ([`super::FieldNorm`]).
    pub forms: Vec<(TyId, TyId)>,
    /// The aggregate's lifetime count.
    pub lifetimes: u32,
    /// The slots of its type arguments' regions.
    pub slots: u32,
}

/// How deep the clauses of aggregates that fields name are looked for.
const NESTED: usize = 8;
/// How many types one body's [`Body::settle_clauses`] looks into.
const SETTLED: usize = 4096;

impl Cx<'_> {
    /// Whether a lifetime clause of aggregate `def`, written or inferred,
    /// may name an associated type (memoized).
    fn clauses_projected(&mut self, def: u32) -> bool {
        if let Some(&known) = self.clauses_projected.get(&def) {
            return known;
        }
        let projected = self.clause_walk(def);
        self.clauses_projected.insert(def, projected);
        projected
    }

    /// [`Cx::clauses_projected`]'s walk of the aggregates `def` names.
    fn clause_walk(&self, def: u32) -> bool {
        let types = &self.out.types;
        let mut seen: FxMap<u32, ()> = FxMap::default();
        let mut defs = vec![def];
        while let Some(def) = defs.pop() {
            if seen.insert(def, ()).is_some() {
                continue;
            }
            let (lifetimes, preds) = self.out.generics_of(def);
            let named = |s: &Subject| matches!(*s, Subject::Type(t) if types.has_projections(t));
            if preds.iter().any(|p| named(&p.subject)) {
                return true;
            }
            // What rustc infers is a bound by one of its own lifetimes.
            if lifetimes.is_empty() {
                continue;
            }
            let mut stack = self.field_types(def);
            while let Some(ty) = stack.pop() {
                if types.has_projections(ty) {
                    return true;
                }
                if let TyKind::Adt { def, .. } = types.kind(ty) {
                    defs.push(def);
                }
                types.push_parts(ty, &mut stack);
            }
        }
        false
    }

    /// The types with projections that aggregate `def`'s lifetime clauses
    /// may have as subjects, over its own parameters: those written, and
    /// the projections in its fields and in the clauses of the aggregates
    /// these name, which rustc infers some of.
    fn projected_subjects(&mut self, def: u32, around: &mut Vec<u32>) -> Vec<TyId> {
        if around.len() == NESTED || around.contains(&def) || !self.clauses_projected(def) {
            return Vec::new();
        }
        let types = &self.out.types;
        let (lifetimes, preds) = self.out.generics_of(def);
        let written = preds.iter().filter_map(|p| match p.subject {
            Subject::Type(t) => Some(t),
            Subject::Region(_) => None,
        });
        let mut subjects: Vec<TyId> = written.filter(|&t| types.has_projections(t)).collect();
        if lifetimes.is_empty() {
            return subjects;
        }
        around.push(def);
        let mut stack = self.field_types(def);
        let mut seen: FxMap<TyId, ()> = FxMap::default();
        while let Some(ty) = stack.pop() {
            if seen.insert(ty, ()).is_some() {
                continue;
            }
            match self.out.types.kind(ty) {
                TyKind::Projection { .. } => {
                    subjects.push(ty);
                    continue;
                }
                TyKind::Adt { def, args, targs } => {
                    let regions = self.out.types.list(args).to_vec();
                    let regions: Vec<Region> = regions.into_iter().map(Region::from_raw).collect();
                    let items = self.out.types.list(targs).to_vec();
                    for t in self.projected_subjects(def, around) {
                        let s = Subst {
                            regions: Some(&regions),
                            types: &items,
                        };
                        stack.push(self.out.types.subst(t, s));
                    }
                }
                _ => {}
            }
            self.out.types.push_parts(ty, &mut stack);
        }
        around.pop();
        subjects.sort_unstable();
        subjects.dedup();
        subjects
    }

    /// The normal forms of `subjects`, those of aggregate `def`'s lifetime
    /// clauses, under type arguments `targs` and assumptions `env`; `None`
    /// when they are as the declaration states them.
    fn clause_norm(
        &mut self,
        env: &[TraitRef],
        subjects: &[TyId],
        (of, def, targs): (TyId, u32, List),
    ) -> Option<ClauseNorm> {
        let lifetimes = self.out.generics_of(def).0.len() as u32;
        let regions: Vec<Region> = (0..lifetimes).map(|i| Region::var(1 + i)).collect();
        let mut next = 1 + lifetimes;
        let labels = Labels {
            keep_static: false,
            unbound: false,
        };
        let items = self.out.types.list(targs).to_vec();
        let labeled: Vec<TyId> = (items.into_iter())
            .map(|t| self.label_with(t, 0, &mut next, labels))
            .collect();
        let s = Subst {
            regions: Some(&regions),
            types: &labeled,
        };
        let mut forms = Vec::new();
        for &subject in subjects {
            let ty = self.out.types.subst(subject, s);
            let normal = self.normalize_keeping(ty, env);
            let normal = self.select_trait_results_keeping(normal);
            if normal != ty {
                forms.push((subject, normal));
            }
        }
        (!forms.is_empty()).then_some(ClauseNorm {
            of,
            forms,
            lifetimes,
            slots: next - 1 - lifetimes,
        })
    }
}

impl Body<'_, '_> {
    /// The type of the inherent impl that `def` is a member of, under the
    /// arguments `targs` of its use.
    fn inherent_self(&mut self, def: u32, targs: List) -> Option<TyId> {
        let inherent = &self.cx.out.inherent;
        let header = inherent.selfs.get(inherent.members.get(&def)?)?.template;
        let items = self.cx.out.types.list(targs).to_vec();
        let s = Subst {
            regions: None,
            types: &items,
        };
        Some(self.cx.out.types.subst(header, s))
    }

    /// Whether type `ty` names no aggregate whose clauses or storage name
    /// an associated type, itself or through what it is made of. A crate's
    /// bodies share most of their types, so the answer is kept by type
    /// ([`super::ty::Types::calm`]).
    fn calms(&mut self, mut ty: TyId) -> bool {
        // What a reference or a list refers to says it all.
        loop {
            let types = &self.cx.out.types;
            if let Some(known) = types.calm(ty) {
                return known;
            }
            ty = match types.kind(ty) {
                TyKind::Reference { referent: t, .. }
                | TyKind::Pointer { pointee: t, .. }
                | TyKind::Array { elem: t, .. }
                | TyKind::Slice(t) => t,
                _ => break,
            };
        }
        // (The lists are kept: most types are one body's own, and have a
        // part or two.)
        let (mut met, mut stack) = std::mem::take(&mut self.cx.calm_lists);
        met.clear();
        stack.clear();
        stack.push(ty);
        let mut calm = true;
        while let Some(t) = stack.pop() {
            match self.cx.out.types.calm(t) {
                Some(true) => continue,
                Some(false) => {
                    calm = false;
                    break;
                }
                None => {}
            }
            // (Until the walk ends, what it met counts as calm.)
            self.cx.out.types.set_calm(t, Some(true));
            met.push(t);
            match self.cx.out.types.kind(t) {
                TyKind::Adt { def, .. }
                    if self.cx.clauses_projected(def) || self.storage_projected(def) =>
                {
                    calm = false;
                    break;
                }
                TyKind::FnItem { def, targs, .. } if targs != List::EMPTY => {
                    stack.extend(self.inherent_self(def, targs));
                }
                _ => {}
            }
            self.cx.out.types.push_parts(t, &mut stack);
        }
        if !calm {
            for &t in &met {
                self.cx.out.types.set_calm(t, None);
            }
            self.cx.out.types.set_calm(ty, Some(false));
        }
        self.cx.calm_lists = (met, stack);
        calm
    }

    /// The types of the body's expressions, each once, and of its bindings
    /// that [`Body::settle_drops`] and [`Body::settle_clauses`] have to look
    /// into: all but the calm ones ([`Body::calms`]).
    pub(super) fn held_types(&mut self) -> (Vec<TyId>, Vec<TyId>) {
        let out = &self.cx.out;
        // What an early evaluation finds may not be declared yet.
        let known = out.traits.all_indexed;
        let loud = |ty: TyId| !known || out.types.calm(ty) != Some(true);
        let written = &out.node_types[self.file as usize];
        let mut values: Vec<TyId> = Vec::new();
        for &(node, _) in self.nodes.iter() {
            if let Some(&ty) = written.get(node as usize)
                && loud(ty)
                && ty != NONE
            {
                values.push(ty);
            }
        }
        values.sort_unstable();
        values.dedup();
        let mut locals: Vec<(u32, T)> = (self.locals.iter())
            .filter(|(_, t)| t.as_canon().is_none_or(loud))
            .map(|(&def, &t)| (def, t))
            .collect();
        locals.sort_unstable_by_key(|&(def, _)| def);
        let mut locals: Vec<TyId> = (locals.into_iter())
            .filter_map(|(_, t)| self.resolve(t))
            .collect();
        if known {
            values.retain(|&ty| !self.calms(ty));
            locals.retain(|&ty| !self.calms(ty));
        }
        (values, locals)
    }

    /// Records the normal forms of what the lifetime clauses of the
    /// aggregates in the types of the body's expressions and bindings,
    /// `held` ([`Body::held_types`]), and of its signature name, and of
    /// those around the associated constants `consts` that it uses
    /// ([`super::Typed::clause_norms`]).
    pub(super) fn settle_clauses(&mut self, mut held: Vec<TyId>, consts: &[(u32, List)]) {
        let signature = self.cx.out.def_ty.get(self.def as usize).copied();
        held.extend(signature.filter(|&ty| ty != NONE));
        for &(def, targs) in consts {
            held.extend_from_slice(self.cx.out.types.list(targs));
            held.extend(self.inherent_self(def, targs));
        }
        if self.cx.out.traits.all_indexed {
            held.retain(|&ty| !self.calms(ty));
        }
        let mut met: FxMap<TyId, ()> = FxMap::default();
        let mut subjects: FxMap<u32, Vec<TyId>> = FxMap::default();
        let mut found: Vec<(TyId, u32, List)> = Vec::new();
        while let Some(ty) = held.pop() {
            if met.len() == SETTLED || met.insert(ty, ()).is_some() {
                continue;
            }
            match self.cx.out.types.kind(ty) {
                TyKind::Adt { def, targs, .. } if targs != List::EMPTY => {
                    if self.cx.clauses_projected(def) {
                        found.push((ty, def, targs));
                    }
                }
                // An impl's member needs its impl's type.
                TyKind::FnItem { def, targs, .. } if targs != List::EMPTY => {
                    held.extend(self.inherent_self(def, targs));
                }
                _ => {}
            }
            self.cx.out.types.push_parts(ty, &mut held);
        }
        if found.is_empty() {
            return;
        }
        let env = self.env();
        let mut norms: Vec<ClauseNorm> = Vec::new();
        for (ty, def, _) in found {
            let ty = fill_static(&mut self.cx.out, ty);
            let ty = self.cx.out.types.erase_regions(ty);
            let TyKind::Adt { targs, .. } = self.cx.out.types.kind(ty) else {
                continue;
            };
            if norms.iter().any(|n| n.of == ty) {
                continue;
            }
            let named = (subjects.entry(def))
                .or_insert_with(|| self.cx.projected_subjects(def, &mut Vec::new()));
            norms.extend(self.cx.clause_norm(&env, named, (ty, def, targs)));
        }
        if !norms.is_empty() {
            let def = self.def;
            self.cx.out.clause_norms.insert(def, norms);
            self.cx.note(|notes| notes.clause_norms.push(def));
        }
    }
}
