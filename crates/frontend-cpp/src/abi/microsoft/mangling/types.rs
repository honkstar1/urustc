//! Type encodings.

use crate::entity_records_h::{ClassEntity, TemplateParameterEntity};
use crate::fundamental_type_h::FundamentalType;
use crate::microsoft_writer_h::MsWriter;
use crate::program_lowering_h::UnitLowering;
use crate::semantic_types_h::{
    RefQualifier, Type as SemanticType, TypeKind as SemanticTypeKind, kConst, kRestrict,
    kVectorcall, kVolatile,
};
use crate::symbol_lowering_cpp::SymbolFailure;
use crate::token_kind_h::TokenKind;

/// How a type's qualifiers are written where the type stands.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Qualifiers {
    /// A parameter or a variable: the top level ones are not part of it.
    Drop,
    /// A pointee: always a qualifier letter before the type.
    Pointee,
    /// A template argument.
    Argument,
    /// A function's result.
    Result,
}

/// `A` to `D`: none, const, volatile, both.
pub fn qualifier_letter(cv: u8) -> u8 {
    b'A' + u8::from(cv & kConst != 0) + 2 * u8::from(cv & kVolatile != 0)
}

/// The letter of a pointer with these qualifiers of its own.
fn pointer_letter(cv: u8) -> u8 {
    b'P' + u8::from(cv & kConst != 0) + 2 * u8::from(cv & kVolatile != 0)
}

