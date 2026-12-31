//! What a source graph's procedures state of their pointer parameters
//! ([`crate::lowered::ParamFact`]), so that the backend may keep a value it
//! loaded across a store it cannot see through and build a result where
//! it is wanted.
//!
//! - The pointer an aggregate result is written through is the callee's
//!   alone until it returns: every call passes a slot no other operand
//!   and no live reference names ([`super::func`]). The slot holds the
//!   result and nothing else, never a part of a larger object: the
//!   backend takes the call to write all of it.
//! - The object an aggregate argument passes the address of is the
//!   callee's: a copy, or the place it is moved out of
//!   ([`super::direct`]).
//! - `&mut T` is unaliased when `T` is `Unpin` (a pinned value may refer
//!   to itself), and points to `T`'s bytes while the callee runs. So does
//!   `&T` when `T` has no interior mutability (another owner may free a
//!   `&T` whose reference count it holds), and nothing writes these bytes.
//!   These are the conditions rustc states the same to LLVM under.
//!
//! A reference, and what holds one, is never null: a procedure that
//! returns one states it, and so does the payload of an enum whose other
//! variant is null as the enum is made (`Some(&x)`), where the test for
//! that variant looks. An iterator over a slice then has no test of each
//! element's address.
//!
//! `T` is taken to be `Unpin` by its structure: no part of it by value has
//! a negative impl of `Unpin` or `UnsafeUnpin` anywhere in the crate graph
//! (`PhantomPinned`, `UnsafePinned`), is a generated body or is unsized; a
//! pointer is `Unpin` whatever it points to, and so are the library's owners
//! (`Box`, `Rc`), as their impls say. An impl that states a type with a
//! `PhantomPinned` to be `Unpin` does not make it so: its author asked for
//! aliases.

use super::Lower;
use super::aggr::Repr;
use crate::lints::linkage::{HINT_ALLOCATES, HINT_COLD, HINT_NO_UNWIND};
use crate::lowered::{Inst, Limit, Operand, ParamFact, Sym, Ty};
use crate::metadata::{Decl, LANG_ROLE, index::NO_HEAD, section};
use crate::names::FxMap;
use crate::types::layout::NULL_CARRIER;
use crate::types::niche::NicheKind;
use crate::types::traits::Lang;
use crate::types::ty::{Conv, TyId, TyKind};

/// The nominal types with a negative impl of `Unpin` or `UnsafeUnpin`, and
/// (`false`) those that the library makes `Unpin` whatever they hold. `None`
/// when any type may have a negative one.
pub(super) type Pinned = Option<FxMap<u32, bool>>;

