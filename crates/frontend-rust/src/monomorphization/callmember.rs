//! The callable traits' members for built-in callables.
//!
//! No impl gives a closure, a function item or a function pointer
//! `Fn::call` or `AsyncFn::async_call`: a call of one through a bound
//! names the callable itself. A member that is named, by core's own impls
//! for references (`F::async_call(*self, args)`) or by a call through an
//! async bound, is an instance whose body is made here, over the receiver
//! and the arguments' tuple (rustc's closure and function pointer shims):
//!
//! - an async closure's future that owns it ([`crate::types::asyncclosure`])
//!   is the tuple's elements and the closure, moved, or copied where the
//!   receiver borrows it;
//! - any other result is a call of the receiver with those elements.
//!
//! An async closure's table slots for the ordinary callable traits are
//! made here too, and so are those of a type that an impl makes callable
//! ([`Walk::member_slot`]), and the members of
//! `FnPtr` that core leaves without a body, through which it compares,
//! hashes and prints a function pointer: `as_ptr` and `from_ptr` (`addr`
//! up to Rust 1.98) give their argument as the declared result, a pointer
//! or a transparent struct of one.

use super::straight::Straight;
use super::{Frame, Walk};
use crate::bodies::{Place, ProjKind, Rvalue};
use crate::lower::{LResult, LowerError};
use crate::names::NONE;
use crate::types::CastKind;
use crate::types::traits::Lang;
use crate::types::ty::{Binders, List, Region, TyId, TyKind};

/// The [`Walk::adapter_items`] kind of a slot for a call trait that is made
/// here, past those of the closures' adapters.
const MEMBER: u8 = 8;

/// The [`Walk::callable_member`] kind of `FnPtr`'s required members.
const ADDRESS: u8 = 3;

