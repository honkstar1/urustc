//! Destruction region requirements (rustc's `dropck_outlives`).
//!
//! Destroying a value requires only some of its type's regions to be
//! live. A nominal type's requirement is its declaration's ([`Need`]),
//! by its own generic parameters: a custom destructor requires every
//! region argument and everything a type argument holds, except at the
//! impl's `#[may_dangle]` parameters (rustc's `destructor_constraints`:
//! `Vec<&'a T>`'s destruction leaves `'a` free); every field then
//! requires what destroying it does, as rustc's `PhantomData<T>` stands
//! for a `T` it owns. References, pointers, functions and scalars
//! require nothing, nor does a type that needs no drop. A declaration is
//! computed when a value of it is first destroyed, with those its fields
//! hold, to a fixpoint for recursive ones: most aggregates of a crate are
//! its libraries', which no body here destroys.
//!
//! What a value's own type decides stays with the value: a closure's
//! captures, and the regions of a trait object, a projection or an
//! opaque result, whose destructor the type hides (rustc's
//! `constraints.outlives`). A generated body holds across its
//! suspensions values only its body types, so when any is destroyed with
//! it every capture is required, as rustc's witness rule does.

use super::Plan;
use crate::bodies::{Bodies, Place, StmtKind, Term};
use crate::names::{Crate, FxMap, NONE};
use crate::regions::rty::{self, RTy, RTypes};
use crate::types::adt::{BLIND_LIFETIME, Field};
use crate::types::assume::Assumption;
use crate::types::ty::{List, Region, TyId, TyKind, Types};
use crate::types::{FieldNorm, Typed};
use std::sync::OnceLock;

/// What destroying a value of a nominal type requires, by its
/// declaration's parameters.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Need {
    /// The region parameters that must be live, ascending.
    regions: Vec<u32>,
    /// The type parameters whose values are destroyed, ascending.
    owned: Vec<u32>,
    /// The type parameters everything in which must be live, ascending.
    live: Vec<u32>,
    /// Whether a field destroys a projection (`T::Item`): the value's
    /// own field types decide.
    fields: bool,
}

/// Adds `at` to ascending set `set`.
fn insert(set: &mut Vec<u32>, at: u32) {
    if let Err(i) = set.binary_search(&at) {
        set.insert(i, at);
    }
}

#[derive(Default)]
pub struct Dropck {
    /// Each aggregate record's requirement, once asked.
    needs: Vec<OnceLock<Box<Need>>>,
    /// The `PhantomData` and `Box` definitions, or [`NONE`]: each owns
    /// its first argument.
    owners: [u32; 2],
    /// The generated bodies a value of whose own is destroyed with them
    /// at a suspension ([`Plan::note_interior`]).
    interior: FxMap<u32, ()>,
    /// The where-clauses that give an associated type `Copy`.
    copied: Vec<Assumption>,
}

/// What a body assumes associated types to outlive
/// ([`crate::regions::facts::BodyView::live_clauses`]).
type Clause = (RTy, Region);

/// What a body knows of its own regions.
#[derive(Clone, Copy)]
pub struct Known<'a> {
    pub clauses: &'a [Clause],
    /// [`crate::regions::facts::BodyView::values`].
    pub values: &'a [(u32, u32)],
}

/// One requirement of a destruction.
#[derive(Clone, Copy, Debug)]
pub enum Required {
    Region(Region),
    /// The inferred regions of a closure's signature
    /// ([`crate::regions::facts::BodyFacts::closure_sigs`]).
    Signature(u32),
}

impl Dropck {
    pub fn new(k: &Crate, typed: &Typed) -> Dropck {
        let lang = |name| k.lang_struct(name).unwrap_or(NONE);
        let mut out = Dropck {
            needs: Vec::new(),
            owners: [lang("phantom_data"), lang("owned_box")],
            interior: FxMap::default(),
            copied: typed.adts.copied_projections(&typed.types),
        };
        out.extend(typed);
        out
    }

    /// How many aggregate records are known.
    pub fn len(&self) -> usize {
        self.needs.len()
    }

    /// Makes room for the aggregates declared since: those of an imported
    /// body decoded when an instance demanded it
    /// ([`crate::monomorphization`]).
    pub fn extend(&mut self, typed: &Typed) {
        self.needs.resize_with(typed.adts.adts.len(), OnceLock::new);
    }