impl Lower<'_> {
    /// The parameter an aggregate result of type `t` is written through.
    pub(super) fn push_result(&mut self, t: TyId) {
        let bytes = self.typed.layouts.get(t).size;
        if !self.whole_graph() || !self.rich_lowering() || bytes == 0 {
            return self.push_result_place();
        }
        self.state(ParamFact::Result(bytes));
        self.p.types.push(Ty::Ptr);
    }

    /// The parameter an aggregate result is written through, where nothing
    /// more is stated of it. AArch64 passes it in a register of its own, so
    /// that every signature there has to say which parameter it is.
    pub(super) fn push_result_place(&mut self) {
        if self.platform.is_arm() {
            let at = self.p.types.len() as u32;
            self.p.param_facts.push((at, ParamFact::Place));
        }
        self.p.types.push(Ty::Ptr);
    }

    /// States what the next parameter, of type `t` and held as `repr`,
    /// points to.
    pub(super) fn state_param(&mut self, t: TyId, repr: Repr) {
        if !self.rich_lowering() {
            return;
        }
        let fact = match repr {
            Repr::Obj {
                size, abi: None, ..
            } if self.whole_graph() => ParamFact::Owned(size),
            Repr::Scalar(ty) | Repr::Obj { abi: Some(ty), .. } if ty != Ty::Ptr => {
                match self.limit_at(t, 0, ty) {
                    Some(limit) => ParamFact::Below(limit),
                    None => return,
                }
            }
            Repr::Scalar(Ty::Ptr) => match self.typed.types.kind(t) {
                TyKind::Reference {
                    referent, mutable, ..
                } => {
                    let layout = *self.typed.layouts.get(referent);
                    match mutable {
                        true if self.moves_freely(referent) => ParamFact::Unaliased(layout.size),
                        false if !layout.interior_mutable() => ParamFact::Unchanged(layout.size),
                        _ => return,
                    }
                }
                _ => return,
            },
            _ => return,
        };
        self.state(fact);
    }

    /// States `fact` of the next parameter.
    fn state(&mut self, fact: ParamFact) {
        let empty = fact.bytes() == 0 && !matches!(fact, ParamFact::Below(_));
        if self.rich_lowering() && !empty {
            let at = self.p.types.len() as u32;
            self.p.param_facts.push((at, fact));
        }
    }

    /// The number that the integer of type `ty` at byte `offset` of every
    /// value of type `t` is less than: the start of the invalid values that go
    /// on to the greatest one, where the enums around `t` begin to number
    /// their variants.
    pub(super) fn limit_at(&self, t: TyId, offset: u32, ty: Ty) -> Option<u64> {
        if !self.whole_graph() || !self.rich_lowering() {
            return None;
        }
        let bytes = ty.size(self.platform);
        let layout = self.typed.layouts.get(t);
        if layout.tag != crate::names::NONE
            && layout.flags & NULL_CARRIER == 0
            && layout.tag_offset == offset
        {
            if self.typed.layouts.get(layout.tag).size != bytes {
                return None;
            }
            // Variants that can't exist only make the limit greater.
            let adts = &self.typed.adts;
            let adt = adts.of_ty(&self.typed.types, t)?;
            let range = adts.discr_range(adt, self.platform, |_| true)?;
            return range.limit(bytes as u8)?.try_into().ok();
        }
        let niche = self.typed.layouts.niches.get(&t)?;
        let whole = niche.offset == offset && u64::from(niche.width) == bytes;
        if !whole || matches!(ty, Ty::I1 | Ty::Ptr | Ty::I128) {
            return None;
        }
        let NicheKind::Run { start, count } = niche.kind else {
            return None;
        };
        let end = 1u128 << (8 * bytes);
        let limit = start + u128::from(niche.used);
        // (A run may go on from zero.)
        (start + count >= end && limit < end).then_some(limit as u64)
    }

    /// Loads the integer of type `ty` at `ptr`, an address or a slot that holds
    /// byte `offset` of a value of type `t`.
    pub(super) fn load_valid(&mut self, (t, offset): (TyId, u32), ty: Ty, ptr: Operand) -> Operand {
        let limit = match ty {
            // The byte that holds a truth value ([`super::truth`]).
            Ty::I1 => self.limit_at(t, offset, Ty::U8).filter(|&limit| limit == 2),
            _ => self.limit_at(t, offset, ty),
        };
        let limit = limit.and_then(Limit::new);
        let dst = self.temp();
        self.emit(match limit {
            Some(limit) => Inst::LoadBelow {
                dst,
                ty,
                ptr,
                limit,
            },
            None => match ptr {
                Operand::Slot(slot) => Inst::Load { dst, ty, slot },
                ptr => Inst::LoadPtr { dst, ty, ptr },
            },
        });
        Operand::Temp(dst)
    }

    /// States that procedure `sym` returns no null pointer, if its result
    /// type `t` says so.
    pub(super) fn state_result(&mut self, sym: Sym, t: TyId, ret: Option<Ty>) {
        if ret == Some(Ty::Ptr) && self.rich_lowering() && self.points(t, 0) {
            self.know(sym, crate::lowered::BOUNDARY_NONNULL);
        }
    }

    /// States `fact` of procedure `sym`.
    fn know(&mut self, sym: Sym, fact: u8) {
        *self.p.boundaries.entry(sym).or_default() |= fact;
    }

    /// What the attributes of function `def` ask of the backend.
    fn hints_at(&self, def: u32) -> u8 {
        match self.k.imported.contains(def) {
            true => self.k.imported.hints(def),
            false => self.hints.get(&def).copied().unwrap_or(0),
        }
    }

    /// Whether a call of `callee` that has something to clean up never
    /// unwinds, by its attribute.
    fn never_unwinds(&self, callee: TyId) -> bool {
        self.f.eh.target != crate::names::NONE
            && self.rich_lowering()
            && match self.typed.types.kind(callee) {
                TyKind::FnItem { def, .. } => self.states_no_unwind(def),
                _ => false,
            }
    }

    /// Begins the handler region of a call of `callee`, if that can unwind.
    pub(super) fn eh_begin_for(&mut self, callee: TyId) {
        if self.never_unwinds(callee) {
            self.f.eh.target = crate::names::NONE;
        }
        self.eh_begin();
    }

    /// Whether function `def` has `#[rustc_nounwind]`: a panic that would
    /// leave it aborts, so its callers clean nothing up for one.
    pub(super) fn states_no_unwind(&self, def: u32) -> bool {
        self.hints_at(def) & HINT_NO_UNWIND != 0
    }

    /// States what the attributes of function `def`, declared here as `sym`,
    /// and its convention say of it: a C function does not unwind.
    pub(super) fn state_declared(&mut self, (sym, def): (Sym, u32), conv: Conv, ret: Ty) {
        if !self.rich_lowering() {
            return;
        }
        let hints = self.hints_at(def);
        if hints & HINT_NO_UNWIND != 0 || conv.is_c() && !conv.unwinds() {
            self.know(sym, crate::lowered::BOUNDARY_NO_UNWIND);
        }
        if hints & HINT_COLD != 0 {
            self.know(sym, crate::lowered::BOUNDARY_COLD);
        }
        if hints & HINT_ALLOCATES != 0 && ret == Ty::Ptr {
            self.know(sym, crate::lowered::BOUNDARY_FRESH);
        }
    }

    /// Pointer `a`, known not to be null.
    pub(super) fn not_null(&mut self, a: Operand) -> Operand {
        let dst = self.temp();
        self.emit(Inst::NonNull { dst, a });
        Operand::Temp(dst)
    }

    /// Whether a value of type `t` holds a pointer that is not null at
    /// byte `offset`, in whichever variant it is.
    pub(super) fn points(&self, t: TyId, offset: u64) -> bool {
        let types = &self.typed.types;
        let layouts = &self.typed.layouts;
        let within = |fields: &[TyId]| {
            (fields.iter().enumerate()).any(|(at, &f)| {
                (offset.checked_sub(layouts.offset(t, at as u32)))
                    .is_some_and(|rest| rest < layouts.get(f).size && self.points(f, rest))
            })
        };
        match types.kind(t) {
            TyKind::Reference { .. } | TyKind::Function { .. } => offset == 0,
            TyKind::Pattern { base, .. } => {
                offset == 0
                    && matches!(types.kind(base), TyKind::Pointer { .. })
                    && layouts.niches.contains_key(&t)
            }
            TyKind::Tuple(items) => within(types.list(items)),
            TyKind::Adt { .. } => {
                let adts = &self.typed.adts;
                match adts.of_ty(types, t).map(|adt| adts.adts[adt as usize]) {
                    Some(a) if !a.is_enum && !a.is_union => {
                        let fields = adts.variant_fields(a.first).iter().map(|f| f.ty);
                        within(&fields.collect::<Vec<_>>())
                    }
                    _ => false,
                }
            }
            _ => false,
        }
    }

    /// The types that the crate graph's impls pin. The imported impls are
    /// read from their crates' tables: a client states an impl only once
    /// something asks for its trait, and nothing need ask for `Unpin`.
    fn pinned(&self) -> Pinned {
        let traits = &self.typed.traits;
        let types = &self.typed.types;
        let imported = &self.k.imported;
        let unpin = (traits.lang_trait(Lang::Unpin))
            .or_else(|| imported.source_role(LANG_ROLE, "unpin"))?;
        let unsafe_unpin = imported.source_role(LANG_ROLE, "unsafe_unpin");
        let mut pinned = FxMap::default();
        for &at in traits.negative.keys() {
            let tref = traits.impls[at as usize].tref;
            if tref.def == unpin || Some(tref.def) == unsafe_unpin {
                match types.kind(types.list(tref.targs)[0]) {
                    TyKind::Adt { def, .. } => pinned.insert(def, true),
                    // No object is held by value.
                    TyKind::Dynamic { .. } => None,
                    _ => return None,
                };
            }
        }
        for def in [Some(unpin), unsafe_unpin].into_iter().flatten() {
            let Some((home, ordinal)) = imported.origin(def) else {
                continue;
            };
            for (c, artifact) in (0..).zip(&imported.graph.crates) {
                let Some(krate) = imported
                    .crate_in(c, home)
                    .filter(|_| artifact.source.is_some())
                else {
                    continue;
                };
                let impls = artifact.impls_by(section::IMPLS_BY_TRAIT, krate, ordinal);
                for row in impls {
                    let (head_krate, head) = row.other;
                    let Decl::Impl {
                        negative, preds, ..
                    } = artifact.decl(row.ordinal)
                    else {
                        continue;
                    };
                    // `impl<F: Unpin> Unpin for PollFn<F>` says no more than
                    // the type's fields. The library's others hold for every
                    // type. Another crate's can have bounds, or be of one type.
                    let depends =
                        (preds.iter()).any(|p| imported.def_in(c, p.krate, p.ordinal) == unpin);
                    let library = matches!(artifact.name.as_str(), "core" | "alloc" | "std");
                    let frees = def == unpin && library && !depends && head_krate != NO_HEAD;
                    if !negative && !frees {
                        continue;
                    }
                    if head_krate == NO_HEAD {
                        return None;
                    }
                    let known = pinned.entry(imported.def_in(c, head_krate, head));
                    *known.or_default() |= negative;
                }
            }
        }
        Some(pinned)
    }

    /// Whether `t` is `Unpin` and `UnsafeUnpin`: nothing it holds by value is
    /// pinned. A type that leads back to itself is not pinned by that. The
    /// answer has to be the same whichever type is asked about first, since
    /// threads ask in any order.
    fn moves_freely(&self, t: TyId) -> bool {
        if let Some(&known) = self.unpinned.borrow().get(&(t, false)) {
            return known;
        }
        // What to look at next, or `None` where the last type of `path` ends.
        // With each type, whether one around it is `Unpin` by its own impl.
        // Of what that holds, only `UnsafeUnpin` is left to ask.
        let mut todo = vec![Some((t, false))];
        let mut path = Vec::new();
        let mut seen = FxMap::default();
        while let Some(next) = todo.pop() {
            let Some(asked) = next else {
                path.pop();
                continue;
            };
            let known = self.unpinned.borrow().get(&asked).copied();
            if known == Some(true) || seen.insert(asked, ()).is_some() {
                continue;
            }
            path.push(asked);
            todo.push(None);
            if known == Some(false) || !self.free_parts(asked, &mut todo) {
                let mut unpinned = self.unpinned.borrow_mut();
                unpinned.extend(path.into_iter().map(|t| (t, false)));
                return false;
            }
        }
        let mut unpinned = self.unpinned.borrow_mut();
        unpinned.extend(seen.into_iter().map(|(t, ())| (t, true)));
        true
    }

    /// Adds to `parts` what a value of type `t` holds and its being `Unpin`
    /// depends on. Returns whether `t` itself allows it. (`own`: it is, and
    /// the question is `UnsafeUnpin`.)
    fn free_parts(&self, (t, own): (TyId, bool), parts: &mut Vec<Option<(TyId, bool)>>) -> bool {
        let types = &self.typed.types;
        let mut own = own;
        let mut add = |own: bool, items: &[TyId]| {
            parts.extend(items.iter().map(|&item| Some((item, own))));
        };
        match types.kind(t) {
            TyKind::Prim(_)
            | TyKind::Never
            | TyKind::Pointer { .. }
            | TyKind::Reference { .. }
            | TyKind::Function { .. }
            | TyKind::FnItem { .. } => {}
            TyKind::Pattern { base, .. } => add(own, &[base]),
            TyKind::Tuple(items) => add(own, types.list(items)),
            // (`PhantomData<[T]>` stands for a slice's elements.)
            TyKind::Array { elem, .. } | TyKind::Slice(elem) => add(own, &[elem]),
            TyKind::Closure { id, targs, .. } if types.generated(t).is_none() => {
                let Some(held) = types.closure_env(id, targs) else {
                    return false;
                };
                add(own, held);
            }
            TyKind::Adt { def, targs, .. } => {
                let pinned = self.pinned.get_or_init(|| self.pinned());
                match pinned.as_ref().map(|p| p.get(&def)) {
                    None | Some(Some(true)) => return false,
                    Some(Some(false)) => own = true,
                    Some(None) => {}
                }
                let adts = &self.typed.adts;
                // It is `UnsafeUnpin` whatever it stands for.
                if def == adts.phantom_data {
                    if !own {
                        add(own, types.list(targs));
                    }
                    return true;
                }
                let Some(adt) = adts.of_ty(types, t) else {
                    return false;
                };
                let a = adts.adts[adt as usize];
                for variant in a.first..a.first + a.count {
                    for field in adts.variant_fields(variant) {
                        add(own, &[field.ty]);
                    }
                }
            }
            _ => return false,
        }
        true
    }
}
