//! What the `dllexport` classes of a unit make this image define: as Clang
//! has it, the special members it declares implicitly or by default, and the
//! inline members of classes that are not implicit instantiations.

use super::analyzer_h::{Analyzer, AnalyzerFailure};
use super::entity_records_h::{ClassEntity, Entity};
use super::function_records_h::{CopyKind, FunctionEntity};
use super::instantiation_context_h::SoftSubstitution;
use super::ir_symbol_model_h::DLL_EXPORT;
use super::semantic_graph_h::{BindingKind, ScopeKind};
use super::template_records_h::TemplateRole;
use crate::compat::arena_h::ArenaNode;
use crate::compat::derived::GraphRef;

/// Whether `entity` is a class template, or a member of one, rather than a
/// specialization.
pub(super) fn in_template(entity: GraphRef<'_, Entity>) -> bool {
    let mut class = entity.downcast::<ClassEntity>().map(GraphRef::get);
    let mut scope = entity.owner.get();
    loop {
        if class
            .and_then(|class| class.templ.get())
            .is_some_and(|facts| {
                let role = facts.role.get();
                facts.dependent.get()
                    || (role != TemplateRole::Specialization
                        && role != TemplateRole::MemberInstance)
            })
        {
            return true;
        }
        let Some(owner) = scope.filter(|owner| owner.kind == ScopeKind::Class) else {
            return false;
        };
        class = owner.entity.get_as::<ClassEntity>();
        scope = owner.parent.get();
    }
}

impl<'a> Analyzer<'a> {
    /// Uses the members of the exported class `class`, and lists those that
    /// lowering has to define. `propagated` is set for a base that has the
    /// attribute from a class derived from it.
    pub(super) fn reference_dll_exports(
        &self,
        class: &'a ClassEntity,
        propagated: bool,
    ) -> Result<(), AnalyzerFailure> {
        if !class.complete.get() || in_template(self.class_node(class).upcast().as_graph_ref()) {
            return Ok(());
        }
        let mut implicit_instantiation = false;
        if let Some(facts) = class.templ.get() {
            let explicit =
                facts.explicit_specialization.get() || facts.explicit_instantiation.get();
            // `extern template` leaves the members to another unit.
            if facts.extern_instantiation.get() && !explicit {
                return Ok(());
            }
            implicit_instantiation = !explicit && !propagated;
        }
        self.export_base_templates(class)?;
        self.implicit_copy_members(class)?;
        if !class.user_declared_constructor.get() {
            // A default constructor that no member allows is deleted.
            self.queried_default_constructor(class)?;
        }
        let node = self.class_node(class);
        let implicit = [
            node.get_same_link(|c| &c.default_constructor),
            node.get_same_link(|c| &c.copy_constructor),
            node.get_same_link(|c| &c.move_constructor),
            node.get_same_link(|c| &c.copy_assignment),
            node.get_same_link(|c| &c.move_assignment),
            node.get_same_link(|c| &c.destructor),
        ];
        for function in implicit.into_iter().flatten() {
            if function.as_ref().implicit.get() {
                self.export_member(class, function, false)?;
            }
        }
        let Some(scope) = class.scope.get() else {
            return Ok(());
        };
        let mut binding = scope.bindings.get();
        while let Some(current) = binding {
            binding = current.next.get();
            if current.kind != BindingKind::Function {
                continue;
            }
            let member = current.entity.handle().filter(|member| {
                member
                    .owner
                    .get()
                    .is_some_and(|owner| std::ptr::eq(owner, scope))
            });
            if let Some(function) = member.and_then(|member| member.downcast::<FunctionEntity>())
                && !function.implicit.get()
            {
                let node = self.function_node(function.get());
                self.export_member(class, node, implicit_instantiation)?;
            }
        }
        Ok(())
    }

    /// Uses one member, unless no definition of it is due here. An implicit
    /// instantiation exports the members that the compiler writes and those
    /// that the unit uses.
    fn export_member(
        &self,
        class: &'a ClassEntity,
        node: ArenaNode<'a, FunctionEntity>,
        implicit_instantiation: bool,
    ) -> Result<(), AnalyzerFailure> {
        let function = node.as_ref();
        // An in-class `= default` constructor gets its facts when first used.
        if function.defaulted.get()
            && function.constructor.get()
            && function.copy_kind.get() == CopyKind::None
            && function.inits.is_null()
        {
            let _soft = SoftSubstitution::new(self);
            self.implicit_default_facts(class, node.as_in_arena())?;
        }
        if function.deleted.get()
            || function.templated.get()
            || function.is_consteval().get()
            || !function.is_inline.get()
        {
            return Ok(());
        }
        let written = function.implicit.get() || function.defaulted.get();
        // Nothing calls a trivial constructor or destructor, but the address
        // of an assignment operator can be taken.
        let assignment = function.is_operator.get() && !function.constructor.get();
        if (written && function.trivial.get() && !assignment)
            || (!written && implicit_instantiation && !function.definition_demanded.get())
            || !self.function_constraints_satisfied(Some(function))?
        {
            return Ok(());
        }
        self.odr_use(function, Some(node), false, None)?;
        self.dll_exports_.push(node.upcast().as_graph_ref())?;
        Ok(())
    }

    /// A base that is an implicit instantiation and has no attribute of its
    /// own is exported with the class.
    fn export_base_templates(&self, class: &'a ClassEntity) -> Result<(), AnalyzerFailure> {
        let mut next = class.bases.get();
        while let Some(edge) = next {
            next = edge.next.get();
            let base = edge.class();
            let Some(facts) = base.templ.get() else {
                continue;
            };
            if facts.explicit_specialization.get() || facts.explicit_instantiation.get() {
                continue;
            }
            let own = |entity: &Entity| {
                self.graph_
                    .symbol_attributes_copy(std::ptr::from_ref(entity))
                    .is_some_and(|attributes| attributes.dll != 0)
            };
            if own(&base.base)
                || facts
                    .pattern
                    .get()
                    .is_some_and(|pattern| own(&pattern.base))
            {
                continue;
            }
            let key = std::ptr::from_ref(base).cast();
            self.graph_
                .update_symbol_attributes(key, |own| own.dll = DLL_EXPORT)?;
            self.reference_dll_exports(base, true)?;
            // Lowering takes its variables from the list.
            self.dll_exports_
                .push(self.class_node(base).upcast().as_graph_ref())?;
        }
        Ok(())
    }
}