    /// What destroying a value of aggregate `adt` requires.
    fn need(&self, typed: &Typed, adt: u32) -> &Need {
        let cell = &self.needs[adt as usize];
        if cell.get().is_none() {
            self.decide(typed, adt);
        }
        cell.get().expect("a decided aggregate")
    }

    /// Decides the requirement of `root` and of the undecided aggregates it
    /// holds, which hold earlier ones or each other.
    #[cold]
    fn decide(&self, typed: &Typed, root: u32) {
        let order = self.declaration_order(typed, root);
        let mut known: FxMap<u32, Box<Need>> = FxMap::default();
        loop {
            let mut changed = false;
            for &adt in &order {
                let need = self.declared(typed, adt, &known);
                if known.get(&adt).is_none_or(|old| **old != need) {
                    // A first answer is news only to a record that holds
                    // one met later, itself included.
                    changed |= known.contains_key(&adt) || need != Need::default();
                    known.insert(adt, Box::new(need));
                }
            }
            if !changed {
                break;
            }
        }
        for (adt, need) in known {
            // Another thread may have come to the same answer first.
            let held = &self.needs[adt as usize];
            if let Err(need) = held.set(need) {
                debug_assert_eq!(held.get(), Some(&need));
            }
        }
    }

    /// Declaration `adt`'s requirement from those decided or `known` so far
    /// of its fields'.
    fn declared(&self, typed: &Typed, adt: u32, known: &FxMap<u32, Box<Need>>) -> Need {
        let (adts, types) = (&typed.adts, &typed.types);
        let a = adts.adts[adt as usize];
        let mut need = Need::default();
        let TyKind::Adt { def, .. } = types.kind(a.ty) else {
            return need;
        };
        if a.drop != NONE {
            let blind = adts.blind.get(&adt).map_or(&[][..], |blind| blind);
            let read = |at: &u32| !blind.contains(at);
            let lifetimes = 0..typed.generics_of(def).0.len() as u32;
            (need.regions).extend(lifetimes.filter(|at| read(&(BLIND_LIFETIME | at))));
            (need.live).extend((0..typed.params_of(def).len() as u32).filter(read));
        }
        if self.owners.contains(&def) {
            insert(&mut need.owned, 0);
        }
        // A union's fields and `ManuallyDrop`'s value are never
        // destroyed.
        if a.is_union || def == adts.manually_drop {
            return need;
        }
        let mut stack: Vec<TyId> = (a.first..a.first + a.count)
            .flat_map(|v| adts.variant_fields(v).iter().map(|f| f.ty))
            .collect();
        while let Some(ty) = stack.pop() {
            match types.kind(ty) {
                TyKind::Tuple(items) => stack.extend_from_slice(types.list(items)),
                TyKind::Array {
                    len_lo: 0,
                    len_hi: 0,
                    ..
                } => {}
                TyKind::Array { elem, .. }
                | TyKind::ArrayN { elem, .. }
                | TyKind::Slice(elem)
                | TyKind::Pattern { base: elem, .. } => stack.push(elem),
                TyKind::Param { index, .. } => insert(&mut need.owned, index),
                TyKind::Projection { .. } => need.fields = true,
                TyKind::Dynamic { .. } | TyKind::Opaque { .. } | TyKind::Closure { .. } => {
                    mentions(types, ty, &mut need);
                }
                TyKind::Adt { def, args, targs } => {
                    let Some(&inner) = adts.of_def.get(&def) else {
                        continue;
                    };
                    let decided = self.needs[inner as usize].get();
                    let Some(inner) = decided.or_else(|| known.get(&inner)) else {
                        continue;
                    };
                    let (args, targs) = (types.list(args), types.list(targs));
                    for &at in &inner.regions {
                        let region = args.get(at as usize).map(|&raw| Region::from_raw(raw));
                        if let Some((0, index)) = region.and_then(Region::as_bound) {
                            insert(&mut need.regions, index);
                        }
                    }
                    for &at in &inner.live {
                        if let Some(&t) = targs.get(at as usize) {
                            mentions(types, t, &mut need);
                        }
                    }
                    stack.extend(inner.owned.iter().filter_map(|&at| targs.get(at as usize)));
                    need.fields |= inner.fields;
                }
                _ => {}
            }
        }
        need
    }

