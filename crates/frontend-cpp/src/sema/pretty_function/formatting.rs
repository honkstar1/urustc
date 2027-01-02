use super::analyzer_h::Analyzer;
use super::conversions_h::IsFloating;
use super::entity_records_h::{ClassEntity, EntityKind, EnumeratorEntity, NamespaceEntity};
use super::function_records_h::FunctionEntity;
use super::fundamental_type_cpp::FundamentalTypeName;
use super::fundamental_type_h::FundamentalType;
use super::integral_arithmetic_h::IsSignedType;
use super::semantic_graph_h::{Scope, ScopeKind};
use super::semantic_types_h::{
    RefQualifier, Type, TypeKind, kAtomic, kConst, kRestrict, kVolatile,
};
use super::subobject_address_h::{SubobjectAddress, SubobjectOf};
use super::template_addresses_cpp::AddressArgument;
use super::template_records_h::{TemplateHead, TemplateRole};
use super::token_kind_h::TokenKind;
use crate::ast_types_h::Declarator;
use crate::compat::byte_string::{ByteString, StringError};
use crate::compat::node::Must as _;
use crate::compat::{decimal, vector};
use crate::pointer_map_h::PointerMap;
use std::ptr;

/// Which of Clang's spellings is printed.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Spelling {
    /// `__PRETTY_FUNCTION__`.
    Pretty,
    /// `__PRETTY_FUNCTION__` for the msvc target.
    Msvc,
    /// Microsoft's `__FUNCSIG__`.
    Signature,
}

/// A spelling, and the analyzer that knows what Clang says of a name: which
/// default arguments it leaves out, and where an unnamed type was declared.
#[derive(Clone, Copy)]
pub(crate) struct Style<'s, 'a> {
    spelling: Spelling,
    analyzer: Option<&'s Analyzer<'a>>,
}

impl PartialEq<Spelling> for Style<'_, '_> {
    fn eq(&self, other: &Spelling) -> bool {
        self.spelling == *other
    }
}

/// `path` as Clang writes it in a type's name: a relative one with `/`, an
/// absolute one with the host's separator.
fn AppendPath(path: &[u8], out: &mut ByteString) -> Result<(), StringError> {
    let absolute =
        matches!(path.first(), Some(b'/' | b'\\')) || path.get(1).is_some_and(|&c| c == b':');
    let (from, to) = if absolute && cfg!(windows) {
        (b'/', b'\\')
    } else {
        (b'\\', b'/')
    };
    for &byte in path {
        out.push_back(if byte == from { to } else { byte })?;
    }
    Ok(())
}

/// `(unnamed struct at FILE:LINE:COLUMN)`, or before `::` without the place.
fn AppendUnnamed(
    what: &[u8],
    location: Option<u32>,
    out: &mut ByteString,
    clang: Style<'_, '_>,
) -> Result<(), StringError> {
    out.push_back(b'(')?;
    out.append(what)?;
    if let Some(location) = location
        && let Some(positions) = clang.analyzer.and_then(|a| a.positions_.get())
    {
        out.append(b" at ")?;
        AppendPath(positions.file_of(location)?.as_bytes(), out)?;
        for number in [
            positions.line_of(location).unwrap_or(0),
            positions.column_of(location).unwrap_or(0),
        ] {
            out.push_back(b':')?;
            out.append(decimal::unsigned(number)?.as_bytes())?;
        }
    }
    out.push_back(b')')
}

/// The prefix of the names of the template parameters an `auto` parameter
/// declares.
const kInvented: &[u8] = b" auto:";

/// Whether a class template specialization holds the scope.
fn InSpecialization(mut scope: Option<&Scope>) -> bool {
    while let Some(current) = scope {
        if current.kind == ScopeKind::Class
            && let Some(class) = current.entity.get_as::<ClassEntity>()
            && let Some(facts) = class.templ.get()
            && facts.role.get() == TemplateRole::Specialization
            && !facts.explicit_specialization.get()
        {
            return true;
        }
        scope = current.parent.get();
    }
    false
}

fn AppendCv(cv: u8, out: &mut ByteString) -> Result<(), StringError> {
    if cv & kConst != 0 {
        crate::compat::cpp_try!(out.append(b"const "));
    }
    if cv & kVolatile != 0 {
        crate::compat::cpp_try!(out.append(b"volatile "));
    }
    if cv & kRestrict != 0 {
        out.append(b"restrict ")?;
    }
    if cv & kAtomic != 0 {
        crate::compat::cpp_try!(out.append(b"_Atomic "));
    }
    Ok(())
}

fn FundamentalSpelling(r#type: FundamentalType) -> &'static [u8] {
    match r#type {
        FundamentalType::ShortInt => b"short",
        FundamentalType::LongInt => b"long",
        FundamentalType::LongLongInt => b"long long",
        FundamentalType::UnsignedShortInt => b"unsigned short",
        FundamentalType::UnsignedLongInt => b"unsigned long",
        FundamentalType::UnsignedLongLongInt => b"unsigned long long",
        FundamentalType::NullptrT => b"std::nullptr_t",
        _ => FundamentalTypeName(r#type).to_bytes(),
    }
}

