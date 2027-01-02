//! Microsoft's record layout and member pointer representations, for the
//! MSVC target (as Clang's MicrosoftRecordLayoutBuilder computes them).
use super::super::analyzer_h::{Analyzer, AnalyzerFailure};
use super::super::declaration_records_h::EmptyWalk;
use super::super::entity_records_h::{
    BaseClass, ClassEntity, DataMember, kLayoutEmptyBases, kLayoutEndsEmpty, kLayoutLeadsEmpty,
    kLayoutModelMask, kLayoutModelShift, kLayoutTrivialAbi, kLayoutVfptr, kPackMask,
    kVtordispShift,
};
use super::super::function_records_h::{CopyKind, FunctionEntity};
use super::super::semantic_graph_h::BindingKind;
use super::super::semantic_types_h::{Access, Type, TypeKind};
use super::super::small_list_h::SmallList;
use super::super::token_kind_h::TokenKind;
use super::super::vtable_records_h::{VirtualBaseCount, VirtualBaseView};
use super::{ElementClass, MemberVariable, RoundUp};
use crate::compat::node::Must as _;
use crate::compat::vector;
use std::ptr;

const kPointer: u64 = 8;

struct Record {
    size: u64,
    alignment: u64,
    // The alignment `__declspec(align)` asks for, which packing keeps.
    required: u64,
    // `#pragma pack`'s limit, 0 for none.
    max_field: u64,
    empty_bases: bool,
    leads_empty: bool,
    ends_empty: bool,
}

impl Record {
    fn capped(&self, alignment: u64) -> u64 {
        if self.max_field != 0 {
            alignment.min(self.max_field)
        } else {
            alignment
        }
    }

    // The alignment a base subobject is placed at.
    fn base_alignment(&mut self, base: &ClassEntity) -> u64 {
        let capped = self.capped(base.alignment.get());
        let required = RequiredAlignment(base);
        self.alignment = self.alignment.max(capped);
        self.required = self.required.max(required);
        self.ends_empty = base.ms_layout_flags.get() & kLayoutEndsEmpty != 0;
        capped.max(required)
    }

    fn rounding(&self) -> u64 {
        self.capped(self.alignment).max(self.required)
    }
}

// A potentially-overlapping member that takes no room of its own.
fn IsEmptyOverlap(data: &DataMember, cls: &ClassEntity) -> bool {
    data.overlapping.get() && cls.empty.get() && cls.nvsize.get() == 0
}

fn RequiredAlignment(cls: &ClassEntity) -> u64 {
    1u64 << cls.ms_required_log2.get()
}

fn LeadsEmpty(cls: &ClassEntity) -> bool {
    cls.ms_layout_flags.get() & kLayoutLeadsEmpty != 0
}