impl Walk<'_> {
    /// The receiver kind (`&self` 0, `&mut self` 1, `self` 2) of callable
    /// trait member `def` over `targs`, where `Self` is a built-in
    /// callable, or [`ADDRESS`].
    pub(super) fn callable_member(&self, def: u32, targs: List) -> Option<u8> {
        let traits = &self.typed.traits;
        let &at = traits.member_of.get(&def)?;
        let lang = traits.lang_of(traits.decls[at as usize].def)?;
        let types = &self.typed.types;
        let &subject = types.list(targs).first()?;
        if lang == Lang::FnPtr {
            return matches!(types.kind(subject), TyKind::Function { .. }).then_some(ADDRESS);
        }
        let kind = lang.callable_kind().or(lang.async_callable_kind())?;
        let built_in = match types.kind(subject) {
            TyKind::Closure { .. } => types.generated(subject).is_none(),
            TyKind::FnItem { .. } | TyKind::Function { .. } => true,
            _ => false,
        };
        built_in.then_some(kind)
    }

    /// Callee `item` itself where it is callable trait member `def` of a
    /// built-in callable: its instance is made here.
    pub(super) fn callable_item_member(&self, def: u32, item: TyId) -> Option<TyId> {
        let TyKind::FnItem { targs, .. } = self.typed.types.kind(item) else {
            return None;
        };
        self.callable_member(def, targs).map(|_| item)
    }

    /// Whether call `call` (a crate value index) of an async closure of
    /// type `closure` gives the future that owns it.
    fn gives_owning(&self, call: usize, closure: TyId) -> bool {
        let types = &self.typed.types;
        let Some(futures) = types.futures(closure) else {
            return false;
        };
        matches!(types.kind(self.b.values[call].ty), TyKind::Closure { id, .. } if id == futures.owning)
    }

    /// Demands the ordinary callable trait's member for call `call` of
    /// callee value `v`, an async closure of type `closure`, where the
    /// call gives the owning future: the closure's own body gives the
    /// other.
    pub(super) fn owning_call(
        &mut self,
        (call, v): (usize, usize),
        closure: TyId,
    ) -> LResult<Option<Option<Frame>>> {
        if call == v || !self.gives_owning(call, closure) {
            return Ok(None);
        }
        Ok(Some(self.impl_call(call, v)?))
    }

    /// The variant of struct type `ty` and the type of its one field, a
    /// pointer (`NonNull`); `None` for any other type.
    fn held_pointer(&mut self, ty: TyId) -> LResult<Option<(u32, TyId)>> {
        if !matches!(self.typed.types.kind(ty), TyKind::Adt { .. }) {
            return Ok(None);
        }
        self.lay_out(ty)?;
        let (types, adts) = (&self.typed.types, &self.typed.adts);
        let erased = |ty| types.find_erased(ty).unwrap_or(ty);
        Ok(adts.of_ty(types, erased(ty)).and_then(|adt| {
            let variant = adts.adts[adt as usize].first;
            let field = adts.variant_fields(variant).first()?;
            Some((variant, erased(field.ty)))
        }))
    }

    /// Appends the body of callable trait member `def` of receiver kind
    /// `kind` over `targs`.
    pub(super) fn callable_body(&mut self, def: u32, targs: List, kind: u8) -> LResult<u32> {
        let args = self.typed.types.list(targs).to_vec();
        let member = self.callee(def, &args)?;
        let (params, result) = self.signature(member.signature);
        let source = self.k.defs[def as usize];
        let source = (source.file, source.node);
        let held = match kind {
            ADDRESS => [self.held_pointer(params[0])?, self.held_pointer(result)?],
            _ => [None; 2],
        };
        let mut maker = Straight::new(self.b, (def, source), (member.signature, &params, result));
        if kind == ADDRESS {
            // Out of the struct that holds the argument's pointer, and into
            // the result's.
            let mut place = Place::Local(0);
            let mut from = params[0];
            if let Some((_, field)) = held[0] {
                from = field;
                place = maker.project(field, place, ProjKind::Field(0));
            }
            let value = maker.value(from, Rvalue::Read(place));
            let kind = CastKind::PointerToPointer;
            let to = held[1].map_or(result, |(_, field)| field);
            let mut address = maker.value(to, Rvalue::Cast { kind, value });
            if let Some((variant, _)) = held[1] {
                let args = maker.args(&[address]);
                address = maker.value(result, Rvalue::Aggregate { variant, args });
            }
            return Ok(maker.finish(address));
        }
        let (subject, tuple) = (args[0], params[1]);
        let items = match self.typed.types.kind(tuple) {
            TyKind::Tuple(items) => self.typed.types.list(items).to_vec(),
            _ => Vec::new(),
        };
        let inputs: Vec<u32> = (0..)
            .zip(&items)
            .map(|(at, &ty)| {
                let place = maker.project(ty, Place::Local(1), ProjKind::Field(at));
                maker.value(ty, Rvalue::Read(place))
            })
            .collect();
        let receiver = Place::Local(0);
        let place = match kind {
            2 => receiver,
            _ => {
                let deref = ProjKind::Deref {
                    region: Region::STATIC.raw(),
                    mutable: kind == 1,
                };
                maker.project(subject, receiver, deref)
            }
        };
        let owning = self.typed.types.futures(subject).map(|f| f.owning);
        let owns = matches!(self.typed.types.kind(result), TyKind::Closure { id, .. } if Some(id) == owning);
        let value = match owns {
            true => maker.owning((subject, place), inputs, result),
            false => {
                let callee = match kind {
                    2 => maker.value(subject, Rvalue::Read(place)),
                    _ => maker.value(params[0], Rvalue::Borrow(place)),
                };
                let signature = self
                    .typed
                    .types
                    .function(Binders::NONE, &items, result, false);
                let args = maker.args(&inputs);
                let call = Rvalue::Call {
                    signature,
                    callee,
                    args,
                };
                maker.value(result, call)
            }
        };
        Ok(maker.finish(value))
    }

    /// The slot of callable trait member `method` over `targs` in the
    /// object table of an async closure, of a type with an impl of the
    /// trait (`Box<dyn Fn()>`), or of references to one, and the body to
    /// walk first; `None` for another callable. The call of an async closure
    /// gives the future that owns the closure, which the closure's own body
    /// does not ([`Self::owning_call`]); that of any other type is a call of
    /// the impl's member. As a closure's body does, the slot takes the value
    /// by the object's data address and the inputs as arguments; `call_once`
    /// moves the value out of the data.
    pub(super) fn member_slot(
        &mut self,
        method: u32,
        targs: &[TyId],
        kind: u8,
    ) -> LResult<Option<(u32, Option<Frame>)>> {
        let mut places = vec![targs[0]];
        while let TyKind::Reference { referent, .. } =
            self.typed.types.kind(places[places.len() - 1])
        {
            places.push(referent);
        }
        let callable = places[places.len() - 1];
        let owning = self.typed.types.futures(callable).is_some();
        if !owning && !matches!(self.typed.types.kind(callable), TyKind::Adt { .. }) {
            return Ok(None);
        }
        let key = (MEMBER + kind, self.typed.types.erase_regions(targs[0]));
        if let Some(&i) = self.adapter_items.get(&key) {
            return Ok(Some((crate::lowered::SYM_INST + i, None)));
        }
        if self.out.instances.len() >= self.bounds.instances {
            return Err(LowerError::new(0, 0, super::TOO_MANY));
        }
        let member = self.callee(method, targs)?;
        let (params, result) = self.signature(member.signature);
        let data = self.typed.types.intern(TyKind::Reference {
            mutable: kind != 0,
            region: Region::STATIC,
            referent: targs[0],
        });
        let mut inputs = vec![data];
        if let TyKind::Tuple(items) = self.typed.types.kind(params[1]) {
            inputs.extend_from_slice(self.typed.types.list(items));
        }
        let signature = self
            .typed
            .types
            .function(Binders::NONE, &inputs, result, false);
        let source = self.k.defs[method as usize];
        let source = (source.file, source.node);
        let mut maker = Straight::new(self.b, (method, source), (signature, &inputs, result));
        let values: Vec<u32> = (0..)
            .zip(&inputs)
            .skip(1)
            .map(|(at, &ty)| maker.value(ty, Rvalue::Read(Place::Local(at))))
            .collect();
        let deref = |mutable| ProjKind::Deref {
            region: Region::STATIC.raw(),
            mutable,
        };
        let value = if owning {
            let mut place = Place::Local(0);
            for (at, &ty) in places.iter().enumerate() {
                place = maker.project(ty, place, deref(at == 0 && kind != 0));
            }
            maker.owning((callable, place), values, result)
        } else {
            let receiver = match kind {
                2 => maker.project(targs[0], Place::Local(0), deref(true)),
                _ => Place::Local(0),
            };
            let receiver = maker.value(params[0], Rvalue::Read(receiver));
            let tuple = Rvalue::Aggregate {
                variant: NONE,
                args: maker.args(&values),
            };
            let tuple = maker.value(params[1], tuple);
            let args = maker.args(&[receiver, tuple]);
            let callee = maker.value(member.item, Rvalue::Function(method));
            let call = Rvalue::Call {
                signature: member.signature,
                callee,
                args,
            };
            maker.value(result, call)
        };
        let body = maker.finish(value);
        let i = self.out.instances.len() as u32;
        self.adapter_items.insert(key, i);
        self.out.body_instances.push(i);
        self.out.instances.push(super::Instance {
            def: method,
            body,
            index: self.ordinary + i,
            item: member.item,
            ident: List::EMPTY,
        });
        *self.active.entry(method).or_insert(0) += 1;
        self.plan_copy(List::EMPTY)?;
        Ok(Some((
            crate::lowered::SYM_INST + i,
            Some(Frame::new(body, i)),
        )))
    }
}