fn AppendParameterTypes<'a>(
    function: &'a Type,
    out: &mut ByteString,
    clang: Style<'_, 'a>,
) -> Result<(), StringError> {
    crate::compat::cpp_try!(out.push_back(b'('));
    for (i, &parameter) in function.param_list().iter().enumerate() {
        if i != 0 {
            crate::compat::cpp_try!(out.append(b", "));
        }
        if parameter.kind == TypeKind::Array {
            let element = parameter.element_type().must();
            crate::compat::cpp_try!(AppendType(
                element,
                crate::compat::cpp_try!(ByteString::from_bytes(
                    if element.kind == TypeKind::Array {
                        b"(*)"
                    } else {
                        b"*"
                    },
                )),
                out,
                clang,
            ));
        } else if parameter.kind == TypeKind::Function {
            crate::compat::cpp_try!(AppendType(
                parameter,
                crate::compat::cpp_try!(ByteString::from_bytes(b"(*)")),
                out,
                clang,
            ));
        } else {
            crate::compat::cpp_try!(AppendType(parameter, ByteString::new(), out, clang));
        }
    }
    if function.variadic {
        crate::compat::cpp_try!(out.append(if function.param_count() != 0 {
            b", ..."
        } else {
            b"..."
        }));
    }
    out.push_back(b')')
}

fn AppendParameters<'a>(
    function: &'a Type,
    out: &mut ByteString,
    clang: Style<'_, 'a>,
) -> Result<(), StringError> {
    AppendParameterTypes(function, out, clang)?;
    if function.function_cv & kConst != 0 {
        crate::compat::cpp_try!(out.append(b" const"));
    }
    if function.function_cv & kVolatile != 0 {
        crate::compat::cpp_try!(out.append(b" volatile"));
    }
    if function.r#ref != RefQualifier::None {
        crate::compat::cpp_try!(out.append(if function.r#ref == RefQualifier::LValue {
            b" &"
        } else {
            b" &&"
        }));
    }
    Ok(())
}

fn AppendClassName<'a>(
    cls: &'a ClassEntity,
    out: &mut ByteString,
    clang: Style<'_, 'a>,
    in_type: bool,
) -> Result<(), StringError> {
    // A type names a local class by itself.
    let local =
        in_type
            && cls.base.owner.get().is_some_and(|owner| {
                !matches!(owner.kind, ScopeKind::Namespace | ScopeKind::Class)
            });
    if !local {
        crate::compat::cpp_try!(AppendScope(cls.base.owner.get(), out, clang));
    }
    let Some(name) = cls.base.name.borrow() else {
        let graph = clang.analyzer.map(|analyzer| analyzer.graph_);
        let what: &[u8] = if graph.is_some_and(|g| g.closure_call(ptr::from_ref(cls)).is_some()) {
            b"lambda"
        } else if cls.key.get() == TokenKind::KW_UNION {
            b"unnamed union"
        } else if cls.key.get() == TokenKind::KW_STRUCT {
            b"unnamed struct"
        } else {
            b"unnamed class"
        };
        let location = graph
            .map(|g| g.unnamed_locations.find(ptr::from_ref(cls).cast()))
            .filter(|&location| in_type && location != PointerMap::kMissing);
        return AppendUnnamed(what, location, out, clang);
    };
    crate::compat::cpp_try!(out.append(name.spelling_cstr().to_bytes()));
    let Some(facts) = cls.templ.get() else {
        return Ok(());
    };
    if facts.role.get() != TemplateRole::Specialization {
        return Ok(());
    }
    let mut printed = clang
        .analyzer
        .map_or(usize::MAX, |a| a.printed_arguments(cls, !in_type));
    crate::compat::cpp_try!(out.push_back(b'<'));
    let mut first = true;
    if let Some(arguments) = facts.argument_types() {
        for &argument in arguments {
            if printed == 0 {
                break;
            }
            printed -= 1;
            let argument_type = argument.must();
            if argument_type.kind == TypeKind::Pack {
                for &element in argument_type.param_list() {
                    if !first {
                        crate::compat::cpp_try!(out.append(b", "));
                    }
                    first = false;
                    crate::compat::cpp_try!(AppendArgument(element, out, clang, false));
                }
            } else {
                if !first {
                    crate::compat::cpp_try!(out.append(b", "));
                }
                first = false;
                crate::compat::cpp_try!(AppendArgument(argument_type, out, clang, false));
            }
        }
    }
    crate::compat::cpp_try!(out.push_back(b'>'));
    Ok(())
}

fn AppendScope<'a>(
    mut scope: Option<&'a Scope>,
    out: &mut ByteString,
    clang: Style<'_, 'a>,
) -> Result<(), StringError> {
    while let Some(candidate) = scope {
        if candidate.kind == ScopeKind::Namespace
            || candidate.kind == ScopeKind::Class
            || (candidate.kind == ScopeKind::Function
                && candidate
                    .entity
                    .get()
                    .is_some_and(|entity| entity.kind() == EntityKind::Function))
        {
            break;
        }
        scope = candidate.parent.get();
    }
    let Some(scope) = scope else {
        return Ok(());
    };
    let Some(entity) = scope.entity.handle() else {
        return Ok(());
    };
    if scope.kind == ScopeKind::Namespace {
        let space = entity.cast::<NamespaceEntity>().get();
        if space.base.owner.is_null() {
            return Ok(());
        }
        crate::compat::cpp_try!(AppendScope(space.base.owner.get(), out, clang));
        if let Some(name) = space.base.name.borrow() {
            if !space.is_inline.get() {
                crate::compat::cpp_try!(out.append(name.spelling_cstr().to_bytes()));
                crate::compat::cpp_try!(out.append(b"::"));
            }
        } else {
            crate::compat::cpp_try!(out.append(b"(anonymous namespace)::"));
        }
        return Ok(());
    }
    if scope.kind == ScopeKind::Class {
        crate::compat::cpp_try!(AppendClassName(
            entity.cast::<ClassEntity>().get(),
            out,
            clang,
            false
        ));
        crate::compat::cpp_try!(out.append(b"::"));
        return Ok(());
    }
    let function = entity.cast::<FunctionEntity>().get();
    crate::compat::cpp_try!(AppendScope(function.base.owner.get(), out, clang));
    crate::compat::cpp_try!(
        out.append(crate::compat::cpp_try!(NameOf(function, clang.analyzer)).as_bytes())
    );
    // Without the qualifiers that follow the parameters.
    crate::compat::cpp_try!(AppendParameterTypes(
        function.base.r#type.get().must(),
        out,
        clang,
    ));
    crate::compat::cpp_try!(out.append(b"::"));
    Ok(())
}

