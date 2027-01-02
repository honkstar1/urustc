//! Template arguments that are values, as clang writes them.

use super::types::{Qualifiers, unsupported};
use crate::compat::byte_string::ByteString;
use crate::entity_records_h::{ClassEntity, DataMember, TemplateParameterEntity, VariableEntity};
use crate::function_records_h::FunctionEntity;
use crate::fundamental_type_h::FundamentalType;
use crate::microsoft_writer_h::MsWriter;
use crate::program_lowering_h::UnitLowering;
use crate::semantic_types_h::{Type as SemanticType, TypeKind as SemanticTypeKind};
use crate::subobject_address_h::SubobjectOf;
use crate::symbol_lowering_cpp::SymbolFailure;
use crate::token_kind_h::TokenKind;
use crate::vftables_cpp::owner_class;

/// Inheritance models of member pointers.
const kSingle: u32 = 1;
const kMultiple: u32 = 2;

/// Whether an address is the argument itself or inside one of class type:
/// clang writes the two differently.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Place {
    Argument,
    Member,
}

/// A step from an object to one of its subobjects.
enum Step<'u> {
    Element(u64),
    Name(&'u [u8]),
}

/// The classes on the way from `class` to its base `target`, which is last.
fn base_path<'u>(
    class: &'u ClassEntity,
    target: &ClassEntity,
    path: &mut Vec<&'u ClassEntity>,
) -> bool {
    let mut base = class.bases.get();
    while let Some(current) = base {
        let entity = current.class();
        path.push(entity);
        if std::ptr::eq(entity, target) || base_path(entity, target, path) {
            return true;
        }
        path.pop();
        base = current.next.get();
    }
    false
}

