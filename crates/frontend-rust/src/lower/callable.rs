//! Callable object entries: the procedures a callable object's vtable
//! slots name when mono leaves them to the lowering
//! ([`crate::monomorphization::CALLABLE_SLOT`]).
//!
//! A reference to a callable object fills its slots with the object
//! call shim of the inner object at the reference's depth
//! ([`Lower::callable_virtual`]). Any other concrete callable (a function
//! item or pointer, a closure without an environment) fills them with
//! its target `@rg.callable.target.N` (numbered in demand order): the
//! slot's procedure taking the data address and the call's arguments,
//! which calls the item or closure body directly with the arguments
//! (the data address unused) or the pointer the data address holds. An
//! item or pointer of C's convention is called by that one, so its target
//! moves each argument and the result between the two
//! ([`Lower::foreign_target`]).

use super::aggr::Repr;
use super::cabi::Abi;
use super::{LResult, Lower, UNSUPPORTED};
use crate::lowered::{CallAbi, Classes, Inst, Operand, SYM_VIRTUAL, Style, Sym, Term, Ty};
use crate::names::NONE;
use crate::types::ty::{List, TyId, TyKind};

impl Lower<'_> {
    /// The procedure of slot `at` of object `object`'s table for
    /// `concrete` that mono left to the lowering: the slot's callable
    /// application's signature is its layout arguments' first.
    pub(super) fn callable_entry(
        &mut self,
        concrete: TyId,
        (object, at): (TyId, usize),
    ) -> LResult<Sym> {
        let types = &self.typed.types;
        let slot = self.mono.layouts.get(&object).and_then(|l| l.get(at));
        let signature = slot.and_then(|s| Some((*types.list(s.args).first()?, s.output, s.method)));
        let Some((sig, output, method)) = signature else {
            return Err(super::LowerError::new(0, 0, UNSUPPORTED));
        };
        let (mut inner, mut borrows) = (concrete, 0u32);
        while let TyKind::Reference { referent, .. } = types.kind(inner) {
            inner = referent;
            borrows += 1;
        }
        if borrows > 0
            && let Some(inner_kind) = self.object_callable_kind(inner)
        {
            return Ok(self.callable_virtual(inner, borrows + 1, (sig, output, inner_kind)));
        }
        // One that tracks its caller is told the method called.
        let member = match self.tracked_item(inner) {
            true => (self.borrowed_as(concrete))
                .and_then(|lang| self.callable_trait_member(lang))
                .unwrap_or(method),
            false => NONE,
        };
        if let Some(&sym) = self.objects.targets.get(&(concrete, member)) {
            return Ok(sym);
        }
        let n = self.p.symbols.virtuals.len() as u32;
        let sym = SYM_VIRTUAL + n;
        let number = self.objects.targets.len() as u32;
        self.p
            .symbols
            .virtuals
            .push((crate::lowered::CALLABLE_TARGET, number));
        // A source core's slot application is the rust-call argument
        // tuple's, its result the slot's.
        self.objects.signatures.push((sig, output));
        self.objects.depths.push(NONE);
        self.objects.targets.insert((concrete, member), sym);
        self.objects.target_of.insert(n, (concrete, member));
        self.demand.queue.push_back(sym);
        Ok(sym)
    }

    /// The strongest callable kind of object type `ty`: its callable
    /// principal's, or the strongest of its principal's closure (a user
    /// trait with a callable supertrait).
    pub(super) fn object_callable_kind(&self, ty: TyId) -> Option<u8> {
        let TyKind::Dynamic { shape, .. } = self.typed.types.kind(ty) else {
            return None;
        };
        let principal = self.typed.types.dyn_shape(shape).principal;
        if let Some(kind) = self.callable_trait_kind(principal) {
            return Some(kind);
        }
        let closure = self.typed.object_closures.get(&principal)?;
        closure
            .apps
            .iter()
            .filter_map(|a| self.callable_trait_kind(a.def))
            .min()
    }

    /// The callable kind of trait `def`: the library's callable traits',
    /// or a source core's `fn`, `fn_mut` and `fn_once` language traits'.
    fn callable_trait_kind(&self, def: u32) -> Option<u8> {
        let lang = || {
            self.typed
                .traits
                .lang_of(def)
                .and_then(crate::types::traits::Lang::callable_kind)
        };
        self.k.callable_kind(def).or_else(lang)
    }

    /// The slot of object type `object`'s callable kind `kind` in its
    /// table: mono's layout walk ([`crate::monomorphization`]'s `object_layout`)
    /// counted up to that kind's application.
    pub(super) fn callable_slot_of(&self, object: TyId, kind: u8) -> u32 {
        let TyKind::Dynamic { shape, .. } = self.typed.types.kind(object) else {
            return 0;
        };
        let principal = self.typed.types.dyn_shape(shape).principal;
        let Some(closure) = self.typed.object_closures.get(&principal) else {
            return 0;
        };
        let apps = &closure.apps;
        let mut seen: crate::names::FxMap<(u32, crate::types::ty::List), ()> =
            crate::names::FxMap::default();
        seen.insert((apps[0].def, apps[0].targs), ());
        let (mut stack, mut slot) = (vec![0usize], 0u32);
        while let Some(i) = stack.pop() {
            // A source core's callable trait's method is its first
            // member.
            let lang = self
                .typed
                .traits
                .lang_of(apps[i].def)
                .and_then(crate::types::traits::Lang::callable_kind);
            match self.k.callable_kind(apps[i].def) {
                Some(k) if k == kind => return slot,
                Some(_) => slot += 1,
                None if lang == Some(kind) => return slot,
                None => {}
            }
            if let Some(&t) = self.typed.traits.of_def.get(&apps[i].def) {
                let members = &self.typed.traits.decls[t as usize].members;
                slot += members
                    .iter()
                    .filter(|m| !self.typed.object_optouts.contains_key(m))
                    .count() as u32;
            }
            for &j in closure.supers.get(i).map_or(&[][..], Vec::as_slice) {
                if seen
                    .insert((apps[j as usize].def, apps[j as usize].targs), ())
                    .is_none()
                {
                    stack.push(j as usize);
                }
            }
        }
        0
    }

    /// The item that function item type `concrete` selects: a trait
    /// member's in its impl.
    fn selected_item(&self, concrete: TyId) -> TyId {
        let selected = self.mono.selected_items.get(&concrete);
        selected.copied().unwrap_or(concrete)
    }

    /// Whether callable type `concrete` is a function item that tracks
    /// its caller.
    fn tracked_item(&self, concrete: TyId) -> bool {
        let item = self.selected_item(concrete);
        let def = match (
            self.mono.object_items.get(&item),
            self.typed.types.kind(item),
        ) {
            (Some(&(object, slot)), _) => self.mono.layouts[&object][slot as usize].method,
            (None, TyKind::FnItem { def, .. }) => def,
            _ => return false,
        };
        self.typed.callers.tracked.contains_key(&def)
    }

    /// The direct callee of concrete callable `concrete`'s target: its
    /// item's or closure body's procedure, demanded, or an object's
    /// method's shim.
    fn target_callee(&mut self, concrete: TyId) -> Option<Sym> {
        let item = self.selected_item(concrete);
        match (
            self.mono.object_items.get(&item).copied(),
            self.typed.types.kind(item),
        ) {
            (Some(slot), TyKind::FnItem { sig, .. }) => Some(self.virtual_shim(slot, sig)),
            _ => self.target_procedure(item),
        }
    }

    /// The procedure of function item or closure type `concrete`,
    /// demanded.
    fn target_procedure(&mut self, concrete: TyId) -> Option<Sym> {
        let instance = self.mono.of_type.get(&concrete).copied();
        let sym = match self.typed.types.kind(concrete) {
            // One the walk made an instance of is that one: of an imported
            // definition without type arguments this unit has nothing else
            // to call.
            TyKind::FnItem { .. } if let Some(i) = instance => crate::lowered::SYM_INST + i,
            TyKind::FnItem { def, targs, .. }
                if targs == crate::types::ty::List::EMPTY && !self.typed.reveals_result(def) =>
            {
                // (A provider-compiled function is its declaration, core.)
                (self.body_of.get(def as usize).is_some_and(|&at| at != NONE)
                    || self.is_ctor(def)
                    || self.k.foreign.contains_key(&def)
                    || self.mono.declared.contains_key(&def))
                .then_some(def)?
            }
            // A closure of a function lowered only as instances (one
            // defining an opaque result) is an instance, as its calls are.
            TyKind::Closure { id, targs, .. }
                if targs == crate::types::ty::List::EMPTY
                    && self.closure_body[id as usize] != NONE =>
            {
                crate::lowered::SYM_CLOSURE + id
            }
            TyKind::FnItem { .. } | TyKind::Closure { .. } => crate::lowered::SYM_INST + instance?,
            _ => return None,
        };
        self.demand_proc(sym);
        Some(sym)
    }

    /// Emits callable target shim `n` of concrete callable `concrete`,
    /// which passes the location of callable trait method `member` if the
    /// callable tracks its caller.
    pub(super) fn callable_target(
        &mut self,
        n: u32,
        (concrete, member): (TyId, u32),
    ) -> LResult<()> {
        let unsupported = || super::LowerError::new(0, 0, UNSUPPORTED);
        let (signature, output) = self.objects.signatures[n as usize];
        let (params, result) = match self.typed.types.kind(signature) {
            TyKind::Function { params, result, .. } => (params, result),
            TyKind::Tuple(items) if output != NONE => (items, output),
            _ => return Err(unsupported()),
        };
        let signature_of = (params, result);
        let result = self.repr(result).ok_or_else(unsupported)?;
        let mut kinds = Vec::new();
        for &p in self.typed.types.list(params) {
            kinds.push(self.repr(p).ok_or_else(unsupported)?.abi());
        }
        let (conv, own) = self.called_conv(signature, concrete);
        let (concrete, borrows) = self.callable_item(concrete);
        let pointer = matches!(self.typed.types.kind(concrete), TyKind::Function { .. });
        let direct = match pointer {
            true => None,
            false => Some(self.target_callee(concrete).ok_or_else(unsupported)?),
        };
        self.begin();
        let first = self.p.types.len() as u32;
        let out = result.out_pointer();
        if out {
            self.push_result_place();
        }
        self.p.types.push(Ty::Ptr);
        self.p.types.extend(kinds.iter().flatten().copied());
        let count = self.p.types.len() as u32 - first;
        let env = u32::from(out);
        let callee = match direct {
            Some(sym) => Operand::Sym(sym),
            None => {
                let mut ptr = Operand::Param(env);
                for _ in 0..=borrows {
                    let dst = self.temp();
                    let ty = Ty::Ptr;
                    self.emit(Inst::LoadPtr { dst, ty, ptr });
                    ptr = Operand::Temp(dst);
                }
                ptr
            }
        };
        if conv.is_c() {
            self.c_signature(own)
                .map_err(|message| super::LowerError::new(0, 0, message))?;
            let abi = Abi::of(conv, self.platform);
            let ret = self.foreign_target(callee, signature_of, env + 1, abi)?;
            self.finish(SYM_VIRTUAL + n, first, count, ret, false, false);
            return Ok(());
        }
        let start = self.p.args.len();
        let sig = match direct {
            Some(_) => u32::MAX,
            None => self.p.types.len() as u32,
        };
        if out {
            self.p.args.push(Operand::Param(0));
            if direct.is_none() {
                self.push_result_place();
            }
        }
        for at in env + 1..count {
            self.p.args.push(Operand::Param(at));
            if direct.is_none() {
                let ty = self.p.types[(first + at) as usize];
                self.p.types.push(ty);
            }
        }
        if member != NONE {
            let location = self.definition_location(member)?;
            self.p.args.push(location);
        }
        let passed = (self.p.args.len() - start) as u32;
        let call = self.call_site(callee, passed, sig, false);
        let ret = if out { None } else { result.abi() };
        match ret {
            None => {
                self.emit(Inst::Call {
                    dst: 0,
                    ret: Ty::Void,
                    call,
                });
                self.terminate(Term::ReturnVoid);
            }
            Some(ty) => {
                let dst = self.temp();
                self.emit(Inst::Call { dst, ret: ty, call });
                self.terminate(Term::Return {
                    ty,
                    value: Operand::Temp(dst),
                });
            }
        }
        self.finish(
            SYM_VIRTUAL + n,
            first,
            count,
            ret.unwrap_or(Ty::Void),
            false,
            false,
        );
        Ok(())
    }

    /// The call of `callee` by C's convention that ends a target whose
    /// parameters from `at` on are arguments of types `params` as Rust's
    /// convention passes them, returning a result of type `result` by
    /// that convention. Returns the target's own result type.
    fn foreign_target(
        &mut self,
        callee: Operand,
        (params, result): (List, TyId),
        mut at: u32,
        abi: Abi,
    ) -> LResult<Ty> {
        let refused = |message| super::LowerError::new(0, 0, message);
        let mut passed = Vec::new();
        let mut boundaries = Vec::new();
        for &t in self.typed.types.list(params) {
            let given = self.repr(t).ok_or_else(|| refused(UNSUPPORTED))?;
            let boundary = self.c_param(t, abi).map_err(refused)?;
            boundaries.push(boundary);
            if given.abi().is_none() {
                if boundary.1 == Classes::INDIRECT {
                    let slot = self.obj_slot(1, self.typed.layouts.get(t).align);
                    passed.push(self.slot_addr(slot));
                }
                continue;
            }
            let param = Operand::Param(at);
            at += 1;
            passed.push(match boundary.0 {
                Repr::Zero => continue,
                Repr::Scalar(_) => param,
                Repr::Obj { abi: Some(ty), .. }
                    if !given.out_pointer() && given.abi() == Some(ty) =>
                {
                    param
                }
                Repr::Obj { abi: Some(ty), .. } => {
                    let from = self.received(given, param);
                    self.load_whole(t, ty, from)
                }
                Repr::Obj { size, align, .. } => {
                    let from = self.received(given, param);
                    match boundary.1 {
                        Classes::INDIRECT => from,
                        _ => {
                            let slot = self.exact_slot(size, align);
                            let to = self.copy_slot(slot);
                            self.transfer(t, from, align, to, align);
                            Operand::Slot(slot)
                        }
                    }
                }
            });
        }
        let objs = self.p.abi_objs.len() as u32;
        let sig = match callee {
            Operand::Sym(_) => u32::MAX,
            _ => self.p.types.len() as u32,
        };
        if sig != u32::MAX {
            for boundary in boundaries {
                self.push_param(boundary, true);
            }
        }
        let count = passed.len() as u32;
        self.p.args.extend(passed);
        let call = self.call_site(callee, count, sig, false);
        let wanted = self.repr(result).ok_or_else(|| refused(UNSUPPORTED))?;
        let boundary = self.c_result(result, abi).map_err(refused)?;
        let whole = Self::obj_abi(boundary);
        let style = abi.style(false);
        if whole.is_some() || self.p.abi_objs.len() as u32 > objs || style != Style::default() {
            let tails = self.p.tails.len() as u32;
            let facts = CallAbi {
                ret: whole,
                objs,
                style,
                fixed: count,
                tails: (tails, tails),
            };
            self.p.call_abis.push((call, facts));
        }
        let ret = match whole {
            Some(_) => Some(Ty::Obj),
            None => boundary.0.abi(),
        };
        let Some(ty) = ret else {
            let ret = Ty::Void;
            self.emit(Inst::Call { dst: 0, ret, call });
            self.terminate(Term::ReturnVoid);
            return Ok(ret);
        };
        let dst = match whole {
            Some(_) => {
                self.f.c_objs += 1;
                self.f.c_objs - 1
            }
            None => self.temp(),
        };
        self.emit(Inst::Call { dst, ret: ty, call });
        let same = whole.is_none() && !wanted.out_pointer() && wanted.abi() == Some(ty);
        let value = if same {
            Operand::Temp(dst)
        } else {
            let to = match (wanted, wanted.out_pointer()) {
                (_, true) => Operand::Param(0),
                (Repr::Obj { size, align, .. }, _) => {
                    let slot = self.obj_slot(size, align);
                    self.slot_addr(slot)
                }
                _ => {
                    let layout = *self.typed.layouts.get(result);
                    let slot = self.obj_slot(layout.size, layout.align);
                    self.slot_addr(slot)
                }
            };
            match whole {
                Some(obj) => {
                    let desc = self.p.objs.len() as u32;
                    self.p.objs.push((obj.size, obj.align));
                    let src = Operand::Obj(dst);
                    self.emit(Inst::CopyObj {
                        obj: desc,
                        src,
                        dst: to,
                    });
                }
                None => {
                    let value = Operand::Temp(dst);
                    self.emit(Inst::StorePtr { ty, value, ptr: to });
                }
            }
            match wanted.abi().filter(|_| !wanted.out_pointer()) {
                Some(ty) => self.load_whole(result, ty, to),
                None => {
                    self.terminate(Term::ReturnVoid);
                    return Ok(Ty::Void);
                }
            }
        };
        let ty = wanted.abi().unwrap_or(ty);
        self.terminate(Term::Return { ty, value });
        Ok(ty)
    }

    /// The address of a value that Rust's convention passes as `param`:
    /// its own, or that of a slot for the scalar it is or travels as.
    fn received(&mut self, given: Repr, param: Operand) -> Operand {
        let (size, align, ty) = match given {
            Repr::Obj {
                abi: Some(ty),
                size,
                align,
            } => (size, align, ty),
            Repr::Scalar(ty @ Ty::I128) => (16, 16, ty),
            _ => return param,
        };
        let slot = self.obj_slot(size, align);
        self.emit(Inst::Store {
            ty,
            value: param,
            slot,
        });
        self.slot_addr(slot)
    }

    /// Whether slot `slot` of object `object`'s layout is a source core's
    /// callable trait method, which takes its inputs as one rust-call
    /// tuple.
    pub(super) fn rust_call_slot(&self, object: TyId, slot: u32) -> bool {
        let Some(s) = self
            .mono
            .layouts
            .get(&object)
            .and_then(|l| l.get(slot as usize))
        else {
            return false;
        };
        let traits = &self.typed.traits;
        let lang = traits
            .member_of
            .get(&s.method)
            .and_then(|&t| traits.lang_of(traits.decls[t as usize].def));
        lang.and_then(crate::types::traits::Lang::callable_kind)
            .is_some()
    }

    /// Passes the elements of rust-call argument tuple `tuple`, received
    /// as `param` by its representation (none when zero-sized), as the
    /// slot's inputs: a scalar loaded from its offset, an object by its
    /// address, which the callee copies.
    pub(super) fn spread_tuple(&mut self, tuple: TyId, param: Option<Operand>) -> LResult<()> {
        let unsupported = || super::LowerError::new(0, 0, UNSUPPORTED);
        let TyKind::Tuple(items) = self.typed.types.kind(tuple) else {
            return Err(unsupported());
        };
        let base = match (self.repr(tuple).ok_or_else(unsupported)?, param) {
            (Repr::Scalar(ty) | Repr::Obj { abi: Some(ty), .. }, Some(value)) => {
                let slot = self.slot(ty);
                self.emit(Inst::Store { ty, value, slot });
                self.slot_addr(slot)
            }
            (Repr::Obj { abi: None, .. }, Some(pointer)) => pointer,
            _ => Operand::Null,
        };
        let items: Vec<TyId> = self.typed.types.list(items).to_vec();
        for (at, item) in items.into_iter().enumerate() {
            let repr = self.repr(item).ok_or_else(unsupported)?;
            let Some(ty) = repr.abi() else {
                continue;
            };
            let address = self.temp();
            let offset = self
                .p
                .int(u128::from(self.typed.layouts.offset(tuple, at as u32)));
            self.emit(Inst::Index {
                dst: address,
                base,
                offset,
            });
            let operand = match repr {
                Repr::Obj { abi: None, .. } => Operand::Temp(address),
                _ => self.load_whole(item, ty, Operand::Temp(address)),
            };
            self.p.args.push(operand);
            self.p.types.push(ty);
        }
        Ok(())
    }
}
