//! Names of the x86_64-pc-windows-msvc target (Microsoft's decorated names,
//! as clang writes them).

#[path = "mangling/names.rs"]
mod names;
#[path = "mangling/special.rs"]
pub mod special;
#[path = "mangling/types.rs"]
mod types;
#[path = "mangling/values.rs"]
mod values;

use types::{Qualifiers, qualifier_letter, unsupported};

use super::entity_records_h::{ClassEntity, Entity, TemplateParameterEntity, VariableEntity};
use super::function_records_h::{
    FunctionEntity, IsLiteralOperator, arguments_slice, kLiteralOperatorPrefix,
};
use super::microsoft_writer_h::MsWriter;
use super::program_lowering_h::{EntryVariant, LoweringError, UnitLowering};
use super::semantic_graph_h::{Binding, Scope, ScopeKind};
use super::semantic_types_h::{
    Access, Type as SemanticType, TypeKind as SemanticTypeKind, kRestrict, kVectorcall,
};
use super::symbol_lowering_cpp::{LinkageScope, SymbolFailure};
use super::token_kind_h::TokenKind;
use crate::compat::byte_string::ByteString;

/// The declarations that a search reads before it asks a scope's index.
const SHORT_SCOPE: usize = 16;

/// The first declaration of each entity of a scope, as far as it was read.
#[derive(Default)]
pub struct DeclaredEntities<'u> {
    first: std::collections::HashMap<usize, &'u Binding>,
    last: Option<&'u Binding>,
}

