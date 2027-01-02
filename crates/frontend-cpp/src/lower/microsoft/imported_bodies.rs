//! Bodies of imported inline functions that optimized code may take over.
//!
//! Another image defines such a function, so a unit never emits it. A body
//! moved into a caller still has to link, and the unit can only name what it
//! defines itself or what an image exports to it. So a body is taken over if
//! all it names is imported too, and then only if it is small enough to be
//! worth lowering.

use super::ast_expressions_h::{
    BinaryExpr, CallExpr, CastExpr, ConditionalExpr, Expr, ExprKind, MemberExpr, SubscriptExpr,
    UnaryExpr, WithoutParentheses,
};
use super::ast_statements_h::{
    AmbiguousStmt, CompoundStmt, ExpressionStmt, IfStmt, LiveElse, LiveThen, Stmt, StmtKind,
    Unlabeled, ValueStmt,
};
use super::conversions_h::ClassOfRef;
use super::entity_records_h::{ClassEntity, Entity, EntityKind, VariableEntity};
use super::expression_facts_h::{
    ExprFacts, ValueCategory, kDirectCall, kFolded, kInitializerList, kIntrinsic, kOperatorCall,
    kPseudoDestructor, kRuntimeSize, kStaticConstant, kUserConverted, kUserLiteral,
};
use super::function_records_h::{FunctionEntity, UsesFunctionBody};
use super::ir_symbol_model_h::DLL_IMPORT;
use super::program_lowering_h::{ProgramLowering, UnitLowering};
use super::semantic_graph_h::ScopeKind;
use super::semantic_types_h::Type;
use crate::compat::node::{Must as _, Node};

/// The statements and expressions of the largest body that is lowered. The
/// optimizer would call a larger one.
const LARGEST_BODY: u32 = 64;

struct BodyScan<'l, 'p, 'a, 'u> {
    unit: &'l UnitLowering<'p, 'a, 'u>,
    left: u32,
}

/// The destructor that objects of `ty` need, if any.
fn destructor_of(mut ty: &Type) -> Option<&FunctionEntity> {
    while let Some(element) = ty.array_element() {
        ty = element;
    }
    ClassOfRef(ty.unqualified_type())?
        .destructor
        .get()
        .filter(|destructor| !destructor.trivial.get())
}

/// Whether `member` is one of a class that `extern template` instantiates.
/// Where that line imports the class, a use before it still names what this
/// image defines, and the other need not export the member.
fn of_extern_instantiation(member: &Entity) -> bool {
    member
        .owner
        .get()
        .and_then(|owner| owner.entity.get_as::<ClassEntity>())
        .and_then(|class| class.templ.get())
        .is_some_and(|facts| facts.extern_instantiation.get())
}

impl ProgramLowering<'_> {
    /// Sets whether the optimizer will inline what the units call.
    pub fn set_takes_imported_bodies(&self, on: bool) {
        self.ms_program_.takes_bodies_.set(on);
    }
}

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    /// Whether the unit lowers the imported inline `function` to put its body
    /// in place of calls.
    pub(super) fn takes_imported_body(&self, function: &'u FunctionEntity) -> bool {
        let required = |function: &FunctionEntity| function.always_inline().get();
        if function.no_inline.get() {
            return false;
        }
        if required(function)
            || super::linker_directives::function_template(function).is_some_and(required)
        {
            return true;
        }
        if !self.ms_program_.takes_bodies_.get()
            || function.constructor.get()
            || function.instantiated.get()
            || function.unanalyzed_body().get()
            || self
                .unit_graph()
                .coroutine_ref(std::ptr::from_ref(function))
                .is_some()
            || !UsesFunctionBody(function)
            || function
                .base
                .r#type
                .get()
                .is_none_or(|ty| ty.canonical_type().variadic)
        {
            return false;
        }
        let Some(body) = function.body.borrow().filter(|b| b.try_block.is_null()) else {
            return false;
        };
        let mut scan = BodyScan {
            unit: self,
            left: LARGEST_BODY,
        };
        (!function.destructor.get() || scan.destroys_imported(function))
            && body
                .body
                .get()
                .is_some_and(|body| scan.statement(body.upcast()))
    }
}

