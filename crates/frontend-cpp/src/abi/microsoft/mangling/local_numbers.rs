//! The numbers in Microsoft names of local entities, as the reference
//! compiler gives them: scope numbers, closure and unnamed tag names, and
//! static guard numbers. Asked only for the msvc target.
use crate::analyzer_microsoft_numbers_cpp::MsNameNumbers;
use crate::compat::derived::GraphRef;
use crate::compat::node::Must as _;
use crate::entity_records_h::{ClassEntity, Entity, VariableEntity};
use crate::function_records_h::{ClosureFacts, FunctionEntity};
use crate::identifier_table_h::Identifier;
use crate::program_lowering_h::UnitLowering;
use crate::semantic_graph_h::ScopeKind;
use crate::symbol_lowering_cpp::{EnclosingFunction, OutermostFunction};
use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap};
use std::ptr;

/// The numbers given out so far; all empty until a name asks.
#[derive(Default)]
pub struct MsNumberState(RefCell<Numbers>);

#[derive(Default)]
struct Numbers {
    // Internal entities by (function, name), in the order first named.
    local_names: HashMap<(usize, usize), u32>,
    locals: HashMap<usize, u32>,
    // The body tokens of each numbering context's closures, in source order,
    // over the `closures_seen` closures of the unit.
    contexts: HashMap<(usize, u32), BTreeSet<u32>>,
    closures_seen: usize,
    // Closures and unnamed tags numbered through the whole unit.
    internal_closures: HashMap<usize, u32>,
    unnamed_tags: HashMap<usize, u32>,
    // Guarded statics by function and storage (thread-local or not).
    guard_counts: HashMap<(usize, bool), u32>,
    guards: HashMap<usize, u32>,
}

/// `<lambda_N>`, or `<lambda_P_N>` for a default argument.
pub struct MsLambdaName<'u> {
    pub number: u32,
    /// P, the parameter counted from the last (1); 0 outside default
    /// arguments.
    pub default_argument: u32,
    /// The variable or data member whose initializer holds the closure, or
    /// the function whose default argument does: the name's further scope.
    /// None: the closure class's owner alone.
    pub context: Option<GraphRef<'u, Entity>>,
}

fn identity<T>(record: &T) -> usize {
    ptr::from_ref(record).addr()
}