impl<'u> DeclaredEntities<'u> {
    fn find(&mut self, scope: &'u Scope, entity: *const Entity) -> Option<&'u Binding> {
        let mut next = match self.last {
            Some(last) => last.next.get(),
            None => scope.bindings.get(),
        };
        while let Some(current) = next {
            if let Some(bound) = current.entity.get() {
                self.first
                    .entry(std::ptr::from_ref(bound).addr())
                    .or_insert(current);
            }
            self.last = Some(current);
            next = current.next.get();
        }
        self.first.get(&entity.addr()).copied()
    }
}

pub fn failure(message: &'static std::ffi::CStr) -> SymbolFailure {
    match LoweringError::new(0, message) {
        Ok(error) => error.into(),
        Err(error) => error.into(),
    }
}

fn operator_code(token: TokenKind, array: bool) -> Option<&'static [u8]> {
    use TokenKind as T;
    Some(match token {
        T::KW_NEW if array => b"?_U",
        T::KW_NEW => b"?2",
        T::KW_DELETE if array => b"?_V",
        T::KW_DELETE => b"?3",
        T::OP_ASS => b"?4",
        T::OP_RSHIFT => b"?5",
        T::OP_LSHIFT => b"?6",
        T::OP_LNOT => b"?7",
        T::OP_EQ => b"?8",
        T::OP_NE => b"?9",
        T::OP_LSQUARE => b"?A",
        T::OP_ARROW => b"?C",
        T::OP_STAR => b"?D",
        T::OP_INC => b"?E",
        T::OP_DEC => b"?F",
        T::OP_MINUS => b"?G",
        T::OP_PLUS => b"?H",
        T::OP_AMP => b"?I",
        T::OP_ARROWSTAR => b"?J",
        T::OP_DIV => b"?K",
        T::OP_MOD => b"?L",
        T::OP_LT => b"?M",
        T::OP_LE => b"?N",
        T::OP_GT => b"?O",
        T::OP_GE => b"?P",
        T::OP_COMMA => b"?Q",
        T::OP_LPAREN => b"?R",
        T::OP_COMPL => b"?S",
        T::OP_XOR => b"?T",
        T::OP_BOR => b"?U",
        T::OP_LAND => b"?V",
        T::OP_LOR => b"?W",
        T::OP_STARASS => b"?X",
        T::OP_PLUSASS => b"?Y",
        T::OP_MINUSASS => b"?Z",
        T::OP_DIVASS => b"?_0",
        T::OP_MODASS => b"?_1",
        T::OP_RSHIFTASS => b"?_2",
        T::OP_LSHIFTASS => b"?_3",
        T::OP_BANDASS => b"?_4",
        T::OP_BORASS => b"?_5",
        T::OP_XORASS => b"?_6",
        T::OP_SPACESHIP => b"?__M",
        T::KW_CO_AWAIT => b"?__L",
        _ => return None,
    })
}

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    /// The access of a member, from the class scope's declarations.
    fn ms_access(&self, scope: Option<&'u Scope>, entity: *const Entity) -> Access {
        self.ms_binding(scope, entity)
            .map_or(Access::Public, |binding| binding.access.get())
    }

    /// The declaration of a function, or for a specialization or an
    /// instantiated member, of the template it comes from.
    fn ms_declaration(&self, function: &'u FunctionEntity) -> Option<&'u Binding> {
        // A member template's declaration is in the scope of its template
        // parameters.
        let own = |declared: &'u FunctionEntity| {
            let entity = std::ptr::from_ref(&declared.base).cast();
            self.ms_binding(declared.template_parameters.get(), entity)
                .or_else(|| self.ms_binding(declared.base.owner.get(), entity))
                .or_else(|| self.ms_binding(function.base.owner.get(), entity))
        };
        own(function)
            .or_else(|| function.primary.get().and_then(own))
            .or_else(|| {
                function
                    .templ
                    .get()
                    .and_then(|templ| templ.pattern.get())
                    .and_then(own)
            })
            .or_else(|| {
                function
                    .primary
                    .get()
                    .and_then(|primary| primary.templ.get())
                    .and_then(|templ| templ.pattern.get())
                    .and_then(own)
            })
    }

    fn ms_function_access(&self, function: &'u FunctionEntity) -> Access {
        let access = self
            .ms_declaration(function)
            .map_or(Access::Public, |binding| binding.access.get());
        let Some(primary) = function.primary.get() else {
            return access;
        };
        if access != Access::Public {
            return access;
        }
        // An out-of-class definition replaced the template's parameter
        // scope; the class still holds its first declaration's.
        let entity = std::ptr::from_ref(&primary.base).cast();
        let mut child = function
            .base
            .owner
            .get()
            .and_then(|scope| scope.children.get());
        while let Some(scope) = child {
            if scope.kind == ScopeKind::TemplateParameters
                && let Some(binding) = self.ms_binding(Some(scope), entity)
                && binding.access.get() != Access::Public
            {
                return binding.access.get();
            }
            child = scope.next_sibling.get();
        }
        access
    }

    /// For a closure's scope, whether its lambda has no trailing return type.
    fn ms_deducing_lambda(&self, scope: Option<&'u Scope>) -> Option<bool> {
        scope
            .and_then(|scope| scope.entity.get_as::<ClassEntity>())
            .and_then(|class| {
                self.unit_graph()
                    .closure_facts_ref(std::ptr::from_ref(class))
            })
            .map(|facts| facts.deduces_result())
    }

    /// The first declaration of an entity in a scope.
    fn ms_binding(&self, scope: Option<&'u Scope>, entity: *const Entity) -> Option<&'u Binding> {
        let scope = scope?;
        let mut binding = scope.bindings.get();
        for _ in 0..SHORT_SCOPE {
            let current = binding?;
            if current
                .entity
                .get()
                .is_some_and(|bound| std::ptr::eq(bound, entity))
            {
                return Some(current);
            }
            binding = current.next.get();
        }
        // The global scope and large namespaces are asked for every symbol.
        self.ms_unit_
            .ms_declared_
            .borrow_mut()
            .entry(std::ptr::from_ref(scope).addr())
            .or_default()
            .find(scope, entity)
    }

    /// The symbol of a function with C++ linkage.
    pub fn ms_function_object(
        &self,
        function: &'u FunctionEntity,
        variant: EntryVariant,
    ) -> Result<ByteString, SymbolFailure> {
        let mut w = MsWriter::default();
        if variant == EntryVariant::Deleting {
            self.ms_function(&mut w, function, variant, b"?_G", None)?;
        } else {
            self.ms_function(&mut w, function, variant, b"?1", None)?;
        }
        let name = w.finish();
        Ok(ByteString::from_bytes(&name)?)
    }

    /// The name of a variable of `owner`: for a local static the function, for
    /// a block's `extern` declaration the namespace.
    pub fn ms_variable_object(
        &self,
        variable: &'u VariableEntity,
        owner: Option<&'u Scope>,
    ) -> Result<ByteString, SymbolFailure> {
        let mut w = MsWriter::default();
        self.ms_variable_symbol(&mut w, variable, owner)?;
        let name = w.finish();
        Ok(ByteString::from_bytes(&name)?)
    }

    /// `??_D` or `??_F`: a member `void()` with the access of `function`, the
    /// destructor or constructor it serves.
    pub fn ms_member_helper(
        &self,
        w: &mut MsWriter,
        prefix: &[u8],
        function: &'u FunctionEntity,
    ) -> Result<(), SymbolFailure> {
        w.put(prefix);
        let class = crate::vftables_cpp::owner_class(function);
        self.ms_qualified_class(w, class)?;
        w.byte(match self.ms_function_access(function) {
            Access::Private => b'A',
            Access::Protected => b'I',
            _ => b'Q',
        });
        w.put(b"EAAXXZ");
        Ok(())
    }

    /// A function's whole decorated name, also where it stands in another one.
    pub fn ms_function_symbol(
        &self,
        w: &mut MsWriter,
        function: &'u FunctionEntity,
    ) -> Result<(), SymbolFailure> {
        self.ms_function(w, function, EntryVariant::Complete, b"?1", None)
    }

    /// `destructor` is the code a destructor is named by; `adjustor` makes
    /// the name that of a thunk.
    fn ms_function(
        &self,
        w: &mut MsWriter,
        function: &'u FunctionEntity,
        variant: EntryVariant,
        destructor: &[u8],
        adjustor: Option<special::Adjustor>,
    ) -> Result<(), SymbolFailure> {
        // A local type in its own function's signature would name itself
        // without end.
        if w.depth >= 32 {
            return Err(unsupported());
        }
        w.depth += 1;
        let written = self.ms_function_body(w, function, variant, destructor, adjustor);
        w.depth -= 1;
        written
    }

    fn ms_function_body(
        &self,
        w: &mut MsWriter,
        function: &'u FunctionEntity,
        variant: EntryVariant,
        destructor: &[u8],
        adjustor: Option<special::Adjustor>,
    ) -> Result<(), SymbolFailure> {
        w.byte(b'?');
        if (function.c_linkage.get() && !function.overloadable().get())
            || crate::symbol_lowering_cpp::IsPlainEntry(function, function.base.name.borrow(), true)
        {
            w.source_name(
                function
                    .base
                    .name
                    .borrow()
                    .ok_or_else(unsupported)?
                    .spelling_cstr()
                    .to_bytes(),
            );
            w.put(b"@9");
            return Ok(());
        }
        let primary = if !function.primary.is_null() && !arguments_slice(function).is_empty() {
            function.primary.get()
        } else {
            None
        };
        let ty: &'u SemanticType = function
            .base
            .r#type
            .get()
            .ok_or_else(unsupported)?
            .canonical_type();

        if let Some(primary) = primary {
            let mut inner = w.nested();
            inner.put(b"?$");
            self.ms_unqualified_function(&mut inner, function, destructor)?;
            self.ms_function_template_name(w, &mut inner, primary, arguments_slice(function))?;
        } else {
            self.ms_unqualified_function(w, function, destructor)?;
        }
        // A block's declaration of a function names one of the namespace.
        let owner = LinkageScope(function.base.owner.get());
        self.ms_scopes(w, owner, Some(&function.base))?;
        w.byte(b'@');

        let member =
            owner.is_some_and(|scope| scope.kind == ScopeKind::Class) && function.member.get();
        let allocation = function.is_operator.get()
            && matches!(
                function.operator_token.get(),
                TokenKind::KW_NEW | TokenKind::KW_DELETE
            );
        let explicit_object = function.explicit_object().get();
        let is_static = function.is_static.get() || allocation || explicit_object;
        let deleting = function.destructor.get() && variant == EntryVariant::Deleting;
        // A closure's call operator, and the static invoker behind its
        // conversion to a function pointer.
        let invoker = is_static
            && !function.is_operator.get()
            && function
                .base
                .name
                .borrow()
                .is_some_and(|name| name.spelling_cstr().to_bytes() == b"__invoke");
        let call =
            function.is_operator.get() && function.operator_token.get() == TokenKind::OP_LPAREN;
        let lambda = (call || invoker)
            .then(|| self.ms_deducing_lambda(owner))
            .flatten();
        if member {
            let access = match self.ms_function_access(function) {
                _ if invoker && lambda.is_some() => Access::Private,
                access => access,
            };
            let access = match access {
                Access::Private => 0,
                Access::Protected => 8,
                _ => 16,
            };
            let kind = if is_static {
                2
            } else if function.is_virtual.get() {
                4
            } else {
                0
            };
            match adjustor {
                Some(adjustor) => {
                    let mut offset = adjustor.offset.wrapping_neg();
                    if let Some(vtordisp) = adjustor.vtordisp {
                        w.byte(b'$');
                        if let Some((back, slot)) = vtordisp.base {
                            w.put(&[b'R', b'0' + access / 4]);
                            w.number(i64::from(back as u32));
                            w.number(slot.into());
                            offset = adjustor.offset;
                        } else {
                            w.byte(b'0' + access / 4);
                        }
                        w.number(i64::from(vtordisp.at as u32));
                    } else {
                        w.byte(b'G' + access);
                    }
                    w.number(i64::from(offset as u32));
                }
                None => w.byte(b'A' + access + kind),
            }
            if !is_static {
                self.ms_this_qualifiers(w, ty);
            }
        } else {
            w.byte(b'Y');
        }
        w.byte(if ty.function_form() & kVectorcall != 0 {
            b'Q'
        } else {
            b'A'
        });
        if deleting {
            w.put(b"PEAXI@Z");
            return Ok(());
        }
        if function.constructor.get() || function.destructor.get() {
            w.byte(b'@');
        } else {
            let deduced = function.placeholder_result.get()
                || primary.is_some_and(|primary| primary.placeholder_result.get());
            if lambda.is_some_and(|deducing| !deducing && !deduced) {
                // A lambda's written result type is not part of the name.
                w.byte(b'@');
            } else if lambda.is_some() {
                let written = self
                    .ms_declaration(primary.unwrap_or(function))
                    .and_then(|binding| binding.r#type.get())
                    .and_then(|ty| ty.canonical_type().element_type());
                let decltype_auto = written.is_some_and(|written| {
                    std::ptr::eq(
                        written.unqualified_type(),
                        self.analyzer().decltype_auto_placeholder(),
                    )
                });
                w.put(if decltype_auto {
                    b"?A?<decltype-auto>@@"
                } else {
                    b"?A?<auto>@@"
                });
            } else if deduced && !function.conversion.get() {
                // The deduced type is never part of the name: it could be
                // local to the function. A specialization shows the written
                // type, placeholder and all.
                match primary {
                    None => w.byte(b'@'),
                    Some(primary) => {
                        let written = primary
                            .templ
                            .get()
                            .and_then(|templ| templ.definition_type.get())
                            .or_else(|| primary.base.r#type.get())
                            .and_then(|ty| ty.canonical_type().element_type())
                            .ok_or_else(unsupported)?;
                        self.ms_type(w, written, Qualifiers::Result)?;
                    }
                }
            } else {
                let result = ty.element_type().ok_or_else(unsupported)?;
                self.ms_type(w, result, Qualifiers::Result)?;
            }
        }
        // Arrays and qualified pointers show in a declaration's name as
        // written, which the adjusted function type does not keep.
        let declared = self
            .ms_declaration(primary.unwrap_or(function))
            .and_then(|binding| binding.r#type.get())
            .map_or(&[][..], |ty| ty.param_list());
        let parameters = ty.param_list();
        if parameters.is_empty() && !ty.variadic {
            w.byte(b'X');
        } else {
            for (i, &parameter) in parameters.iter().enumerate() {
                let written = declared.get(i).copied();
                let written = match written {
                    // A qualified one stays as written: it repeats no
                    // other parameter.
                    Some(written)
                        if primary.is_some()
                            && written.kind == SemanticTypeKind::TemplateParameter
                            && written.cv == 0 =>
                    {
                        arguments_slice(function)
                            .get(
                                written
                                    .entity
                                    .get_as::<TemplateParameterEntity>()
                                    .map_or(usize::MAX, |entity| entity.index.get() as usize),
                            )
                            .copied()
                    }
                    written => written,
                };
                if explicit_object && i == 0 {
                    w.put(b"_V");
                }
                self.ms_declared_parameter(w, parameter, written)?;
            }
            w.byte(if ty.variadic { b'Z' } else { b'@' });
        }
        w.byte(b'Z');
        Ok(())
    }

    fn ms_unqualified_function(
        &self,
        w: &mut MsWriter,
        function: &'u FunctionEntity,
        destructor: &[u8],
    ) -> Result<(), SymbolFailure> {
        if function.constructor.get() {
            w.put(b"?0");
        } else if function.destructor.get() {
            w.put(destructor);
        } else if function.conversion.get() {
            w.put(b"?B");
        } else if function.is_operator.get() {
            let code = operator_code(function.operator_token.get(), function.operator_array.get())
                .ok_or_else(unsupported)?;
            w.put(code);
        } else if IsLiteralOperator(function) {
            let name = function.base.name.borrow().ok_or_else(unsupported)?;
            w.put(b"?__K");
            w.source_name(
                name.spelling_suffix_cstr(kLiteralOperatorPrefix.len() - 1)
                    .to_bytes(),
            );
        } else {
            let name = function.base.name.borrow().ok_or_else(unsupported)?;
            w.source_name(name.spelling_cstr().to_bytes());
        }
        Ok(())
    }

    /// A variable's own name: an identifier or a template-id.
    pub fn ms_variable_name(
        &self,
        w: &mut MsWriter,
        variable: &'u VariableEntity,
    ) -> Result<(), SymbolFailure> {
        let name = variable.base.name.borrow();
        let name = name.map_or(&b"$unnamed"[..], |name| name.spelling_cstr().to_bytes());
        let specialization = variable
            .templ
            .get()
            .and_then(crate::template_records_h::VariableTemplateFacts::argument_types);
        if let Some(arguments) = specialization {
            let mut inner = w.nested();
            inner.put(b"?$");
            inner.source_name(name);
            self.ms_template_arguments(&mut inner, &[], arguments)?;
            w.template_name(inner);
        } else {
            w.source_name(name);
        }
        Ok(())
    }

    /// A variable's whole decorated name, also where it stands in another one.
    pub fn ms_variable_symbol(
        &self,
        w: &mut MsWriter,
        variable: &'u VariableEntity,
        owner: Option<&'u Scope>,
    ) -> Result<(), SymbolFailure> {
        let name = variable
            .base
            .name
            .borrow()
            .map(|name| name.spelling_cstr().to_bytes());
        if variable.c_linkage.get()
            && let Some(name) = name
        {
            w.put(name);
            return Ok(());
        }
        w.byte(b'?');
        self.ms_variable_name(w, variable)?;
        self.ms_scopes(w, owner, Some(&variable.base))?;
        w.byte(b'@');
        let storage = match owner.map(|scope| scope.kind) {
            Some(ScopeKind::Class) => {
                match self.ms_access(owner, std::ptr::from_ref(&variable.base).cast()) {
                    Access::Private => b'0',
                    Access::Protected => b'1',
                    _ => b'2',
                }
            }
            Some(ScopeKind::Function | ScopeKind::Block) => b'4',
            _ => b'3',
        };
        w.byte(storage);
        let ty: &'u SemanticType = variable
            .base
            .r#type
            .get()
            .ok_or_else(unsupported)?
            .canonical_type();
        let written = self
            .ms_binding(owner, std::ptr::from_ref(&variable.base).cast())
            .and_then(|binding| binding.r#type.get());
        match ty.unqualified_type().kind {
            SemanticTypeKind::Array => {
                let bare = ty.unqualified_type();
                let element = bare.element_type().ok_or_else(unsupported)?;
                let mut innermost = element;
                while innermost.kind == SemanticTypeKind::Array {
                    innermost = innermost.element_type().ok_or_else(unsupported)?;
                }
                let cv = ty.cv | innermost.cv;
                w.byte(if cv & crate::semantic_types_h::kConst != 0 {
                    b'Q'
                } else {
                    b'P'
                });
                self.ms_decayed_array(w, bare, written)?;
                w.byte(if element.kind == SemanticTypeKind::Array {
                    b'A'
                } else {
                    qualifier_letter(cv)
                });
            }
            SemanticTypeKind::Pointer
            | SemanticTypeKind::LValueReference
            | SemanticTypeKind::RValueReference => {
                self.ms_type_as(w, ty, Qualifiers::Drop, written)?;
                w.byte(b'E');
                if ty.cv & kRestrict != 0 {
                    w.byte(b'I');
                }
                // An array pointee has its element's qualifiers.
                let mut pointee = ty
                    .unqualified_type()
                    .element_type()
                    .ok_or_else(unsupported)?;
                while pointee.kind == SemanticTypeKind::Array {
                    pointee = pointee.element_type().ok_or_else(unsupported)?;
                }
                w.byte(qualifier_letter(pointee.cv));
            }
            SemanticTypeKind::MemberPointer => {
                self.ms_type_as(w, ty, Qualifiers::Drop, written)?;
                let bare = ty.unqualified_type();
                let pointee = bare.element_type().ok_or_else(unsupported)?;
                let class = bare
                    .owner_type()
                    .and_then(|owner| owner.class_entity())
                    .ok_or_else(unsupported)?;
                w.byte(b'E');
                if ty.cv & kRestrict != 0 {
                    w.byte(b'I');
                }
                w.byte(b'Q' + (qualifier_letter(pointee.cv) - b'A'));
                self.ms_qualified_class(w, class)?;
            }
            _ => {
                self.ms_type(w, ty, Qualifiers::Drop)?;
                w.byte(qualifier_letter(ty.cv));
            }
        }
        Ok(())
    }
}