    /// `root` and the undecided aggregates it holds by value, each after
    /// those its fields hold (a recursive one's in the order met).
    fn declaration_order(&self, typed: &Typed, root: u32) -> Vec<u32> {
        let (adts, types) = (&typed.adts, &typed.types);
        let mut order = Vec::new();
        let mut seen: FxMap<u32, ()> = FxMap::default();
        let mut stack = vec![(root, false)];
        while let Some((adt, done)) = stack.pop() {
            if done {
                order.push(adt);
                continue;
            }
            if seen.insert(adt, ()).is_some() {
                continue;
            }
            stack.push((adt, true));
            let a = adts.adts[adt as usize];
            let mut held: Vec<TyId> = (a.first..a.first + a.count)
                .flat_map(|v| adts.variant_fields(v).iter().map(|f| f.ty))
                .collect();
            while let Some(ty) = held.pop() {
                if let TyKind::Adt { def, .. } = types.kind(ty)
                    && let Some(&inner) = adts.of_def.get(&def)
                    && self.needs[inner as usize].get().is_none()
                    && !seen.contains_key(&inner)
                {
                    stack.push((inner, false));
                }
                held.extend_from_slice(&parts(types, ty));
            }
        }
        order
    }

    /// Whether the clauses of the body entered ([`Adts::enter_body`]) say that a
    /// value of type `ty` needs no drop: `struct K<T: L>(T::Out)` where `T::Out:
    /// Copy` (rustc's `needs_drop` under the body's assumptions).
    ///
    /// [`Adts::enter_body`]: crate::types::adt::Adts::enter_body
    pub fn assumed_trivial(&self, typed: &Typed, ty: TyId) -> bool {
        let (types, adts) = (&typed.types, &typed.adts);
        if self.copied.is_empty() || !types.has_params(ty) {
            return false;
        }
        // Each part, and the arguments of the declaration whose field it is.
        let mut stack: Vec<(TyId, Option<Vec<TyId>>)> = vec![(ty, None)];
        let mut seen: FxMap<(TyId, Option<Vec<TyId>>), ()> = FxMap::default();
        while let Some((ty, args)) = stack.pop() {
            if !typed.layouts.may_drop(ty)
                || match &args {
                    None => adts.is_copy(types, ty),
                    Some(args) => adts.assumes_field_copy(types, &self.copied, (ty, args)),
                }
                || seen.insert((ty, args.clone()), ()).is_some()
            {
                continue;
            }
            let given = |t: TyId| match (&args, types.kind(t)) {
                (None, _) => Some(t),
                (Some(args), TyKind::Param { index, .. }) => args.get(index as usize).copied(),
                _ => (!types.has_params(t)).then_some(t),
            };
            match types.kind(ty) {
                TyKind::Param { .. } if args.is_some() => match given(ty) {
                    Some(t) => stack.push((t, None)),
                    None => return false,
                },
                TyKind::Adt { def, targs, .. } => {
                    let (Some(adt), Some(targs)) = (
                        adts.of_ty(types, ty),
                        (types.list(targs).iter().map(|&t| given(t)))
                            .collect::<Option<Vec<TyId>>>(),
                    ) else {
                        return false;
                    };
                    let a = adts.adts[adt as usize];
                    if a.drop != NONE {
                        return false;
                    }
                    if !a.is_union && def != adts.manually_drop {
                        let own = (adts.of_def.get(&def) == Some(&adt)).then_some(targs);
                        let fields =
                            (a.first..a.first + a.count).flat_map(|v| adts.variant_fields(v));
                        stack.extend(fields.map(|f| (f.ty, own.clone())));
                    }
                }
                TyKind::Tuple(_)
                | TyKind::Array { .. }
                | TyKind::ArrayN { .. }
                | TyKind::Pattern { .. } => {
                    stack.extend(parts(types, ty).into_iter().map(|t| (t, args.clone())));
                }
                _ => return false,
            }
        }
        true
    }