impl<'u> BodyScan<'_, '_, '_, 'u> {
    fn imported(&self, function: &'u FunctionEntity) -> bool {
        self.unit.imported_member(function) && !of_extern_instantiation(&function.base)
    }

    fn imported_class(&self, class: &'u ClassEntity) -> bool {
        class
            .destructor
            .get()
            .is_none_or(|destructor| destructor.trivial.get() || self.imported(destructor))
    }

    /// Whether the bases and members that `destructor` destroys have imported
    /// destructors or none.
    fn destroys_imported(&self, destructor: &'u FunctionEntity) -> bool {
        let Some(class) = destructor
            .base
            .owner
            .get()
            .and_then(|owner| owner.entity.get_as::<ClassEntity>())
        else {
            return false;
        };
        let mut base = class.bases.get();
        while let Some(current) = base {
            if current.is_virtual.get() || !self.imported_class(current.class()) {
                return false;
            }
            base = current.next.get();
        }
        let mut member = class.members.get();
        while let Some(current) = member {
            let ty = current.variable.get().must().r#type.get().must();
            if destructor_of(ty).is_some_and(|destructor| !self.imported(destructor)) {
                return false;
            }
            member = current.next.get();
        }
        true
    }

    fn statement(&mut self, stmt: Node<'u, Stmt>) -> bool {
        let Some(left) = self.left.checked_sub(1) else {
            return false;
        };
        self.left = left;
        let stmt = Unlabeled(stmt);
        match stmt.kind {
            StmtKind::Compound => stmt
                .cast::<CompoundStmt>()
                .get()
                .items
                .iter()
                .all(|item| self.statement(item)),
            StmtKind::Expression => {
                self.expression(stmt.cast::<ExpressionStmt>().get().expression.get())
            }
            StmtKind::Return => self.expression(stmt.cast::<ValueStmt>().get().value.get()),
            StmtKind::If => {
                let branch = stmt.cast::<IfStmt>().get();
                branch.condition.declaration.is_null()
                    && self.expression(branch.condition.expression.get())
                    && (LiveThen(branch).is_null()
                        || branch.then_branch.get().is_some_and(|s| self.statement(s)))
                    && (LiveElse(branch).is_null()
                        || branch.else_branch.get().is_some_and(|s| self.statement(s)))
            }
            StmtKind::Ambiguous => {
                self.statement(AmbiguousStmt::reading(stmt.cast::<AmbiguousStmt>()))
            }
            _ => false,
        }
    }

    /// Whether the unit can name what `facts` designates.
    fn names(&self, facts: &'u ExprFacts) -> bool {
        match facts.entity.get().map(Entity::kind) {
            Some(EntityKind::Enumerator | EntityKind::Parameter) => true,
            Some(EntityKind::Function) => facts
                .entity
                .get_as::<FunctionEntity>()
                .is_some_and(|function| self.imported(function)),
            Some(EntityKind::Variable) => {
                let Some(variable) = facts.entity.get_as::<VariableEntity>() else {
                    return false;
                };
                let object = match variable.base.owner.get().map(|owner| owner.kind) {
                    Some(ScopeKind::Class) => !variable.is_static.get(),
                    Some(ScopeKind::Namespace) | None => false,
                    _ => !variable.is_static.get() && !variable.is_extern.get(),
                };
                object
                    || facts.flags() & kStaticConstant != 0
                    || (!variable.is_thread_local().get()
                        && !of_extern_instantiation(&variable.base)
                        && self.unit.dll_storage(&variable.base, None, false) == DLL_IMPORT)
            }
            _ => false,
        }
    }

    /// Whether `expr` names only what the unit can name, and neither makes nor
    /// destroys an object of a class.
    fn expression(&mut self, expr: Option<Node<'u, Expr>>) -> bool {
        let Some(expr) = expr.map(WithoutParentheses) else {
            return true;
        };
        let (Some(left), Some(facts)) = (self.left.checked_sub(1), expr.get().facts.get()) else {
            return false;
        };
        self.left = left;
        if facts
            .conversion
            .borrow()
            .is_some_and(|c| !c.constructor.is_null() || c.temporary || c.initializer_list)
        {
            return false;
        }
        let flags = facts.flags();
        if flags & kFolded != 0 {
            return true;
        }
        if facts.rewrites(expr.kind)
            || flags & (kOperatorCall | kUserConverted | kUserLiteral | kInitializerList) != 0
        {
            return false;
        }
        match expr.kind {
            ExprKind::Literal | ExprKind::KeywordLiteral => true,
            ExprKind::Id => self.names(facts),
            ExprKind::Member => {
                self.names(facts) && self.expression(expr.cast::<MemberExpr>().get().base.node())
            }
            ExprKind::Binary | ExprKind::Assign => {
                let binary = expr.cast::<BinaryExpr>().get();
                self.expression(binary.left.get()) && self.expression(binary.right.get())
            }
            ExprKind::Conditional => {
                let choice = expr.cast::<ConditionalExpr>().get();
                self.expression(choice.condition.get())
                    && self.expression(choice.then_expr.get())
                    && self.expression(choice.else_expr.get())
            }
            ExprKind::Unary | ExprKind::Postfix => {
                self.expression(expr.cast::<UnaryExpr>().get().operand.get())
            }
            ExprKind::Subscript => {
                let subscript = expr.cast::<SubscriptExpr>().get();
                self.expression(subscript.base.get()) && self.expression(subscript.index.get())
            }
            ExprKind::Cast => {
                flags & kRuntimeSize == 0
                    && facts.entity.is_null()
                    && self.expression(expr.cast::<CastExpr>().get().operand.get())
            }
            ExprKind::Call => self.call(expr.cast::<CallExpr>().get(), facts),
            _ => false,
        }
    }

    fn call(&mut self, call: &'u CallExpr, facts: &'u ExprFacts) -> bool {
        if facts.flags() & (kDirectCall | kIntrinsic | kPseudoDestructor) != kDirectCall {
            return false;
        }
        let Some(function) = facts.entity.get_as::<FunctionEntity>() else {
            return false;
        };
        let object = facts.category() == ValueCategory::PRValue
            && facts
                .r#type
                .get()
                .is_some_and(|ty| ClassOfRef(ty).is_some());
        let parameters = function
            .base
            .r#type
            .get()
            .must()
            .canonical_type()
            .param_count();
        // A default argument is an expression of the callee's own.
        if object || call.arguments.len() < parameters || !self.imported(function) {
            return false;
        }
        self.expression(call.callee.node())
            && call
                .arguments
                .as_nodes()
                .iter()
                .all(|&argument| self.expression(argument))
    }
}