fn AppendCharacter(value: u64, out: &mut ByteString) -> Result<(), StringError> {
    let escape: &[u8] = match value {
        0x5c => b"\\\\",
        0x27 => b"\\'",
        7 => b"\\a",
        8 => b"\\b",
        12 => b"\\f",
        10 => b"\\n",
        13 => b"\\r",
        9 => b"\\t",
        11 => b"\\v",
        0x20..0x7f => return out.push_back(value as u8),
        _ => {
            let text = if value < 0x100 {
                format!("\\x{value:02x}")
            } else if value <= 0xffff {
                format!("\\u{value:04x}")
            } else {
                format!("\\U{value:08x}")
            };
            return out.append(text.as_bytes());
        }
    };
    out.append(escape)
}

/// `clang` spells a value as Clang does for the msvc target, whose libraries
/// read enumerator names out of `__PRETTY_FUNCTION__`.
/// A floating template argument as Clang prints it: `%e`.
fn FloatingSpelling(r#type: &Type, bits: u64) -> String {
    let value = if r#type.unqualified_type().fundamental == FundamentalType::Float {
        f64::from(f32::from_bits(bits as u32))
    } else {
        f64::from_bits(bits)
    };
    if value.is_finite() {
        let text = format!("{value:.6e}");
        if let Some((mantissa, exponent)) = text.split_once('e') {
            let (sign, digits) = match exponent.strip_prefix('-') {
                Some(digits) => ('-', digits),
                None => ('+', exponent),
            };
            return format!("{mantissa}e{sign}{digits:0>2}");
        }
    }
    let sign = if value.is_sign_negative() { "-" } else { "" };
    let name = if value.is_nan() { "nan" } else { "inf" };
    format!("{sign}{name}")
}

