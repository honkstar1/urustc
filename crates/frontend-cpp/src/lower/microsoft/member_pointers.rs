//! Member pointers in Microsoft's representation, told apart by their type:
//! i32 (data, null is -1), u32 (data of a polymorphic class, null is 0),
//! i64 (function, single inheritance) and objects told apart by size and
//! alignment: {code, i32 adjustment} (function, multiple inheritance), for
//! virtual inheritance {code, i32 adjustment, i32 vbtable offset} or
//! {i32 offset, i32 vbtable offset}, and for unknown inheritance
//! {i32 offset | code, [i32 adjustment,] i32 vbptr offset, i32 vbtable offset}.
//! A class of virtual inheritance keeps its offsets from the base that
//! introduced its vbptr, whose vbtable entry 0 leads back there.
use super::constant_lowering_cpp::IntegerItem;
use super::constant_values_h::ConstValue;
use super::entity_records_h::{ClassEntity, VariableEntity};
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::{FunctionLowering, FunctionLoweringScope, Place, RValue};
use super::function_records_h::FunctionEntity;
use super::global_lowering_cpp::IntegerConstant;
use super::ir_symbol_model_h::{IPK_NONE, SBM_WEAK};
use super::lowir_instruction_h::{SymbolId, Value};
use super::lowir_local_kinds_h::BlockKind;
use super::lowir_local_kinds_h::SlotKind;
use super::lowir_program_h::{DataItem, Global, SymbolKind};
use super::lowir_types_h::{
    BinaryOp, ComparePredicate, ConvertOp, DataItemKind, GlobalInit, Type, TypeKind,
};
use super::microsoft_mangling_cpp::special::MsSpecialName;
use super::program_lowering_h::{EntryVariant, LoweringError, UnitLowering};
use super::semantic_types_h::{Type as SemanticType, TypeKind as SemanticKind};
use super::symbol_lowering_cpp::SymbolFailure;
use super::target_model_h::is_msvc;
use super::vftables_cpp::owner_class;
use super::virtual_bases_cpp::{ms_vbptr, vbptr_introducer};
use super::vtable_records_h::{VirtualBaseCount, VirtualBaseView};
use crate::compat::{byte_string::ByteString, decimal, node::Must as _};

/// How a member pointer of an inheritance model is represented. This is the
/// only mapping between the representations and the IR types that carry them.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MemberPointerRepr {
    /// An offset: u32 in a polymorphic class, else i32.
    Data {
        polymorphic: bool,
    },
    VirtualData,
    UnknownData,
    Function,
    MultipleFunction,
    VirtualFunction,
    UnknownFunction,
}

impl MemberPointerRepr {
    /// `model` and `polymorphic` as `Analyzer::microsoft_member_model` gives
    /// them.
    pub fn new(function: bool, model: u32, polymorphic: bool) -> Self {
        match (function, model) {
            (true, 1) => Self::Function,
            (true, 2) => Self::MultipleFunction,
            (true, 3) => Self::VirtualFunction,
            (true, _) => Self::UnknownFunction,
            (false, 3) => Self::VirtualData,
            (false, 4) => Self::UnknownData,
            (false, _) => Self::Data { polymorphic },
        }
    }

    // No other value of this target has an object type of these sizes and
    // alignments, apart from those returned or passed in registers (as
    // `VirtualData` is).
    pub fn storage(self) -> Type {
        match self {
            Self::Data { polymorphic } => Type::scalar(if polymorphic {
                TypeKind::U32
            } else {
                TypeKind::I32
            }),
            Self::VirtualData => Type::object(8, 1),
            Self::UnknownData => Type::object(12, 2),
            Self::Function => Type::scalar(TypeKind::I64),
            Self::MultipleFunction => Type::object(16, 2),
            Self::VirtualFunction => Type::object(16, 1),
            Self::UnknownFunction => Type::object(24, 3),
        }
    }

    /// The representation that an object of the IR type `ty` holds, if any.
    pub fn of_object(ty: Type) -> Option<Self> {
        [
            Self::VirtualData,
            Self::UnknownData,
            Self::MultipleFunction,
            Self::VirtualFunction,
            Self::UnknownFunction,
        ]
        .into_iter()
        .find(|repr| ty == repr.storage())
    }
}

fn unsupported(message: &'static std::ffi::CStr) -> SymbolFailure {
    match LoweringError::new(0, message) {
        Ok(error) => error.into(),
        Err(error) => error.into(),
    }
}

/// The items of a null data member pointer that is an object: the offset (and
/// the vbptr offset), 0, then the vbtable offset, -1.
pub fn microsoft_null_data_items(ty: Type) -> [DataItem; 2] {
    let narrow = Type::scalar(TypeKind::I32);
    let leading = if ty == MemberPointerRepr::UnknownData.storage() {
        Type::scalar(TypeKind::I64)
    } else {
        narrow
    };
    [(leading, 0), (narrow, u64::from(u32::MAX))].map(|(r#type, bits)| DataItem {
        kind: DataItemKind::Scalar,
        r#type,
        constant: IntegerItem(bits),
        address: 0,
        amount: 0,
    })
}

// The places of a representation's fields behind the first.
struct Shape {
    function: bool,
    adjustment: Option<u64>,
    vbptr: Option<u64>,
    vbtable: Option<u64>,
}

