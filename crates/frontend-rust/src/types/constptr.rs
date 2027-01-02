//! Pointer arithmetic and transfers of the typer's constant machine, and
//! the intrinsics that ask about a type or a referent.
//!
//! A pointer to an element of the machine's storage
//! ([`super::constmem::Pointer`]) keeps the array as its storage and its
//! byte offset in it: `a.as_mut_ptr().add(2)` is a pointer to `a`, eight
//! bytes in. `offset` moves it inside the array or one past its end;
//! `arith_offset` moves it anywhere, and the access faults.
//!
//! - An access as the array's own element type, or as an array of it, is
//!   to the cells the array holds ([`Eval::cells`]): a store is seen
//!   through every pointer to the array. `aggregate_raw_ptr` makes a
//!   subslice of the same cells (`split_at_mut`'s halves).
//! - Any other access goes through the storage's byte image, at an address
//!   the storage's type aligns ([`Eval::check_aligned`]).
//! - `copy` and `copy_nonoverlapping` read every element before they store
//!   the first, so `copy`'s ranges may overlap; `copy_nonoverlapping`'s and
//!   the two values of `typed_swap_nonoverlapping` may not.

use super::constframe::Slot;
use super::constintrinsic::NOT_IMPLEMENTED;
use super::constlayout::{Image, LErr};
use super::constmem::{Place, Pointer};
use super::consttype::MTy;
use super::constval::OUT_OF_BOUNDS;
use super::discr::{EResult, Eval, NOT_CONSTANT, Value, mask, signed};
use super::ty::{self, TyKind};
use crate::literal::IntTy;
use crate::syntax::NodeId;

/// `copy_nonoverlapping` or a typed swap of ranges that share bytes.
pub(super) const OVERLAP: &str = "constant copy of overlapping memory ranges";
/// An access at an address its type does not allow.
pub(super) const UNALIGNED: &str = "constant memory access is unaligned";

/// Consecutive elements of an array: the first one's cell, and how far
/// apart their cells are (none for a repeat, which holds one).
#[derive(Clone, Copy)]
pub(super) struct Run {
    pub first: u32,
    step: u32,
}

impl Run {
    fn cell(self, i: u64) -> u32 {
        self.first + i as u32 * self.step
    }
}

/// The length of array, slice or string `value`.
pub(super) fn length(value: Value) -> Option<u64> {
    match value {
        Value::Array(_, len) | Value::Str(_, len) => Some(u64::from(len)),
        Value::Repeat(_, count) => Some(count),
        _ => None,
    }
}

impl Eval<'_, '_> {
    /// The cells of the `count` values of type `access` from `place`, whose
    /// storage is an array of them, or of the elements an `access` that is
    /// an array itself has. A repeat about to be `stored` to is split.
    /// `None` for storage of other types, whose bytes are read instead.
    pub(super) fn cells(
        &self,
        (file, node): (u32, NodeId),
        place: Place,
        (access, count): (MTy, u64),
        stored: bool,
    ) -> EResult<Option<Run>> {
        let Some(storage) = place.view else {
            return Ok(None);
        };
        let Some(elem) = self.element_of(storage) else {
            return Ok(None);
        };
        // `[T; N]` from storage of `T`s is `N` of its cells.
        let group = match self.same_ty(elem, access, 0) {
            true => None,
            false => match self.element_of(access) {
                Some(inner) if self.same_ty(elem, inner, 0) => {
                    match self.resolve(access).and_then(|m| self.array_lanes(m)) {
                        Some(lanes) => Some(lanes),
                        None => return Ok(None),
                    }
                }
                _ => return Ok(None),
            },
        };
        let size = self
            .layout(elem, 0)
            .map_err(|e| self.layout_error(file, node, e, false))?
            .size;
        if size == 0 || !place.offset.is_multiple_of(size) {
            return Ok(None);
        }
        let from = place.offset / size;
        let end = (count.checked_mul(group.unwrap_or(1))).and_then(|n| n.checked_add(from));
        let within = |len: u64| end.is_some_and(|end| end <= len);
        let run = match self.read(place.slot) {
            Value::Array(_, len) if !within(u64::from(len)) => None,
            Value::Repeat(_, len) if !within(len) => None,
            Value::Array(first, _) => Some(Run {
                first: first + from as u32,
                step: 1,
            }),
            Value::Repeat(element, _) if !stored && group.is_none() => Some(Run {
                first: element,
                step: 0,
            }),
            Value::Repeat(element, len) => {
                let first = self.split_repeat(file, node, element, len)?;
                self.escape(place.slot);
                self.write(place.slot, Value::Array(first, len as u32));
                Some(Run {
                    first: first + from as u32,
                    step: 1,
                })
            }
            _ => return Ok(None),
        };
        let Some(run) = run else {
            return Err(self.error(file, node, OUT_OF_BOUNDS));
        };
        let Some(lanes) = group else {
            return Ok(Some(run));
        };
        self.charge_cells(count, count)?;
        let arrays: Vec<Value> = (0..count)
            .map(|i| Value::Array(run.cell(i * lanes), lanes as u32))
            .collect();
        Ok(Some(Run {
            first: self.push_all(&arrays),
            step: 1,
        }))
    }