    /// Calls `f` on each requirement of destroying a value of type
    /// checking type `pty`, whose region type is `ty`, in a body that
    /// knows `known` of its regions ([`RTypes::visit_live`]).
    pub fn required(
        &self,
        rt: &mut RTypes,
        (typed, known): (&Typed, Known<'_>),
        (pty, ty): (TyId, RTy),
        f: &mut dyn FnMut(Required),
    ) {
        self.require(rt, (typed, known), (pty, ty), false, f);
    }

    /// [`Self::required`]; `within` the normal form of a projection, whose
    /// regions may be marks ([`foreign`]).
    fn require(
        &self,
        rt: &mut RTypes,
        (typed, known): (&Typed, Known<'_>),
        (pty, ty): (TyId, RTy),
        within: bool,
        f: &mut dyn FnMut(Required),
    ) {
        let (types, clauses) = (&typed.types, known.clauses);
        let mut stack = vec![(pty, ty)];
        let mut opened: FxMap<(TyId, Vec<u32>), ()> = FxMap::default();
        while let Some((pty, ty)) = stack.pop() {
            if ty == NONE || !may_drop(typed, pty) && !hides(types, rt, (pty, ty)) {
                continue;
            }
            let parts = parts(types, pty);
            let part = |at: usize| parts.get(at).copied().unwrap_or(NONE);
            match rt.kind(ty) {
                TyKind::Tuple(items) => {
                    let items = rt.list(items).iter().enumerate();
                    stack.extend(items.map(|(at, &item)| (part(at), item)));
                }
                TyKind::Array { elem, .. }
                | TyKind::ArrayN { elem, .. }
                | TyKind::Slice(elem)
                | TyKind::Pattern { base: elem, .. } => stack.push((part(0), elem)),
                TyKind::Adt { def, args, targs } => {
                    let Some(&adt) = typed.adts.of_def.get(&def) else {
                        continue;
                    };
                    let need = self.need(typed, adt);
                    for &at in &need.regions {
                        if let Some(&raw) = rt.list(args).get(at as usize) {
                            f(Required::Region(Region::from_raw(raw)));
                        }
                    }
                    for &at in &need.live {
                        if let Some(&t) = rt.list(targs).get(at as usize) {
                            live(rt, t, clauses, f);
                        }
                    }
                    for &at in &need.owned {
                        if let Some(&t) = rt.list(targs).get(at as usize) {
                            stack.push((part(at as usize), t));
                        }
                    }
                    if need.fields && opened.insert((pty, outline(rt, ty)), ()).is_none() {
                        for (pty, field, declared) in field_types(rt, typed, (pty, ty)) {
                            let whole = declared.filter(|_| !within);
                            let Some(whole) = whole else {
                                stack.push((pty, field));
                                continue;
                            };
                            // Where it requires a region that is not one of
                            // the value's, it is any type of its projection's
                            // regions.
                            let mut found = Vec::new();
                            let one = (pty, field);
                            self.require(rt, (typed, known), one, true, &mut |r| found.push(r));
                            match found.iter().any(|&r| foreign(typed, known, r)) {
                                true => stack.push((pty, whole)),
                                false => found.into_iter().for_each(&mut *f),
                            }
                        }
                    }
                }
                TyKind::Closure { id, args, .. } => {
                    let own = rt.environments.get(&id).copied();
                    match own.filter(|_| !self.interior.contains_key(&id)) {
                        Some((own, fields)) => {
                            let fields: Vec<RTy> = rt.list(fields).to_vec();
                            let at: FxMap<u32, u32> = match own == args {
                                true => FxMap::default(),
                                false => (rt.list(own).iter().copied())
                                    .zip(rt.list(args).iter().copied())
                                    .collect(),
                            };
                            for (i, field) in fields.into_iter().enumerate() {
                                let one = (part(i), field);
                                self.require(rt, (typed, known), one, within, &mut |r| {
                                    f(match r {
                                        Required::Region(r) => {
                                            let raw = at.get(&r.raw()).copied();
                                            Required::Region(raw.map_or(r, Region::from_raw))
                                        }
                                        r => r,
                                    });
                                });
                            }
                        }
                        None => live(rt, ty, clauses, f),
                    }
                }
                // An opaque result's destructor may read all its type may
                // name, whatever type it hides (rustc's borrow check never
                // reveals it).
                TyKind::Opaque { .. } => live(rt, ty, clauses, f),
                TyKind::Projection { .. } if of_opaque(rt, ty) => live(rt, ty, clauses, f),
                // The concrete type, where type checking knows it, may
                // still hold nothing its destruction reads. A projection
                // that stays one is any type to the destruction of what
                // holds it, `Copy` or not.
                TyKind::Dynamic { .. } | TyKind::Projection { .. }
                    if pty == NONE
                        || matches!(types.kind(pty), TyKind::Projection { .. })
                        || self.may_require(typed, pty) =>
                {
                    live(rt, ty, clauses, f);
                }
                _ => {}
            }
        }
    }

    /// Whether destroying a value of type checking type `ty` may
    /// require a region (types of inferred bindings omit region
    /// arguments).
    pub fn may_require(&self, typed: &Typed, ty: TyId) -> bool {
        let types = &typed.types;
        if !may_drop(typed, ty) {
            return false;
        }
        // Its value's region type may still name opaque results.
        if typed.opaques.concealing.contains_key(&ty) {
            return true;
        }
        let mut stack = vec![ty];
        let mut opened: FxMap<TyId, ()> = FxMap::default();
        while let Some(ty) = stack.pop() {
            if !may_drop(typed, ty) && !types.has_projections(ty) || silent(typed, ty) {
                continue;
            }
            match types.kind(ty) {
                TyKind::Adt { def, targs, .. } => {
                    let Some(&adt) = typed.adts.of_def.get(&def) else {
                        continue;
                    };
                    let need = self.need(typed, adt);
                    let targs = types.list(targs);
                    let held = |at: &u32| targs.get(*at as usize).is_some_and(|&t| holds(typed, t));
                    if !need.regions.is_empty() || need.live.iter().any(held) {
                        return true;
                    }
                    if need.fields && opened.insert(ty, ()).is_none() {
                        // The instance states what its projections are, which
                        // may name regions that its type does not: those of
                        // a closure's result.
                        match instance_fields(typed, ty) {
                            Some(fields) => stack.extend(fields),
                            None if holds(typed, ty) => {
                                stack.extend(declared_fields(typed, adt).map(|f| f.ty));
                            }
                            None => {}
                        }
                    }
                    stack.extend(need.owned.iter().filter_map(|&at| targs.get(at as usize)));
                }
                TyKind::Closure { id, .. } if types.generated(ty).is_some() => {
                    let inputs = match types.kind(types.closures[id as usize].sig) {
                        TyKind::Function { params, .. } => types.list(params),
                        _ => &[],
                    };
                    if holds(typed, ty) || inputs.iter().any(|&t| holds(typed, t)) {
                        return true;
                    }
                }
                TyKind::Dynamic { .. } | TyKind::Projection { .. } | TyKind::Opaque { .. } => {
                    return true;
                }
                _ => stack.extend_from_slice(&parts(types, ty)),
            }
        }
        false
    }
}

impl Plan {
    /// Records whether generated body `at` destroys a value of its own
    /// when it is destroyed suspended: not its captures, which are its
    /// environment's.
    pub(super) fn note_interior(&mut self, typed: &Typed, b: &Bodies, at: usize) {
        let body = &b.bodies[at];
        if body.closure == NONE
            || typed.types.closures[body.closure as usize]
                .generated
                .is_none()
        {
            return;
        }
        let [_, _, _, blocks, projections] = b.ranges(at);
        let first = blocks.start as u32;
        let mut stack: Vec<u32> = (b.blocks[blocks.clone()].iter())
            .filter_map(|block| match block.term {
                Term::Suspend { cancel, .. } => Some(cancel),
                _ => None,
            })
            .collect();
        let mut seen: FxMap<u32, ()> = FxMap::default();
        while let Some(block) = stack.pop() {
            if block == NONE || seen.insert(block, ()).is_some() {
                continue;
            }
            let block = b.blocks[(first + block) as usize];
            for stmt in block.first..block.end {
                let StmtKind::Drop { place, .. } = b.stmts[stmt as usize].kind else {
                    continue;
                };
                let mut root = place;
                while let Place::Projection(p) = root {
                    root = b.projections[projections.start + p as usize].base;
                }
                if root != Place::Local(0) && self.op(at, stmt).is_some() {
                    self.dropck.interior.insert(body.closure, ());
                    return;
                }
            }
            stack.extend(block.term.successors());
        }
    }
}

/// The types type checking type `ty` holds by value or names as an
/// argument: an aggregate's type arguments, a tuple's elements, an
/// array's, a closure's captures.
fn parts(types: &Types, ty: TyId) -> Vec<TyId> {
    if ty == NONE {
        return Vec::new();
    }
    match types.kind(ty) {
        TyKind::Tuple(list) | TyKind::Adt { targs: list, .. } => types.list(list).to_vec(),
        TyKind::Array { elem, .. }
        | TyKind::ArrayN { elem, .. }
        | TyKind::Slice(elem)
        | TyKind::Pattern { base: elem, .. } => vec![elem],
        TyKind::Closure { id, targs, .. } => types.closure_env(id, targs).unwrap_or(&[]).to_vec(),
        _ => Vec::new(),
    }
}

/// Whether a value of type checking type `ty` may need drop ([`NONE`]:
/// unknown).
fn may_drop(typed: &Typed, ty: TyId) -> bool {
    ty == NONE || typed.layouts.may_drop(ty)
}

/// Whether a value of type checking type `pty`, whose region type is
/// `ty`, holds an opaque result or a projection. Destroying a value that
/// needs drop requires such a part's regions even when the part itself
/// needs none (rustc: `(impl Copy + 'a, Guard<'b>)` requires `'a`, though
/// `impl Copy + 'a` alone is never destroyed).
fn hides(types: &Types, rt: &RTypes, (pty, ty): (TyId, RTy)) -> bool {
    rt.t.has_opaques(ty) || pty != NONE && types.has_projections(pty)
}

/// Whether `ty` is an associated type of an opaque type, or of such a one:
/// as unknown to its user as the opaque type is.
fn of_opaque(rt: &RTypes, mut ty: RTy) -> bool {
    while let TyKind::Projection { targs, .. } = rt.kind(ty) {
        match rt.list(targs).first() {
            Some(&base) => ty = base,
            None => return false,
        }
    }
    matches!(rt.kind(ty), TyKind::Opaque { .. })
}

/// Adds every parameter declared type `ty` mentions to `need`.
fn mentions(types: &Types, ty: TyId, need: &mut Need) {
    let mut budget = 1u32 << 16;
    rty::visit_free(types, ty, 0, &mut budget, &mut |r| {
        if let Some((_, index)) = r.as_bound() {
            insert(&mut need.regions, index);
        }
    });
    let mut stack = vec![ty];
    while let Some(ty) = stack.pop() {
        match types.kind(ty) {
            TyKind::Param { index, .. } => insert(&mut need.live, index),
            TyKind::Reference { referent: t, .. } | TyKind::Pointer { pointee: t, .. } => {
                stack.push(t);
            }
            TyKind::Function { params, result, .. } => {
                stack.extend_from_slice(types.list(params));
                stack.push(result);
            }
            TyKind::FnItem { targs, .. }
            | TyKind::Dynamic { targs, .. }
            | TyKind::Projection { targs, .. }
            | TyKind::Opaque { targs, .. } => stack.extend_from_slice(types.list(targs)),
            _ => stack.extend(parts(types, ty)),
        }
    }
}

/// Calls `f` on what a live value of region type `ty` keeps live.
fn live(rt: &RTypes, ty: RTy, clauses: &[Clause], f: &mut dyn FnMut(Required)) {
    rt.visit_live(ty, 0, clauses, &mut |r, _| {
        if r.as_bound().is_none() {
            f(Required::Region(r));
        }
    });
    let mut closures = Vec::new();
    rt.live_closures(ty, clauses, &mut closures);
    closures
        .into_iter()
        .for_each(|id| f(Required::Signature(id)));
}

/// Whether type checking type `ty` names a region anywhere, or an
/// aggregate with lifetime parameters, whose arguments type checking
/// may omit.
fn holds(typed: &Typed, ty: TyId) -> bool {
    names(typed, ty, false)
}

/// Whether aggregate `ty` can hold no region of a value of it: neither its
/// arguments nor what its fields project from them names one. The trait
/// objects its declaration writes are `'static`.
fn silent(typed: &Typed, ty: TyId) -> bool {
    matches!(typed.types.kind(ty), TyKind::Adt { .. }) && !names(typed, ty, true)
}

/// [`holds`], or with `closures` also whether `ty` names a closure, whose
/// result may name regions that its captures do not.
fn names(typed: &Typed, ty: TyId, closures: bool) -> bool {
    let types = &typed.types;
    let mut stack = vec![ty];
    while let Some(ty) = stack.pop() {
        match types.kind(ty) {
            TyKind::Adt { def, targs, .. } => {
                if !typed.generics_of(def).0.is_empty() {
                    return true;
                }
                stack.extend_from_slice(types.list(targs));
            }
            TyKind::Tuple(items) => stack.extend_from_slice(types.list(items)),
            TyKind::Closure { .. } if closures => return true,
            TyKind::Closure { id, targs, .. } => {
                stack.extend_from_slice(types.closure_env(id, targs).unwrap_or(&[]));
            }
            TyKind::Array { elem, .. }
            | TyKind::ArrayN { elem, .. }
            | TyKind::Slice(elem)
            | TyKind::Pattern { base: elem, .. } => stack.push(elem),
            TyKind::Pointer { pointee, .. } => stack.push(pointee),
            TyKind::Reference { .. }
            | TyKind::Dynamic { .. }
            | TyKind::Projection { .. }
            | TyKind::Opaque { .. }
            | TyKind::FnItem { .. }
            | TyKind::Function { .. } => return true,
            _ => {}
        }
    }
    false
}

/// What tells region type `ty` from others of one type checking type: its
/// parts without projections, and the regions of each projection. (The
/// fields of `Stack<T: Layer>` holding a `Box<Stack<T::Below>>` name longer
/// projections at each step, of types that repeat.)
fn outline(rt: &RTypes, ty: RTy) -> Vec<u32> {
    let mut out = Vec::new();
    let mut stack = vec![ty];
    while let Some(ty) = stack.pop() {
        if !rt.t.has_projections(ty) {
            out.push(ty);
            continue;
        }
        let first = out.len() + 1;
        match rt.kind(ty) {
            TyKind::Tuple(items) => stack.extend_from_slice(rt.list(items)),
            TyKind::Array { elem, .. }
            | TyKind::ArrayN { elem, .. }
            | TyKind::Slice(elem)
            | TyKind::Pattern { base: elem, .. } => stack.push(elem),
            TyKind::Reference {
                region, referent, ..
            } => {
                out.push(region.raw());
                stack.push(referent);
            }
            TyKind::Adt { args, targs, .. } => {
                out.extend_from_slice(rt.list(args));
                stack.extend_from_slice(rt.list(targs));
            }
            _ => {
                out.push(NONE);
                rt.visit_live(ty, 0, &[], &mut |r, _| out.push(r.raw()));
                out[first..].sort_unstable();
                let mut last = NONE;
                let mut kept = first;
                for at in first..out.len() {
                    if out[at] != last {
                        last = out[at];
                        out[kept] = last;
                        kept += 1;
                    }
                }
                out.truncate(kept);
            }
        }
    }
    out
}

/// The fields that may need drop of a value of nominal type `ty` (type
/// checking's `pty`, whose instance states its concrete field types). One
/// whose normal form the body settled comes with its declared type if that
/// form names regions other than the value's.
fn field_types(
    rt: &mut RTypes,
    typed: &Typed,
    (pty, ty): (TyId, RTy),
) -> Vec<(TyId, RTy, Option<RTy>)> {
    let TyKind::Adt { def, args, targs } = rt.kind(ty) else {
        return Vec::new();
    };
    let adts = &typed.adts;
    let Some(&adt) = adts.of_def.get(&def) else {
        return Vec::new();
    };
    let known = instance_fields(typed, pty);
    let args: Vec<u32> = (rt.list(args).iter())
        .filter_map(|&raw| rty::rg(Region::from_raw(raw)))
        .collect();
    let normal = typed
        .held_fields(pty)
        .and_then(|s| typed.field_norm_sets.get(s.norm as usize));
    let normal = normal.and_then(|norm| Some((norm, slots(rt, norm, &args, targs)?)));
    let a = adts.adts[adt as usize];
    let indices = (a.first..a.first + a.count).flat_map(|v| {
        let v = adts.variants[v as usize];
        v.first..v.first + v.count
    });
    let mut out = Vec::new();
    for (at, (index, field)) in indices.zip(declared_fields(typed, adt)).enumerate() {
        let known = match &known {
            Some(known) => known.get(at).copied().unwrap_or(NONE),
            None => field.ty,
        };
        if !may_drop(typed, known) && !typed.types.has_projections(known) {
            continue;
        }
        let declared = rt.import(&typed.types, field.ty, &mut |r, _| r);
        let declared = rt.substitute_all(declared, &args, targs);
        let normal = normal.as_ref().and_then(|(norm, slots)| {
            let &(_, ty) = norm.fields.iter().find(|f| f.0 == index)?;
            Some((ty, slots))
        });
        let Some((ty, slots)) = normal else {
            out.push((known, declared, None));
            continue;
        };
        let slot = |r: Region| (r.as_var()?.checked_sub(1)).and_then(|n| slots.get(n as usize));
        let form = rt.import(&typed.types, ty, &mut |r, _| {
            slot(r).map_or(r, |&rg| rty::region(rg))
        });
        let (mut budget, mut own) = (1u32 << 16, true);
        rty::visit_free(&typed.types, ty, 0, &mut budget, &mut |r| {
            own &= r == Region::STATIC || slot(r).is_some();
        });
        out.push((known, form, (!own || budget == 0).then_some(declared)));
    }
    out
}

/// Whether requirement `r` of a projection's normal form is of a region
/// that the body does not have: a lifetime of its owner's assumptions, or
/// one of what a body it does not contain gives.
fn foreign(typed: &Typed, known: Known<'_>, r: Required) -> bool {
    match r {
        Required::Region(r) => {
            r.as_bound().is_some()
                || typed.value_regions.of(r).is_some() && known.value(r).is_none()
        }
        Required::Signature(_) => false,
    }
}

impl Known<'_> {
    /// The graph number of the region that `r` marks.
    pub fn value(self, r: Region) -> Option<u32> {
        let at = self.values.binary_search_by_key(&r.raw(), |v| v.0).ok()?;
        Some(self.values[at].1)
    }
}

/// The regions that the slots of `norm` stand for in an aggregate of region
/// arguments `args` and type arguments `targs` (as the region check's
/// `field_norm`), if they are as many.
fn slots(rt: &RTypes, norm: &FieldNorm, args: &[u32], targs: List) -> Option<Vec<u32>> {
    let mut slots = args.to_vec();
    for &t in rt.list(targs) {
        rt.visit_labeled(t, 0, &mut |r, depth| match r.as_bound() {
            Some((d, _)) if d < depth => {}
            _ => slots.extend(rty::rg(r)),
        });
    }
    let same = args.len() == norm.lifetimes as usize
        && slots.len() == (norm.lifetimes + norm.slots) as usize;
    same.then_some(slots)
}

/// The fields of declaration (or instance record) `adt`, in variant and
/// field order.
fn declared_fields(typed: &Typed, adt: u32) -> impl Iterator<Item = &Field> {
    let a = typed.adts.adts[adt as usize];
    (a.first..a.first + a.count).flat_map(|v| typed.adts.variant_fields(v))
}

/// The field types of a value of nominal type checking type `ty`
/// ([`NONE`]: unknown), in variant and field order: its record's, or for a
/// type of the entered body's parameters those the body has settled
/// ([`Typed::settled_fields`]). `None` where only the declaration is known.
fn instance_fields(typed: &Typed, ty: TyId) -> Option<Vec<TyId>> {
    let (types, adts) = (&typed.types, &typed.adts);
    if ty == NONE {
        return Some(Vec::new());
    }
    if types.has_params(ty) {
        return typed.held_fields(ty).map(|s| s.fields.clone());
    }
    let record = match adts.inst_of.get(&ty) {
        Some(&record) => record,
        None => match types.kind(ty) {
            TyKind::Adt { targs, .. } if targs == List::EMPTY => adts.of_ty(types, ty)?,
            _ => *adts.inst_of.get(&types.find_erased(ty)?)?,
        },
    };
    Some(declared_fields(typed, record).map(|f| f.ty).collect())
}