fn shape(ty: Type) -> Shape {
    use MemberPointerRepr as Repr;
    let (function, adjustment, vbptr, vbtable) = match Repr::of_object(ty) {
        Some(Repr::MultipleFunction) => (true, Some(8), None, None),
        Some(Repr::VirtualFunction) => (true, Some(8), None, Some(12)),
        Some(Repr::VirtualData) => (false, None, None, Some(4)),
        Some(Repr::UnknownFunction) => (true, Some(8), Some(12), Some(16)),
        Some(Repr::UnknownData) => (false, None, Some(4), Some(8)),
        _ => (ty == Repr::Function.storage(), None, None, None),
    };
    Shape {
        function,
        adjustment,
        vbptr,
        vbtable,
    }
}

// What a pointer to a member function holds.
struct Target {
    symbol: SymbolId,
    adjustment: u64,
    // The byte offset in the vbtable of the virtual base with the function's
    // vfptr, or 0.
    vbtable: u64,
}

// The fields of a member pointer: the code or offset, then those its
// representation has.
struct Parts {
    first: RValue,
    adjustment: Option<RValue>,
    vbptr: Option<RValue>,
    vbtable: Option<RValue>,
}

/// The stored value of a null data member pointer of the IR type `ty`.
pub fn null_data_member_of(ty: Type) -> u64 {
    if ty == Type::scalar(TypeKind::U32) {
        0
    } else {
        u64::MAX
    }
}

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    pub fn microsoft_member_storage(
        &self,
        r#type: &'u SemanticType,
    ) -> Result<Type, SymbolFailure> {
        let function = r#type.element_type().must().kind == SemanticKind::Function;
        let (model, polymorphic) =
            crate::compat::cpp_try!(self.analyzer().microsoft_member_model(r#type));
        // Their constants still take the form of unknown inheritance.
        if !function && model == 3 {
            return Err(unsupported(
                c"a data member pointer of a class with virtual inheritance is not implemented for this target",
            ));
        }
        Ok(MemberPointerRepr::new(function, model, polymorphic).storage())
    }

    /// Whether `result` is a member pointer that a function returns in memory,
    /// by the address a hidden parameter gives: one of more than 8 bytes.
    #[inline]
    pub fn member_result_in_memory(&self, result: &'u SemanticType) -> Result<bool, SymbolFailure> {
        if !is_msvc(self.program_.target()) || result.is_reference() {
            return Ok(false);
        }
        self.large_member_pointer(result)
    }

    fn large_member_pointer(&self, result: &'u SemanticType) -> Result<bool, SymbolFailure> {
        let bare = result.unqualified_type();
        Ok(bare.kind == SemanticKind::MemberPointer
            && {
                let storage = crate::compat::cpp_try!(self.microsoft_member_storage(bare));
                if storage == MemberPointerRepr::VirtualData.storage() {
                    return Err(unsupported(
                        c"returning a data member pointer of a class with virtual inheritance for the Microsoft ABI",
                    ));
                }
                storage.is_object()
            })
    }

    // The initializer of a global that is a null data member pointer.
    pub fn null_data_member_global(&self, global: &mut Global) -> Result<(), SymbolFailure> {
        if !global.r#type.is_object() {
            global.init = GlobalInit::Constant;
            global.constant = IntegerConstant(null_data_member_of(global.r#type));
            return Ok(());
        }
        let items = microsoft_null_data_items(global.r#type);
        global.init = GlobalInit::Data;
        global.first_item = self.program_.data_items_len() as u32;
        global.item_count = items.len() as u32;
        crate::compat::cpp_try!(self.program_.insert_data_items(&items));
        Ok(())
    }

    // The data items of a member pointer constant; returns their count.
    pub fn microsoft_member_items(
        &self,
        value: &'u ConstValue,
        items: &mut [DataItem; 2],
        location: u32,
    ) -> Result<u32, SymbolFailure> {
        let ty = value.r#type().must();
        let storage = crate::compat::cpp_try!(self.storage_type(ty));
        let function = ty.element_type().must().kind == SemanticKind::Function;
        let word = Type::scalar(TypeKind::I64);
        let item = |r#type: Type, bits: u64| DataItem {
            kind: DataItemKind::Scalar,
            r#type,
            constant: IntegerItem(bits),
            address: 0,
            amount: 0,
        };
        let member = value.address_entity().as_entity();
        let mut adjustment = value.address_offset() as u64;
        let bias = self.ms_member_bias(ty)?;
        if !function && storage.is_object() {
            *items = microsoft_null_data_items(storage);
            if let Some(member) = member {
                let variable = member.cast::<VariableEntity>().get();
                let offset = crate::compat::cpp_try!(self.member_home_offset(variable, location));
                let offset = offset.wrapping_add(adjustment).wrapping_sub(bias);
                items[0].constant = IntegerItem(offset & u64::from(u32::MAX));
                items[1].constant = IntegerItem(0);
            }
            return Ok(2);
        }
        if !function {
            let bits = match member {
                Some(member) => {
                    let variable = member.cast::<VariableEntity>().get();
                    crate::compat::cpp_try!(self.member_home_offset(variable, location))
                        .wrapping_add(adjustment)
                }
                None => null_data_member_of(storage),
            };
            items[0] = item(storage, bits);
            return Ok(1);
        }
        items[0] = item(word, 0);
        items[1] = item(word, 0);
        if storage == MemberPointerRepr::VirtualFunction.storage() {
            // A null pointer's vbtable offset is -1.
            items[1] = item(word, u64::from(u32::MAX) << 32);
        }
        if storage == MemberPointerRepr::UnknownFunction.storage() {
            items[1].kind = DataItemKind::Zero;
            items[1].amount = 16;
        }
        if let Some(member) = member {
            let target = member.cast::<FunctionEntity>().get();
            let found = self.ms_member_target(ty, target, adjustment)?;
            let (symbol, vbtable) = (found.symbol, found.vbtable);
            adjustment = found.adjustment;
            items[0].kind = DataItemKind::Address;
            items[0].r#type = self.program_.pointer_type();
            items[0].address = symbol;
            if storage != MemberPointerRepr::UnknownFunction.storage() {
                // The i32 adjustment and, with virtual inheritance, the vbtable
                // offset.
                items[1] = item(word, adjustment & u64::from(u32::MAX) | vbtable << 32);
            } else if adjustment != 0 {
                return Err(crate::compat::cpp_try!(LoweringError::new(
                    0,
                    c"an adjusted constant member pointer of a class of unknown inheritance",
                ))
                .into());
            }
        }
        Ok(if storage.is_object() { 2 } else { 1 })
    }

    // The class of a member pointer type and its inheritance model.
    pub fn ms_member_class(
        &self,
        r#type: &'u SemanticType,
    ) -> Result<(Option<&'u ClassEntity>, u32), SymbolFailure> {
        let model = crate::compat::cpp_try!(self.analyzer().microsoft_member_model(r#type)).0;
        let cls = r#type
            .owner_type()
            .and_then(|owner| owner.unqualified_type().class_entity());
        Ok((cls, model))
    }

    // Where a class of virtual inheritance counts its members' offsets from.
    pub fn ms_member_bias(&self, r#type: &'u SemanticType) -> Result<u64, SymbolFailure> {
        let (cls, model) = self.ms_member_class(r#type)?;
        let Some(cls) = cls.filter(|_| model == 3) else {
            return Ok(0);
        };
        crate::compat::cpp_try!(self.size_of(cls.base.r#type.get().must(), 0));
        Ok(vbptr_introducer(cls).1)
    }

    // The code, adjustment and vbtable offset of a pointer of the type `r#type`
    // to `function`, whose class is `adjustment` bytes into the type's.
    fn ms_member_target(
        &self,
        r#type: &'u SemanticType,
        function: &'u FunctionEntity,
        adjustment: u64,
    ) -> Result<Target, SymbolFailure> {
        let storage = crate::compat::cpp_try!(self.storage_type(r#type));
        let mut found = Target {
            symbol: 0,
            adjustment,
            vbtable: 0,
        };
        if function.is_virtual.get() {
            let at = crate::compat::cpp_try!(self.vftable_location(function)).0;
            let owner = owner_class(function);
            if VirtualBaseCount(owner) != 0
                && let Some((base, offset)) = self.holding_virtual_base(owner, at)
            {
                let (cls, model) = self.ms_member_class(r#type)?;
                if model != 3 || adjustment != 0 {
                    return Err(unsupported(
                        c"this member pointer to a function of a virtual base's table for the Microsoft ABI",
                    ));
                }
                let Ok(slot) = self.vbtable_slot(cls.must(), base) else {
                    return Err(unsupported(c"a virtual base the class does not have"));
                };
                found.vbtable = slot;
                found.adjustment = at - offset;
            } else {
                found.adjustment = adjustment.wrapping_add(crate::compat::cpp_try!(
                    self.microsoft_vfptr_adjustment(function, storage)
                ));
            }
            found.symbol = crate::compat::cpp_try!(self.microsoft_vcall_thunk(function));
        } else {
            crate::compat::cpp_try!(self.demand(function, EntryVariant::Complete));
            found.symbol = crate::compat::cpp_try!(self.function_symbol(function));
        }
        if found.vbtable == 0 {
            found.adjustment = found.adjustment.wrapping_sub(self.ms_member_bias(r#type)?);
        }
        Ok(found)
    }

    // What a pointer to the virtual `function` adds to `this` so that its
    // thunk finds the vfptr there, in a representation of the type `ty`.
    fn microsoft_vfptr_adjustment(
        &self,
        function: &'u FunctionEntity,
        ty: Type,
    ) -> Result<u64, SymbolFailure> {
        let at = crate::compat::cpp_try!(self.vftable_location(function)).0;
        if at != 0 && !ty.is_object() {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                0,
                c"a member pointer of single inheritance to a function of another base",
            ))
            .into());
        }
        Ok(at)
    }

    // The function a pointer to a virtual member function points to: a jump
    // through the object's table. Nothing is copied, so every argument arrives.
    pub fn microsoft_vcall_thunk(
        &self,
        function: &'u FunctionEntity,
    ) -> Result<SymbolId, SymbolFailure> {
        let slot = crate::compat::cpp_try!(self.vftable_location(function)).1;
        let offset = u64::from(slot) * 8;
        let name = crate::compat::cpp_try!(self.ms_special_name(MsSpecialName::VirtualCallThunk {
            class: owner_class(function),
            offset,
        }));
        let symbol =
            crate::compat::cpp_try!(self.external_symbol(name.as_bytes(), name.as_bytes()));
        if self.program_.symbol(symbol as usize).kind == SymbolKind::Unresolved {
            let mut text =
                crate::compat::cpp_try!(ByteString::from_bytes(b"movq (%rcx), %rax\njmpq *"));
            crate::compat::cpp_try!(
                text.append(crate::compat::cpp_try!(decimal::unsigned(offset)).as_bytes())
            );
            crate::compat::cpp_try!(text.append(b"(%rax)\n"));
            crate::compat::cpp_try!(self.define_assembly_function(function, symbol, &text));
        }
        Ok(symbol)
    }

    fn define_assembly_function(
        &self,
        function: &'u FunctionEntity,
        symbol: SymbolId,
        text: &ByteString,
    ) -> Result<(), SymbolFailure> {
        let signature = crate::compat::cpp_try!(self.argument_signature(function));
        crate::compat::cpp_try!(self.program_.declare_function(
            symbol,
            SymbolKind::FunctionDefinition,
            signature,
        ));
        self.program_.set_symbol_binding(symbol as usize, SBM_WEAK);
        {
            let body = crate::compat::cpp_try!(FunctionLoweringScope::new(
                self,
                symbol,
                None,
                EntryVariant::Complete,
            ));
            crate::compat::cpp_try!(body.lowering().lower_assembly_body(text, 0, 0));
        }
        self.program_.with_program_mut(|program| {
            super::lowir_assembly_functions_cpp::retain_assembly_function(
                program,
                symbol,
                super::asm_model_h::FunctionUnwind::Initial,
            )
        })?;
        Ok(())
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    // A call of a function that returns a member pointer in memory gets a slot
    // for it as its first argument here: callers see an object value.
    #[inline]
    pub fn member_result_slot(
        &self,
        result: Type,
        base: usize,
    ) -> Result<Option<Place>, EmissionFailure> {
        if !is_msvc(self.program_.target())
            || matches!(
                MemberPointerRepr::of_object(result),
                None | Some(MemberPointerRepr::VirtualData)
            )
        {
            return Ok(None);
        }
        self.insert_member_result(result, base).map(Some)
    }

    fn insert_member_result(&self, result: Type, base: usize) -> Result<Place, EmissionFailure> {
        let mut place: Place = crate::compat::zeroed::zeroed();
        place.storage = Value::slot(crate::compat::cpp_try!(
            self.generated_slot(SlotKind::Retobj, result)
        ));
        let address = crate::compat::cpp_try!(self.address_of(&place));
        crate::compat::cpp_try!(self.arguments_.push(address));
        for at in (base + 1..self.arguments_.len()).rev() {
            self.arguments_.set_at(at, self.arguments_.at(at - 1));
        }
        self.arguments_.set_at(base, address);
        Ok(place)
    }

    fn microsoft_field(&self, base: Value, offset: u64) -> Result<Place, EmissionFailure> {
        let offset = crate::compat::cpp_try!(self.integer(Type::scalar(TypeKind::I64), offset));
        let mut place: Place = crate::compat::zeroed::zeroed();
        place.storage = crate::compat::cpp_try!(self.index(
            Type::scalar(TypeKind::I8),
            IPK_NONE.0,
            base,
            &offset
        ))
        .value;
        Ok(place)
    }

    fn microsoft_member_parts(&self, value: &RValue) -> Result<Parts, EmissionFailure> {
        let mut parts = Parts {
            first: *value,
            adjustment: None,
            vbptr: None,
            vbtable: None,
        };
        if !value.r#type.is_object() {
            return Ok(parts);
        }
        let shape = shape(value.r#type);
        let narrow = Type::scalar(TypeKind::I32);
        let first = if shape.function {
            Type::scalar(TypeKind::I64)
        } else {
            narrow
        };
        let mut object: Place = crate::compat::zeroed::zeroed();
        object.storage = Value::slot(crate::compat::cpp_try!(
            self.generated_slot(SlotKind::Bits, value.r#type)
        ));
        crate::compat::cpp_try!(self.store(value.r#type, value, &object));
        let copy = crate::compat::cpp_try!(self.address_of(&object));
        let place = crate::compat::cpp_try!(self.microsoft_field(copy, 0));
        parts.first = crate::compat::cpp_try!(self.load(first, &place));
        let load = |offset: Option<u64>| -> Result<Option<RValue>, EmissionFailure> {
            let Some(offset) = offset else {
                return Ok(None);
            };
            let place = crate::compat::cpp_try!(self.microsoft_field(copy, offset));
            Ok(Some(crate::compat::cpp_try!(self.load(narrow, &place))))
        };
        parts.adjustment = crate::compat::cpp_try!(load(shape.adjustment));
        parts.vbptr = crate::compat::cpp_try!(load(shape.vbptr));
        parts.vbtable = crate::compat::cpp_try!(load(shape.vbtable));
        Ok(parts)
    }

    // A member pointer of the type `ty` from its fields; an absent one is 0.
    fn microsoft_member_build(&self, ty: Type, parts: &Parts) -> Result<RValue, EmissionFailure> {
        if !ty.is_object() {
            return self.copy(ty, &parts.first);
        }
        let shape = shape(ty);
        let narrow = Type::scalar(TypeKind::I32);
        let mut object: Place = crate::compat::zeroed::zeroed();
        object.storage = Value::slot(crate::compat::cpp_try!(
            self.generated_slot(SlotKind::Bits, ty)
        ));
        let address = crate::compat::cpp_try!(self.address_of(&object));
        let fields = [
            (Some(0), Some(parts.first)),
            (shape.adjustment, parts.adjustment),
            (shape.vbptr, parts.vbptr),
            (shape.vbtable, parts.vbtable),
        ];
        for (offset, value) in fields {
            let Some(offset) = offset else {
                continue;
            };
            let value = match value {
                Some(value) => value,
                None => crate::compat::cpp_try!(self.integer(narrow, 0)),
            };
            let place = crate::compat::cpp_try!(self.microsoft_field(address, offset));
            crate::compat::cpp_try!(self.store(value.r#type, &value, &place));
        }
        self.load(ty, &object)
    }

    // 1 or 0 as i64: whether `value` is not null.
    pub fn microsoft_member_truth(&self, value: &RValue) -> Result<RValue, EmissionFailure> {
        let shape = shape(value.r#type);
        if shape.function {
            let parts = crate::compat::cpp_try!(self.microsoft_member_parts(value));
            let word = Type::scalar(TypeKind::I64);
            let null = crate::compat::cpp_try!(self.integer(word, 0));
            return self.compare(ComparePredicate::Ne, word, &parts.first, &null);
        }
        if !value.r#type.is_object() {
            let null = crate::compat::cpp_try!(
                self.integer(value.r#type, null_data_member_of(value.r#type))
            );
            return self.compare(ComparePredicate::Ne, value.r#type, value, &null);
        }
        // Null is {0, [0,] -1}.
        let narrow = Type::scalar(TypeKind::I32);
        let parts = crate::compat::cpp_try!(self.microsoft_member_parts(value));
        let zero = crate::compat::cpp_try!(self.integer(narrow, 0));
        let minus = crate::compat::cpp_try!(self.integer(narrow, u64::MAX));
        let mut offsets = parts.first;
        if let Some(vbptr) = parts.vbptr {
            offsets =
                crate::compat::cpp_try!(self.binary(BinaryOp::Or, narrow, &offsets, &vbptr, 0));
        }
        let moved =
            crate::compat::cpp_try!(self.compare(ComparePredicate::Ne, narrow, &offsets, &zero));
        let vbtable = parts.vbtable.must();
        let indexed =
            crate::compat::cpp_try!(self.compare(ComparePredicate::Ne, narrow, &vbtable, &minus));
        self.binary(
            BinaryOp::Or,
            Type::scalar(TypeKind::I64),
            &moved,
            &indexed,
            0,
        )
    }

    pub fn microsoft_member_equal(
        &self,
        left: &RValue,
        right: &RValue,
        equal: bool,
    ) -> Result<RValue, EmissionFailure> {
        let same = if equal {
            ComparePredicate::Eq
        } else {
            ComparePredicate::Ne
        };
        if !left.r#type.is_object() {
            return self.compare(same, left.r#type, left, right);
        }
        let word = Type::scalar(TypeKind::I64);
        let (all, any) = if equal {
            (BinaryOp::And, BinaryOp::Or)
        } else {
            (BinaryOp::Or, BinaryOp::And)
        };
        let function = shape(left.r#type).function;
        let a = crate::compat::cpp_try!(self.microsoft_member_parts(left));
        let b = crate::compat::cpp_try!(self.microsoft_member_parts(right));
        let first = crate::compat::cpp_try!(self.compare(same, a.first.r#type, &a.first, &b.first));
        let mut rest = None;
        for (l, r) in [
            (a.adjustment, b.adjustment),
            (a.vbptr, b.vbptr),
            (a.vbtable, b.vbtable),
        ] {
            if let (Some(l), Some(r)) = (l, r) {
                let field = crate::compat::cpp_try!(self.compare(same, l.r#type, &l, &r));
                rest = Some(match rest {
                    Some(rest) => {
                        crate::compat::cpp_try!(self.binary(all, word, &rest, &field, 0))
                    }
                    None => field,
                });
            }
        }
        let mut rest = rest.must();
        if function {
            // The other fields of a null pointer are ignored.
            let zero = crate::compat::cpp_try!(self.integer(word, 0));
            let null = crate::compat::cpp_try!(self.compare(same, word, &a.first, &zero));
            rest = crate::compat::cpp_try!(self.binary(any, word, &rest, &null, 0));
        }
        self.binary(all, word, &first, &rest, 0)
    }

    // `if_set` where `flag`, an i32 of 0 or 1, is 1, else `if_clear`.
    fn ms_choose(
        &self,
        flag: &RValue,
        if_set: &RValue,
        if_clear: &RValue,
    ) -> Result<RValue, EmissionFailure> {
        let narrow = Type::scalar(TypeKind::I32);
        let difference = self.binary(BinaryOp::Sub, narrow, if_set, if_clear, 0)?;
        let taken = self.binary(BinaryOp::Mul, narrow, flag, &difference, 0)?;
        self.binary(BinaryOp::Add, narrow, if_clear, &taken, 0)
    }

    fn ms_flag(
        &self,
        predicate: ComparePredicate,
        value: &RValue,
        with: u64,
    ) -> Result<RValue, EmissionFailure> {
        let with = self.integer(value.r#type, with)?;
        let truth = self.compare(predicate, value.r#type, value, &with)?;
        self.convert_op(ConvertOp::Trunc, Type::scalar(TypeKind::I32), &truth)
    }

    // A conversion from or to a member pointer of a class with virtual bases:
    // an offset is adjusted where the vbtable offset is 0, the vbtable offset
    // is renumbered for the destination's table, and each side counts from its
    // own base.
    fn ms_virtual_member_converted(
        &self,
        value: &RValue,
        from: &'u SemanticType,
        adjustment: u64,
        to: &'u SemanticType,
    ) -> Result<RValue, EmissionFailure> {
        let narrow = Type::scalar(TypeKind::I32);
        let (from_class, from_model) = self.lowering_.ms_member_class(from)?;
        let (to_class, to_model) = self.lowering_.ms_member_class(to)?;
        let ty = crate::compat::cpp_try!(self.lowering_.storage_type(to));
        let (from_class, to_class) = (from_class.must(), to_class.must());
        let function = shape(ty).function;
        let present = self.microsoft_member_truth(value)?;
        let present = self.convert_op(ConvertOp::Trunc, narrow, &present)?;
        let mut parts = self.microsoft_member_parts(value)?;
        let zero = self.integer(narrow, 0)?;
        let mut field = if function {
            match parts.adjustment {
                Some(field) => field,
                None => zero,
            }
        } else {
            self.copy(narrow, &parts.first)?
        };
        let table = match parts.vbtable {
            Some(table) => table,
            None => zero,
        };
        let fixed = self.ms_flag(ComparePredicate::Eq, &table, 0)?;
        let from_bias = self.integer(narrow, self.lowering_.ms_member_bias(from)?)?;
        let biased = self.ms_choose(&fixed, &from_bias, &zero)?;
        field = self.binary(BinaryOp::Add, narrow, &field, &biased, 0)?;
        let by = self.integer(narrow, adjustment)?;
        field = self.binary(BinaryOp::Add, narrow, &field, &by, 0)?;
        if from_model >= 3 {
            field = self.ms_choose(&fixed, &field, &zero)?;
        }
        let to_bias = self.integer(narrow, self.lowering_.ms_member_bias(to)?)?;
        let biased = self.ms_choose(&fixed, &to_bias, &zero)?;
        field = self.binary(BinaryOp::Sub, narrow, &field, &biased, 0)?;
        let mut moved = table;
        if from_model >= 3 && to_model >= 3 && !std::ptr::eq(from_class, to_class) {
            for base in VirtualBaseView(from_class) {
                let base = base.base_record().class();
                // A derived-to-base conversion may leave bases behind.
                let (Ok(old), Ok(new)) = (
                    self.lowering_.vbtable_slot(from_class, base),
                    self.lowering_.vbtable_slot(to_class, base),
                ) else {
                    continue;
                };
                if old != new {
                    let here = self.ms_flag(ComparePredicate::Eq, &table, old)?;
                    let by = self.integer(narrow, new.wrapping_sub(old))?;
                    let by = self.binary(BinaryOp::Mul, narrow, &here, &by, 0)?;
                    moved = self.binary(BinaryOp::Add, narrow, &moved, &by, 0)?;
                }
            }
        }
        let shape = shape(ty);
        if function {
            parts.adjustment = Some(self.ms_choose(&present, &field, &zero)?);
        } else {
            let null = if ty.is_object() {
                0
            } else {
                null_data_member_of(ty)
            };
            let null = self.integer(narrow, null)?;
            parts.first = self.ms_choose(&present, &field, &null)?;
        }
        parts.vbptr = None;
        if shape.vbptr.is_some() {
            let size = to_class.base.r#type.get().must();
            crate::compat::cpp_try!(self.lowering_.size_of(size, 0));
            if VirtualBaseCount(to_class) != 0 {
                let floating = self.ms_flag(ComparePredicate::Ne, &moved, 0)?;
                let at = self.integer(narrow, ms_vbptr(to_class))?;
                let there = self.ms_choose(&floating, &at, &zero)?;
                parts.vbptr = Some(self.ms_choose(&present, &there, &zero)?);
            }
        }
        let none = self.integer(narrow, u64::MAX)?;
        parts.vbtable = Some(self.ms_choose(&present, &moved, &none)?);
        self.microsoft_member_build(ty, &parts)
    }

    // Whether converting between the types needs more than an offset added.
    fn ms_converts_virtually(
        &self,
        from: &'u SemanticType,
        to: &'u SemanticType,
    ) -> Result<bool, EmissionFailure> {
        let (from_class, from_model) = self.lowering_.ms_member_class(from)?;
        let (to_class, to_model) = self.lowering_.ms_member_class(to)?;
        let (Some(from_class), Some(to_class)) = (from_class, to_class) else {
            return Ok(false);
        };
        if std::ptr::eq(from_class, to_class) {
            return Ok(false);
        }
        for (cls, model) in [(from_class, from_model), (to_class, to_model)] {
            if model == 3 {
                return Ok(true);
            }
            if model == 4 && cls.complete.get() {
                let size = cls.base.r#type.get().must();
                crate::compat::cpp_try!(self.lowering_.size_of(size, 0));
                if VirtualBaseCount(cls) != 0 {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    // `value`, of the type `from`, as a member pointer of the type `to`, moved
    // by `adjustment` bytes.
    pub fn microsoft_member_converted(
        &self,
        value: &RValue,
        from: &'u SemanticType,
        adjustment: u64,
        to: &'u SemanticType,
    ) -> Result<RValue, EmissionFailure> {
        if self.ms_converts_virtually(from, to)? {
            return self.ms_virtual_member_converted(value, from, adjustment, to);
        }
        let to = crate::compat::cpp_try!(self.lowering_.storage_type(to));
        if adjustment == 0 && value.r#type == to {
            return Ok(*value);
        }
        let narrow = Type::scalar(TypeKind::I32);
        let present = crate::compat::cpp_try!(self.microsoft_member_truth(value));
        let mut parts = crate::compat::cpp_try!(self.microsoft_member_parts(value));
        let small = crate::compat::cpp_try!(self.convert_op(ConvertOp::Trunc, narrow, &present));
        if shape(value.r#type).function {
            let old = match parts.adjustment {
                Some(old) => old,
                None => crate::compat::cpp_try!(self.integer(narrow, 0)),
            };
            let by = crate::compat::cpp_try!(self.integer(narrow, adjustment));
            let by = crate::compat::cpp_try!(self.binary(BinaryOp::Mul, narrow, &small, &by, 0));
            parts.adjustment = Some(crate::compat::cpp_try!(self.binary(
                BinaryOp::Add,
                narrow,
                &old,
                &by,
                0
            )));
            return self.microsoft_member_build(to, &parts);
        }
        let null = if to.is_object() {
            0
        } else {
            null_data_member_of(to)
        };
        let offset = crate::compat::cpp_try!(self.copy(narrow, &parts.first));
        let by = crate::compat::cpp_try!(self.integer(narrow, adjustment.wrapping_sub(null)));
        let moved = crate::compat::cpp_try!(self.binary(BinaryOp::Add, narrow, &offset, &by, 0));
        let moved = crate::compat::cpp_try!(self.binary(BinaryOp::Mul, narrow, &small, &moved, 0));
        let null = crate::compat::cpp_try!(self.integer(narrow, null));
        parts.first = crate::compat::cpp_try!(self.binary(BinaryOp::Add, narrow, &moved, &null, 0));
        if parts.vbtable.is_none() {
            let one = crate::compat::cpp_try!(self.integer(narrow, 1));
            parts.vbtable = Some(crate::compat::cpp_try!(self.binary(
                BinaryOp::Sub,
                narrow,
                &small,
                &one,
                0
            )));
        }
        self.microsoft_member_build(to, &parts)
    }

    // `&C::f` as a member pointer of the type `r#type`.
    pub fn microsoft_member_function(
        &self,
        function: &'u FunctionEntity,
        adjustment: u64,
        r#type: &'u SemanticType,
    ) -> Result<RValue, EmissionFailure> {
        let ty = crate::compat::cpp_try!(self.lowering_.storage_type(r#type));
        let found = self
            .lowering_
            .ms_member_target(r#type, function, adjustment)?;
        let (symbol, adjustment) = (found.symbol, found.adjustment);
        let address = RValue {
            value: crate::compat::cpp_try!(self.address_of_symbol(symbol)),
            r#type: self.program_.pointer_type(),
        };
        let word = Type::scalar(TypeKind::I64);
        let parts = Parts {
            first: crate::compat::cpp_try!(self.copy(word, &address)),
            adjustment: Some(crate::compat::cpp_try!(
                self.integer(Type::scalar(TypeKind::I32), adjustment)
            )),
            vbptr: None,
            vbtable: Some(crate::compat::cpp_try!(
                self.integer(Type::scalar(TypeKind::I32), found.vbtable)
            )),
        };
        self.microsoft_member_build(ty, &parts)
    }

    // `&C::m` of a data member at `offset`, as a member pointer of the type `ty`.
    pub fn microsoft_member_offset(
        &self,
        offset: u64,
        r#type: &'u SemanticType,
    ) -> Result<RValue, EmissionFailure> {
        let ty = crate::compat::cpp_try!(self.lowering_.storage_type(r#type));
        let offset = if ty == MemberPointerRepr::VirtualData.storage() {
            offset.wrapping_sub(self.lowering_.ms_member_bias(r#type)?) & u64::from(u32::MAX)
        } else {
            offset
        };
        if !ty.is_object() {
            return Ok(crate::compat::cpp_try!(self.integer(ty, offset)));
        }
        let parts = Parts {
            first: crate::compat::cpp_try!(self.integer(Type::scalar(TypeKind::I32), offset)),
            adjustment: None,
            vbptr: None,
            vbtable: None,
        };
        self.microsoft_member_build(ty, &parts)
    }

    pub fn microsoft_member_null(&self, ty: Type) -> Result<RValue, EmissionFailure> {
        if !ty.is_object() {
            let null = if ty == Type::scalar(TypeKind::I64) {
                0
            } else {
                null_data_member_of(ty)
            };
            return Ok(crate::compat::cpp_try!(self.integer(ty, null)));
        }
        let narrow = Type::scalar(TypeKind::I32);
        let first = if shape(ty).function {
            Type::scalar(TypeKind::I64)
        } else {
            narrow
        };
        let parts = Parts {
            first: crate::compat::cpp_try!(self.integer(first, 0)),
            adjustment: None,
            vbptr: None,
            vbtable: Some(crate::compat::cpp_try!(self.integer(narrow, u64::MAX))),
        };
        self.microsoft_member_build(ty, &parts)
    }

    // The address of a copy of the object `value`.
    pub fn microsoft_member_copy(&self, value: &RValue) -> Result<Value, EmissionFailure> {
        let mut copy: Place = crate::compat::zeroed::zeroed();
        copy.storage = Value::slot(crate::compat::cpp_try!(
            self.generated_slot(SlotKind::Arg, value.r#type)
        ));
        crate::compat::cpp_try!(self.store(value.r#type, value, &copy));
        Ok(crate::compat::cpp_try!(self.address_of(&copy)))
    }

    // The subobject of `object` that a pointer of virtual or unknown
    // inheritance is relative to, through the vbtable of the object's vbptr. A
    // pointer of unknown inheritance says where the vbptr is and gives no offset
    // where there is none; `cls`, of virtual inheritance, has it in a fixed place.
    fn microsoft_member_base(
        &self,
        object: Value,
        parts: &Parts,
        cls: Option<&'u ClassEntity>,
    ) -> Result<Value, EmissionFailure> {
        let Some(vbtable) = parts.vbtable else {
            return Ok(object);
        };
        let (vbptr, fixed) = match parts.vbptr {
            Some(vbptr) => (vbptr, false),
            None => {
                let cls = cls.must();
                crate::compat::cpp_try!(self.lowering_.size_of(cls.base.r#type.get().must(), 0));
                if VirtualBaseCount(cls) == 0 {
                    return Err(unsupported(
                        c"virtual inheritance without virtual bases for the Microsoft ABI",
                    )
                    .into());
                }
                let at = self.integer(Type::scalar(TypeKind::I32), ms_vbptr(cls))?;
                (at, true)
            }
        };
        let pointer = self.program_.pointer_type();
        let narrow = Type::scalar(TypeKind::I32);
        let word = Type::scalar(TypeKind::I64);
        let byte = Type::scalar(TypeKind::I8);
        let mut base: Place = crate::compat::zeroed::zeroed();
        base.storage = Value::slot(crate::compat::cpp_try!(
            self.generated_slot(SlotKind::MemberPointerCallee, pointer)
        ));
        let object_value = RValue {
            value: object,
            r#type: pointer,
        };
        crate::compat::cpp_try!(self.store(pointer, &object_value, &base));
        let end = if fixed {
            None
        } else {
            let zero = self.integer(narrow, 0)?;
            let indexed = self.compare(ComparePredicate::Ne, narrow, &vbtable, &zero)?;
            let through = self.new_block(BlockKind::MemberPointerVirtual)?;
            let end = self.new_block(BlockKind::MemberPointerEnd)?;
            self.branch(&indexed, through, end)?;
            self.place(through)?;
            Some(end)
        };
        let at = crate::compat::cpp_try!(self.convert_op(ConvertOp::SExt, word, &vbptr));
        let holder = crate::compat::cpp_try!(self.index(byte, IPK_NONE.0, object, &at));
        let mut slot: Place = crate::compat::zeroed::zeroed();
        slot.storage = holder.value;
        let table = crate::compat::cpp_try!(self.load(pointer, &slot)).value;
        let index = crate::compat::cpp_try!(self.convert_op(ConvertOp::SExt, word, &vbtable));
        let mut entry: Place = crate::compat::zeroed::zeroed();
        entry.storage = crate::compat::cpp_try!(self.index(byte, IPK_NONE.0, table, &index)).value;
        let offset = crate::compat::cpp_try!(self.load(narrow, &entry));
        let offset = crate::compat::cpp_try!(self.convert_op(ConvertOp::SExt, word, &offset));
        let moved = crate::compat::cpp_try!(self.index(byte, IPK_NONE.0, holder.value, &offset));
        let moved = RValue {
            value: moved.value,
            r#type: pointer,
        };
        self.store(pointer, &moved, &base)?;
        if let Some(end) = end {
            self.jump(end)?;
            self.place(end)?;
        }
        Ok(crate::compat::cpp_try!(self.load(pointer, &base)).value)
    }

    // The address of the member that the data member pointer `value`, of
    // several fields, selects in `object`, of the class `cls`.
    pub fn microsoft_member_address(
        &self,
        object: Value,
        value: &RValue,
        cls: Option<&'u ClassEntity>,
    ) -> Result<Value, EmissionFailure> {
        let parts = crate::compat::cpp_try!(self.microsoft_member_parts(value));
        let base = self.microsoft_member_base(object, &parts, cls)?;
        let offset = crate::compat::cpp_try!(self.convert_op(
            ConvertOp::SExt,
            Type::scalar(TypeKind::I64),
            &parts.first
        ));
        Ok(crate::compat::cpp_try!(self.index(
            Type::scalar(TypeKind::I8),
            IPK_NONE.0,
            base,
            &offset
        ))
        .value)
    }

    // The code to call through `value`; moves the object argument.
    pub fn microsoft_member_callee(
        &self,
        value: &RValue,
        object_argument: usize,
        cls: Option<&'u ClassEntity>,
    ) -> Result<Value, EmissionFailure> {
        let parts = crate::compat::cpp_try!(self.microsoft_member_parts(value));
        if let Some(adjustment) = parts.adjustment {
            let object = self.arguments_.at(object_argument);
            let object = self.microsoft_member_base(object, &parts, cls)?;
            let adjustment = crate::compat::cpp_try!(self.convert_op(
                ConvertOp::SExt,
                Type::scalar(TypeKind::I64),
                &adjustment
            ));
            let moved = crate::compat::cpp_try!(self.index(
                Type::scalar(TypeKind::I8),
                IPK_NONE.0,
                object,
                &adjustment
            ));
            self.arguments_.set_at(object_argument, moved.value);
        }
        Ok(crate::compat::cpp_try!(self.copy(self.program_.pointer_type(), &parts.first)).value)
    }
}
