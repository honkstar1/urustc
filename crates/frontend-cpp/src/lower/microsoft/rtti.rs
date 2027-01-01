//! Microsoft's run-time type information: type descriptors (`??_R0`), the
//! descriptors of a class hierarchy (`??_R1` to `??_R3`), the complete object
//! locator before each vftable (`??_R4`), and the calls into the runtime.

use super::entity_records_h::ClassEntity;
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::FunctionLowering;
use super::function_lowering_h::{Place, RValue};
use super::ir_symbol_model_h::*;
use super::lowir_instruction_h::{SymbolId, Value, kNoId};
use super::lowir_local_kinds_h::{BlockKind, SlotKind};
use super::lowir_program_h::{DataItem, Parameter, Signature, SymbolKind, SymbolMetadata};
use super::lowir_types_h::{
    BinaryOp, ComparePredicate, ConvertOp, DataItemKind, Type as IrType, TypeKind as IrKind,
};
use super::microsoft_mangling_cpp::special::MsSpecialName;
use super::program_lowering_h::{Locality, LoweringError, UnitLowering};
use super::semantic_types_h::{Access, Type};
use super::symbol_lowering_cpp::SymbolFailure;
use super::virtual_bases_cpp::ms_vbptr;
use super::vtable_lowering_cpp::{AddressItem, ScalarItem};
use super::vtable_records_h::{VirtualBaseCount, VirtualBaseView};
use crate::compat::{byte_string::ByteString, node::Must as _};
use std::ffi::CStr;
use std::ptr;

// Of a base class descriptor.
const NOT_VISIBLE: u32 = 1;
const AMBIGUOUS: u32 = 2;
const NOT_PUBLIC: u32 = 4;
const NOT_PUBLIC_ON_PATH: u32 = 8;
const VIRTUAL_BASE: u32 = 16;
const HAS_HIERARCHY: u32 = 64;
// Of a class hierarchy descriptor.
const MULTIPLE_INHERITANCE: u32 = 1;
const VIRTUAL_INHERITANCE: u32 = 2;
const AMBIGUOUS_BASES: u32 = 4;

/// One subobject of a hierarchy, in preorder.
struct BaseNode<'u> {
    cls: &'u ClassEntity,
    /// In the virtual base around it, or in the hierarchy's class.
    offset: u64,
    /// The innermost virtual base around it.
    vbase: Option<&'u ClassEntity>,
    flags: u32,
    /// The subobjects below this one.
    contained: u32,
}

