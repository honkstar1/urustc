//! Associated item constraints on trait bounds (families): `Tr<Out =
//! X>` equalities and `Tr<Out: B>` bounds, the declaration and
//! application each names, and their projections.

use super::elab::{Lower, Mode};
use super::infer::T;
use super::quantified::{after_slots, ref_has_local};
use super::traits::TraitRef;
use super::ty::{Region, TyId, TyKind};
use super::{Cx, Predicate, Subject, TResult};
use crate::syntax::{ItemKind, Kind, NodeId};

/// A quantified bound's equality whose value names a lifetime of the
/// binder that the trait application's inputs do not (rustc's E0582).
const UNNAMED_LIFETIME: &str =
    "bound lifetime in an associated type equality must appear in a trait input";

/// The outlives predicates that the associated item constraints in a
/// trait's bounds write ([`Cx::trait_constraints`]).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraitConstraints {
    /// Those of its supertraits (`trait O: A<Out: 'static>`), which a bound
    /// `T: O` implies.
    pub supers: Vec<Predicate>,
    /// Those of its associated types' bounds (`type D: A<Out: 'static>`),
    /// which it does not.
    pub results: Vec<Predicate>,
    /// Those of its generic associated types' bounds, over the frame of
    /// each ([`super::family::Family::frame`]).
    pub families: Vec<(u32, Vec<Predicate>)>,
}

impl TraitConstraints {
    /// Whether there are none.
    pub fn is_empty(&self) -> bool {
        self.supers.is_empty() && self.results.is_empty() && self.families.is_empty()
    }

    /// Those of generic associated type `def`'s bounds.
    pub fn of_family(&self, def: u32) -> &[Predicate] {
        let own = self.families.iter().find(|f| f.0 == def);
        own.map_or(&[], |f| &f.1)
    }

    /// Every one.
    pub fn all(&self) -> impl Iterator<Item = &Predicate> {
        let families = self.families.iter().flat_map(|f| &f.1);
        self.supers.iter().chain(&self.results).chain(families)
    }
}