fn AppendValue<'a>(
    mut r#type: &'a Type,
    bits: u64,
    out: &mut ByteString,
    clang: Style<'_, 'a>,
) -> Result<(), StringError> {
    if IsFloating(r#type) {
        return out.append(FloatingSpelling(r#type, bits).as_bytes());
    }
    if r#type.kind == TypeKind::Enum {
        let enumeration = r#type.enum_entity().must();
        let scope = if enumeration.scoped.get() {
            enumeration.scope.get()
        } else {
            enumeration.base.owner.get()
        };
        let mut binding = scope
            .filter(|_| {
                // Clang knows the enumerators once the definition is
                // instantiated, which a scoped one's is not until used.
                !(clang != Spelling::Pretty
                    && enumeration.scoped.get()
                    && !enumeration.enumerator_named.get()
                    && InSpecialization(enumeration.base.owner.get()))
            })
            .and_then(|scope| scope.bindings.get());
        while let Some(current) = binding {
            let Some(enumerator) = current.entity.get_as::<EnumeratorEntity>() else {
                binding = current.next.get();
                continue;
            };
            if enumerator.enumeration.ptr().cast_const() != ptr::from_ref(enumeration)
                || enumerator.value.bits.get() != bits
            {
                binding = current.next.get();
                continue;
            }
            if enumeration.scoped.get() {
                crate::compat::cpp_try!(AppendType(r#type, ByteString::new(), out, clang));
                crate::compat::cpp_try!(out.append(b"::"));
            } else {
                crate::compat::cpp_try!(AppendScope(enumerator.base.owner.get(), out, clang));
            }
            crate::compat::cpp_try!(
                out.append(
                    enumerator
                        .base
                        .name
                        .borrow()
                        .must()
                        .spelling_cstr()
                        .to_bytes()
                )
            );
            return Ok(());
        }
        crate::compat::cpp_try!(out.push_back(b'('));
        crate::compat::cpp_try!(AppendType(r#type, ByteString::new(), out, clang));
        crate::compat::cpp_try!(out.push_back(b')'));
        if let Some(underlying) = enumeration.underlying.get() {
            r#type = underlying;
        }
        if clang != Spelling::Pretty {
            let text = if IsSignedType(Some(r#type)) {
                decimal::signed(bits as i64)?
            } else {
                decimal::unsigned(bits)?
            };
            return out.append(text.as_bytes());
        }
        if r#type.kind == TypeKind::Enum {
            crate::compat::cpp_try!(
                out.append(crate::compat::cpp_try!(decimal::unsigned(bits)).as_bytes())
            );
            return Ok(());
        }
    }
    let negative = IsSignedType(Some(r#type)) && (bits as i64) < 0;
    let digits = if negative {
        let mut result = crate::compat::cpp_try!(decimal::unsigned(0u64.wrapping_sub(bits)));
        crate::compat::cpp_try!(result.insert_prefix(b"-"));
        result
    } else {
        crate::compat::cpp_try!(decimal::unsigned(bits))
    };
    match r#type.fundamental {
        FundamentalType::Bool => {
            crate::compat::cpp_try!(out.append(if bits != 0 { b"true" } else { b"false" }))
        }
        FundamentalType::Char
        | FundamentalType::Char16T
        | FundamentalType::Char8T
        | FundamentalType::Char32T
        | FundamentalType::WcharT => {
            crate::compat::cpp_try!(out.append(match r#type.fundamental {
                FundamentalType::Char8T => b"u8'",
                FundamentalType::Char16T => b"u'",
                FundamentalType::Char32T => b"U'",
                FundamentalType::WcharT => b"L'",
                _ => b"'",
            }));
            crate::compat::cpp_try!(AppendCharacter(bits, out));
            crate::compat::cpp_try!(out.push_back(b'\''));
        }
        FundamentalType::UnsignedInt
        | FundamentalType::LongInt
        | FundamentalType::UnsignedLongInt
        | FundamentalType::LongLongInt
        | FundamentalType::UnsignedLongLongInt => {
            let suffix: &[u8] = match r#type.fundamental {
                FundamentalType::UnsignedInt => b"U",
                FundamentalType::LongInt => b"L",
                FundamentalType::UnsignedLongInt => b"UL",
                FundamentalType::LongLongInt => b"LL",
                _ => b"ULL",
            };
            // The pinned const-string + literal overload reserves the
            // combined length once on an empty result string.
            let combined = crate::compat::cpp_try!(ByteString::concat(digits.as_bytes(), suffix));
            crate::compat::cpp_try!(out.append(combined.as_bytes()));
        }
        FundamentalType::Int => crate::compat::cpp_try!(out.append(digits.as_bytes())),
        FundamentalType::SignedChar | FundamentalType::UnsignedChar => {
            out.push_back(b'(')?;
            out.append(FundamentalSpelling(r#type.fundamental))?;
            out.append(b")'")?;
            AppendCharacter(bits & 0xff, out)?;
            out.push_back(b'\'')?;
        }
        _ => {
            crate::compat::cpp_try!(out.push_back(b'('));
            crate::compat::cpp_try!(out.append(FundamentalSpelling(r#type.fundamental)));
            crate::compat::cpp_try!(out.push_back(b')'));
            crate::compat::cpp_try!(out.append(digits.as_bytes()));
        }
    }
    Ok(())
}

fn AppendSubobject<'a>(
    address: &'a SubobjectAddress,
    out: &mut ByteString,
    clang: Style<'_, 'a>,
    qualified: bool,
) -> Result<(), StringError> {
    let Some(path) = address.described_path() else {
        let mut text = decimal::signed(address.offset)?;
        text.insert_prefix(b" + ")?;
        text.append(b" bytes")?;
        return out.append(text.as_bytes());
    };
    for step in path {
        let Some(member) = step.member.get() else {
            let mut text = decimal::unsigned(step.index)?;
            text.insert_prefix(b"[")?;
            text.push_back(b']')?;
            out.append(text.as_bytes())?;
            continue;
        };
        let variable = member.variable.get().must();
        out.push_back(b'.')?;
        if qualified {
            let owner_entity = variable.owner.get().must().entity.get().must();
            if !owner_entity.name.is_null() {
                AppendType(
                    owner_entity.r#type.get().must(),
                    ByteString::new(),
                    out,
                    clang,
                )?;
                out.append(b"::")?;
            }
        }
        out.append(variable.name.borrow().must().spelling_cstr().to_bytes())?;
    }
    if address.one_past {
        out.append(b" + 1")?;
    }
    Ok(())
}

/// A class or array value's braces, as Clang's `APValue` prints them. The
/// analyzer leaves out the zeros at a value's end, so `value` is absent for a
/// subobject that is all zero.
fn AppendObject<'a>(
    ty: &'a Type,
    value: Option<&'a Type>,
    out: &mut ByteString,
    clang: Style<'_, 'a>,
) -> Result<(), StringError> {
    let elements = value.map_or(&[][..], Type::param_list);
    out.push_back(b'{')?;
    if ty.kind == TypeKind::Array {
        let element = ty.element_type().must();
        for (i, &given) in elements.iter().enumerate() {
            if i != 0 {
                out.append(b", ")?;
            }
            AppendMemberValue(element, Some(given), out, clang)?;
        }
        return out.push_back(b'}');
    }
    let Some(class) = ty.class_entity() else {
        return out.push_back(b'}');
    };
    let mut member = class.members.get();
    if class.key.get() == TokenKind::KW_UNION {
        // The bound is the active member's number, from 1.
        let active = value.map_or(0, |value| value.bound);
        while let Some(current) = member {
            if u64::from(current.ordinal.get()) + 1 == active
                && let Some(variable) = current.variable.get()
                && let Some(ty) = variable.r#type.get()
            {
                if let Some(name) = variable.name.borrow() {
                    out.push_back(b'.')?;
                    out.append(name.spelling_cstr().to_bytes())?;
                    out.append(b" = ")?;
                }
                AppendMemberValue(ty, elements.first().copied(), out, clang)?;
                break;
            }
            member = current.next.get();
        }
        return out.push_back(b'}');
    }
    let mut elements = elements.iter().copied();
    let mut first = true;
    let mut base = class.bases.get();
    while let Some(current) = base {
        if !first {
            out.append(b", ")?;
        }
        first = false;
        if let Some(ty) = current.entity().r#type.get() {
            AppendMemberValue(ty, elements.next(), out, clang)?;
        }
        base = current.next.get();
    }
    while let Some(current) = member {
        if !first {
            out.append(b", ")?;
        }
        let variable = current.variable.get().must();
        // Clang separates an unnamed bit-field and prints nothing for it.
        if !(current.bit_field.get() && variable.name.is_null()) {
            first = false;
            AppendMemberValue(variable.r#type.get().must(), elements.next(), out, clang)?;
        }
        member = current.next.get();
    }
    out.push_back(b'}')
}

/// A member, base or element of a value: numbers have no type or suffix.
fn AppendMemberValue<'a>(
    ty: &'a Type,
    value: Option<&'a Type>,
    out: &mut ByteString,
    clang: Style<'_, 'a>,
) -> Result<(), StringError> {
    let bare = ty.unqualified_type();
    let bits = value.map_or(0, |value| value.bound);
    match bare.kind {
        TypeKind::Class | TypeKind::Array => AppendObject(bare, value, out, clang),
        TypeKind::Fundamental if bare.fundamental == FundamentalType::Bool => {
            out.append(if bits != 0 { b"true" } else { b"false" })
        }
        TypeKind::Fundamental if bare.fundamental == FundamentalType::NullptrT => {
            out.append(b"nullptr")
        }
        TypeKind::Fundamental if IsFloating(bare) => {
            out.append(FloatingSpelling(bare, bits).as_bytes())
        }
        TypeKind::Fundamental | TypeKind::Enum => {
            let signed = match bare.enum_entity().and_then(|e| e.underlying.get()) {
                Some(underlying) => IsSignedType(Some(underlying)),
                None => IsSignedType(Some(bare)),
            };
            let text = if signed {
                decimal::signed(bits as i64)?
            } else {
                decimal::unsigned(bits)?
            };
            out.append(text.as_bytes())
        }
        _ => match value.filter(|value| !value.entity.is_null()) {
            // Clang names an object's address here without its scope.
            Some(value) if bare.kind == TypeKind::Pointer => {
                out.push_back(b'&')?;
                if let Some(name) = value.entity.get().and_then(|e| e.name.borrow()) {
                    out.append(name.spelling_cstr().to_bytes())?;
                }
                match SubobjectOf(value) {
                    Some(address) => AppendSubobject(address, out, clang, false),
                    None => Ok(()),
                }
            }
            Some(value) => AppendArgument(value, out, clang, false),
            None if bare.kind == TypeKind::MemberPointer => out.push_back(b'0'),
            None => out.append(b"nullptr"),
        },
    }
}

fn AppendArgument<'a>(
    argument: &'a Type,
    out: &mut ByteString,
    clang: Style<'_, 'a>,
    source_location: bool,
) -> Result<(), StringError> {
    match argument.kind {
        TypeKind::Value => {
            if AddressArgument(argument) {
                let Some(entity) = argument.entity.get() else {
                    crate::compat::cpp_try!(out.append(b"nullptr"));
                    return Ok(());
                };
                let address = SubobjectOf(argument);
                let pointer = !argument.element_type().must().is_reference();
                let qualified = source_location && address.is_some();
                if pointer {
                    out.append(if qualified { b"(& " } else { b"&" })?;
                }
                crate::compat::cpp_try!(AppendScope(entity.owner.get(), out, clang));
                crate::compat::cpp_try!(
                    out.append(
                        entity
                            .name
                            .borrow()
                            .map_or(b"" as &[u8], |name| name.spelling_cstr().to_bytes()),
                    )
                );
                if let Some(address) = address {
                    AppendSubobject(address, out, clang, qualified)?;
                    if qualified && pointer {
                        out.push_back(b')')?;
                    }
                }
                return Ok(());
            }
            let bare = argument.element_type().must().unqualified_type();
            if matches!(bare.kind, TypeKind::Class | TypeKind::Array) {
                if bare.kind == TypeKind::Class {
                    AppendType(bare, ByteString::new(), out, clang)?;
                }
                return AppendObject(bare, Some(argument), out, clang);
            }
            crate::compat::cpp_try!(AppendValue(
                argument.element_type().must(),
                argument.bound,
                out,
                clang,
            ));
        }
        TypeKind::Template => {
            let entity = argument.entity.get().must();
            crate::compat::cpp_try!(AppendScope(entity.owner.get(), out, clang));
            crate::compat::cpp_try!(
                out.append(
                    entity
                        .name
                        .borrow()
                        .map_or(b"" as &[u8], |name| name.spelling_cstr().to_bytes()),
                )
            );
        }
        TypeKind::Pack => {
            crate::compat::cpp_try!(out.push_back(b'<'));
            for (i, &element) in argument.param_list().iter().enumerate() {
                if i != 0 {
                    crate::compat::cpp_try!(out.append(b", "));
                }
                crate::compat::cpp_try!(AppendArgument(element, out, clang, source_location));
            }
            crate::compat::cpp_try!(out.push_back(b'>'));
        }
        _ => crate::compat::cpp_try!(AppendType(argument, ByteString::new(), out, clang)),
    }
    Ok(())
}

fn AppendType<'a>(
    mut r#type: &'a Type,
    mut inner: ByteString,
    out: &mut ByteString,
    clang: Style<'_, 'a>,
) -> Result<(), StringError> {
    loop {
        let wrap = !inner.as_bytes().is_empty();
        match r#type.kind {
            TypeKind::Pointer
            | TypeKind::BlockPointer
            | TypeKind::LValueReference
            | TypeKind::RValueReference
            | TypeKind::MemberPointer => {
                let mut prefix = ByteString::new();
                if r#type.kind == TypeKind::MemberPointer {
                    crate::compat::cpp_try!(AppendType(
                        r#type.owner_type().must(),
                        ByteString::new(),
                        &mut prefix,
                        clang,
                    ));
                    crate::compat::cpp_try!(prefix.append(b"::"));
                }
                crate::compat::cpp_try!(prefix.append(
                    if r#type.kind == TypeKind::Pointer || r#type.kind == TypeKind::MemberPointer {
                        b"*"
                    } else if r#type.kind == TypeKind::BlockPointer {
                        b"^"
                    } else if r#type.kind == TypeKind::LValueReference {
                        b"&"
                    } else {
                        b"&&"
                    },
                ));
                if r#type.cv != 0 {
                    let mut cv = ByteString::new();
                    crate::compat::cpp_try!(AppendCv(r#type.cv, &mut cv));
                    crate::compat::cpp_try!(cv.resize(cv.len() - 1, 0));
                    crate::compat::cpp_try!(prefix.append(cv.as_bytes()));
                    if wrap {
                        crate::compat::cpp_try!(prefix.push_back(b' '));
                    }
                }
                inner.move_assign(crate::compat::cpp_try!(ByteString::concat(
                    prefix.as_bytes(),
                    inner.as_bytes(),
                )));
                let element = r#type.element_type().must();
                let next = element.kind;
                if next == TypeKind::Array || next == TypeKind::Function {
                    let mut wrapped =
                        crate::compat::cpp_try!(ByteString::concat(b"(", inner.as_bytes()));
                    crate::compat::cpp_try!(wrapped.append(b")"));
                    inner.move_assign(wrapped);
                }
                r#type = element;
                continue;
            }
            TypeKind::Complex => {
                crate::compat::cpp_try!(AppendCv(r#type.cv, out));
                {
                    let mut text = crate::compat::cpp_try!(ByteString::from_bytes(b"_Complex "));
                    crate::compat::cpp_try!(text.append(FundamentalSpelling(
                        r#type.element_type().must().fundamental
                    )));
                    crate::compat::cpp_try!(out.append(text.as_bytes()));
                }
                if !inner.as_bytes().is_empty() {
                    crate::compat::cpp_try!(
                        out.append(
                            crate::compat::cpp_try!(ByteString::concat(b" ", inner.as_bytes()))
                                .as_bytes(),
                        )
                    );
                }
                return Ok(());
            }
            TypeKind::Mode => {
                r#type = r#type.element_type().must();
                continue;
            }
            TypeKind::Vector => {
                crate::compat::cpp_try!(AppendCv(r#type.cv, out));
                {
                    let mut text = crate::compat::cpp_try!(decimal::unsigned(r#type.bound));
                    crate::compat::cpp_try!(text.insert_prefix(b"__attribute__((__vector_size__("));
                    crate::compat::cpp_try!(text.append(b" * sizeof("));
                    crate::compat::cpp_try!(text.append(FundamentalSpelling(
                        r#type.element_type().must().fundamental
                    )));
                    crate::compat::cpp_try!(text.append(b")))) "));
                    crate::compat::cpp_try!(text.append(FundamentalSpelling(
                        r#type.element_type().must().fundamental
                    )));
                    crate::compat::cpp_try!(out.append(text.as_bytes()));
                }
                if !inner.as_bytes().is_empty() {
                    crate::compat::cpp_try!(
                        out.append(
                            crate::compat::cpp_try!(ByteString::concat(b" ", inner.as_bytes()))
                                .as_bytes(),
                        )
                    );
                }
                return Ok(());
            }
            TypeKind::Array => {
                if r#type.has_array_bound() {
                    let mut text = crate::compat::cpp_try!(decimal::unsigned(r#type.bound));
                    crate::compat::cpp_try!(text.insert_prefix(b"["));
                    crate::compat::cpp_try!(text.append(b"]"));
                    crate::compat::cpp_try!(inner.append(text.as_bytes()));
                } else {
                    crate::compat::cpp_try!(inner.append(b"[]"));
                }
                r#type = r#type.element_type().must();
                continue;
            }
            TypeKind::Function => {
                let mut parameters = ByteString::new();
                crate::compat::cpp_try!(AppendParameters(r#type, &mut parameters, clang));
                if r#type.is_nothrow_function() {
                    parameters.append(b" noexcept")?;
                }
                crate::compat::cpp_try!(inner.append(parameters.as_bytes()));
                r#type = r#type.element_type().must();
                continue;
            }
            _ => (),
        }
        crate::compat::cpp_try!(AppendCv(r#type.cv, out));
        match r#type.kind {
            TypeKind::Fundamental => {
                crate::compat::cpp_try!(out.append(FundamentalSpelling(r#type.fundamental)))
            }
            TypeKind::Class => {
                crate::compat::cpp_try!(AppendClassName(
                    r#type.class_entity().must(),
                    out,
                    clang,
                    true
                ))
            }
            TypeKind::Enum => {
                let enumeration = r#type.enum_entity().must();
                let entity = r#type.entity.get().must();
                let local = entity.owner.get().is_some_and(|owner| {
                    !matches!(owner.kind, ScopeKind::Namespace | ScopeKind::Class)
                });
                if !local {
                    crate::compat::cpp_try!(AppendScope(entity.owner.get(), out, clang));
                }
                if let Some(name) = entity.name.borrow() {
                    out.append(name.spelling_cstr().to_bytes())?;
                } else {
                    let location = enumeration.definition.get().map(|d| d.location);
                    AppendUnnamed(b"unnamed enum", location, out, clang)?;
                }
            }
            TypeKind::Expansion => {
                crate::compat::cpp_try!(AppendType(
                    r#type.element_type().must(),
                    ByteString::new(),
                    out,
                    clang,
                ));
                crate::compat::cpp_try!(out.append(b"..."));
            }
            TypeKind::BoundPack | TypeKind::Value | TypeKind::Pack | TypeKind::Template => {
                crate::compat::cpp_try!(AppendArgument(
                    if r#type.kind == TypeKind::BoundPack {
                        r#type.element_type().must()
                    } else {
                        r#type
                    },
                    out,
                    clang,
                    false,
                ))
            }
            _ => crate::compat::cpp_try!(
                out.append(
                    r#type
                        .entity
                        .get()
                        .and_then(|entity| entity.name.borrow())
                        .map(|name| name.spelling_cstr().to_bytes())
                        .filter(|name| { !name.starts_with(kInvented) })
                        .unwrap_or(b"auto"),
                )
            ),
        }
        if wrap {
            crate::compat::cpp_try!(
                out.append(
                    crate::compat::cpp_try!(ByteString::concat(
                        if inner.as_bytes()[0] == b'[' {
                            b""
                        } else {
                            b" "
                        },
                        inner.as_bytes(),
                    ))
                    .as_bytes(),
                )
            );
        }
        return Ok(());
    }
}

/// The name `declarator` declares, and a colon.
fn AppendDeclaratorId(declarator: &Declarator, out: &mut ByteString) -> Result<(), StringError> {
    if let Some(name) = declarator.name.get() {
        if let Some(identifier) = name
            .components
            .len()
            .checked_sub(1)
            .and_then(|last| name.components.get(last))
            .and_then(|component| component.identifier())
        {
            crate::compat::cpp_try!(out.append(identifier.spelling_cstr().to_bytes()));
            crate::compat::cpp_try!(out.push_back(b':'));
        }
        return Ok(());
    }
    match declarator.nested.get() {
        Some(nested) => AppendDeclaratorId(&nested, out),
        None => Ok(()),
    }
}

/// `x:` before the `auto` of the parameter `x` of `function` whose type is the
/// invented template parameter `invented`.
fn AppendInvented(
    function: &FunctionEntity,
    invented: &[u8],
    out: &mut ByteString,
) -> Result<(), StringError> {
    let (Some(r#type), Some(clause)) = (function.base.r#type.get(), function.parameters.get())
    else {
        return Ok(());
    };
    for (&parameter, declared) in r#type.param_list().iter().zip(clause.parameters.iter()) {
        let mut inner = parameter;
        while matches!(
            inner.kind,
            TypeKind::Pointer
                | TypeKind::LValueReference
                | TypeKind::RValueReference
                | TypeKind::Array
                | TypeKind::Expansion
        ) {
            inner = inner.element_type().must();
        }
        let named = inner
            .entity
            .get()
            .and_then(|entity| entity.name.borrow())
            .is_some_and(|name| name.spelling_cstr().to_bytes() == invented);
        if !named {
            continue;
        }
        if let Some(declared) = declared.get()
            && let Some(declarator) = declared.declarator.get()
        {
            crate::compat::cpp_try!(AppendDeclaratorId(&declarator, out));
        }
        return Ok(());
    }
    Ok(())
}

fn AppendBindings<'a>(
    head: &'a TemplateHead,
    arguments: impl IntoIterator<Item = Option<&'a Type>>,
    out: &mut ByteString,
    clang: Style<'_, 'a>,
    source_location: bool,
    invented_by: Option<&'a FunctionEntity>,
) -> Result<(), StringError> {
    for (&parameter, argument) in head.parameter_list().iter().zip(arguments) {
        let Some(name) = parameter.base.name.borrow() else {
            continue;
        };
        crate::compat::cpp_try!(out.append(if out.as_bytes().is_empty() {
            b""
        } else {
            b", "
        }));
        let mut name = name.spelling_cstr().to_bytes();
        if name.starts_with(kInvented) {
            if let Some(declared) = invented_by {
                crate::compat::cpp_try!(AppendInvented(declared, name, out));
            }
            name = b"auto";
        }
        crate::compat::cpp_try!(out.append(name));
        crate::compat::cpp_try!(out.append(b" = "));
        crate::compat::cpp_try!(AppendArgument(argument.must(), out, clang, source_location,));
    }
    Ok(())
}

pub(super) fn predefined_function_name(
    function: &FunctionEntity,
) -> Result<ByteString, StringError> {
    NameOf(function, None)
}

/// A function's name; `analyzer` spells the type a conversion function names.
fn NameOf<'a>(
    function: &'a FunctionEntity,
    analyzer: Option<&Analyzer<'a>>,
) -> Result<ByteString, StringError> {
    let label = function.label.as_bytes().must();
    if function.conversion.get() {
        let mut name = crate::compat::cpp_try!(ByteString::from_bytes(b"operator "));
        crate::compat::cpp_try!(AppendType(
            function.base.r#type.get().must().element_type().must(),
            ByteString::new(),
            &mut name,
            Style {
                spelling: Spelling::Pretty,
                analyzer,
            },
        ));
        return Ok(name);
    }
    if label.starts_with(b"operator") && label.len() > 8 && label[8].is_ascii_lowercase() {
        let mut name = crate::compat::cpp_try!(ByteString::from_bytes(b"operator "));
        crate::compat::cpp_try!(name.append(&label[8..]));
        return Ok(name);
    }
    ByteString::from_bytes(label)
}

pub(super) fn pretty_function_name<'a>(
    function: &'a FunctionEntity,
    source_location: bool,
    spelling: Style<'_, 'a>,
) -> Result<ByteString, StringError> {
    let graph = spelling.analyzer.map(|analyzer| analyzer.graph_);
    let signature = spelling == Spelling::Signature;
    // `__FUNCSIG__` spells a specialization's type as its template does.
    let pattern = if signature && !function.explicit_specialization.get() {
        function
            .primary
            .get()
            .or_else(|| function.templ.get().and_then(|templ| templ.pattern.get()))
    } else {
        None
    };
    let shape = pattern.unwrap_or(function).base.r#type.get().must();
    let mut text = ByteString::new();
    if function.is_static.get() && function.member.get() {
        crate::compat::cpp_try!(text.append(b"static "));
    }
    if function.is_virtual.get() {
        crate::compat::cpp_try!(text.append(b"virtual "));
    }
    let mut declarator = ByteString::new();
    if signature {
        crate::compat::cpp_try!(declarator.append(b"__cdecl "));
    }
    crate::compat::cpp_try!(AppendScope(
        function.base.owner.get(),
        &mut declarator,
        spelling
    ));
    crate::compat::cpp_try!(
        declarator.append(crate::compat::cpp_try!(NameOf(function, spelling.analyzer)).as_bytes())
    );
    let parameters = declarator.len();
    crate::compat::cpp_try!(AppendParameters(shape, &mut declarator, spelling));
    if signature && shape.param_count() == 0 && !shape.variadic {
        let mut spelled = ByteString::from_bytes(&declarator.as_bytes()[..parameters + 1])?;
        spelled.append(b"void")?;
        spelled.append(&declarator.as_bytes()[parameters + 1..])?;
        declarator.move_assign(spelled);
    }
    let lambda = function.base.owner.get().is_some_and(|owner| {
        owner.kind == ScopeKind::Class
            && owner
                .entity
                .get_as::<ClassEntity>()
                .and_then(|cls| graph.and_then(|g| g.closure_call(ptr::from_ref(cls))))
                .is_some_and(|call| ptr::eq(call, function))
    });
    if function.constructor.get() || function.destructor.get() {
        crate::compat::cpp_try!(text.append(declarator.as_bytes()));
    } else if function.placeholder_result.get() || lambda {
        crate::compat::cpp_try!(text.append(
            crate::compat::cpp_try!(ByteString::concat(b"auto ", declarator.as_bytes())).as_bytes(),
        ));
    } else {
        crate::compat::cpp_try!(AppendType(
            shape.element_type().must(),
            crate::compat::cpp_try!(ByteString::from_bytes(declarator.as_bytes())),
            &mut text,
            spelling,
        ));
    }
    let mut classes = Vec::new();
    let mut scope = function.base.owner.get();
    while let Some(owner) = scope {
        if owner.kind == ScopeKind::Class
            && let Some(class) = owner.entity.get_as::<ClassEntity>()
            && let Some(template) = class.templ.get()
            && template.role.get() == TemplateRole::Specialization
            && template
                .pattern
                .get()
                .is_some_and(|pattern| !pattern.templ.is_null())
            && !template.explicit_specialization.get()
        {
            crate::compat::cpp_try!(vector::push(&mut classes, class));
        }
        scope = owner.parent.get();
    }
    let mut bindings = ByteString::new();
    let mut i = classes.len();
    while i != 0 {
        i -= 1;
        let facts = classes[i].templ.get().must();
        if let Some(head) = facts
            .pattern
            .get()
            .and_then(|pattern| pattern.templ.get())
            .and_then(|templ| templ.head.get())
            && let Some(arguments) = facts.argument_types()
        {
            crate::compat::cpp_try!(AppendBindings(
                head,
                arguments.iter().copied(),
                &mut bindings,
                spelling,
                source_location,
                None,
            ));
        }
    }
    if let Some(primary) = function.primary.get()
        && !function.explicit_specialization.get()
        && let Some(templ) = function.templ.get()
        && !templ.argument_list().is_empty()
        && let Some(head) = primary.templ.get().and_then(|templ| templ.head.get())
    {
        crate::compat::cpp_try!(AppendBindings(
            head,
            templ.argument_list().iter().copied().map(Some),
            &mut bindings,
            spelling,
            source_location,
            Some(primary),
        ));
    }
    if !bindings.as_bytes().is_empty() {
        let mut suffix = crate::compat::cpp_try!(ByteString::concat(b" [", bindings.as_bytes()));
        crate::compat::cpp_try!(suffix.append(b"]"));
        crate::compat::cpp_try!(text.append(suffix.as_bytes()));
    }
    Ok(text)
}

#[inline(never)]
pub fn PredefinedFunctionName(function: &FunctionEntity) -> Result<ByteString, StringError> {
    predefined_function_name(function)
}

/// `__FUNCTION__` in Microsoft's mode: the name after the scopes that hold it.
#[inline(never)]
pub(crate) fn ScopedFunctionName<'a>(
    function: &'a FunctionEntity,
    analyzer: &Analyzer<'a>,
) -> Result<ByteString, StringError> {
    let style = Style {
        spelling: Spelling::Msvc,
        analyzer: Some(analyzer),
    };
    let mut name = ByteString::new();
    AppendScope(function.base.owner.get(), &mut name, style)?;
    name.append(NameOf(function, style.analyzer)?.as_bytes())?;
    Ok(name)
}

#[inline(never)]
pub(crate) fn PrettyFunctionName<'a>(
    function: &'a FunctionEntity,
    analyzer: &Analyzer<'a>,
    source_location: bool,
    clang_values: bool,
) -> Result<ByteString, StringError> {
    let spelling = if clang_values {
        Spelling::Msvc
    } else {
        Spelling::Pretty
    };
    let analyzer = Some(analyzer);
    pretty_function_name(function, source_location, Style { spelling, analyzer })
}

/// Microsoft's `__FUNCSIG__`, as Clang spells it.
#[inline(never)]
pub(crate) fn FunctionSignature<'a>(
    function: &'a FunctionEntity,
    analyzer: &Analyzer<'a>,
) -> Result<ByteString, StringError> {
    let spelling = Spelling::Signature;
    let analyzer = Some(analyzer);
    pretty_function_name(function, false, Style { spelling, analyzer })
}