    /// The element type of array or slice type `m`.
    fn element_of(&self, m: MTy) -> Option<MTy> {
        let m = self.resolve(m)?;
        match self.cx.out.types.kind(m.ty) {
            TyKind::Slice(elem) | TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } => {
                Some(MTy {
                    ty: elem,
                    env: m.env,
                })
            }
            _ => None,
        }
    }

    /// The element type of slice type `m`.
    pub(super) fn slice_element(&self, m: MTy) -> Option<MTy> {
        let own = self.resolve(m)?;
        match self.cx.out.types.kind(own.ty) {
            TyKind::Slice(_) => self.element_of(m),
            _ => None,
        }
    }

    /// Whether `slice` is the slice type of array or slice type `m`.
    pub(super) fn is_slice_of(&self, slice: MTy, m: MTy) -> bool {
        self.resolve(slice)
            .is_some_and(|slice| matches!(self.cx.out.types.kind(slice.ty), TyKind::Slice(_)))
            && matches!(
                (self.element_of(slice), self.element_of(m)),
                (Some(a), Some(b)) if self.same_ty(a, b, 0)
            )
    }

    /// The place raw pointer or reference `p` points to, read or `stored`
    /// to as `access`: the element's own cell when its storage is an array
    /// of `access`.
    pub(super) fn pointed_place(
        &self,
        (file, node): (u32, NodeId),
        p: Pointer,
        access: MTy,
        stored: bool,
    ) -> EResult<Place> {
        let place = self.pointee(file, node, p)?;
        if place.readonly || place.view.is_none() {
            return Ok(place);
        }
        Ok(
            match self.cells((file, node), place, (access, 1), stored)? {
                Some(run) if run.step == 1 => Place::plain(Slot::Arena(run.first)),
                _ => place,
            },
        )
    }

    /// Faults when an access of type `access` at `place`, whose storage has
    /// another type, is at an address that type does not allow. A local's
    /// address is as aligned as its type; an arena cell's may be more
    /// aligned than its own, which its container's offset would tell: only
    /// an access inside it must then follow from its type.
    pub(super) fn check_aligned(
        &self,
        (file, node): (u32, NodeId),
        place: Place,
        access: MTy,
    ) -> EResult<()> {
        let Some(storage) = place.view else {
            return Ok(());
        };
        if place.offset == 0 && matches!(place.slot, Slot::Arena(_)) {
            return Ok(());
        }
        let align = |m: MTy| {
            let m = self.element_of(m).unwrap_or(m);
            if self.is_str(m) {
                return Ok(1);
            }
            self.layout(m, 0)
                .map(|lay| lay.align)
                .map_err(|e| self.layout_error(file, node, e, false))
        };
        let own = align(storage)?;
        let here = match place.offset {
            0 => own,
            offset => own.min(1 << offset.trailing_zeros()),
        };
        match align(access)? <= here {
            true => Ok(()),
            false => Err(self.error(file, node, UNALIGNED)),
        }
    }

    /// Whether `m` is `str`.
    pub(super) fn is_str(&self, m: MTy) -> bool {
        self.resolve(m).is_some_and(|m| m.ty == ty::STR)
    }

    /// `intrinsics::offset`, or `arith_offset` when `wrapped`, of pointer
    /// `p` into the machine's storage by `step` values of type `pointee`.
    pub(super) fn move_pointer(
        &self,
        (file, node): (u32, NodeId),
        p: Pointer,
        (pointee, step): (MTy, i128),
        wrapped: bool,
    ) -> EResult<Pointer> {
        let layout = |e| self.layout_error(file, node, e, false);
        let place = self.pointee(file, node, p)?;
        let storage = place.view.unwrap_or_else(|| self.kept(pointee));
        let stride = self.layout(pointee, 0).map_err(layout)?.size;
        let offset = if wrapped {
            p.offset.wrapping_add((step as u64).wrapping_mul(stride))
        } else {
            let size = self
                .storage_size(self.read(place.slot), storage)
                .map_err(layout)?;
            let moved = step
                .checked_mul(i128::from(stride))
                .and_then(|delta| delta.checked_add(i128::from(p.offset)));
            match moved.and_then(|at| u64::try_from(at).ok()) {
                Some(at) if at <= size => at,
                // The storage may be an element of an array, where the
                // pointer would still be in bounds.
                _ if place.view.is_none() && matches!(place.slot, Slot::Arena(_)) => {
                    return Err(self.error(file, node, NOT_IMPLEMENTED));
                }
                _ => return Err(self.error(file, node, OUT_OF_BOUNDS)),
            }
        };
        Ok(Pointer {
            ty: storage.ty,
            env: storage.env,
            align: 0,
            offset,
            ..p
        })
    }

    /// Values `count` of type `elem` from pointer `ptr` on, copied.
    fn read_run(
        &self,
        (file, node): (u32, NodeId),
        ptr: Value,
        (elem, count): (MTy, u64),
    ) -> EResult<Vec<Value>> {
        let layout = |e| self.layout_error(file, node, e, false);
        let values: Vec<Value> = match ptr {
            Value::Ref(at) => {
                let size = self.layout(elem, 0).map_err(layout)?.size;
                let mut values = Vec::with_capacity(count as usize);
                for i in 0..count {
                    let cell = (i.checked_mul(size))
                        .and_then(|by| self.slice_ptr_cell_after(at, by))
                        .ok_or_else(|| self.error(file, node, OUT_OF_BOUNDS))?;
                    values.push(self.get(cell));
                }
                values
            }
            Value::Mut(p) => {
                let place = self.pointee(file, node, p)?;
                match (
                    self.cells((file, node), place, (elem, count), false)?,
                    place.view,
                ) {
                    (Some(run), _) => (0..count).map(|i| self.get(run.cell(i))).collect(),
                    (None, None) if count == 1 => vec![self.read(place.slot)],
                    (None, None) => return Err(self.error(file, node, NOT_IMPLEMENTED)),
                    (None, Some(storage)) => {
                        self.check_aligned((file, node), place, elem)?;
                        let size = self.layout(elem, 0).map_err(layout)?.size;
                        let needed = size
                            .checked_mul(count)
                            .ok_or_else(|| self.error(file, node, OUT_OF_BOUNDS))?;
                        let held = self.read(place.slot);
                        let image = self
                            .slice_storage_image(held, storage, place.offset, needed)
                            .map_err(layout)?;
                        (0..count)
                            .map(|i| self.decode(elem, &image, place.offset + i * size, 0))
                            .collect::<Result<_, LErr>>()
                            .map_err(layout)?
                    }
                }
            }
            _ => return Err(self.error(file, node, NOT_IMPLEMENTED)),
        };
        values
            .into_iter()
            .map(|value| self.owned(file, node, value))
            .collect()
    }

    /// Stores `values` of type `elem` from pointer `ptr` on.
    fn write_run(
        &self,
        (file, node): (u32, NodeId),
        ptr: Value,
        elem: MTy,
        values: &[Value],
    ) -> EResult<()> {
        let Value::Mut(p) = ptr else {
            return Err(self.error(file, node, NOT_IMPLEMENTED));
        };
        let place = self.pointee(file, node, p)?;
        if place.readonly {
            return Err(self.error(file, node, NOT_CONSTANT));
        }
        let count = values.len() as u64;
        if let Some(run) = self.cells((file, node), place, (elem, count), true)? {
            for (i, &value) in (0..).zip(values) {
                self.store(file, node, Slot::Arena(run.cell(i)), value, 0)?;
            }
            return Ok(());
        }
        let Some(storage) = place.view else {
            return match values {
                &[value] => self.store(file, node, place.slot, value, 0),
                _ => Err(self.error(file, node, NOT_IMPLEMENTED)),
            };
        };
        self.check_aligned((file, node), place, elem)?;
        let size = self
            .layout(elem, 0)
            .map_err(|e| self.layout_error(file, node, e, false))?
            .size;
        self.edit_storage((file, node), place, storage, size * count, |image| {
            (0..).zip(values).try_for_each(|(i, &value)| {
                self.encode(value, elem, image, place.offset + i * size, 0)
            })
        })
    }

    /// Stores into `place` the storage's value after `edit` changed the
    /// `needed` bytes from its offset in the storage's image.
    pub(super) fn edit_storage(
        &self,
        (file, node): (u32, NodeId),
        place: Place,
        storage: MTy,
        needed: u64,
        edit: impl FnOnce(&mut Image) -> Result<(), LErr>,
    ) -> EResult<()> {
        let value = self
            .slice_storage_image(self.read(place.slot), storage, place.offset, needed)
            .and_then(|mut image| {
                edit(&mut image)?;
                self.decode_storage(storage, &image)
            })
            .map_err(|e| self.layout_error(file, node, e, false))?;
        self.store(file, node, place.slot, value, 0)
    }

    /// The value of storage type `m`, unsized too, whose bytes are `image`.
    fn decode_storage(&self, m: MTy, image: &Image) -> Result<Value, LErr> {
        let resolved = self.resolve(m).ok_or(NOT_CONSTANT)?;
        let TyKind::Slice(elem) = self.cx.out.types.kind(resolved.ty) else {
            return self.decode(m, image, 0, 0);
        };
        let elem = MTy {
            ty: elem,
            env: resolved.env,
        };
        let size = self.layout(elem, 0)?.size.max(1);
        let values = (0..image.len() / size)
            .map(|i| self.decode(elem, image, i * size, 0))
            .collect::<Result<Vec<_>, LErr>>()?;
        Ok(Value::Array(self.push_all(&values), values.len() as u32))
    }

    /// `copy::<elem>(from, to, count)`, or `copy_nonoverlapping` when
    /// `disjoint`.
    pub(super) fn copy_run(
        &self,
        at: (u32, NodeId),
        (from, to): (Value, Value),
        (elem, count): (MTy, u64),
        disjoint: bool,
    ) -> EResult<()> {
        let layout = |e| self.layout_error(at.0, at.1, e, false);
        if count == 0 || self.layout(elem, 0).map_err(layout)?.size == 0 {
            self.check_empty(at, from, elem)?;
            return self.check_empty(at, to, elem);
        }
        self.charge_cells(count, count)?;
        if disjoint && self.overlap(at, (from, to), (elem, count))? {
            return Err(self.error(at.0, at.1, OVERLAP));
        }
        let values = self.read_run(at, from, (elem, count))?;
        self.write_run(at, to, elem, &values)
    }

    /// Faults unless pointer `ptr` may be used for no values of type `elem`:
    /// any aligned address may.
    fn check_empty(&self, at: (u32, NodeId), ptr: Value, elem: MTy) -> EResult<()> {
        let (file, node) = at;
        match ptr {
            Value::Ref(_) => Ok(()),
            Value::Mut(p) => {
                let place = self.pointee(file, node, p)?;
                self.check_aligned(at, place, elem)
            }
            Value::Address(address) => {
                let align = self
                    .layout(elem, 0)
                    .map_err(|e| self.layout_error(file, node, e, false))?
                    .align;
                match address.is_multiple_of(align) {
                    true => Ok(()),
                    false => Err(self.error(file, node, UNALIGNED)),
                }
            }
            _ => Err(self.error(file, node, NOT_IMPLEMENTED)),
        }
    }

    /// Whether the `count` values of type `elem` from `a` and from `b` on
    /// share storage.
    pub(super) fn overlap(
        &self,
        (file, node): (u32, NodeId),
        (a, b): (Value, Value),
        (elem, count): (MTy, u64),
    ) -> EResult<bool> {
        let size = self
            .layout(elem, 0)
            .map_err(|e| self.layout_error(file, node, e, false))?
            .size;
        if size == 0 {
            return Ok(false);
        }
        let near = |x: u64, y: u64, len: u64| x.abs_diff(y) < len;
        // A shared reference to a product has its place's own cells.
        let product = |ptr: Value| match self.load_plain(file, node, ptr) {
            Ok(Value::Tuple(first, _) | Value::Array(first, _) | Value::Adt(_, first)) => {
                Some(first)
            }
            _ => None,
        };
        if count == 1 && product(a).is_some_and(|first| product(b) == Some(first)) {
            return Ok(true);
        }
        if let (Value::Mut(p), Value::Mut(q)) = (a, b)
            && (p.at, p.serial) == (q.at, q.serial)
        {
            return Ok(near(p.offset, q.offset, size.saturating_mul(count)));
        }
        // Two pointers into one array may reach it through different slots.
        let first = self.first_cell((file, node), a, size)?;
        Ok(
            first.is_some_and(|x| match self.first_cell((file, node), b, size) {
                Ok(Some(y)) => near(x, y, count),
                _ => false,
            }),
        )
    }

    /// The arena cell where the elements of `size` bytes from pointer `ptr`
    /// on begin.
    fn first_cell(
        &self,
        (file, node): (u32, NodeId),
        ptr: Value,
        size: u64,
    ) -> EResult<Option<u64>> {
        let (value, offset) = match ptr {
            Value::Mut(p) => {
                let place = self.pointee(file, node, p)?;
                match (place.view, place.slot) {
                    (None, Slot::Arena(at)) => return Ok(Some(u64::from(at))),
                    (None, Slot::Local(_)) => return Ok(None),
                    (Some(_), slot) => (self.read(slot), place.offset),
                }
            }
            Value::Ref(at) => match self.slice_origin(at) {
                Some((origin, offset)) => (self.get(origin), offset),
                None => return Ok(Some(u64::from(at))),
            },
            _ => return Ok(None),
        };
        Ok(match value {
            Value::Array(first, _) => Some(u64::from(first) + offset / size),
            _ => None,
        })
    }

    /// `write_bytes::<elem>(ptr, byte, count)`.
    pub(super) fn fill_run(
        &self,
        at: (u32, NodeId),
        ptr: Value,
        (elem, count): (MTy, u64),
        byte: u8,
    ) -> EResult<()> {
        let (file, node) = at;
        let layout = |e| self.layout_error(file, node, e, false);
        let size = self.layout(elem, 0).map_err(layout)?.size;
        if count == 0 || size == 0 {
            return self.check_empty(at, ptr, elem);
        }
        let Value::Mut(p) = ptr else {
            return Err(self.error(file, node, NOT_IMPLEMENTED));
        };
        let place = self.pointee(file, node, p)?;
        if place.readonly {
            return Err(self.error(file, node, NOT_CONSTANT));
        }
        if let Some(storage) = place.view
            && self.cells(at, place, (elem, count), true)?.is_none()
        {
            self.check_aligned(at, place, elem)?;
            let needed = size
                .checked_mul(count)
                .ok_or_else(|| self.error(file, node, OUT_OF_BOUNDS))?;
            return self.edit_storage(at, place, storage, needed, |image| {
                image.fill(place.offset, needed, byte);
                Ok(())
            });
        }
        self.charge_cells(count, count)?;
        if size > super::constmem::MAX_IMAGE {
            return Err(self.error(file, node, NOT_CONSTANT));
        }
        let mut image = Image::new(size, self.cx.platform());
        image.fill(0, size, byte);
        let value = self.decode(elem, &image, 0, 0).map_err(layout)?;
        self.write_run(at, ptr, elem, &vec![value; count as usize])
    }

    /// `aggregate_raw_ptr::<*mut [T], *mut T, usize>(data, len)`, or of
    /// `*const [T]`, for `data` into the machine's storage: a part of the
    /// same array. An empty slice to store to is storage of its own.
    /// `None` for another slice.
    pub(super) fn aggregate_storage(
        &self,
        at: (u32, NodeId),
        dst: MTy,
        data: Value,
        len: Value,
    ) -> EResult<Option<Value>> {
        let types = &self.cx.out.types;
        let Some(m) = self.resolve(dst) else {
            return Ok(None);
        };
        let TyKind::Pointer { mutable, pointee } = types.kind(m.ty) else {
            return Ok(None);
        };
        let slice = MTy {
            ty: pointee,
            env: m.env,
        };
        let (Some(elem), Value::Int(len, _)) = (self.element_of(slice), len) else {
            return Ok(None);
        };
        match data {
            Value::Mut(p) if len > 0 => self.subslice(at, p, (elem, len as u64), mutable),
            Value::Mut(_) | Value::Ref(_) | Value::Address(1..) if mutable && len == 0 => {
                let empty = self.push(Value::Array(0, 0));
                Ok(Some(Value::Mut(
                    self.pointer_to(Place::plain(Slot::Arena(empty))),
                )))
            }
            _ => Ok(None),
        }
    }

    /// The slice of `count` elements of type `elem` from pointer `p` on,
    /// sharing their cells: a pointer to it when it is `mutable`, else a
    /// reference. `None` when the storage is not an array of them.
    fn subslice(
        &self,
        at: (u32, NodeId),
        p: Pointer,
        (elem, count): (MTy, u64),
        mutable: bool,
    ) -> EResult<Option<Value>> {
        let place = self.pointee(at.0, at.1, p)?;
        if place.readonly && mutable {
            return Ok(None);
        }
        let len = u32::try_from(count).map_err(|_| self.error(at.0, at.1, OUT_OF_BOUNDS))?;
        let first = match (
            self.cells(at, place, (elem, count), mutable)?,
            place.slot,
            place.view,
        ) {
            (Some(run), ..) if run.step == 1 => run.first,
            (Some(run), ..) => {
                let repeat = self.push(Value::Repeat(run.first, count));
                return Ok(Some(Value::Ref(repeat)));
            }
            // One value is a slice of one.
            (None, Slot::Arena(cell), None) if count == 1 => cell,
            _ => return Ok(None),
        };
        let slice = self.push(Value::Array(first, len));
        Ok(Some(match mutable {
            true => Value::Mut(self.pointer_to(Place::plain(Slot::Arena(slice)))),
            false => Value::Ref(slice),
        }))
    }

    /// `ptr_guaranteed_cmp(a, b)`: whether two addresses are equal, when
    /// evaluation knows: those of two numbers, and a pointer into storage
    /// against null.
    fn guaranteed_cmp(
        &self,
        (file, node): (u32, NodeId),
        (a, b): (Value, Value),
    ) -> EResult<Option<u8>> {
        let inside = match (a, b) {
            (Value::Address(a), Value::Address(b)) => return Ok(Some(u8::from(a == b))),
            (Value::Address(0), Value::Ref(at)) | (Value::Ref(at), Value::Address(0)) => {
                self.slice_ptr_in_bounds(at)
            }
            (Value::Address(0), Value::Mut(p)) | (Value::Mut(p), Value::Address(0)) => {
                let place = self.pointee(file, node, p)?;
                match place.view {
                    Some(storage) => {
                        self.storage_size(self.read(place.slot), storage)
                            .map_err(|e| self.layout_error(file, node, e, false))?
                            >= place.offset
                    }
                    None => true,
                }
            }
            _ => false,
        };
        Ok(inside.then_some(0))
    }

    /// The size or alignment (when not `size`) of the value of type
    /// `pointee` that pointer `ptr` addresses, a slice's or string's from
    /// its length.
    fn value_shape(
        &self,
        (file, node): (u32, NodeId),
        size: bool,
        pointee: MTy,
        ptr: Value,
    ) -> EResult<Value> {
        let layout = |e| self.layout_error(file, node, e, false);
        let slice = match self.resolve(pointee) {
            Some(m) if m.ty == ty::STR => Some(MTy::closed(ty::U8)),
            Some(m) if matches!(self.cx.out.types.kind(m.ty), TyKind::Slice(_)) => {
                self.element_of(m)
            }
            _ => None,
        };
        let Some(elem) = slice else {
            let lay = self.layout(pointee, 0).map_err(layout)?;
            return Ok(self.word_int(if size { lay.size } else { lay.align }));
        };
        let lay = self.layout(elem, 0).map_err(layout)?;
        if !size {
            return Ok(self.word_int(lay.align));
        }
        length(self.load_plain(file, node, ptr)?)
            .and_then(|len| len.checked_mul(lay.size))
            .map(|bytes| self.word_int(bytes))
            .ok_or_else(|| self.error(file, node, NOT_IMPLEMENTED))
    }

    fn word_int(&self, value: u64) -> Value {
        Value::Int(u128::from(value), IntTy::Usize)
    }

    /// The aggregate, by its record, that function `def` returns.
    fn result_adt(&self, def: u32) -> Option<u32> {
        let types = &self.cx.out.types;
        let TyKind::FnItem { sig, .. } = types.kind(self.cx.out.def_ty[def as usize]) else {
            return None;
        };
        let TyKind::Function { result, .. } = types.kind(sig) else {
            return None;
        };
        match types.kind(result) {
            TyKind::Adt { def, .. } => self.cx.out.records.of_def.get(&def).copied(),
            _ => None,
        }
    }

    /// The value of declared intrinsic `def` of type arguments `targs` on
    /// `values`, one of this module's; `None` for another.
    pub(super) fn pointer_intrinsic(
        &self,
        at: (u32, NodeId),
        def: u32,
        targs: &[MTy],
        values: &[Value],
    ) -> EResult<Option<Value>> {
        let (file, node) = at;
        let name = self.cx.k.name(self.cx.k.defs[def as usize].name);
        let platform = self.cx.platform();
        Ok(Some(match (name, targs, values) {
            (
                "copy" | "copy_nonoverlapping",
                &[elem],
                &[from, to, Value::Int(count, IntTy::Usize)],
            ) => {
                let count = (count & mask(IntTy::Usize, platform)) as u64;
                let disjoint = name == "copy_nonoverlapping";
                self.copy_run(at, (from, to), (elem, count), disjoint)?;
                Value::Unit
            }
            ("ptr_guaranteed_cmp", _, &[a, b]) => match self.guaranteed_cmp(at, (a, b))? {
                Some(known) => Value::Int(u128::from(known), IntTy::U8),
                None => return Ok(None),
            },
            ("size_of_val" | "align_of_val", &[pointee], &[ptr]) => {
                self.value_shape(at, name == "size_of_val", pointee, ptr)?
            }
            ("needs_drop", &[m], &[]) => Value::Bool(
                self.needs_drop(m, 0)
                    .map_err(|e| self.layout_error(file, node, e, false))?,
            ),
            // The optimizer's barrier has no part in an evaluation.
            ("black_box", &[_], &[value]) => value,
            // The tag behind the reference (`mem::discriminant`); a type
            // without variants has the discriminant zero.
            ("discriminant_value", &[_], &[ptr]) => match self.load_plain(file, node, ptr)? {
                Value::Variant(v) | Value::Adt(v, _)
                    if self.cx.out.records.adts
                        [self.cx.out.records.variants[v as usize].adt as usize]
                        .is_enum =>
                {
                    self.variant_discr(v)?
                }
                Value::Vacant => return Err(self.error(file, node, NOT_CONSTANT)),
                _ => Value::Int(0, IntTy::U8),
            },
            ("three_way_compare", &[_], &[a, b]) => {
                let order = match (a, b) {
                    (Value::Int(a, int), Value::Int(b, _)) if int.is_signed() => {
                        signed(a, int, platform).cmp(&signed(b, int, platform))
                    }
                    (Value::Int(a, int), Value::Int(b, _)) => {
                        (a & mask(int, platform)).cmp(&(b & mask(int, platform)))
                    }
                    (Value::Char(a), Value::Char(b)) => a.cmp(&b),
                    (Value::Bool(a), Value::Bool(b)) => a.cmp(&b),
                    _ => return Ok(None),
                };
                // `Less`, `Equal`, `Greater`.
                match self.result_adt(def) {
                    Some(adt) => {
                        let first = self.cx.out.records.adts[adt as usize].first;
                        Value::Variant(first + (order as i8 + 1) as u32)
                    }
                    None => return Ok(None),
                }
            }
            _ => return Ok(None),
        }))
    }
}