/// Marks the classes that `cls` has more than one subobject of. Returns the
/// attributes of the hierarchy.
fn ms_mark_ambiguous(cls: &ClassEntity, nodes: &mut [BaseNode<'_>]) -> u32 {
    let mut virtuals = std::collections::HashSet::new();
    let mut unique = std::collections::HashSet::new();
    let mut ambiguous = std::collections::HashSet::new();
    let mut at = 0;
    while at < nodes.len() {
        let node = &nodes[at];
        let class = ptr::from_ref(node.cls);
        // A virtual base that was already seen is the same subobject.
        if node.flags & VIRTUAL_BASE != 0 && !virtuals.insert(class) {
            at += node.contained as usize + 1;
            continue;
        }
        if !unique.insert(class) {
            ambiguous.insert(class);
        }
        at += 1;
    }
    let mut attributes = 0;
    for node in nodes {
        if ambiguous.contains(&ptr::from_ref(node.cls)) {
            node.flags |= AMBIGUOUS;
            attributes |= AMBIGUOUS_BASES;
        }
        if node
            .cls
            .bases
            .get()
            .is_some_and(|edge| edge.next.get().is_some())
        {
            attributes |= MULTIPLE_INHERITANCE;
        }
    }
    if attributes & MULTIPLE_INHERITANCE != 0 && VirtualBaseCount(cls) != 0 {
        attributes |= VIRTUAL_INHERITANCE;
    }
    attributes
}

fn refused(message: &'static CStr) -> SymbolFailure {
    match LoweringError::new(0, message) {
        Ok(error) => error.into(),
        Err(error) => error.into(),
    }
}

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    /// The symbol of the object `name`, and whether it is still to be defined.
    pub(super) fn ms_rtti_symbol(
        &self,
        name: &ByteString,
        internal: bool,
    ) -> Result<(SymbolId, bool), SymbolFailure> {
        if let Some(&known) = self.ms_unit_.ms_rtti_.borrow().get(name.as_bytes()) {
            return Ok((known, false));
        }
        let spelling = format!("__ms_rtti${}", self.ms_unit_.ms_rtti_.borrow().len());
        let spelling = ByteString::from_bytes(spelling.as_bytes())?;
        let symbol = self.generated_symbol(name, &spelling, internal)?;
        self.ms_unit_
            .ms_rtti_
            .borrow_mut()
            .insert(name.as_bytes().to_vec(), symbol);
        let fresh = self.program_.symbol(symbol as usize).kind == SymbolKind::Unresolved;
        Ok((symbol, fresh))
    }

    pub(super) fn ms_rtti_data(
        &self,
        symbol: SymbolId,
        items: &[DataItem],
        internal: bool,
    ) -> Result<(), SymbolFailure> {
        let first = self.program_.data_items_len() as u32;
        for item in items {
            self.data_item(item)?;
        }
        let mut metadata = SymbolMetadata::default();
        metadata.facts.binding = if internal { SBM_INTERNAL } else { SBM_WEAK };
        self.define_data(symbol, first, metadata)?;
        Ok(())
    }

    pub(super) fn image_relative(&self, symbol: SymbolId) -> DataItem {
        let mut item = AddressItem(&self.program_, symbol, 0);
        item.kind = DataItemKind::ImageRelative;
        item.r#type = IrType::scalar(IrKind::I32);
        item
    }

    fn ms_class_is_internal(&self, cls: &'u ClassEntity) -> Result<bool, SymbolFailure> {
        Ok(self.entity_locality(&cls.base)? != Locality::External)
    }

    /// `??_R0` of `ty`: what `typeid` names and what the other records and the
    /// exception tables point to. Its name is `.` and the type's encoding.
    pub fn ms_type_descriptor(&self, ty: &'u Type) -> Result<SymbolId, SymbolFailure> {
        let ty = ty.canonical_type().unqualified_type();
        let code = self.ms_type_code(ty)?;
        let internal = self.type_locality(ty, false)? != Locality::External;
        self.ms_descriptor_of(&code, internal)
    }

    /// `??_R0` of the type that `code` encodes.
    pub(super) fn ms_descriptor_of(
        &self,
        code: &ByteString,
        internal: bool,
    ) -> Result<SymbolId, SymbolFailure> {
        let object = ByteString::concat(b"??_R0", code.as_bytes())?;
        let object = ByteString::concat(object.as_bytes(), b"@8")?;
        let (symbol, fresh) = self.ms_rtti_symbol(&object, internal)?;
        if !fresh {
            return Ok(symbol);
        }
        let table = self.external_symbol(b"??_7type_info@@6B@", b"__ms_type_info_vftable")?;
        self.declare_runtime_rtti(table)?;
        let mut items = vec![
            AddressItem(&self.program_, table, 0),
            ScalarItem(IrKind::I64, 0),
        ];
        for &byte in b".".iter().chain(code.as_bytes()).chain(b"\0") {
            items.push(ScalarItem(IrKind::I8, u64::from(byte)));
        }
        self.ms_rtti_data(symbol, &items, internal)?;
        // The runtime keeps the undecorated name in the spare pointer.
        self.program_
            .set_symbol_storage(symbol as usize, GSM_DEFAULT);
        Ok(symbol)
    }

    fn ms_walk_hierarchy(
        &self,
        cls: &'u ClassEntity,
        offset: u64,
        vbase: Option<&'u ClassEntity>,
        flags: u32,
        nodes: &mut Vec<BaseNode<'u>>,
    ) -> Result<(), SymbolFailure> {
        const LIMIT: usize = 4096;
        if nodes.len() == LIMIT {
            return Err(refused(
                c"run-time type information of that large a hierarchy for the Microsoft ABI",
            ));
        }
        let at = nodes.len();
        nodes.push(BaseNode {
            cls,
            offset,
            vbase,
            flags,
            contained: 0,
        });
        self.size_of(cls.base.r#type.get().must(), 0)?;
        let mut next = cls.bases.get();
        while let Some(edge) = next {
            next = edge.next.get();
            // A virtual base starts anew: its access does not depend on the path.
            let (at_base, vbase, mut below) = if edge.is_virtual.get() {
                (0, Some(edge.class()), HAS_HIERARCHY | VIRTUAL_BASE)
            } else {
                let below = HAS_HIERARCHY | (flags & (NOT_VISIBLE | NOT_PUBLIC_ON_PATH));
                (offset + edge.offset.get(), vbase, below)
            };
            if edge.access.get() != Access::Public {
                below |= NOT_VISIBLE | NOT_PUBLIC | NOT_PUBLIC_ON_PATH;
            }
            self.ms_walk_hierarchy(edge.class(), at_base, vbase, below, nodes)?;
        }
        nodes[at].contained = (nodes.len() - at - 1) as u32;
        Ok(())
    }

    /// `??_R3`, with its array of bases `??_R2` and their `??_R1`.
    fn ms_class_hierarchy(&self, cls: &'u ClassEntity) -> Result<SymbolId, SymbolFailure> {
        let internal = self.ms_class_is_internal(cls)?;
        let name = self.ms_special_name(MsSpecialName::ClassHierarchy(cls))?;
        let (symbol, fresh) = self.ms_rtti_symbol(&name, internal)?;
        if !fresh {
            return Ok(symbol);
        }
        let mut nodes = Vec::new();
        self.ms_walk_hierarchy(cls, 0, None, HAS_HIERARCHY, &mut nodes)?;
        let attributes = ms_mark_ambiguous(cls, &mut nodes);
        let array_name = self.ms_special_name(MsSpecialName::BaseClassArray(cls))?;
        let (array, array_fresh) = self.ms_rtti_symbol(&array_name, internal)?;
        let items = [
            ScalarItem(IrKind::I32, 0),
            ScalarItem(IrKind::I32, attributes.into()),
            ScalarItem(IrKind::I32, nodes.len() as u64),
            self.image_relative(array),
        ];
        // The class's own descriptor points back here, so this comes first.
        self.ms_rtti_data(symbol, &items, internal)?;
        let mut entries = Vec::with_capacity(nodes.len() + 1);
        for node in &nodes {
            let descriptor = self.ms_base_descriptor(cls, node)?;
            entries.push(self.image_relative(descriptor));
        }
        entries.push(ScalarItem(IrKind::I32, 0));
        if array_fresh {
            self.ms_rtti_data(array, &entries, internal)?;
        }
        Ok(symbol)
    }

    fn ms_base_descriptor(
        &self,
        top: &'u ClassEntity,
        node: &BaseNode<'u>,
    ) -> Result<SymbolId, SymbolFailure> {
        // Where the hierarchy's vbptr is and which vbtable entry to add.
        let (vbptr, slot) = match node.vbase {
            Some(vbase) => {
                let Ok(slot) = self.vbtable_slot(top, vbase) else {
                    return Err(refused(c"a virtual base the class does not have"));
                };
                (ms_vbptr(top) as u32, slot as u32)
            }
            None => (u32::MAX, 0),
        };
        let internal = self.ms_class_is_internal(node.cls)?;
        let name = self.ms_special_name(MsSpecialName::BaseClass {
            class: node.cls,
            offset: node.offset,
            vbptr: vbptr as i32,
            slot,
            flags: node.flags,
        })?;
        let (symbol, fresh) = self.ms_rtti_symbol(&name, internal)?;
        if !fresh {
            return Ok(symbol);
        }
        let ty = self.ms_type_descriptor(node.cls.base.r#type.get().must())?;
        let hierarchy = self.ms_class_hierarchy(node.cls)?;
        let items = [
            self.image_relative(ty),
            ScalarItem(IrKind::I32, node.contained.into()),
            ScalarItem(IrKind::I32, node.offset),
            ScalarItem(IrKind::I32, vbptr.into()),
            ScalarItem(IrKind::I32, slot.into()),
            ScalarItem(IrKind::I32, node.flags.into()),
            self.image_relative(hierarchy),
        ];
        self.ms_rtti_data(symbol, &items, internal)?;
        Ok(symbol)
    }

    /// The pointer to `??_R4` that precedes the vftable of `cls` for the
    /// vfptr at `offset`, `displaced` past the vtordisp of its virtual base
    /// (0 without one).
    pub fn ms_locator_item(
        &self,
        cls: &'u ClassEntity,
        offset: u64,
        displaced: u64,
        path: &[&'u ClassEntity],
    ) -> Result<DataItem, SymbolFailure> {
        let internal = self.ms_class_is_internal(cls)?;
        let name = self.ms_special_name(MsSpecialName::Locator { class: cls, path })?;
        let (symbol, fresh) = self.ms_rtti_symbol(&name, internal)?;
        if fresh {
            let ty = self.ms_type_descriptor(cls.base.r#type.get().must())?;
            let hierarchy = self.ms_class_hierarchy(cls)?;
            let items = [
                // The signature of a record of image-relative addresses.
                ScalarItem(IrKind::I32, 1),
                ScalarItem(IrKind::I32, offset),
                ScalarItem(IrKind::I32, displaced),
                self.image_relative(ty),
                self.image_relative(hierarchy),
                self.image_relative(symbol),
            ];
            self.ms_rtti_data(symbol, &items, internal)?;
        }
        let mut item = AddressItem(&self.program_, symbol, 0);
        item.kind = DataItemKind::Prefix;
        Ok(item)
    }

    /// A function of Microsoft's runtime. `parameters` spells each as `p`, a
    /// pointer, or `i`, an `int`.
    pub(super) fn ms_runtime(
        &self,
        name: &[u8],
        parameters: &[u8],
    ) -> Result<SymbolId, SymbolFailure> {
        if let Some(&known) = self.ms_unit_.ms_rtti_.borrow().get(name) {
            return Ok(known);
        }
        let symbol = self.external_symbol(name, name)?;
        self.ms_unit_
            .ms_rtti_
            .borrow_mut()
            .insert(name.to_vec(), symbol);
        if self.program_.symbol(symbol as usize).kind != SymbolKind::Unresolved {
            return Ok(symbol);
        }
        let mut signature = Signature {
            first_parameter: self.program_.parameters_len() as u32,
            parameter_count: parameters.len() as u32,
            result: self.program_.pointer_type(),
            boundary: self.program_.c_boundary(),
        };
        for (index, &kind) in parameters.iter().enumerate() {
            let parameter = Parameter {
                name: self.argument_name(index as u32)?,
                r#type: if kind == b'i' {
                    IrType::scalar(IrKind::I32)
                } else {
                    self.program_.pointer_type()
                },
                metadata: Default::default(),
            };
            self.program_.push_parameter(parameter)?;
        }
        signature.parameter_count = parameters.len() as u32;
        let id = self.program_.add_signature(&signature)?;
        self.program_
            .declare_function(symbol, SymbolKind::FunctionDeclaration, id)?;
        self.program_.set_symbol_linkage(symbol as usize, LLM_C);
        self.program_
            .set_symbol_binding(symbol as usize, SBM_STRONG);
        let object = self.intern_bytes(name)?;
        self.program_.set_symbol_object(symbol as usize, object);
        Ok(symbol)
    }
}

impl<'u> FunctionLowering<'_, '_, 'u> {
    fn ms_runtime_call(
        &self,
        name: &[u8],
        parameters: &[u8],
        arguments: &[Value],
    ) -> Result<Value, EmissionFailure> {
        // Without RTTI the vftables have no locator for the runtime to read.
        if !self.lowering_.rtti() {
            return Err(refused(
                c"dynamic_cast and typeid of a polymorphic object require RTTI (-frtti)",
            )
            .into());
        }
        let runtime = self.lowering_.ms_runtime(name, parameters)?;
        Ok(Value::temp(self.builder_.call(
            self.program_.pointer_type(),
            Value::symbol(runtime),
            arguments,
            kNoId,
            0,
            0,
        )?))
    }

    /// The subobject of `object`, of class `cls`, that has a vfptr for the
    /// runtime to read, and how far it is from `object`. A class without one of
    /// its own takes that of its first polymorphic virtual base.
    fn ms_rtti_object(
        &self,
        object: Value,
        cls: &'u ClassEntity,
        nullable: bool,
    ) -> Result<(Value, Value), EmissionFailure> {
        let int = IrType::scalar(IrKind::I32);
        let leading = |cls: &'u ClassEntity| {
            let tables = self.lowering_.vftables(cls)?;
            let leads = tables
                .iter()
                .any(|table| table.vbase.is_none() && table.offset == 0);
            Ok::<_, SymbolFailure>(leads)
        };
        let mut found = None;
        if VirtualBaseCount(cls) != 0 && !leading(cls)? {
            for base in VirtualBaseView(cls) {
                let base = base.base_record().class();
                if base.dynamic.get() && leading(base)? {
                    found = Some(base);
                    break;
                }
            }
        }
        let Some(vbase) = found else {
            return Ok((object, self.integer(int, 0)?.value));
        };
        let pointer = self.program_.pointer_type();
        let slot = crate::compat::cpp_try!(self.lowering_.vbtable_slot(cls, vbase));
        let mut adjusted: Place = crate::compat::zeroed::zeroed();
        adjusted.storage = Value::slot(self.generated_slot(SlotKind::DynCast, pointer)?);
        let mut moved: Place = crate::compat::zeroed::zeroed();
        moved.storage = Value::slot(self.generated_slot(SlotKind::DynCast, int)?);
        let end = if nullable {
            let value = RValue {
                value: object,
                r#type: pointer,
            };
            let null = self.integer(pointer, 0)?;
            self.store(pointer, &null, &adjusted)?;
            let zero = self.integer(int, 0)?;
            self.store(int, &zero, &moved)?;
            let scan = self.new_block(BlockKind::DynCastScan)?;
            let end = self.new_block(BlockKind::DynCastEnd)?;
            let test = self.compare(ComparePredicate::Eq, pointer, &value, &null)?;
            self.branch(&test, end, scan)?;
            self.place(scan)?;
            Some(end)
        } else {
            None
        };
        let vbptr = ms_vbptr(cls);
        let mut holder: Place = crate::compat::zeroed::zeroed();
        holder.storage = self.offset_pointer(object, vbptr)?;
        let mut entry: Place = crate::compat::zeroed::zeroed();
        entry.storage = self.offset_pointer(self.load(pointer, &holder)?.value, slot)?;
        let entry = self.load(int, &entry)?;
        let before = self.integer(int, vbptr)?;
        let delta = self.binary(BinaryOp::Add, int, &entry, &before, 0)?;
        let wide = self.convert_op(ConvertOp::SExt, IrType::scalar(IrKind::I64), &delta)?;
        let address = self.index(IrType::scalar(IrKind::I8), 0, object, &wide)?;
        let address = RValue {
            value: address.value,
            r#type: pointer,
        };
        self.store(pointer, &address, &adjusted)?;
        self.store(int, &delta, &moved)?;
        if let Some(end) = end {
            self.jump(end)?;
            self.place(end)?;
        }
        Ok((
            self.load(pointer, &adjusted)?.value,
            self.load(int, &moved)?.value,
        ))
    }

    /// The `type_info` of the object of class `cls` at `object`. The runtime
    /// throws `std::bad_typeid` for a null pointer.
    pub fn ms_dynamic_typeid(
        &self,
        object: Value,
        cls: &'u ClassEntity,
        through_pointer: bool,
    ) -> Result<Value, EmissionFailure> {
        let (object, _) = self.ms_rtti_object(object, cls, through_pointer)?;
        self.ms_runtime_call(b"__RTtypeid", b"p", &[object])
    }

    /// `dynamic_cast` to a class, which gives null for a null pointer and
    /// throws `std::bad_cast` where a reference has no such object.
    pub fn ms_dynamic_cast(
        &self,
        from: &'u ClassEntity,
        to: &'u ClassEntity,
        object: Value,
        reference: bool,
    ) -> Result<Value, EmissionFailure> {
        let (object, delta) = self.ms_rtti_object(object, from, !reference)?;
        let int = IrType::scalar(IrKind::I32);
        let from = self
            .lowering_
            .ms_type_descriptor(from.base.r#type.get().must())?;
        let to = self
            .lowering_
            .ms_type_descriptor(to.base.r#type.get().must())?;
        let arguments = [
            object,
            // Where the vfptr is from the start of the source's subobject.
            delta,
            self.address_of_symbol(from)?,
            self.address_of_symbol(to)?,
            self.integer(int, u64::from(reference))?.value,
        ];
        self.ms_runtime_call(b"__RTDynamicCast", b"pippi", &arguments)
    }

    /// `dynamic_cast<void *>`: the most derived object.
    pub fn ms_cast_to_void(
        &self,
        object: Value,
        cls: &'u ClassEntity,
    ) -> Result<Value, EmissionFailure> {
        let (object, _) = self.ms_rtti_object(object, cls, true)?;
        self.ms_runtime_call(b"__RTCastToVoid", b"p", &[object])
    }
}