fn member_name(member: &DataMember) -> Option<&[u8]> {
    let name = member.variable.get()?.name.borrow()?;
    Some(name.spelling_cstr().to_bytes())
}

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    /// The name of the object a template parameter of class type denotes.
    pub fn ms_parameter_object(
        &self,
        argument: &'u SemanticType,
    ) -> Result<ByteString, SymbolFailure> {
        let ty = argument.element_type().ok_or_else(unsupported)?;
        let mut w = MsWriter::default();
        w.put(b"??__N");
        self.ms_object_value(&mut w, ty.unqualified_type(), Some(argument))?;
        w.byte(b'@');
        Ok(ByteString::from_bytes(&w.finish())?)
    }

    pub(super) fn ms_value_argument(
        &self,
        w: &mut MsWriter,
        parameter: Option<&'u TemplateParameterEntity>,
        argument: &'u SemanticType,
    ) -> Result<(), SymbolFailure> {
        let ty = argument
            .element_type()
            .ok_or_else(unsupported)?
            .unqualified_type();
        w.byte(b'$');
        if ty.kind == SemanticTypeKind::Class {
            return self.ms_object_value(w, ty, Some(argument));
        }
        if parameter.is_some_and(|p| self.ms_placeholder_parameter(p)) {
            w.byte(b'M');
            self.ms_type(w, ty, Qualifiers::Drop)?;
        }
        self.ms_scalar_value(w, ty, Some(argument), Place::Argument)
    }

    /// A class or array value. The analyzer leaves out the zeros at its end,
    /// so `value` is absent for a subobject that is all zero.
    fn ms_object_value(
        &self,
        w: &mut MsWriter,
        ty: &'u SemanticType,
        value: Option<&'u SemanticType>,
    ) -> Result<(), SymbolFailure> {
        let elements = value.map_or(&[][..], SemanticType::param_list);
        if ty.kind == SemanticTypeKind::Array {
            let element = ty.element_type().ok_or_else(unsupported)?;
            w.byte(b'3');
            self.ms_type(w, element, Qualifiers::Argument)?;
            for i in 0..ty.bound {
                self.ms_subobject_value(w, element, elements.get(i as usize).copied(), false)?;
                w.byte(b'@');
            }
            w.byte(b'@');
            return Ok(());
        }
        let class = ty.class_entity().ok_or_else(unsupported)?;
        let is_union = class.key.get() == TokenKind::KW_UNION;
        w.byte(if is_union { b'7' } else { b'2' });
        self.ms_type(w, ty, Qualifiers::Argument)?;
        let mut member = class.members.get();
        if is_union {
            // The bound is the active member's number, from 1.
            let active = value.map_or(0, |value| value.bound);
            while let Some(current) = member
                && active != 0
            {
                if u64::from(current.ordinal.get()) + 1 == active {
                    w.source_name(member_name(current).ok_or_else(unsupported)?);
                    let ty = current
                        .variable
                        .get()
                        .and_then(|v| v.r#type.get())
                        .ok_or_else(unsupported)?;
                    self.ms_subobject_value(w, ty, elements.first().copied(), false)?;
                    break;
                }
                member = current.next.get();
            }
            w.byte(b'@');
            return Ok(());
        }
        let mut elements = elements.iter().copied();
        let mut base = class.bases.get();
        while let Some(current) = base {
            let ty = current.entity().r#type.get().ok_or_else(unsupported)?;
            self.ms_subobject_value(w, ty, elements.next(), false)?;
            base = current.next.get();
        }
        while let Some(current) = member {
            let variable = current.variable.get().ok_or_else(unsupported)?;
            if !(current.bit_field.get() && variable.name.is_null()) {
                let ty = variable.r#type.get().ok_or_else(unsupported)?;
                self.ms_subobject_value(w, ty, elements.next(), true)?;
            }
            member = current.next.get();
        }
        w.byte(b'@');
        Ok(())
    }

    /// A member, base or element of an object; `typed` writes a scalar's type.
    fn ms_subobject_value(
        &self,
        w: &mut MsWriter,
        ty: &'u SemanticType,
        value: Option<&'u SemanticType>,
        typed: bool,
    ) -> Result<(), SymbolFailure> {
        let bare = ty.unqualified_type();
        if matches!(bare.kind, SemanticTypeKind::Class | SemanticTypeKind::Array) {
            return self.ms_object_value(w, bare, value);
        }
        if typed {
            self.ms_type(w, ty, Qualifiers::Argument)?;
        }
        self.ms_scalar_value(w, bare, value, Place::Member)
    }

    fn ms_scalar_value(
        &self,
        w: &mut MsWriter,
        ty: &'u SemanticType,
        value: Option<&'u SemanticType>,
        place: Place,
    ) -> Result<(), SymbolFailure> {
        let bits = value.map_or(0, |value| value.bound);
        match ty.kind {
            SemanticTypeKind::MemberPointer => self.ms_member_value(w, ty, value, place),
            SemanticTypeKind::Fundamental if ty.fundamental == FundamentalType::Float => {
                w.byte(b'A');
                w.hexadecimal(bits);
                Ok(())
            }
            SemanticTypeKind::Fundamental
                if matches!(
                    ty.fundamental,
                    FundamentalType::Double | FundamentalType::LongDouble
                ) =>
            {
                w.byte(b'B');
                w.hexadecimal(bits);
                Ok(())
            }
            SemanticTypeKind::Fundamental | SemanticTypeKind::Enum => {
                w.byte(b'0');
                w.number(bits as i64);
                Ok(())
            }
            _ => match value.filter(|value| !value.entity.is_null()) {
                Some(value) => self.ms_address_value(w, ty, value, place),
                None if bits != 0 => Err(unsupported()),
                None => {
                    w.put(b"0A@");
                    Ok(())
                }
            },
        }
    }

    /// The address of an object, a part of one or a function.
    fn ms_address_value(
        &self,
        w: &mut MsWriter,
        ty: &'u SemanticType,
        value: &'u SemanticType,
        place: Place,
    ) -> Result<(), SymbolFailure> {
        let steps = self.ms_address_steps(value)?;
        let whole = if place == Place::Member { b'E' } else { b'1' };
        let closed =
            place == Place::Member && !steps.is_empty() && ty.kind == SemanticTypeKind::Pointer;
        if closed {
            w.byte(b'5');
        }
        for step in steps.iter().rev() {
            w.byte(match step {
                Step::Element(_) => b'C',
                Step::Name(_) => b'6',
            });
        }
        w.byte(whole);
        if let Some(function) = value.entity.get_as::<FunctionEntity>() {
            self.ms_function_symbol(w, function)?;
        } else {
            let variable = value
                .entity
                .get_as::<VariableEntity>()
                .ok_or_else(unsupported)?;
            self.ms_variable_symbol(w, variable, variable.base.owner.get())?;
        }
        for step in steps {
            match step {
                Step::Element(index) => {
                    w.byte(b'0');
                    w.number(index as i64);
                }
                Step::Name(name) => w.source_name(name),
            }
            w.byte(b'@');
        }
        if closed {
            w.byte(b'@');
        }
        Ok(())
    }

    fn ms_address_steps(&self, value: &'u SemanticType) -> Result<Vec<Step<'u>>, SymbolFailure> {
        let mut steps = Vec::new();
        let Some(address) = SubobjectOf(value) else {
            return Ok(steps);
        };
        let path = address.described_path().ok_or_else(unsupported)?;
        let mut object = address.storage.get().ok_or_else(unsupported)?;
        for step in path {
            let Some(member) = step.member.get() else {
                steps.push(Step::Element(step.index));
                object = object.element_type().ok_or_else(unsupported)?;
                continue;
            };
            let variable = member.variable.get().ok_or_else(unsupported)?;
            let owner = variable
                .owner
                .get()
                .and_then(|scope| scope.entity.get_as::<ClassEntity>());
            let mut bases = Vec::new();
            if let (Some(class), Some(owner)) = (object.unqualified_type().class_entity(), owner)
                && !std::ptr::eq(class, owner)
                && base_path(class, owner, &mut bases)
            {
                for base in bases {
                    let name = base.base.name.borrow().ok_or_else(unsupported)?;
                    steps.push(Step::Name(name.spelling_cstr().to_bytes()));
                }
            }
            steps.push(Step::Name(member_name(member).ok_or_else(unsupported)?));
            object = variable.r#type.get().ok_or_else(unsupported)?;
        }
        // One past an element counts as the next one.
        if address.one_past
            && let Some(Step::Element(index)) = steps.last_mut()
        {
            *index += 1;
        }
        Ok(steps)
    }

    fn ms_member_value(
        &self,
        w: &mut MsWriter,
        ty: &'u SemanticType,
        value: Option<&'u SemanticType>,
        place: Place,
    ) -> Result<(), SymbolFailure> {
        let (class, model) = self.ms_member_class(ty)?;
        let function_type = ty
            .element_type()
            .is_some_and(|member| member.kind == SemanticTypeKind::Function);
        let Some(value) = value.filter(|value| !value.entity.is_null()) else {
            if place == Place::Member && (model == kSingle || !function_type) {
                w.byte(b'N');
            } else if place == Place::Argument && function_type && model == kSingle {
                w.put(b"0A@");
            } else if place == Place::Argument && !function_type && model <= kMultiple {
                // No member of a polymorphic class is at 0.
                let polymorphic = class.is_some_and(|class| class.polymorphic.get());
                w.byte(b'0');
                w.number(if polymorphic { 0 } else { -1 });
            } else {
                return Err(unsupported());
            }
            return Ok(());
        };
        if let Some(function) = value.entity.get_as::<FunctionEntity>() {
            let multiple = place == Place::Argument && model == kMultiple;
            if model > kMultiple {
                return Err(unsupported());
            }
            w.byte(match place {
                Place::Member => b'E',
                Place::Argument if multiple => b'H',
                Place::Argument => b'1',
            });
            let mut adjustment = 0;
            if function.is_virtual.get() {
                let (at, slot) = self.vftable_location(function)?;
                adjustment = at;
                self.ms_virtual_call_thunk(w, owner_class(function), u64::from(slot) * 8)?;
            } else {
                self.ms_function_symbol(w, function)?;
            }
            if multiple {
                w.number(adjustment as i64);
            }
            return Ok(());
        }
        let variable = value
            .entity
            .get_as::<VariableEntity>()
            .ok_or_else(unsupported)?;
        let member = variable.data_member.get().ok_or_else(unsupported)?;
        if place == Place::Member {
            let owner = variable
                .base
                .owner
                .get()
                .and_then(|scope| scope.entity.get_as::<ClassEntity>())
                .ok_or_else(unsupported)?;
            w.byte(b'8');
            self.ms_qualified_class(w, owner)?;
            w.source_name(member_name(member).ok_or_else(unsupported)?);
            w.byte(b'@');
        } else if model <= kMultiple {
            // From the start of the class, also for a member of an anonymous union.
            let offset = crate::compat::cpp_try!(self.member_home_offset(variable, 0));
            w.byte(b'0');
            w.number(offset as i64);
        } else {
            return Err(unsupported());
        }
        Ok(())
    }
}