impl Cx<'_> {
    /// Lowers the values of the `Out = X` constraints bound path `path`
    /// writes, recording nothing (their interning order before a
    /// quantified bound's shifted subject, [`Cx::push_constraints`]
    /// lowering them again; an error reports there).
    pub(super) fn lower_constraint_values(
        &mut self,
        file: u32,
        lifetimes: &[(u32, u32)],
        path: NodeId,
    ) {
        for arg in self.path_args(file, path) {
            let Kind::Constraint { eq: Some(ty), .. } =
                self.k.files[file as usize].ast.node(arg).kind
            else {
                continue;
            };
            let mut nodes = Vec::new();
            let mut lower = Lower::new(file, Mode::Signature, None, &mut nodes);
            lower.declare(lifetimes.to_vec());
            lower.carry_elision(self.carried_elision);
            self.quantify(&mut lower);
            if self.lower(&mut lower, ty).is_err() {
                return;
            }
        }
    }

    /// Pushes the associated item constraints bound path `path` writes
    /// for application `tref` (after its predicate): `Out = X` as the
    /// equality predicate `<S as Tr>::Out == X` ([`super::traits::Traits::is_equality`]),
    /// `Out: B` as `B` bounds on that projection. A name the trait and
    /// its supertraits do not declare is an error at the constraint.
    pub(super) fn push_constraints(
        &mut self,
        file: u32,
        lifetimes: &[(u32, u32)],
        path: NodeId,
        tref: TraitRef,
    ) -> TResult<()> {
        let args = self.path_args(file, path);
        if !args.iter().any(|&a| self.is_constraint(file, a)) {
            return Ok(());
        }
        // The bound's own predicate (just pushed).
        let at = self.out.traits.preds.len() as u32 - 1;
        let bound = NodeId::from_index(self.out.traits.preds[at as usize].node);
        let mut eqs: Vec<(u32, TraitRef)> = Vec::new();
        // Every value lowers before any projection (`member-formed`).
        let mut written: Vec<(NodeId, u32, TraitRef, Option<TyId>, crate::syntax::ListId)> =
            Vec::new();
        for arg in args {
            let Kind::Constraint { target, eq, bounds } =
                self.k.files[file as usize].ast.node(arg).kind
            else {
                continue;
            };
            let Some((decl, app)) = self.constraint_target(file, target, tref) else {
                return Err(self.error(file, arg, super::assoc::NO_SUCH));
            };
            // Under a canonical quantifier a supertrait's own lifetimes are
            // the same binder's.
            let app = match self.canonical_quantifier {
                true => super::quantified::canonical_slots(&mut self.out.types, app),
                false => app,
            };
            let app = {
                let mut nodes = Vec::new();
                let mut lower = Lower::new(file, Mode::Signature, None, &mut nodes);
                lower.declare(lifetimes.to_vec());
                lower.carry_elision(self.carried_elision);
                self.quantify(&mut lower);
                let family = self.constraint_family(&mut lower, target, decl, app)?;
                // A family application is a written projection (the
                // semantic view's `normalized-node` at the constraint).
                // Not a trait header's or an opaque bound's (the
                // reference's supertrait and opaque constraints record none).
                let header = self.out.types.list(app.targs).first().is_some_and(|&s| {
                    match self.out.types.kind(s) {
                        TyKind::Param { def, .. } => self.out.traits.of_self(def),
                        TyKind::Opaque { .. } => true,
                        _ => false,
                    }
                });
                if family != app && !header {
                    let proj = TyKind::Projection {
                        def: decl,
                        owner: family.def,
                        args: family.args,
                        targs: family.targs,
                    };
                    nodes.push((arg.index(), T::canon(self.out.types.intern(proj))));
                }
                self.record_nodes(file, &nodes);
                family
            };
            let value = match eq {
                Some(ty) => {
                    let mut nodes = Vec::new();
                    let value = {
                        let mut lower = Lower::new(file, Mode::Signature, None, &mut nodes);
                        lower.declare(lifetimes.to_vec());
                        lower.carry_elision(self.carried_elision);
                        self.quantify(&mut lower);
                        self.lower(&mut lower, ty)?
                    };
                    self.record_nodes(file, &nodes);
                    Some(value.as_canon().expect("declaration types are canonical"))
                }
                None => None,
            };
            written.push((arg, decl, app, value, bounds));
        }
        for (arg, decl, app, value, bounds) in written {
            let proj = match self.canonical_quantifier {
                true => self.out.types.intern(TyKind::Projection {
                    def: decl,
                    owner: app.def,
                    args: app.args,
                    targs: app.targs,
                }),
                false => self.env_projection(decl, app),
            };
            if let Some(value) = value {
                let mut items: Vec<TyId> = self.out.types.list(app.targs).to_vec();
                items.push(value);
                let targs = self.out.types.intern_list(&items);
                // A canonical quantifier's equality in its environment
                // form.
                if self.canonical_quantifier {
                    let key = crate::names::node_key(file, arg.index());
                    self.out
                        .quantified_canon
                        .insert(key, (proj, super::semantic::Bound::Equal(value)));
                }
                let eq = self.env_ref(TraitRef {
                    def: decl,
                    args: app.args,
                    targs,
                });
                // A quantified supertrait's too (`T: S<Out = u8>` with
                // `trait S: for<'a> R<'a>` is `for<'a> <T as R<'a>>::Out ==
                // u8`).
                let count = Some(self.first_own_slot(&eq));
                let count = count.filter(|&n| n > 0 || self.quantifier.is_some());
                if self.quantifier.is_some() && self.unmapped_value(eq, true) {
                    return Err(self.error(file, bound, UNNAMED_LIFETIME));
                }
                // Its projection's environment form prints as its
                // canonical one ([`Cx::env_ty`]).
                self.env_ty(proj);
                self.out.traits.push_pred(super::traits::TraitPred {
                    tref: eq,
                    file,
                    node: arg.index(),
                });
                self.note_quantified_by(file, arg.index(), count);
                // A quantified one's binder regions are no item lifetimes:
                // nothing interns before the signature probe
                // (`gat-values/quantified-equality`).
                if self.semantics
                    && self.out.bound_owner != crate::names::NONE
                    && self.quantifier.is_none()
                {
                    self.alias_family_equality(lifetimes, proj, value);
                }
                if self.semantics {
                    eqs.push((arg.index(), eq));
                }
            }
            let nested: Vec<u32> = self.k.files[file as usize].ast.list(bounds).to_vec();
            // The lifetimes of a quantified supertrait that declares the
            // type quantify its bounds as well. They have no names here.
            let inherited = self.quantifier.is_none() && ref_has_local(&self.out.types, &app);
            if inherited && !nested.is_empty() {
                let count = super::quantified::local_count(&self.out.types, &app);
                self.quantifier = Some(vec![crate::names::NONE; count as usize]);
            }
            let pushed = self.push_nested_bounds(file, lifetimes, proj, nested);
            if inherited {
                self.quantifier = None;
            }
            pushed?;
        }
        if !eqs.is_empty() {
            let own = self.out.traits.preds[at as usize];
            self.out
                .semantic
                .constraint_eqs
                .insert(crate::names::node_key(own.file, own.node), eqs);
        }
        Ok(())
    }

    /// Pushes the trait bounds among the bounds `nested` of an associated
    /// item constraint on its projection `proj`.
    fn push_nested_bounds(
        &mut self,
        file: u32,
        lifetimes: &[(u32, u32)],
        proj: TyId,
        nested: Vec<u32>,
    ) -> TResult<()> {
        for b in nested {
            let bound = NodeId::from_index(b);
            // `Out: ?Sized` relaxes no declared parameter (rustc's
            // E0658/`?Trait` only on type parameters).
            if let Kind::Bound { maybe: true, .. } =
                self.k.files[file as usize].ast.node(bound).kind
            {
                return Err(self.error(file, bound, super::headers::RELAXED_SUPER));
            }
            // A lifetime is an outlives predicate
            // ([`Cx::constraint_outlives`]).
            if !self.is_trait_bound(file, bound) {
                continue;
            }
            self.push_trait_bound_on(file, lifetimes, T::canon(proj), bound)?;
        }
        Ok(())
    }

    /// A function's family equality constraint over its lifetimes under
    /// the aliases its body opens: the reference interns the projection,
    /// then the value, each early lifetime its alias (`'1`.. in early
    /// order, a lifetime a trait bound names) as the constraint lowers;
    /// a trait lifetime's (`G<'a, Out = u8>`) and a bound's (`Out<'a>:
    /// G`) wait for the body. `lifetimes` are the declared `(def,
    /// index)` slots.
    fn alias_family_equality(&mut self, lifetimes: &[(u32, u32)], proj: TyId, value: TyId) {
        let TyKind::Projection {
            def, args, targs, ..
        } = self.out.types.kind(proj)
        else {
            return;
        };
        let (ra, _) = self.out.types.family_split(def, args, targs);
        if !self.out.types.list(args)[ra..]
            .iter()
            .any(|&r| Region::from_raw(r).as_bound().is_some())
        {
            return;
        }
        let (file, _, item) = self.item_of(self.out.bound_owner);
        let named = self.trait_bound_lifetimes(file, &item);
        let mut slots = lifetimes.to_vec();
        slots.sort_by_key(|s| s.1);
        let mut rank = 0;
        let aliases: Vec<Region> = slots
            .iter()
            .map(|s| match named.contains(&s.0) {
                true => {
                    rank += 1;
                    Region::var(rank)
                }
                false => Region::STATIC,
            })
            .collect();
        self.out.types.substitute(proj, &aliases);
        self.out.types.substitute(value, &aliases);
        self.family_aliases.insert(self.out.bound_owner, rank);
    }

    /// Interns the projections and values of the associated equality
    /// constraints bound path `path` writes for `tref` (the semantic
    /// view's header order); errors are the checks' to report.
    /// Returns the `(projection, value)` equalities that lower.
    pub(super) fn intern_constraints(
        &mut self,
        lower: &mut Lower<'_>,
        path: NodeId,
        tref: TraitRef,
    ) -> Vec<(TyId, TyId)> {
        let file = lower.file;
        // Every value lowers before any projection (`header-formed`).
        let mut values = Vec::new();
        for arg in self.path_args(file, path) {
            let Kind::Constraint {
                target,
                eq: Some(ty),
                ..
            } = self.k.files[file as usize].ast.node(arg).kind
            else {
                continue;
            };
            if let Some(value) = self.lower(lower, ty).ok().and_then(|v| v.as_canon()) {
                values.push((target, value));
            }
        }
        let mut out = Vec::new();
        for (target, value) in values {
            let Some((decl, app)) = self.constraint_target(file, target, tref) else {
                continue;
            };
            let Ok(app) = self.constraint_family(lower, target, decl, app) else {
                continue;
            };
            let proj = self.out.types.intern(TyKind::Projection {
                def: decl,
                owner: app.def,
                args: app.args,
                targs: app.targs,
            });
            out.push((proj, value));
        }
        out
    }

    /// Whether an associated item constraint of trait bound `bound`, or of
    /// one of its bounds in turn, writes a lifetime (`T: A<Out: 'a>`).
    pub(super) fn constrains_lifetime(&self, file: u32, bound: NodeId) -> bool {
        let ast = &self.k.files[file as usize].ast;
        let mut stack = vec![bound];
        while let Some(bound) = stack.pop() {
            let Kind::Bound { value, .. } = ast.node(bound).kind else {
                continue;
            };
            let Kind::Path { segments, .. } = ast.node(value).kind else {
                continue;
            };
            let last = ast.list(segments).last().copied();
            let Some(Kind::Applied { args, .. }) =
                last.map(|last| ast.node(NodeId::from_index(last)).kind)
            else {
                continue;
            };
            for &arg in ast.list(args) {
                let Kind::Constraint { bounds, .. } = ast.node(NodeId::from_index(arg)).kind else {
                    continue;
                };
                for &b in ast.list(bounds) {
                    let b = NodeId::from_index(b);
                    if !self.is_trait_bound(file, b) {
                        return true;
                    }
                    stack.push(b);
                }
            }
        }
        false
    }

    /// Adds the outlives predicates that the associated item constraints of
    /// trait bound `bound` on `subject` write: `T: A<Out: 'a>` requires `<T
    /// as A>::Out: 'a` as a where-clause would. An error is the trait
    /// predicate's to report ([`Cx::push_constraints`]). The semantic views
    /// list none.
    pub(super) fn constraint_outlives(
        &mut self,
        lower: &mut Lower<'_>,
        subject: TyId,
        bound: NodeId,
        predicates: &mut Vec<Predicate>,
    ) {
        let file = lower.file;
        if self.semantics || !self.constrains_lifetime(file, bound) {
            return;
        }
        let (Some(trait_def), Kind::Bound { value, .. }) = (
            self.user_trait_of(file, bound),
            self.k.files[file as usize].ast.node(bound).kind,
        ) else {
            return;
        };
        // A binder scopes the constraints too, a constraint's bound's with
        // the one around it.
        let around = lower.quantifier.clone();
        match (self.scoping_binder(file, bound), &mut lower.quantifier) {
            (Some(own), None) => lower.quantifier = Some((own, lower.frame_depth())),
            (Some(own), Some((active, _))) if own.iter().any(|d| !active.contains(d)) => {
                active.extend(own);
            }
            _ => {}
        }
        let active = lower.quantifier.as_ref().map(|q| q.0.clone());
        let outer = self.open_quantifier(active);
        if let Ok(tref) = self.trait_ref(lower, value, trait_def, T::canon(subject)) {
            for arg in self.path_args(file, value) {
                let Kind::Constraint { target, bounds, .. } =
                    self.k.files[file as usize].ast.node(arg).kind
                else {
                    continue;
                };
                let bounds: Vec<u32> = self.k.files[file as usize].ast.list(bounds).to_vec();
                if bounds.is_empty() {
                    continue;
                }
                let Some((decl, app)) = self.constraint_target(file, target, tref) else {
                    continue;
                };
                let Ok(app) = self.constraint_family(lower, target, decl, app) else {
                    continue;
                };
                let proj = self.env_projection(decl, app);
                for b in bounds {
                    let b = NodeId::from_index(b);
                    if self.is_trait_bound(file, b) {
                        self.constraint_outlives(lower, proj, b, predicates);
                    } else if let Ok(bound) = self.bound_region(lower, b) {
                        let subject = Subject::Type(proj);
                        predicates.push(Predicate { subject, bound });
                    }
                }
            }
        }
        self.close_quantifier(outer);
        lower.quantifier = around;
    }

    /// Adds what a use of a member of trait `def` requires of the associated
    /// types that the trait's supertraits constrain
    /// ([`TraitConstraints::supers`]): `object.method()` on a `dyn O<Out =
    /// &'a u8>` needs `&'a u8: 'static` for `trait O: A<Out: 'static>`.
    pub(super) fn super_constraints(
        &mut self,
        def: u32,
        lower: &mut Lower<'_>,
        predicates: &mut Vec<Predicate>,
    ) {
        let traits = &self.out.traits;
        let Some(&t) = traits.of_def.get(&def).filter(|_| !self.semantics) else {
            return;
        };
        let term = traits.decls[t as usize].self_term;
        // Not one over the lifetimes of a supertrait's binder, which the
        // bound that proves the trait implies as it is written.
        let file = lower.file;
        let bounds = self.self_bounds(def).into_iter().map(|(_, b)| b);
        let bounds = bounds.filter(|&b| self.scoping_binder(file, b).is_none());
        for bound in bounds.collect::<Vec<_>>() {
            self.constraint_outlives(lower, term, bound, predicates);
        }
    }

    /// The outlives predicates that the constraints in trait `def`'s own
    /// bounds write, over its parameters. An implementation must meet them.
    pub(super) fn trait_constraints(&mut self, def: u32) -> std::sync::Arc<TraitConstraints> {
        if let Some(found) = self.proofs.trait_constraints.get(&def) {
            return found.clone();
        }
        let none = std::sync::Arc::<TraitConstraints>::default();
        let Some(&at) = self.out.traits.of_def.get(&def) else {
            return none;
        };
        if self.semantics || self.k.defs[def as usize].file == crate::names::NONE {
            let stated = self.out.traits.constraint_outlives.get(&def);
            return stated.cloned().unwrap_or(none);
        }
        let decl = &self.out.traits.decls[at as usize];
        let (self_def, term, assoc) = (decl.self_def, decl.self_term, decl.assoc.clone());
        let supers = self.self_bounds(def);
        let mut results: Vec<(TyId, u32, NodeId)> = Vec::new();
        let mut families: Vec<(u32, TyId, u32, NodeId)> = Vec::new();
        for d in assoc {
            let (file, _, item) = self.item_of(d);
            let proj = self.out.def_ty[d as usize];
            if let ItemKind::TypeAlias { bounds, .. } = item.kind
                && proj != crate::names::NONE
            {
                let bounds = self.k.files[file as usize].ast.list(bounds).iter();
                let bounds = bounds.map(|&b| NodeId::from_index(b));
                match Self::is_family_item(&item) {
                    true => families.extend(bounds.map(|b| (d, proj, file, b))),
                    false => results.extend(bounds.map(|b| (proj, file, b))),
                }
            }
        }
        let constrained = |cx: &Self, file, bound| {
            cx.is_trait_bound(file, bound) && cx.constrains_lifetime(file, bound)
        };
        let Some(frame) = self.impl_frames.get(&self_def) else {
            return none;
        };
        let lifetimes = frame.lifetimes.clone();
        let mut found = TraitConstraints::default();
        let supers = supers.into_iter().map(|(file, bound)| (term, file, bound));
        for (at, (subject, file, bound)) in supers
            .map(|s| (true, s))
            .chain(results.into_iter().map(|r| (false, r)))
        {
            if !constrained(self, file, bound) {
                continue;
            }
            let mut nodes = Vec::new();
            let mut lower = Lower::new(file, Mode::Signature, None, &mut nodes);
            lower.declare(lifetimes.clone());
            let out = match at {
                true => &mut found.supers,
                false => &mut found.results,
            };
            self.constraint_outlives(&mut lower, subject, bound, out);
        }
        for (def, proj, file, bound) in families {
            if !constrained(self, file, bound) {
                continue;
            }
            let Some(frame) = self.out.traits.families.get(&def).map(|f| f.frame.clone()) else {
                continue;
            };
            let mut nodes = Vec::new();
            let mut lower = Lower::new(file, Mode::Signature, None, &mut nodes);
            lower.declare(frame);
            let mut own = Vec::new();
            self.constraint_outlives(&mut lower, proj, bound, &mut own);
            match found.families.last_mut() {
                Some(last) if last.0 == def => last.1.append(&mut own),
                _ => found.families.push((def, own)),
            }
        }
        let found = std::sync::Arc::new(found);
        self.proofs.trait_constraints.insert(def, found.clone());
        found
    }

    /// Whether trait `def` or one of its supertraits constrains a
    /// supertrait's associated type by a lifetime.
    pub(super) fn implies_constraints(&mut self, def: u32) -> bool {
        if let Some(&known) = self.proofs.implies_constraints.get(&def) {
            return known;
        }
        let mut work = vec![def];
        // Whether the headers of all of them are recorded.
        let mut settled = true;
        let mut at = 0;
        while let Some(&t) = work.get(at) {
            at += 1;
            if !self.trait_constraints(t).supers.is_empty() {
                self.proofs.implies_constraints.insert(def, true);
                return true;
            }
            settled &=
                self.out.traits.supers.contains_key(&t) || !self.out.traits.of_def.contains_key(&t);
            for s in self.out.traits.supers_of(t) {
                if !work.contains(&s.tref.def) {
                    work.push(s.tref.def);
                }
            }
        }
        if settled {
            self.proofs.implies_constraints.insert(def, false);
        }
        false
    }

    /// Adds the outlives predicates that bound `tref` implies of the
    /// associated types its supertraits constrain (`T: O` with `trait O:
    /// A<Out: 'static>` gives `<T as A>::Out: 'static`): every
    /// implementation meets them.
    pub(super) fn implied_constraints(&mut self, tref: TraitRef, out: &mut Vec<Predicate>) {
        if self.semantics || !self.implies_constraints(tref.def) {
            return;
        }
        for app in self.super_apps(tref) {
            let own = self.trait_constraints(app.def);
            for &p in &own.supers {
                let p = self.applied_constraint(p, app);
                if !out.contains(&p) {
                    out.push(p);
                }
            }
        }
    }

    /// Outlives predicate `p` of a trait's constraint under `app`.
    fn applied_constraint(&mut self, p: Predicate, app: TraitRef) -> Predicate {
        let Subject::Type(subject) = p.subject else {
            return p;
        };
        let targs: Vec<TyId> = self.out.types.list(app.targs).to_vec();
        let regions = self.out.types.list(app.args).iter();
        let regions: Vec<Region> = regions.map(|&x| Region::from_raw(x)).collect();
        // Its own binder's lifetimes follow those of the application.
        let slots = super::quantified::local_count(&self.out.types, &app);
        let moved = super::objcoerce::moved(slots);
        let types = &mut self.out.types;
        let subject = match slots {
            0 => subject,
            _ => {
                let mut memo = crate::names::FxMap::default();
                super::erased::map_outer::<true, true>(types, subject, 0, &moved, &mut memo)
            }
        };
        let bound = match moved(p.bound, 0).as_bound() {
            Some((0, k)) => (regions.get(k as usize).copied()).unwrap_or(Region::STATIC),
            _ => moved(p.bound, 0),
        };
        let s = super::ty::Subst {
            regions: Some(&regions),
            types: &targs,
        };
        Predicate {
            subject: Subject::Type(types.subst(subject, s)),
            bound,
        }
    }

    /// The supertrait applications of `tref`, transitively, each once:
    /// its trait's `Self` bounds lowered in the trait's frame (they may
    /// not be recorded yet) under `tref`'s arguments.
    pub(super) fn super_apps(&mut self, tref: TraitRef) -> Vec<TraitRef> {
        self.super_apps_naming(tref, None)
    }

    /// [`Cx::super_apps`], of the supertraits that declare associated type
    /// `name` (written in a unit) or have one that does: no other is
    /// lowered, since its arguments may be what looks `name` up (`trait S:
    /// R + C<Self::O>` for `R`'s `O`; rustc's `SelfTraitThatDefines`).
    ///
    /// The lifetimes a supertrait's own binder declares (`trait S: for<'a>
    /// R<'a>`) are own regions after those of `tref` and of the active
    /// quantifier ([`Cx::first_own_slot`]).
    fn super_apps_naming(&mut self, tref: TraitRef, name: Option<(u32, NodeId)>) -> Vec<TraitRef> {
        let names = |cx: &Self, t: u32| {
            name.is_none_or(|(file, at)| {
                cx.assoc_named(t, file, at).is_some() || cx.inherited_assoc(t, file, at).is_some()
            })
        };
        let mut out = vec![tref];
        let mut at = 0;
        while at < out.len() && out.len() < 256 {
            let r = out[at];
            at += 1;
            // A stated library trait's supertrait (`IndexMut:
            // Index<Rhs>`) has no syntax.
            if let Some(index) = self.library_super(r) {
                if !out.contains(&index) {
                    out.push(index);
                }
                continue;
            }
            if self.cmp_bit(r.def).is_some() {
                for s in self.cmp_supers(r) {
                    if !out.contains(&s) {
                        out.push(s);
                    }
                }
                continue;
            }
            let Some(&t) = self.out.traits.of_def.get(&r.def) else {
                continue;
            };
            // An imported trait's supertraits are its metadata predicates
            // (a client's `F: Fn(A) -> R` reaches `FnOnce`).
            if self.k.defs[r.def as usize].file == crate::names::NONE
                && self.k.imported.contains(r.def)
            {
                let targs: Vec<TyId> = self.out.types.list(r.targs).to_vec();
                let regions: Vec<Region> = self
                    .out
                    .types
                    .list(r.args)
                    .iter()
                    .map(|&x| Region::from_raw(x))
                    .collect();
                let (a, b) = self
                    .out
                    .traits
                    .supers
                    .get(&r.def)
                    .copied()
                    .unwrap_or((0, 0));
                let slots = self.first_own_slot(&r);
                for p in a..b {
                    let s = self.out.traits.preds[p as usize].tref;
                    let s = after_slots(&mut self.out.types, s, slots);
                    let goal = self.instantiate_pred(s, &targs, Some(&regions));
                    let args: Vec<u32> = self
                        .instantiate_regions(s.args, Some(&regions))
                        .iter()
                        .map(|r| r.raw())
                        .collect();
                    let new = TraitRef {
                        def: s.def,
                        args: self.out.types.intern_list(&args),
                        targs: self.out.types.intern_list(&goal),
                    };
                    if !out.contains(&new) {
                        out.push(new);
                    }
                }
                continue;
            }
            let (self_def, term) = (
                self.out.traits.decls[t as usize].self_def,
                self.out.traits.decls[t as usize].self_term,
            );
            // A header written before the trait may name its supertraits.
            self.declare_trait_header(r.def);
            let Some(lifetimes) = self.impl_frames.get(&self_def).map(|f| f.lifetimes.clone())
            else {
                continue;
            };
            let targs: Vec<TyId> = self.out.types.list(r.targs).to_vec();
            let regions: Vec<Region> = self
                .out
                .types
                .list(r.args)
                .iter()
                .map(|&x| Region::from_raw(x))
                .collect();
            let slots = self.first_own_slot(&r);
            for (bfile, bound) in self.self_bounds(r.def) {
                let Some(super_def) =
                    (self.user_trait_of(bfile, bound)).filter(|&t| names(self, t))
                else {
                    continue;
                };
                let Kind::Bound { value, .. } = self.k.files[bfile as usize].ast.node(bound).kind
                else {
                    continue;
                };
                let mut nodes = Vec::new();
                let lowered = {
                    let mut lower = Lower::new(bfile, Mode::Signature, None, &mut nodes);
                    lower.declare(lifetimes.clone());
                    let own = self.scoping_binder(bfile, bound);
                    lower.quantifier = own.map(|own| (own, lower.frame_depth()));
                    self.trait_ref(&mut lower, value, super_def, T::canon(term))
                };
                let Ok(s) = lowered else {
                    continue;
                };
                let s = after_slots(&mut self.out.types, s, slots);
                let goal = self.instantiate_pred(s, &targs, Some(&regions));
                let args: Vec<u32> = self
                    .instantiate_regions(s.args, Some(&regions))
                    .iter()
                    .map(|r| r.raw())
                    .collect();
                let new = TraitRef {
                    def: s.def,
                    args: self.out.types.intern_list(&args),
                    targs: self.out.types.intern_list(&goal),
                };
                if !out.contains(&new) {
                    out.push(new);
                }
            }
        }
        out
    }

    /// How many own regions `tref` and the active quantifier have: a binder
    /// of one of `tref`'s supertraits starts after them.
    pub(super) fn first_own_slot(&self, tref: &TraitRef) -> u32 {
        let active = self.quantifier.as_ref().map_or(0, |own| own.len() as u32);
        active.max(super::quantified::local_count(&self.out.types, tref))
    }

    /// The associated type declaration a constraint names (`target`)
    /// and the application that declares it: `tref`'s trait or the first
    /// of its supertraits that declares the name.
    pub(super) fn constraint_target(
        &mut self,
        file: u32,
        target: NodeId,
        tref: TraitRef,
    ) -> Option<(u32, TraitRef)> {
        let (name, _) = self.constraint_member(file, target)?;
        if let Some(decl) = self.assoc_named(tref.def, file, name) {
            return Some((decl, tref));
        }
        let closed = self.super_apps_naming(tref, Some((file, name)));
        closed
            .into_iter()
            .skip(1)
            .find_map(|app| self.assoc_named(app.def, file, name).map(|d| (d, app)))
    }
}