impl<'a> Analyzer<'a> {
    pub(super) fn microsoft_layout(
        &self,
        entity: &'a ClassEntity,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let pack = u64::from(entity.pack.get() & kPackMask);
        let flags = entity.ms_layout_flags.get();
        let mut record = Record {
            size: 0,
            alignment: 1,
            required: 1,
            max_field: if entity.packed.get() {
                1
            } else if pack <= kPointer {
                pack
            } else {
                0
            },
            empty_bases: flags & kLayoutEmptyBases != 0,
            leads_empty: false,
            ends_empty: false,
        };
        let has_vbptr = VirtualBaseCount(entity) != 0;
        let (vbptr_site, shared_vbptr, primary) =
            crate::compat::cpp_try!(self.microsoft_bases(entity, &mut record, location));
        let own_vfptr = !primary && entity.polymorphic.get() && self.introduces_virtual(entity);
        crate::compat::cpp_try!(self.microsoft_fields(entity, &mut record, location));
        let own_vbptr = has_vbptr && !shared_vbptr;
        let mut vbptr = 0;
        if own_vbptr {
            // The vbptr goes behind the last non-virtual base; what follows
            // moves by a multiple of the alignment.
            let start = RoundUp(vbptr_site, record.capped(kPointer)).wrapping_add(kPointer);
            let shift = RoundUp(
                start.wrapping_sub(vbptr_site),
                record.required.max(record.alignment),
            );
            vbptr = start - kPointer;
            record.size = record.size.wrapping_add(shift);
            self.shift_members(entity, shift, vbptr_site);
        }
        if own_vfptr {
            let shift = RoundUp(kPointer, record.required.max(record.alignment));
            record.size = record.size.wrapping_add(shift);
            vbptr += shift;
            self.shift_members(entity, shift, 0);
        }
        if own_vfptr || own_vbptr {
            record.alignment = record.alignment.max(record.capped(kPointer));
        }
        record.size = RoundUp(record.size, record.capped(record.alignment));
        let nvsize = record.size;
        let nvalign = record.alignment;
        record.required = record
            .required
            .max(u64::from(entity.alignment_request.get()).max(1));
        if has_vbptr {
            crate::compat::cpp_try!(self.microsoft_virtual_bases(entity, &mut record, location));
        }
        let request = u64::from(entity.alignment_request.get());
        if request != 0 && request < record.alignment && !entity.alignment_request_gnu.get() {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(
                    c"a class alignment-specifier weaker than its natural alignment",
                ),
            ));
        }
        record.alignment = record.alignment.max(record.required);
        record.size = RoundUp(record.size, record.rounding());
        if record.size == 0 {
            if !(record.empty_bases && entity.empty.get()) {
                record.leads_empty = true;
                record.ends_empty = true;
            }
            let minimum = if self.c_source_.get() { 4 } else { 1 };
            record.size = if record.required >= minimum {
                record.alignment
            } else {
                minimum
            };
        }
        crate::compat::cpp_try!(Self::check_class_size(self, record.size, location));
        let mut flags = flags & !(kLayoutLeadsEmpty | kLayoutEndsEmpty | kLayoutVfptr);
        if record.leads_empty {
            flags |= kLayoutLeadsEmpty;
        }
        if record.ends_empty {
            flags |= kLayoutEndsEmpty;
        }
        if own_vfptr || primary {
            flags |= kLayoutVfptr;
        }
        entity.ms_layout_flags.set(flags);
        entity
            .ms_required_log2
            .set(record.required.trailing_zeros() as u8);
        entity.size.set(record.size);
        entity.alignment.set(record.alignment);
        entity.nvsize.set(nvsize);
        if has_vbptr {
            let virtuals = entity.virtuals.get().must();
            virtuals.nvalign.set(nvalign as u32);
            if shared_vbptr {
                vbptr = SharedVbptr(entity);
            }
            virtuals.ms_vbptr.set(vbptr as u32);
        }
        Ok(())
    }

    // The non-virtual bases, those with a vfptr to extend first. Returns the
    // place an own vbptr takes, whether a base brings one, and whether there
    // is a primary base.
    fn microsoft_bases(
        &self,
        entity: &'a ClassEntity,
        record: &mut Record,
        location: u32,
    ) -> Result<(u64, bool, bool), AnalyzerFailure> {
        let mut primary = false;
        let mut shared_vbptr = false;
        let mut previous_ends_empty = false;
        let mut site = 0;
        let mut base = entity.bases.get();
        while let Some(edge) = base {
            base = edge.next.get();
            if edge.is_virtual.get() {
                continue;
            }
            let cls = edge.class();
            shared_vbptr = shared_vbptr || VirtualBaseCount(cls) != 0;
            if cls.ms_layout_flags.get() & kLayoutVfptr != 0 {
                if !primary {
                    primary = true;
                    record.leads_empty = LeadsEmpty(cls);
                }
                crate::compat::cpp_try!(self.microsoft_base(
                    edge,
                    record,
                    &mut previous_ends_empty,
                    location
                ));
            }
        }
        let mut check_leading = !primary;
        let mut base = entity.bases.get();
        while let Some(edge) = base {
            base = edge.next.get();
            if edge.is_virtual.get() {
                continue;
            }
            let cls = edge.class();
            if cls.ms_layout_flags.get() & kLayoutVfptr == 0 {
                if check_leading {
                    check_leading = false;
                    record.leads_empty = LeadsEmpty(cls);
                }
                crate::compat::cpp_try!(self.microsoft_base(
                    edge,
                    record,
                    &mut previous_ends_empty,
                    location
                ));
            }
            site = edge.offset.get().wrapping_add(cls.nvsize.get());
        }
        Ok((site, shared_vbptr, primary))
    }

    fn microsoft_base(
        &self,
        edge: &'a BaseClass,
        record: &mut Record,
        previous_ends_empty: &mut bool,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let cls = edge.class();
        // Two zero-sized subobjects do not share an address.
        if *previous_ends_empty && LeadsEmpty(cls) && !record.empty_bases {
            record.size = record.size.wrapping_add(1);
        }
        let alignment = record.base_alignment(cls);
        *previous_ends_empty = record.ends_empty;
        if record.empty_bases && cls.empty.get() && cls.nvsize.get() == 0 {
            edge.offset.set(0);
        } else {
            record.size = RoundUp(record.size, alignment);
            edge.offset.set(record.size);
            record.size = record.size.wrapping_add(cls.nvsize.get());
        }
        Self::check_class_size(self, record.size, location)
    }

    // A virtual function that overrides nothing needs a slot of its own.
    fn introduces_virtual(&self, entity: &'a ClassEntity) -> bool {
        let mut binding = entity.scope.get().and_then(|scope| scope.bindings.get());
        while let Some(b) = binding {
            binding = b.next.get();
            if b.kind == BindingKind::Function
                && b.entity.get().must().owner.ptr() == entity.scope.ptr()
                && let Some(function) = b.entity.get_as::<FunctionEntity>()
                && function.is_virtual.get()
                && function.overridden.is_null()
                && !function.overrides_other_base.get()
                && !(function.destructor.get() && function.implicit.get())
            {
                return true;
            }
        }
        false
    }

    fn microsoft_fields(
        &self,
        entity: &'a ClassEntity,
        record: &mut Record,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let is_union = entity.key.get() == TokenKind::KW_UNION;
        // The unit the last member, a bit-field, left open: its size and the
        // bits that remain.
        let mut unit: Option<(u64, u64)> = None;
        // The end of the empty members that overlap others.
        let mut extent = 0;
        let overlaps = ContainsEmptyOverlap(entity);
        if overlaps {
            crate::compat::cpp_try!(self.reset_empty_subobjects(u64::MAX));
            self.layout_claims_.set(false);
        }
        let mut member = entity.members.get();
        while let Some(data) = member {
            member = data.next.get();
            let member_type = MemberVariable(data).r#type.get().must();
            let mut size = 0;
            let mut natural = 1;
            crate::compat::cpp_try!(self.member_size(
                member_type,
                &mut size,
                &mut natural,
                location
            ));
            crate::compat::cpp_try!(Self::check_class_size(self, size | record.size, location));
            let mut count = 0;
            let element = ElementClass(member_type, &mut count);
            let requested = data
                .variable
                .get_as::<super::super::entity_records_h::VariableEntity>()
                .map_or(0, |var| u64::from(var.alignment_request.get()));
            let mut required = requested.max(self.declared_member_alignment(data, 0));
            let bit_field = data.bit_field.get();
            let mut alignment = natural;
            if bit_field {
                alignment = alignment.max(required);
            } else {
                if let Some(element) = element {
                    record.ends_empty = element.ms_layout_flags.get() & kLayoutEndsEmpty != 0;
                    required = required.max(RequiredAlignment(element));
                    // A class with an alignment of its own keeps all of it
                    // as a member, packed or not.
                    if element.alignment_request.get() != 0 {
                        required = required.max(element.alignment.get());
                    }
                }
                record.required = record.required.max(required.max(1));
            }
            alignment = record.capped(alignment);
            if data.packed.get() {
                alignment = 1;
            }
            alignment = alignment.max(required).max(1);
            if self.c_source_.get() {
                data.c_alignment.set(alignment as u32);
            }
            if bit_field {
                record.size = record.size.max(extent);
                self.microsoft_bit_field(data, record, &mut unit, (size, alignment), is_union);
                continue;
            }
            unit = None;
            record.alignment = record.alignment.max(alignment);
            let offset = if is_union {
                record.size = record.size.max(size);
                0
            } else if overlaps && let Some(cls) = element.filter(|cls| IsEmptyOverlap(data, cls)) {
                let offset =
                    crate::compat::cpp_try!(self.microsoft_overlapping(cls, alignment, location));
                extent = extent.max(offset.wrapping_add(size));
                offset
            } else {
                let mut offset = RoundUp(record.size, alignment);
                if overlaps {
                    while crate::compat::cpp_try!(self.member_conflict(
                        member_type,
                        offset,
                        location
                    )) {
                        offset = offset.wrapping_add(alignment);
                    }
                    crate::compat::cpp_try!(self.record_member(
                        member_type,
                        offset,
                        offset.wrapping_add(size),
                        location,
                    ));
                }
                record.size = offset.wrapping_add(size);
                offset
            };
            data.offset.set(offset.wrapping_mul(8));
            if is_union {
                data.unit_offset.set(0);
                data.unit_bytes.set(size as u8);
            }
        }
        record.size = record.size.max(extent);
        Ok(())
    }

    // An empty [[msvc::no_unique_address]] member takes the first place from
    // 0 where no member holds a subobject of its class.
    fn microsoft_overlapping(
        &self,
        cls: &'a ClassEntity,
        alignment: u64,
        location: u32,
    ) -> Result<u64, AnalyzerFailure> {
        let mut offset = 0;
        while crate::compat::cpp_try!(self.empty_subobjects(
            cls,
            offset,
            EmptyWalk::Conflict,
            location,
            true,
        )) {
            offset = offset.wrapping_add(alignment);
        }
        crate::compat::cpp_try!(self.empty_subobjects(
            cls,
            offset,
            EmptyWalk::Record,
            location,
            true,
        ));
        Ok(offset)
    }

    // Adjacent bit-fields share a unit only when their declared types have
    // the same size.
    fn microsoft_bit_field(
        &self,
        data: &'a DataMember,
        record: &mut Record,
        unit: &mut Option<(u64, u64)>,
        (size, alignment): (u64, u64),
        is_union: bool,
    ) {
        let width = data.width.get().min(size.wrapping_mul(8));
        data.unit_split.set(0);
        data.unit_shared.set(false);
        data.unit_bytes.set(size as u8);
        let bit;
        if width != 0
            && !is_union
            && let Some((open, remaining)) = *unit
            && open == size
            && width <= remaining
        {
            bit = record.size.wrapping_mul(8).wrapping_sub(remaining);
            *unit = Some((open, remaining - width));
        } else if width == 0 && unit.is_none() {
            bit = if is_union {
                0
            } else {
                record.size.wrapping_mul(8)
            };
        } else {
            let offset = if is_union {
                record.size = record.size.max(size);
                0
            } else {
                let offset = RoundUp(record.size, alignment);
                record.size = offset.wrapping_add(if width == 0 { 0 } else { size });
                record.alignment = record.alignment.max(alignment);
                offset
            };
            bit = offset.wrapping_mul(8);
            *unit = (width != 0).then(|| (size, size.wrapping_mul(8) - width));
        }
        data.offset.set(bit);
        let unit = (bit / 8).checked_div(size).unwrap_or(0);
        data.unit_offset.set(unit * size);
    }

    // Moves every member, and the non-virtual bases at or behind `site`.
    fn shift_members(&self, entity: &'a ClassEntity, shift: u64, site: u64) {
        let mut member = entity.members.get();
        while let Some(data) = member {
            member = data.next.get();
            data.offset
                .set(data.offset.get().wrapping_add(shift.wrapping_mul(8)));
            if data.bit_field.get() {
                data.unit_offset
                    .set(data.unit_offset.get().wrapping_add(shift));
            }
        }
        let mut base = entity.bases.get();
        while let Some(edge) = base {
            base = edge.next.get();
            if !edge.is_virtual.get() && edge.offset.get() >= site {
                edge.offset.set(edge.offset.get().wrapping_add(shift));
            }
        }
    }

    fn microsoft_virtual_bases(
        &self,
        entity: &'a ClassEntity,
        record: &mut Record,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        for vb in VirtualBaseView(entity) {
            let cls = vb.base_record().class();
            record.required = record.required.max(RequiredAlignment(cls));
        }
        let vtordisp = record.capped(4).max(record.required);
        self.microsoft_vtordisps(entity);
        let order = crate::compat::cpp_try!(self.microsoft_virtual_base_order(entity));
        let mut previous_ends_empty = false;
        for base in order {
            let cls = base.class();
            if (previous_ends_empty && LeadsEmpty(cls) && !record.empty_bases)
                || base.vtordisp.get()
            {
                record.size = RoundUp(record.size, vtordisp).wrapping_add(4);
                record.alignment = record.alignment.max(vtordisp);
            }
            let alignment = record.base_alignment(cls);
            previous_ends_empty = record.ends_empty;
            if record.empty_bases && cls.empty.get() && cls.nvsize.get() == 0 {
                base.offset.set(0);
            } else {
                let offset = RoundUp(record.size, alignment);
                base.offset.set(offset);
                record.size = offset.wrapping_add(cls.nvsize.get());
            }
            crate::compat::cpp_try!(Self::check_class_size(self, record.size, location));
        }
        Ok(())
    }

    // The virtual bases as Microsoft orders them: depth first, a base after
    // its own virtual bases.
    fn microsoft_virtual_base_order(
        &self,
        entity: &'a ClassEntity,
    ) -> Result<Vec<&'a BaseClass>, AnalyzerFailure> {
        let records = VirtualBaseView(entity);
        let mut order: Vec<&'a BaseClass> = Vec::new();
        let mut visited: Vec<*const ClassEntity> = Vec::new();
        let mut stack: Vec<(Option<&'a BaseClass>, Option<&'a BaseClass>)> = Vec::new();
        crate::compat::cpp_try!(vector::push(&mut stack, (None, entity.bases.get())));
        while let Some(frame) = stack.last_mut() {
            let emit;
            if let Some(edge) = frame.1 {
                frame.1 = edge.next.get();
                let cls = edge.class();
                if VirtualBaseCount(cls) != 0 && !visited.contains(&ptr::from_ref(cls)) {
                    crate::compat::cpp_try!(vector::push(&mut visited, ptr::from_ref(cls)));
                    crate::compat::cpp_try!(vector::push(
                        &mut stack,
                        (Some(edge), cls.bases.get())
                    ));
                    continue;
                }
                emit = Some(edge);
            } else {
                emit = frame.0;
                stack.pop();
            }
            let Some(edge) = emit.filter(|edge| edge.is_virtual.get()) else {
                continue;
            };
            let cls = edge.class();
            if order.iter().any(|base| ptr::eq(base.class(), cls)) {
                continue;
            }
            if let Some(vb) = records
                .iter()
                .find(|vb| ptr::eq(vb.base_record().class(), cls))
            {
                crate::compat::cpp_try!(vector::push(&mut order, vb.base_record()));
            }
        }
        Ok(order)
    }

    // A virtual base has a vtordisp if it has one in a base, or if a class
    // with a constructor or destructor overrides one of its functions.
    fn microsoft_vtordisps(&self, entity: &'a ClassEntity) {
        let mode = (entity.pack.get() >> kVtordispShift)
            .checked_sub(1)
            .unwrap_or(1);
        // Mode 2: every virtual base with a vfptr.
        if mode == 2 {
            for vb in VirtualBaseView(entity) {
                let record = vb.base_record();
                let flags = record.class().ms_layout_flags.get();
                record.vtordisp.set(flags & kLayoutVfptr != 0);
            }
            return;
        }
        let constructed = entity.user_declared_constructor.get()
            || entity
                .destructor
                .get()
                .is_some_and(|destructor| !destructor.implicit.get());
        for vb in VirtualBaseView(entity) {
            let record = vb.base_record();
            let cls = record.class();
            let mut needed = false;
            let mut base = entity.bases.get();
            while let Some(edge) = base
                && !needed
            {
                base = edge.next.get();
                needed = VirtualBaseView(edge.class()).iter().any(|inherited| {
                    let inherited = inherited.base_record();
                    inherited.vtordisp.get() && ptr::eq(inherited.class(), cls)
                });
            }
            record
                .vtordisp
                .set(needed || (mode != 0 && constructed && self.overrides_in(entity, cls)));
        }
    }

    // Whether a function of `entity` overrides one that `base` or a
    // non-virtual base of it introduces.
    fn overrides_in(&self, entity: &'a ClassEntity, base: &'a ClassEntity) -> bool {
        let mut binding = entity.scope.get().and_then(|scope| scope.bindings.get());
        while let Some(b) = binding {
            binding = b.next.get();
            if b.kind == BindingKind::Function
                && b.entity.get().must().owner.ptr() == entity.scope.ptr()
                && let Some(function) = b.entity.get_as::<FunctionEntity>()
                && function.is_virtual.get()
                && !function.destructor.get()
                && !function.pure.get()
                && (!function.overridden.is_null() || function.overrides_other_base.get())
                && self.introduced_in(base, function)
            {
                return true;
            }
        }
        false
    }

    fn introduced_in(&self, base: &'a ClassEntity, function: &FunctionEntity) -> bool {
        if !base.polymorphic.get() {
            return false;
        }
        if let Some(found) = self.declared_overrider(base, function) {
            let found = found.as_ref();
            if found.overridden.is_null() && !found.overrides_other_base.get() {
                return true;
            }
        }
        let mut next = base.bases.get();
        while let Some(edge) = next {
            next = edge.next.get();
            if !edge.is_virtual.get() && self.introduced_in(edge.class(), function) {
                return true;
            }
        }
        false
    }

    /// Whether 64-bit Windows may return an object of `entity` in a register:
    /// a C++14-style aggregate with a trivial destructor and copy assignment
    /// (Clang's isTrivialForMSVC).
    pub(crate) fn trivial_for_msvc(
        &self,
        entity: &'a ClassEntity,
    ) -> Result<bool, AnalyzerFailure> {
        if !entity.bases.is_null()
            || entity.dynamic.get()
            || entity.polymorphic.get()
            || entity
                .destructor
                .get()
                .is_some_and(|destructor| !destructor.trivial.get())
        {
            return Ok(false);
        }
        let mut member = entity.members.get();
        while let Some(data) = member {
            member = data.next.get();
            if data.access.get() != Access::Public {
                return Ok(false);
            }
        }
        let mut assignments = SmallList::<&'a FunctionEntity, 8>::new();
        crate::compat::cpp_try!(self.copy_members(entity, true, &mut assignments));
        for &function in assignments.as_slice() {
            if function.copy_kind.get() == CopyKind::CopyAssignment
                && !function.deleted.get()
                && !function.trivial.get()
            {
                return Ok(false);
            }
        }
        let constructors = entity
            .scope
            .get()
            .and_then(|scope| self.names_.find(scope, self.constructor_key_.get().must()));
        let mut next = constructors
            .and_then(|entry| entry.functions)
            .map(|f| f.as_ref());
        while let Some(node) = next {
            next = node.next.get();
            if let Some(function) = node.binding.get().must().entity.get_as::<FunctionEntity>()
                && !function.implicit.get()
                && !function.defaulted.get()
                && !function.deleted.get()
            {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Whether 64-bit Windows passes an object of `entity`, if it is of a
    /// register's size, in a register: its copy constructor is trivial, or
    /// trivial for calls as its destructor then must be.
    pub(crate) fn passed_by_value(&self, entity: &'a ClassEntity) -> Result<bool, AnalyzerFailure> {
        Ok(self.trivial_copy_constructor(entity)? || self.trivial_for_calls(entity)?)
    }

    /// Whether the copy constructor and the destructor count as trivial when
    /// the object is an argument: they are, or clang's `trivial_abi` says so
    /// for the class, or for all they call when they are not user-provided.
    fn trivial_for_calls(&self, entity: &'a ClassEntity) -> Result<bool, AnalyzerFailure> {
        let stated = entity.ms_layout_flags.get() & kLayoutTrivialAbi != 0;
        if entity.polymorphic.get() || HasVirtualBase(entity) {
            return Ok(false);
        }
        let written = |function: &FunctionEntity| {
            !function.trivial.get() && !function.implicit.get() && !function.defaulted.get()
        };
        if let Some(destructor) = entity.destructor.get()
            && (destructor.deleted.get() || (!stated && written(destructor)))
        {
            return Ok(false);
        }
        let mut constructors = SmallList::<&'a FunctionEntity, 8>::new();
        crate::compat::cpp_try!(self.copy_members(entity, false, &mut constructors));
        if !constructors.as_slice().iter().any(|f| {
            f.copy_kind.get() == CopyKind::CopyConstructor
                && !f.deleted.get()
                && (stated || !written(f))
        }) {
            return Ok(false);
        }
        // clang drops the attribute from a class that holds an object which
        // has to stay in memory.
        let part = |part: &'a ClassEntity| -> Result<bool, AnalyzerFailure> {
            Ok(self.trivial_for_calls(part)?
                || (stated && part.size.get() <= 8 && self.trivial_copy_constructor(part)?))
        };
        let mut next = entity.bases.get();
        while let Some(base) = next {
            next = base.next.get();
            if !part(base.class())? {
                return Ok(false);
            }
        }
        let mut next = entity.members.get();
        while let Some(member) = next {
            next = member.next.get();
            let mut ty = member.variable.get().must().r#type.get().must();
            while ty.kind == TypeKind::Array {
                ty = ty.element_type().must();
            }
            if let Some(class) = ty.unqualified_type().class_entity()
                && !part(class)?
            {
                return Ok(false);
            }
        }
        Ok(true)
    }

    // The inheritance model of the member pointer type `r#type` (1 single, 2
    // multiple, 3 virtual, 4 unknown) and whether its class is polymorphic.
    pub fn microsoft_member_model(&self, r#type: &'a Type) -> Result<(u32, bool), AnalyzerFailure> {
        let (mut size, mut alignment) = (0, 0);
        self.microsoft_member_pointer(r#type, &mut size, &mut alignment)?;
        let cls = r#type
            .owner_type()
            .and_then(|owner| owner.unqualified_type().class_entity());
        Ok(cls.map_or((4, false), |cls| {
            let model = (cls.ms_layout_flags.get() >> kLayoutModelShift) & kLayoutModelMask;
            (u32::from(model), cls.polymorphic.get())
        }))
    }

    // The sizes of Microsoft's member pointers follow the class's inheritance
    // model, fixed at the first use.
    pub(super) fn microsoft_member_pointer(
        &self,
        r#type: &'a Type,
        size: &mut u64,
        alignment: &mut u64,
    ) -> Result<(), AnalyzerFailure> {
        const kSingle: u8 = 1;
        const kMultiple: u8 = 2;
        const kVirtual: u8 = 3;
        const kUnspecified: u8 = 4;
        let function = r#type
            .element_type()
            .is_some_and(|element| element.kind == TypeKind::Function);
        let cls = r#type
            .owner_type()
            .and_then(|owner| owner.unqualified_type().class_entity());
        let mut model = kUnspecified;
        if let Some(cls) = cls {
            model = (cls.ms_layout_flags.get() >> kLayoutModelShift) & kLayoutModelMask;
            if model == 0 {
                // A class being defined has its bases; an incomplete one not.
                let defined = crate::compat::cpp_try!(self.require_complete(Some(cls)))
                    || !cls.scope.is_null();
                model = if !defined {
                    kUnspecified
                } else if VirtualBaseCount(cls) != 0 || HasVirtualBase(cls) {
                    kVirtual
                } else if MultipleInheritance(cls) {
                    kMultiple
                } else {
                    kSingle
                };
                cls.ms_layout_flags
                    .set(cls.ms_layout_flags.get() | (model << kLayoutModelShift));
            }
        }
        (*size, *alignment) = if function {
            let words = match model {
                kSingle => 1,
                kUnspecified => 3,
                _ => 2,
            };
            (words * kPointer, kPointer)
        } else {
            let ints = match model {
                kVirtual => 2,
                kUnspecified => 3,
                _ => 1,
            };
            (ints * 4, 4)
        };
        Ok(())
    }
}

// The vbptr of the first non-virtual base that has one.
fn SharedVbptr(cls: &ClassEntity) -> u64 {
    let mut base = cls.bases.get();
    while let Some(edge) = base {
        base = edge.next.get();
        if !edge.is_virtual.get() && VirtualBaseCount(edge.class()) != 0 {
            let vbptr = edge.class().virtuals.get().must().ms_vbptr.get();
            return edge.offset.get() + u64::from(vbptr);
        }
    }
    0
}

fn ContainsEmptyOverlap(entity: &ClassEntity) -> bool {
    let mut member = entity.members.get();
    while let Some(data) = member {
        member = data.next.get();
        let mut count = 0;
        if ElementClass(MemberVariable(data).r#type.get().must(), &mut count)
            .is_some_and(|cls| IsEmptyOverlap(data, cls))
        {
            return true;
        }
    }
    false
}

// A class being defined has no list of its virtual bases yet.
fn HasVirtualBase(cls: &ClassEntity) -> bool {
    let mut base = cls.bases.get();
    while let Some(edge) = base {
        base = edge.next.get();
        if edge.is_virtual.get() || VirtualBaseCount(edge.class()) != 0 {
            return true;
        }
    }
    false
}

// More than one base somewhere on the first-base chain, or a polymorphic class
// whose base is not.
fn MultipleInheritance(mut cls: &ClassEntity) -> bool {
    while let Some(first) = cls.bases.get() {
        if first.next.get().is_some() || (cls.polymorphic.get() && !first.class().polymorphic.get())
        {
            return true;
        }
        cls = first.class();
    }
    false
}