fn fundamental_code(fundamental: FundamentalType) -> &'static [u8] {
    use FundamentalType as F;
    match fundamental {
        F::Void => b"X",
        F::Bool => b"_N",
        F::Char => b"D",
        F::SignedChar => b"C",
        F::UnsignedChar => b"E",
        F::WcharT => b"_W",
        F::Char8T => b"_Q",
        F::Char16T => b"_S",
        F::Char32T => b"_U",
        F::ShortInt => b"F",
        F::UnsignedShortInt => b"G",
        F::Int => b"H",
        F::UnsignedInt => b"I",
        F::LongInt => b"J",
        F::UnsignedLongInt => b"K",
        F::LongLongInt => b"_J",
        F::UnsignedLongLongInt => b"_K",
        F::Int128 => b"_L",
        F::UnsignedInt128 => b"_M",
        F::Float => b"M",
        F::Double => b"N",
        F::LongDouble => b"O",
        F::NullptrT => b"$$T",
        F::Float16 => b"U_Float16@__clang@@",
        F::BFloat16 => b"U__bf16@__clang@@",
        F::StorageHalf => b"$f16@",
        _ => b"U__float128@__clang@@",
    }
}

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    pub fn ms_type(
        &self,
        w: &mut MsWriter,
        ty: &'u SemanticType,
        mode: Qualifiers,
    ) -> Result<(), SymbolFailure> {
        self.ms_type_as(w, ty, mode, None)
    }

    /// `written` is the type as a declaration spells it, where known: it keeps
    /// the arrays and qualifiers that a function type's parameters lose.
    pub fn ms_type_as(
        &self,
        w: &mut MsWriter,
        ty: &'u SemanticType,
        mode: Qualifiers,
        written: Option<&'u SemanticType>,
    ) -> Result<(), SymbolFailure> {
        use SemanticTypeKind as K;
        let cv = ty.cv;
        let bare = ty.unqualified_type();
        if bare.kind == K::Class
            && let Some(aliased) = self.analyzer().aliased_of(bare)
        {
            return self.ms_type_as(w, aliased, mode, written);
        }
        if bare.kind == K::Mode {
            return self.ms_type_as(
                w,
                bare.element_type().ok_or_else(unsupported)?,
                mode,
                written,
            );
        }
        let pointer = matches!(bare.kind, K::Pointer | K::MemberPointer | K::BlockPointer);
        // A placeholder result type, as written in a template's declaration.
        let placeholder: Option<&[u8]> = if std::ptr::eq(bare, self.analyzer().auto_placeholder()) {
            Some(b"_P")
        } else if std::ptr::eq(bare, self.analyzer().decltype_auto_placeholder()) {
            Some(b"_T")
        } else {
            None
        };
        let tag = placeholder.is_some()
            || matches!(bare.kind, K::Class | K::Enum | K::Vector | K::Complex);
        match mode {
            Qualifiers::Drop => {}
            Qualifiers::Pointee => {
                if bare.kind == K::Function {
                    w.byte(b'6');
                    return self.ms_function_type(w, bare, false, written);
                }
                // An array's qualifiers are written with its element.
                let element_cv = if bare.kind == K::Array { 0 } else { cv };
                w.byte(qualifier_letter(element_cv));
            }
            Qualifiers::Argument => {
                if bare.kind == K::Function {
                    if bare.function_cv & (kConst | kVolatile) != 0
                        || bare.r#ref != RefQualifier::None
                    {
                        w.put(b"$$A8@@");
                        return self.ms_function_type(w, bare, true, None);
                    }
                    w.put(b"$$A6");
                    return self.ms_function_type(w, bare, false, None);
                }
                if bare.kind == K::Array {
                    w.put(b"$$B");
                } else if cv & (kConst | kVolatile) != 0 && !pointer {
                    w.put(b"$$C");
                    w.byte(qualifier_letter(cv));
                }
            }
            Qualifiers::Result => {
                // Clang drops the qualifiers of a `void` result.
                let void = bare.kind == K::Fundamental && bare.fundamental == FundamentalType::Void;
                if (!pointer && !void && cv & (kConst | kVolatile) != 0)
                    || tag
                    || bare.kind == K::Array
                {
                    w.byte(b'?');
                    w.byte(qualifier_letter(cv));
                }
            }
        }
        if let Some(code) = placeholder {
            w.put(code);
            return Ok(());
        }
        match bare.kind {
            K::Fundamental => w.put(fundamental_code(bare.fundamental)),
            K::Class => {
                self.ms_class_type(w, bare.class_entity().ok_or_else(unsupported)?)?;
            }
            K::Enum => {
                w.put(b"W4");
                self.ms_entity_name(w, bare.entity.get().ok_or_else(unsupported)?)?;
            }
            K::Pointer => self.ms_pointer(w, bare, cv, written)?,
            K::LValueReference | K::RValueReference => {
                self.ms_reference(w, bare, cv, written)?;
            }
            K::MemberPointer => self.ms_member_pointer(w, bare, cv, written)?,
            K::Array => {
                let mut dimensions = Vec::new();
                let mut element = bare;
                while element.kind == K::Array {
                    dimensions.push(element.bound);
                    element = element.element_type().ok_or_else(unsupported)?;
                }
                w.byte(b'Y');
                w.number(dimensions.len() as i64);
                for bound in dimensions {
                    w.number(bound as i64);
                }
                self.ms_type(w, element, Qualifiers::Argument)?;
            }
            K::Function => self.ms_function_type(w, bare, false, written)?,
            K::Vector => self.ms_vector(w, bare)?,
            K::Complex => {
                let mut inner = w.nested();
                inner.put(b"?$");
                inner.source_name(b"_Complex");
                self.ms_type(
                    &mut inner,
                    bare.element_type().ok_or_else(unsupported)?,
                    Qualifiers::Argument,
                )?;
                w.byte(b'U');
                w.template_name(inner);
                w.source_name(b"__clang");
                w.byte(b'@');
            }
            _ => return Err(unsupported()),
        }
        Ok(())
    }

    /// A parameter of a function declaration whose declared type is
    /// `written`.
    pub fn ms_declared_parameter(
        &self,
        w: &mut MsWriter,
        ty: &'u SemanticType,
        written: Option<&'u SemanticType>,
    ) -> Result<(), SymbolFailure> {
        use SemanticTypeKind as K;
        let bare = ty.unqualified_type();
        // Top-level qualifiers as written also keep two parameters of one
        // type apart in the back-references.
        let (cv, form) = match written {
            Some(written) if written.kind == K::Array && bare.kind == K::Pointer => (kConst, 1),
            Some(written) => (written.cv & (kConst | kVolatile | kRestrict), 0),
            None => (0, 0),
        };
        if cv == 0 {
            return self.ms_parameter_as(w, ty, written);
        }
        let key = (std::ptr::from_ref(bare) as usize, cv | (form << 7));
        if w.repeated_argument(key) {
            return Ok(());
        }
        let start = w.len();
        match bare.kind {
            K::Pointer => self.ms_pointer(w, bare, cv, written)?,
            K::MemberPointer => self.ms_member_pointer(w, bare, cv, written)?,
            K::LValueReference | K::RValueReference => {
                self.ms_reference(w, bare, cv, written)?;
            }
            _ => self.ms_type_as(w, bare, Qualifiers::Drop, written)?,
        }
        w.argument_written(key, start);
        Ok(())
    }

    fn ms_pointer(
        &self,
        w: &mut MsWriter,
        bare: &'u SemanticType,
        cv: u8,
        written: Option<&'u SemanticType>,
    ) -> Result<(), SymbolFailure> {
        let element = bare.element_type().ok_or_else(unsupported)?;
        w.byte(pointer_letter(cv));
        self.ms_pointee(w, element, cv, written)
    }

    fn ms_reference(
        &self,
        w: &mut MsWriter,
        bare: &'u SemanticType,
        cv: u8,
        written: Option<&'u SemanticType>,
    ) -> Result<(), SymbolFailure> {
        let element = bare.element_type().ok_or_else(unsupported)?;
        w.put(if bare.kind == SemanticTypeKind::LValueReference {
            b"A"
        } else {
            b"$$Q"
        });
        self.ms_pointee(w, element, cv, written)
    }

    fn ms_member_pointer(
        &self,
        w: &mut MsWriter,
        bare: &'u SemanticType,
        cv: u8,
        written: Option<&'u SemanticType>,
    ) -> Result<(), SymbolFailure> {
        let element = bare.element_type().ok_or_else(unsupported)?;
        let written = written.and_then(|written| written.unqualified_type().element_type());
        let owner = bare
            .owner_type()
            .and_then(|owner| owner.class_entity())
            .ok_or_else(unsupported)?;
        w.byte(pointer_letter(cv));
        if element.kind == SemanticTypeKind::Function {
            w.byte(b'8');
            self.ms_qualified_class(w, owner)?;
            self.ms_function_type(w, element, true, written)?;
        } else {
            w.byte(b'E');
            if cv & kRestrict != 0 {
                w.byte(b'I');
            }
            w.byte(b'Q' + (qualifier_letter(element.cv) - b'A'));
            self.ms_qualified_class(w, owner)?;
            self.ms_type(w, element, Qualifiers::Drop)?;
        }
        Ok(())
    }

    /// The pointee of a pointer or reference with qualifiers `own`.
    fn ms_pointee(
        &self,
        w: &mut MsWriter,
        element: &'u SemanticType,
        own: u8,
        written: Option<&'u SemanticType>,
    ) -> Result<(), SymbolFailure> {
        // Of the written pointer or reference, what it points to.
        let written = written.and_then(|written| written.unqualified_type().element_type());
        if element.kind != SemanticTypeKind::Function {
            w.byte(b'E');
        }
        if own & kRestrict != 0 {
            w.byte(b'I');
        }
        self.ms_type_as(w, element, Qualifiers::Pointee, written)
    }

    /// An array variable or parameter, which is written as a pointer.
    pub fn ms_decayed_array(
        &self,
        w: &mut MsWriter,
        array: &'u SemanticType,
        written: Option<&'u SemanticType>,
    ) -> Result<(), SymbolFailure> {
        let element = array.element_type().ok_or_else(unsupported)?;
        let written = written.and_then(|written| written.unqualified_type().element_type());
        self.ms_type_as(w, element, Qualifiers::Pointee, written)
    }

    fn ms_vector(&self, w: &mut MsWriter, bare: &'u SemanticType) -> Result<(), SymbolFailure> {
        let element = bare.element_type().ok_or_else(unsupported)?;
        let element = element.unqualified_type();
        let size = if element.kind == SemanticTypeKind::Fundamental {
            u64::from(crate::fundamental_type_h::FundamentalTypeSize(
                element.fundamental,
            )) * bare.bound
        } else {
            0
        };
        let fundamental =
            (element.kind == SemanticTypeKind::Fundamental).then_some(element.fundamental);
        let intrinsic: Option<(u8, &[u8])> = match (size, fundamental) {
            (16, Some(FundamentalType::Float)) => Some((b'T', b"__m128")),
            (16, Some(FundamentalType::LongLongInt)) => Some((b'T', b"__m128i")),
            (16, Some(FundamentalType::Double)) => Some((b'U', b"__m128d")),
            (32, Some(FundamentalType::Float)) => Some((b'T', b"__m256")),
            (32, Some(FundamentalType::LongLongInt)) => Some((b'T', b"__m256i")),
            (32, Some(FundamentalType::Double)) => Some((b'U', b"__m256d")),
            (64, Some(FundamentalType::Float)) => Some((b'T', b"__m512")),
            (64, Some(FundamentalType::LongLongInt)) => Some((b'T', b"__m512i")),
            (64, Some(FundamentalType::Double)) => Some((b'U', b"__m512d")),
            (8, Some(FundamentalType::LongLongInt)) => Some((b'T', b"__m64")),
            _ => None,
        };
        if let Some((tag, name)) = intrinsic {
            w.byte(tag);
            w.source_name(name);
            w.byte(b'@');
            return Ok(());
        }
        let mut inner = w.nested();
        inner.put(b"?$");
        inner.source_name(b"__vector");
        self.ms_type(&mut inner, element, Qualifiers::Argument)?;
        inner.put(b"$0");
        inner.number(bare.bound as i64);
        w.byte(b'T');
        w.template_name(inner);
        w.source_name(b"__clang");
        w.byte(b'@');
        Ok(())
    }

    /// The class key letter and qualified name of a class type.
    pub fn ms_class_type(
        &self,
        w: &mut MsWriter,
        class: &'u ClassEntity,
    ) -> Result<(), SymbolFailure> {
        w.byte(match class.key.get() {
            TokenKind::KW_UNION => b'T',
            TokenKind::KW_STRUCT => b'U',
            _ => b'V',
        });
        self.ms_qualified_class(w, class)
    }

    /// A function parameter: a repeated one is a back-reference.
    pub fn ms_parameter(
        &self,
        w: &mut MsWriter,
        ty: &'u SemanticType,
    ) -> Result<(), SymbolFailure> {
        // A pointer's own qualifiers are part of its encoding.
        self.ms_parameter_as(w, ty, None)
    }

    fn ms_parameter_as(
        &self,
        w: &mut MsWriter,
        ty: &'u SemanticType,
        written: Option<&'u SemanticType>,
    ) -> Result<(), SymbolFailure> {
        let ty = if ty.unqualified_type().kind == SemanticTypeKind::Pointer {
            ty
        } else {
            ty.unqualified_type()
        };
        let key = (std::ptr::from_ref(ty) as usize, 0);
        if w.repeated_argument(key) {
            return Ok(());
        }
        let start = w.len();
        self.ms_type_as(w, ty, Qualifiers::Drop, written)?;
        w.argument_written(key, start);
        Ok(())
    }

    /// Calling convention, result, parameters and exception specification,
    /// after `this` qualifiers for a member function type.
    pub fn ms_function_type(
        &self,
        w: &mut MsWriter,
        ty: &'u SemanticType,
        member: bool,
        written: Option<&'u SemanticType>,
    ) -> Result<(), SymbolFailure> {
        if member {
            self.ms_this_qualifiers(w, ty);
        }
        w.byte(if ty.function_form() & kVectorcall != 0 {
            b'Q'
        } else {
            b'A'
        });
        self.ms_type(
            w,
            ty.element_type().ok_or_else(unsupported)?,
            Qualifiers::Result,
        )?;
        let written = written
            .map(SemanticType::unqualified_type)
            .filter(|written| written.kind == SemanticTypeKind::Function)
            .map_or(&[][..], |written| written.param_list());
        let parameters = ty.param_list();
        if parameters.is_empty() && !ty.variadic {
            w.byte(b'X');
        } else {
            for (i, &parameter) in parameters.iter().enumerate() {
                self.ms_declared_parameter(w, parameter, written.get(i).copied())?;
            }
            w.byte(if ty.variadic { b'Z' } else { b'@' });
        }
        w.put(if ty.is_nothrow_function() {
            b"_E"
        } else {
            b"Z"
        });
        Ok(())
    }

    /// `E` (a 64-bit `this`), the ref-qualifier and the cv-qualifiers.
    pub fn ms_this_qualifiers(&self, w: &mut MsWriter, ty: &SemanticType) {
        w.byte(b'E');
        if ty.function_cv & kRestrict != 0 {
            w.byte(b'I');
        }
        if ty.r#ref == RefQualifier::LValue {
            w.byte(b'G');
        } else if ty.r#ref == RefQualifier::RValue {
            w.byte(b'H');
        }
        w.byte(qualifier_letter(ty.function_cv));
    }

    /// The kind of an NTTP's declared type that makes it deduced.
    pub fn ms_placeholder_parameter(&self, parameter: &'u TemplateParameterEntity) -> bool {
        parameter.value_type.get().is_some_and(|ty| {
            let bare = ty.unqualified_type();
            std::ptr::eq(bare, self.analyzer().auto_placeholder())
                || std::ptr::eq(bare, self.analyzer().decltype_auto_placeholder())
        })
    }
}

pub fn unsupported() -> SymbolFailure {
    crate::microsoft_mangling_cpp::failure(c"a name the Microsoft scheme of urc does not cover")
}
