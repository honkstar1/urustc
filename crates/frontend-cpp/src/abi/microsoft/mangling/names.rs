//! Unqualified names, scopes and template arguments.

use super::types::{Qualifiers, unsupported};
use crate::entity_records_h::{
    ClassEntity, Entity, EntityKind, TemplateParameterEntity, VariableEntity,
};
use crate::function_records_h::{FunctionEntity, head_ref};
use crate::identifier_table_h::Identifier;
use crate::microsoft_writer_h::MsWriter;
use crate::program_lowering_h::UnitLowering;
use crate::semantic_graph_h::{BindingKind, Scope, ScopeKind};
use crate::semantic_types_h::{Type as SemanticType, TypeKind as SemanticTypeKind};
use crate::symbol_lowering_cpp::SymbolFailure;
use crate::template_records_h::TemplateRole;

fn unnamed_name(kind: &str, name: &Identifier) -> Vec<u8> {
    let mut unnamed = format!("<unnamed-{kind}-").into_bytes();
    unnamed.extend_from_slice(name.spelling_cstr().to_bytes());
    unnamed.push(b'>');
    unnamed
}

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    /// The scopes around a name, the innermost first, without the closing `@`.
    pub fn ms_scopes(
        &self,
        w: &mut MsWriter,
        mut scope: Option<&'u Scope>,
        local: Option<&'u Entity>,
    ) -> Result<(), SymbolFailure> {
        while let Some(current) = scope
            && current.parent.get().is_some()
        {
            match current.kind {
                ScopeKind::Namespace => {
                    let name = current.entity.get().and_then(|entity| entity.name.borrow());
                    match name {
                        Some(name) => w.source_name(name.spelling_cstr().to_bytes()),
                        None => w.source_name(b"?A0x00000000"),
                    }
                }
                ScopeKind::Class => {
                    let class = current
                        .entity
                        .get_as::<ClassEntity>()
                        .ok_or_else(unsupported)?;
                    return self.ms_class_and_scopes(w, class);
                }
                ScopeKind::Enum => {
                    let entity = current.entity.get().ok_or_else(unsupported)?;
                    self.ms_unqualified_type_name(w, entity)?;
                    return self.ms_scopes(w, entity.owner.get(), Some(entity));
                }
                ScopeKind::Function | ScopeKind::Block => {
                    let mut function = Some(current);
                    while let Some(inner) = function
                        && inner.kind != ScopeKind::Function
                    {
                        function = inner.parent.get();
                    }
                    let function = function
                        .and_then(|scope| scope.entity.get_as::<FunctionEntity>())
                        .ok_or_else(unsupported)?;
                    let number = local.map_or(1, |entity| self.ms_scope_number(entity));
                    w.byte(b'?');
                    w.number(i64::from(number));
                    w.byte(b'?');
                    // The function's own name ends the chain.
                    return self.ms_function_symbol(w, function);
                }
                _ => {}
            }
            scope = current.parent.get();
        }
        Ok(())
    }

    /// A class's name and scopes, with the closing `@`.
    pub fn ms_qualified_class(
        &self,
        w: &mut MsWriter,
        class: &'u ClassEntity,
    ) -> Result<(), SymbolFailure> {
        self.ms_class_and_scopes(w, class)?;
        w.byte(b'@');
        Ok(())
    }

    /// An enumeration's name and scopes, with the closing `@`.
    pub fn ms_entity_name(
        &self,
        w: &mut MsWriter,
        entity: &'u Entity,
    ) -> Result<(), SymbolFailure> {
        self.ms_unqualified_type_name(w, entity)?;
        self.ms_scopes(w, entity.owner.get(), Some(entity))?;
        w.byte(b'@');
        Ok(())
    }

    fn ms_unqualified_type_name(
        &self,
        w: &mut MsWriter,
        entity: &'u Entity,
    ) -> Result<(), SymbolFailure> {
        match entity.name.borrow() {
            Some(name) => w.source_name(name.spelling_cstr().to_bytes()),
            None => w.source_name(&self.ms_unnamed_name(entity)),
        }
        Ok(())
    }

    /// An unnamed type goes by the first name declared with it (a variable,
    /// member or typedef), or else its first enumerator, or else a number.
    fn ms_unnamed_name(&self, entity: &'u Entity) -> Vec<u8> {
        if let Some(name) = self.ms_unnamed_declarator(entity) {
            return unnamed_name("type", name);
        }
        // A member's declarator is not noted: find it in the scope.
        let mut enumerator = None;
        let mut binding = entity.owner.get().and_then(|scope| scope.bindings.get());
        while let Some(current) = binding {
            binding = current.next.get();
            let mut ty = current.r#type.get();
            while let Some(outer) = ty
                && let Some(element) = outer.unqualified_type().element_type()
            {
                ty = Some(element);
            }
            let declares = ty
                .and_then(|ty| ty.unqualified_type().entity.get())
                .is_some_and(|named| std::ptr::eq(named, entity));
            if declares
                && let Some(name) = current.entity.get().and_then(|entity| entity.name.borrow())
            {
                if current.kind != BindingKind::Enumerator {
                    return unnamed_name("type", name);
                }
                enumerator.get_or_insert(name);
            }
        }
        match enumerator {
            Some(name) => unnamed_name("enum", name),
            None => format!("<unnamed-type-$S{}>", self.ms_unnamed_serial(entity)).into_bytes(),
        }
    }

    /// A class's name and scopes, without the closing `@`. A closure is
    /// named after the variable or member its initializer is in, and one in
    /// a default argument is in the function's scope.
    fn ms_class_and_scopes(
        &self,
        w: &mut MsWriter,
        class: &'u ClassEntity,
    ) -> Result<(), SymbolFailure> {
        let scope = class.base.owner.get();
        if self.closure_call(class).is_none() {
            self.ms_class_name(w, class)?;
            return self.ms_scopes(w, scope, Some(&class.base));
        }
        let lambda = self.ms_lambda_name(class);
        let name = match lambda.default_argument {
            0 => format!("<lambda_{}>", lambda.number),
            parameter => format!("<lambda_{parameter}_{}>", lambda.number),
        };
        w.source_name(name.as_bytes());
        if let Some(context) = lambda.context {
            if let Some(function) = context.downcast::<FunctionEntity>().map(|f| f.get()) {
                w.put(b"?0?");
                return self.ms_function_symbol(w, function);
            }
            if let Some(variable) = context.downcast::<VariableEntity>().map(|v| v.get()) {
                self.ms_variable_name(w, variable)?;
            }
        }
        // A closure takes no scope number of its own.
        self.ms_scopes(w, scope, None)
    }

    /// A class's own name: an identifier or a template-id.
    fn ms_class_name(&self, w: &mut MsWriter, class: &'u ClassEntity) -> Result<(), SymbolFailure> {
        if let Some(facts) = class.templ.get()
            && facts.role.get() == TemplateRole::Specialization
            && let Some(pattern) = facts.pattern.get()
        {
            // The name is written in a context of its own, so it is the same
            // wherever the class appears. Writing it again at each use would
            // repeat all the names nested in it.
            let key = std::ptr::from_ref(class).addr();
            if let Some(written) = self.ms_unit_.ms_template_ids_.borrow().get(&key) {
                w.source_name(written);
                return Ok(());
            }
            let head = pattern.templ.get().and_then(|templ| templ.head.get());
            let name = class
                .base
                .name
                .borrow()
                .ok_or_else(unsupported)?
                .spelling_cstr()
                .to_bytes();
            let mut inner = w.nested();
            inner.put(b"?$");
            inner.source_name(name);
            self.ms_template_arguments(
                &mut inner,
                head.map_or(&[], |head| head.parameter_list()),
                facts.argument_types().unwrap_or(&[]),
            )?;
            let written = inner.into_bytes();
            w.source_name(&written);
            self.ms_unit_
                .ms_template_ids_
                .borrow_mut()
                .insert(key, written.into_boxed_slice());
            return Ok(());
        }
        self.ms_unqualified_type_name(w, &class.base)
    }

    pub fn ms_template_arguments<T: Copy + Into<Option<&'u SemanticType>>>(
        &self,
        w: &mut MsWriter,
        parameters: &[&'u TemplateParameterEntity],
        arguments: &[T],
    ) -> Result<(), SymbolFailure> {
        let mut after_pack = false;
        for (i, &argument) in arguments.iter().enumerate() {
            let argument: &'u SemanticType = argument.into().ok_or_else(unsupported)?;
            let parameter = parameters.get(i).or_else(|| parameters.last()).copied();
            if argument.kind == SemanticTypeKind::Pack {
                if after_pack {
                    w.put(b"$$Z");
                }
                after_pack = true;
                if argument.param_count() == 0 {
                    let value = parameter.is_some_and(|p| p.non_type.get());
                    w.put(if value { b"$S" } else { b"$$V" });
                }
                for &element in argument.param_list() {
                    self.ms_template_argument(w, parameter, element)?;
                }
            } else {
                after_pack = false;
                self.ms_template_argument(w, parameter, argument)?;
            }
        }
        Ok(())
    }

    fn ms_template_argument(
        &self,
        w: &mut MsWriter,
        parameter: Option<&'u TemplateParameterEntity>,
        argument: &'u SemanticType,
    ) -> Result<(), SymbolFailure> {
        match argument.kind {
            SemanticTypeKind::Value => self.ms_value_argument(w, parameter, argument),
            SemanticTypeKind::Template => {
                let entity = argument.entity.get().ok_or_else(unsupported)?;
                let class = (entity.kind() == EntityKind::Class)
                    .then(|| entity.r#type.get())
                    .flatten()
                    .and_then(|ty| ty.entity.get_as::<ClassEntity>());
                if let Some(class) = class {
                    self.ms_class_type(w, class)
                } else {
                    w.put(b"$$Y");
                    self.ms_entity_name(w, entity)
                }
            }
            _ => self.ms_type(w, argument, Qualifiers::Argument),
        }
    }

    /// A function template specialization's name with its arguments.
    pub fn ms_function_template_name(
        &self,
        w: &mut MsWriter,
        inner: &mut MsWriter,
        primary: &'u FunctionEntity,
        arguments: &[&'u SemanticType],
    ) -> Result<(), SymbolFailure> {
        let head = head_ref(primary).ok_or_else(unsupported)?;
        self.ms_template_arguments(inner, head.parameter_list(), arguments)?;
        w.function_template_name(std::mem::take(inner));
        Ok(())
    }
}
