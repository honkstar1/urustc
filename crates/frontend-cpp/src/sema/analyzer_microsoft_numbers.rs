//! What Microsoft names of local entities need from the analyzer (msvc
//! target only): the scope number of each entity with a per-function number,
//! the name an unnamed tag is spelled with, and the declaration a closure's
//! initializer or default argument belongs to.
use super::analyzer_h::{Analyzer, AnalyzerFailure};
use super::ast_declarations_h::{Decl, DeclKind, SimpleDecl};
use super::ast_expressions_h::ExprKind;
use super::ast_types_h::{DeclSpecKind, Initializer};
use super::conversions_h::ClassOfRef;
use super::entity_records_h::{Entity, VariableEntity};
use super::function_records_h::FunctionEntity;
use super::identifier_table_h::Identifier;
use super::pointer_map_h::PointerMap;
use super::semantic_graph_h::{Scope, ScopeKind};
use super::semantic_types_h::{Type, TypeKind};
use crate::compat::BadAlloc;
use crate::compat::arena_h::ArenaNode;
use crate::compat::derived::GraphRef;
use crate::compat::node::Node;
use crate::compat::reentrant::Slot;
use std::cell::Cell;
use std::ptr;

/// What the analyzer notes for the mangler, by the entity's address.
pub struct MsNameNumbers<'g> {
    /// The scope number of the declaration statement being analyzed.
    pub(crate) current_scope: Cell<u16>,
    /// The variable whose initializer is being analyzed.
    pub(crate) current_variable: Cell<Option<GraphRef<'g, Entity>>>,
    pub(crate) local_scopes: Slot<PointerMap>,
    pub(crate) static_counts: Slot<PointerMap>,
    pub(crate) static_index: Slot<PointerMap>,
    pub(crate) tag_names: Slot<Vec<&'g Identifier>>,
    pub(crate) tag_index: Slot<PointerMap>,
    /// Per closure: context, parameter counted from the last, shared.
    pub(crate) closure_contexts: Slot<Vec<(GraphRef<'g, Entity>, u32, bool)>>,
    pub(crate) closure_index: Slot<PointerMap>,
}

impl Default for MsNameNumbers<'_> {
    fn default() -> Self {
        Self {
            current_scope: Cell::new(0),
            current_variable: Cell::new(None),
            local_scopes: Slot::new(PointerMap::new()),
            static_counts: Slot::new(PointerMap::new()),
            static_index: Slot::new(PointerMap::new()),
            tag_names: Slot::new(Vec::new()),
            tag_index: Slot::new(PointerMap::new()),
            closure_contexts: Slot::new(Vec::new()),
            closure_index: Slot::new(PointerMap::new()),
        }
    }
}

impl<'a> Analyzer<'a> {
    /// The scope number of a block declaration statement, while it is analyzed.
    pub(super) fn ms_declaration_statement(
        &self,
        decl: Node<'a, Decl>,
        scope: ArenaNode<'a, Scope>,
        number: u16,
    ) -> Result<(), AnalyzerFailure> {
        let Some(names) = self.graph_.ms_names.as_deref() else {
            return self.declaration(decl, scope);
        };
        let enclosing = names.current_scope.replace(number);
        let mut result = self.declaration(decl, scope);
        if result.is_ok() {
            result = self.ms_note_tag_name(decl).map_err(Into::into);
        }
        names.current_scope.set(enclosing);
        result
    }

    /// A local entity that takes a per-function number.
    pub(super) fn ms_note_local(&self, entity: &'a Entity) -> Result<(), BadAlloc> {
        if let Some(names) = self.graph_.ms_names.as_deref()
            && names.current_scope.get() != 0
        {
            let identity = ptr::from_ref(entity).cast();
            let number = u32::from(names.current_scope.get());
            names.local_scopes.set(identity, number)?;
        }
        Ok(())
    }

    /// A local static: besides its scope number, its place among the
    /// function's statics of the same storage duration, from 0 in
    /// declaration order, which its guard is numbered with. (Statics of
    /// discarded statements are not analyzed and so not counted.)
    pub(super) fn ms_note_static(
        &self,
        variable: &'a VariableEntity,
        thread_local: bool,
    ) -> Result<(), BadAlloc> {
        let Some(names) = self.graph_.ms_names.as_deref() else {
            return Ok(());
        };
        self.ms_note_local(&variable.base)?;
        let Some(function) = self.with_body_ref(|body| body.function).flatten() else {
            return Ok(());
        };
        let counts = &names.static_counts;
        let function = ptr::from_ref(function).cast();
        let known = counts.find(function);
        let known = if known == PointerMap::kMissing {
            0
        } else {
            known
        };
        let shift = if thread_local { 16 } else { 0 };
        counts.set(function, known + (1 << shift))?;
        names
            .static_index
            .set(ptr::from_ref(variable).cast(), known >> shift & 0xffff)
    }