fn is_externally_numbered(function: &FunctionEntity) -> bool {
    let outer = OutermostFunction(function);
    outer.is_inline.get() || outer.instantiated.get()
}

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    fn ms_names(&self) -> &'p MsNameNumbers<'u> {
        self.unit_graph().ms_names.as_deref().must()
    }

    /// The N of `?N?` before the enclosing function's name, for a static
    /// variable or a named (or unnamed) class or enumeration local to a
    /// function: the number itself, not its encoding.
    ///
    /// In inline functions and templates it is the number of the scope that
    /// declares the entity, counted from the syntax. Elsewhere the name is
    /// internal and N counts the function's entities of that name from 2, in
    /// the order they are first named.
    pub fn ms_scope_number(&self, entity: &'u Entity) -> u32 {
        let scope = self
            .ms_names()
            .local_scopes
            .find(ptr::from_ref(entity).cast());
        let scope = if scope == crate::pointer_map_h::PointerMap::kMissing {
            1
        } else {
            scope
        };
        let Some(function) = EnclosingFunction(entity.owner.get()) else {
            return scope;
        };
        if is_externally_numbered(function) {
            return scope;
        }
        let mut numbers = self.ms_program_.ms_numbers_.0.borrow_mut();
        if let Some(&number) = numbers.locals.get(&identity(entity)) {
            return number;
        }
        let name = entity.name.get().addr();
        let count = numbers
            .local_names
            .entry((identity(function), name))
            .or_insert(1);
        *count += 1;
        let number = *count;
        numbers.locals.insert(identity(entity), number);
        number
    }

    /// Whether the guards of a local static are shared with other units.
    pub fn ms_shared_local(&self, variable: &'u VariableEntity) -> bool {
        EnclosingFunction(variable.base.owner.get()).is_some_and(is_externally_numbered)
    }

    /// The bit of a local thread-local static in its guard word: its own in a
    /// shared word, the first in a word of its own.
    pub fn ms_thread_guard_mask(&self, variable: &'u VariableEntity) -> u32 {
        let (word, bit) = self.ms_thread_guard(variable);
        if word == 0 && self.ms_shared_local(variable) {
            1 << bit
        } else {
            1
        }
    }

    /// The closure type's name. In a context that other units share, closures
    /// count from 1 in source order (of those the instantiation has); the
    /// others count through the unit from 0, in the order first named.
    pub fn ms_lambda_name(&self, closure: &'u ClassEntity) -> MsLambdaName<'u> {
        let graph = self.unit_graph();
        let facts = graph.closure_facts_ref(ptr::from_ref(closure)).must();
        let (context, default_argument, shared) = match self.ms_closure_context(closure) {
            Some((context, parameter, shared)) => {
                // A variable may be declared inline only after it is noted.
                let variable = context.downcast::<VariableEntity>().map(|v| v.get());
                let shared = shared || variable.is_some_and(|v| v.is_inline().get());
                if let Some(function) = context.downcast::<FunctionEntity>().map(|f| f.get()) {
                    // A template's default argument is in its
                    // specialization's scope, numbered or not.
                    if shared {
                        (Some(context), parameter, true)
                    } else if function.instantiated.get() || !function.primary.is_null() {
                        (Some(context), 0, false)
                    } else {
                        (None, 0, false)
                    }
                } else {
                    // Its initializer may be internal to the unit.
                    (shared.then_some(context), 0, shared)
                }
            }
            None => (
                None,
                0,
                !facts.context.is_null()
                    || facts.enclosing.get().is_some_and(is_externally_numbered),
            ),
        };
        let number = if shared {
            let key = self.ms_closure_key(closure, facts);
            self.ms_index_closures();
            let numbers = self.ms_program_.ms_numbers_.0.borrow();
            let token = facts.body_token.get();
            numbers
                .contexts
                .get(&key)
                .map_or(0, |tokens| tokens.range(..token).count()) as u32
                + 1
        } else {
            let mut numbers = self.ms_program_.ms_numbers_.0.borrow_mut();
            let next = numbers.internal_closures.len() as u32;
            *numbers
                .internal_closures
                .entry(identity(closure))
                .or_insert(next)
        };
        MsLambdaName {
            number,
            default_argument,
            context,
        }
    }

    fn ms_closure_context(
        &self,
        closure: &'u ClassEntity,
    ) -> Option<(GraphRef<'u, Entity>, u32, bool)> {
        let names = self.ms_names();
        let index = names.closure_index.find(ptr::from_ref(closure).cast());
        if index == crate::pointer_map_h::PointerMap::kMissing {
            return None;
        }
        let (context, parameter, shared) = names.closure_contexts.at(index as usize);
        Some((context, parameter, shared))
    }

    /// The closures sharing one count: those of an initializer or default
    /// argument, of a function body, or else of a class or namespace.
    fn ms_closure_key(&self, closure: &'u ClassEntity, facts: &'u ClosureFacts) -> (usize, u32) {
        if let Some((context, parameter, _)) = self.ms_closure_context(closure) {
            (identity(context.get()), parameter)
        } else if let Some(function) = facts.enclosing.get() {
            (identity(function), u32::MAX)
        } else {
            (closure.base.owner.get().map_or(0, identity), u32::MAX)
        }
    }

    fn ms_index_closures(&self) {
        let graph = self.unit_graph();
        let count = graph.closures.len();
        let seen = self.ms_program_.ms_numbers_.0.borrow().closures_seen;
        for i in seen..count {
            let facts: &'u ClosureFacts = graph.closures.at(i).as_ref();
            let Some(owner) = facts.call.get().and_then(|call| call.base.owner.get()) else {
                continue;
            };
            if owner.kind != ScopeKind::Class {
                continue;
            }
            let Some(closure) = owner.entity.get_as::<ClassEntity>() else {
                continue;
            };
            let key = self.ms_closure_key(closure, facts);
            self.ms_program_
                .ms_numbers_
                .0
                .borrow_mut()
                .contexts
                .entry(key)
                .or_default()
                .insert(facts.body_token.get());
        }
        self.ms_program_.ms_numbers_.0.borrow_mut().closures_seen = count;
    }

    /// The declarator an unnamed class or enumeration is spelled with
    /// (`<unnamed-type-x>`). Without one the name is `<unnamed-enum-e>`, e the
    /// first enumerator, or `<unnamed-type-$SN>`, N from `ms_unnamed_serial`.
    pub fn ms_unnamed_declarator(&self, tag: &'u Entity) -> Option<&'u Identifier> {
        let names = self.ms_names();
        let index = names.tag_index.find(ptr::from_ref(tag).cast());
        (index != crate::pointer_map_h::PointerMap::kMissing)
            .then(|| names.tag_names.at(index as usize))
    }

    pub fn ms_unnamed_serial(&self, tag: &'u Entity) -> u32 {
        let mut numbers = self.ms_program_.ms_numbers_.0.borrow_mut();
        let next = numbers.unnamed_tags.len() as u32 + 1;
        *numbers.unnamed_tags.entry(identity(tag)).or_insert(next)
    }

    /// The n of the guard `?$TSSn@` of a local static that needs a
    /// thread-safe one. In an inline function or a template it counts the
    /// function's statics without thread storage duration, from 0 in
    /// declaration order, guarded or not. Elsewhere the guard is internal and
    /// counts the guarded ones in the order asked.
    pub fn ms_static_guard_number(&self, variable: &'u VariableEntity) -> u32 {
        self.ms_guard(variable, false)
    }

    /// The bit of a thread-local static's guard: bit `.1` of the function's
    /// word `.0` (`??__J`), 32 bits a word; numbered as above among the
    /// thread-local statics.
    pub fn ms_thread_guard(&self, variable: &'u VariableEntity) -> (u32, u32) {
        let index = self.ms_guard(variable, true);
        (index / 32, index % 32)
    }

    fn ms_guard(&self, variable: &'u VariableEntity, thread_local: bool) -> u32 {
        let function = EnclosingFunction(variable.base.owner.get());
        if function.is_some_and(is_externally_numbered) {
            let index = self
                .ms_names()
                .static_index
                .find(ptr::from_ref(variable).cast());
            if index != crate::pointer_map_h::PointerMap::kMissing {
                return index;
            }
        }
        let function = function.map_or(0, identity);
        let mut numbers = self.ms_program_.ms_numbers_.0.borrow_mut();
        if let Some(&number) = numbers.guards.get(&identity(variable)) {
            return number;
        }
        let count = numbers
            .guard_counts
            .entry((function, thread_local))
            .or_insert(0);
        let number = *count;
        *count += 1;
        numbers.guards.insert(identity(variable), number);
        number
    }
}