    /// The first declarator (or enumerator) of an unnamed class or
    /// enumeration, which the reference compiler spells the type with.
    pub(super) fn ms_note_tag_name(&self, decl: Node<'a, Decl>) -> Result<(), BadAlloc> {
        let Some(names) = self.graph_.ms_names.as_deref() else {
            return Ok(());
        };
        if decl.kind != DeclKind::Simple {
            return Ok(());
        }
        let simple = decl.cast::<SimpleDecl>().get();
        let tag = simple.specifiers.iter().any(|specifier| {
            specifier.kind == DeclSpecKind::Class || specifier.kind == DeclSpecKind::Enum
        });
        if !tag {
            return Ok(());
        }
        let Some(declarator) = simple.declarators.iter().next() else {
            return Ok(());
        };
        let Some(entity) = declarator
            .declared
            .get()
            .and_then(|binding| binding.entity.get())
        else {
            return Ok(());
        };
        let Some(name) = entity.name.borrow() else {
            return Ok(());
        };
        let mut ty = entity.r#type.get();
        while let Some(current) = ty {
            if matches!(current.kind, TypeKind::Class | TypeKind::Enum) {
                if let Some(tag) = current.entity.get()
                    && tag.name.get().is_null()
                {
                    let identity = ptr::from_ref(tag).cast();
                    let known = names.tag_names.len();
                    names.tag_index.set(identity, known as u32)?;
                    names.tag_names.push(name)?;
                }
                break;
            }
            ty = current.element_type();
        }
        Ok(())
    }

    /// The variable whose initializer is analyzed from now on (msvc only);
    /// gives back the enclosing one, for the caller to restore.
    pub(super) fn ms_enter_variable(
        &self,
        variable: ArenaNode<'a, VariableEntity>,
    ) -> Option<GraphRef<'a, Entity>> {
        let names = self.graph_.ms_names.as_deref()?;
        names
            .current_variable
            .replace(Some(variable.as_graph_ref().upcast()))
    }

    pub(super) fn ms_leave_variable(&self, enclosing: Option<GraphRef<'a, Entity>>) {
        if let Some(names) = self.graph_.ms_names.as_deref() {
            names.current_variable.set(enclosing);
        }
    }

    /// `auto x = [..] {..}`: the closure was made while the type was
    /// deduced, before there was a variable to note it with.
    pub(super) fn ms_note_deduced_closure(
        &self,
        ty: &'a Type,
        initializer: &'a Initializer,
    ) -> Result<(), BadAlloc> {
        let outside = self.with_body_ref(|body| body.function).flatten().is_none();
        if let Some(names) = self.graph_.ms_names.as_deref()
            && outside
            && initializer
                .expression
                .get()
                .is_some_and(|value| value.kind == ExprKind::Lambda)
            && let Some(closure) = ClassOfRef(ty)
        {
            let closure = ptr::from_ref(closure).cast();
            if names.closure_index.find(closure) == PointerMap::kMissing {
                self.ms_note_closure(closure, None, 0, true)?;
            }
        }
        Ok(())
    }

    /// The variable, member or function whose initializer or default
    /// argument holds a closure. `outside_functions`: the closure is in no
    /// function body.
    pub(super) fn ms_note_closure(
        &self,
        closure: *const std::ffi::c_void,
        context: Option<GraphRef<'a, Entity>>,
        default_argument: u32,
        outside_functions: bool,
    ) -> Result<(), BadAlloc> {
        let Some(names) = self.graph_.ms_names.as_deref() else {
            return Ok(());
        };
        let variable = names
            .current_variable
            .get()
            .filter(|_| outside_functions && context.is_none());
        if let Some(context) = context.or(variable) {
            // A default argument's context names the parameter counted from
            // the last; an initializer's is shared between units when the
            // variable is.
            // Only member functions have parameter contexts, and only inline
            // or templated variables (or data members) shared ones; the
            // others count through the unit.
            let mut parameter = 0;
            let mut shared = true;
            if let Some(function) = context.downcast::<FunctionEntity>() {
                let function = function.get();
                let member = function
                    .base
                    .owner
                    .get()
                    .is_some_and(|owner| owner.kind == ScopeKind::Class);
                if member && let Some(ty) = function.base.r#type.get() {
                    let parameters = ty.canonical_type().param_list().len() as u32;
                    parameter = parameters.saturating_sub(default_argument);
                } else {
                    shared = false;
                }
            } else if let Some(entity) = context.downcast::<VariableEntity>() {
                let entity = entity.get();
                shared = entity.is_inline().get()
                    || !entity.templ.is_null()
                    || entity.member.get() && variable.is_none();
            }
            let known = names.closure_contexts.len();
            names.closure_index.set(closure, known as u32)?;
            names.closure_contexts.push((context, parameter, shared))?;
        }
        Ok(())
    }
}
