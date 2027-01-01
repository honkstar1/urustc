//! Microsoft's `__declspec(property(get=G, put=P))` members. The member is
//! declared static, so it has no layout, and a side table keeps its
//! accessors. `o.p` is rewritten to `o.G()`, `o.p = v` to `o.P(v)`, and
//! `o.p op= v` and `o.p++` to `o.P(o.G() op v)`, as Clang does. Subscripted
//! properties are refused.

use super::analyzer_h::{Analyzer, AnalyzerFailure, Message};
use super::analyzer_keys_h::EntityPair;
use crate::compat::node::OptChildSlot;

use super::ast_expressions_h::{BinaryExpr, CallExpr, Expr, ExprKind, MemberExpr, UnaryExpr};
use super::ast_types_h::{Attribute, AttributeKind, Declarator};
use super::declaration_records_h::Specifiers;
use super::expression_facts_h::{ExprFacts, ValueCategory, kCommuted, kRewrittenComparison};
use super::fundamental_type_h::FundamentalType;
use super::identifier_table_h::Identifier;
use super::semantic_graph_h::Scope;
use super::semantic_types_h::TypeKind;
use super::token_kind_h::{TokenKind, compound_operator};
use crate::ast_expressions_h::WithoutParentheses;
use crate::compat::CppDefault;
use crate::compat::arena_h::ArenaNode;
use crate::compat::derived::GraphRef;
use crate::compat::node::Must as _;
use crate::compat::node::{Node, RefNode};
use std::ffi::CStr;
use std::mem::MaybeUninit;
use std::ptr;

use super::entity_records_h::Entity;

/// The accessors one property names.
#[derive(Clone, Copy, Default)]
pub struct Accessors<'a> {
    get: Option<&'a Identifier>,
    put: Option<&'a Identifier>,
}

fn property_key(entity: GraphRef<'_, Entity>) -> EntityPair {
    EntityPair {
        first: entity.as_ptr().cast_const().cast(),
        second: ptr::null(),
    }
}

impl CppDefault for Accessors<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::new(Self::default())
    }
}

/// The specifiers of a declarator whose attributes declare a property: it is
/// declared static, as it has no layout.
pub(super) fn property_specifiers<'s>(
    specifiers: &Specifiers<'s>,
    declaration: Option<RefNode<'s, Attribute>>,
    declarator: Option<RefNode<'s, Declarator>>,
) -> Option<Specifiers<'s>> {
    (declares_property(declaration)
        || declarator.is_some_and(|d| declares_property(d.get().attributes.get())))
    .then_some(Specifiers {
        is_static: true,
        ..*specifiers
    })
}

/// Whether an attribute list declares a property.
fn declares_property(mut list: Option<RefNode<'_, Attribute>>) -> bool {
    while let Some(attribute) = list {
        if matches!(
            attribute.get().kind,
            AttributeKind::PropertyGet | AttributeKind::PropertyPut
        ) {
            return true;
        }
        list = attribute.get().next.get();
    }
    false
}

impl<'a> Analyzer<'a> {
    pub(super) fn note_property(
        &self,
        entity: GraphRef<'a, Entity>,
        attribute: &'a Attribute,
    ) -> Result<(), AnalyzerFailure> {
        let Some(name) = attribute.head.get_a() else {
            return Ok(());
        };
        let key = property_key(entity);
        let mut accessors = self.properties_.find(&key).unwrap_or_default();
        if attribute.kind == AttributeKind::PropertyGet {
            accessors.get = Some(name);
        } else {
            accessors.put = Some(name);
        }
        self.properties_.insert(&key, &accessors)?;
        Ok(())
    }

    /// The accessors of `entity`, when it is a property. A program without
    /// properties looks at the table's emptiness only.
    #[inline(always)]
    pub(super) fn property_of(
        &self,
        entity: Option<GraphRef<'a, Entity>>,
    ) -> Option<Accessors<'a>> {
        if self.properties_.size() == 0 {
            return None;
        }
        self.properties_.find(&property_key(entity?))
    }

    fn property_error(&self, location: u32, message: &'static CStr) -> AnalyzerFailure {
        Self::error(self, location, Message::new(message))
    }

    /// `object.name(argument)`, on the object expression of `access`.
    fn accessor_call(
        &self,
        access: Node<'a, MemberExpr>,
        name: &'a Identifier,
        argument: Option<Node<'a, Expr>>,
    ) -> Result<Node<'a, Expr>, AnalyzerFailure> {
        let location = access.get().base_.location;
        let mut arena = self.arena_.as_discard_arena();
        let mut member = arena.alloc_zeroed::<MemberExpr>()?;
        member.sub_mut(|m| &m.base_).set(|e| &e.location, location);
        member
            .sub_mut(|m| &m.base_)
            .set(|e| &e.kind, ExprKind::Member);
        member.set(|m| &m.op, access.get().op);
        member.set_link_node(|m| &m.base, access.get().base.node());
        let name = self.implicit_name(Some(name), location)?;
        member.set_ref(|m| &m.member, Some(name));
        let callee = member.publish_derived().upcast();
        let mut call = arena.alloc_zeroed::<CallExpr>()?;
        call.sub_mut(|c| &c.base_).set(|e| &e.location, location);
        call.sub_mut(|c| &c.base_).set(|e| &e.kind, ExprKind::Call);
        call.set_link_node(|c| &c.callee, Some(callee));
        if let Some(argument) = argument {
            let mut arguments = self
                .arena_
                .alloc_zeroed_draft_slice::<OptChildSlot<Expr>>(1)?;
            arguments.set_child(0, Some(argument));
            let arguments = arguments.publish();
            call.set_opt_child_list_cell(|c| &c.arguments, arguments);
        }
        Ok(call.publish_derived().upcast())
    }

    /// Gives `expr` the meaning of `call`.
    fn publish_accessor(
        &self,
        expr: Node<'a, Expr>,
        call: Node<'a, Expr>,
        scope: ArenaNode<'a, Scope>,
        entity: Option<GraphRef<'a, Entity>>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let Some(result) = self.typed(Some(call), scope)? else {
            return Ok(None);
        };
        let facts = self.new_facts_node(expr, result.r#type.get(), result.category())?;
        facts.set_flags(kRewrittenComparison | kCommuted);
        facts.set_tagged_node(|f| &f.data, Some(call));
        if let Some(entity) = entity {
            facts.set_link(|f| &f.entity, Some(self.arena_.own_graph(entity)));
        }
        Ok(Some(facts.as_ref()))
    }

    /// A member access that names a property: the call of its get
    /// accessor. A write takes the place of this meaning. Without a get
    /// accessor the access is a `void` value, which nothing can read.
    #[inline(never)]
    pub(super) fn property_access(
        &self,
        access: Node<'a, MemberExpr>,
        entity: GraphRef<'a, Entity>,
        accessors: Accessors<'a>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let declared = entity.get().r#type.get().must();
        if declared.kind == TypeKind::Array {
            return Err(self.property_error(
                access.get().base_.location,
                c"a subscripted __declspec(property) is not supported",
            ));
        }
        let expr = access.upcast();
        if let Some(get) = accessors.get {
            let call = self.accessor_call(access, get, None)?;
            return self.publish_accessor(expr, call, scope, Some(entity));
        }
        let void = self.types_.fundamental_ref(FundamentalType::Void);
        let facts = self.new_facts_node(expr, void, ValueCategory::PRValue)?;
        facts.set_link(|f| &f.entity, Some(self.arena_.own_graph(entity)));
        Ok(Some(facts.as_ref()))
    }

    /// An object expression that may be evaluated twice.
    fn repeatable_object(&self, expr: Node<'a, Expr>) -> bool {
        let expr = WithoutParentheses(expr);
        let rewritten = expr
            .get()
            .facts
            .get()
            .is_some_and(|f| f.flags() & kRewrittenComparison != 0);
        match expr.kind {
            ExprKind::Id | ExprKind::KeywordLiteral => true,
            ExprKind::Member => {
                !rewritten
                    && expr
                        .cast::<MemberExpr>()
                        .get()
                        .base
                        .node()
                        .is_some_and(|base| self.repeatable_object(base))
            }
            ExprKind::Unary => {
                let unary = expr.cast::<UnaryExpr>().get();
                unary.op == TokenKind::OP_STAR
                    && unary
                        .operand
                        .get()
                        .is_some_and(|operand| self.repeatable_object(operand))
            }
            _ => false,
        }
    }

    /// An assignment, compound assignment, `++` or `--` whose left operand
    /// is a property: the call of its put accessor, with the meaning and
    /// type of that call.
    #[inline(never)]
    pub(super) fn property_store(
        &self,
        expr: Node<'a, Expr>,
        target: Node<'a, Expr>,
        (op, value): (TokenKind, Option<Node<'a, Expr>>),
        accessors: Accessors<'a>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let target = WithoutParentheses(target);
        let location = expr.location;
        if target.kind != ExprKind::Member {
            return Err(self.property_error(
                location,
                c"a property written without an object is not supported",
            ));
        }
        let access = target.cast::<MemberExpr>();
        let Some(put) = accessors.put else {
            return Err(self.property_error(location, c"the property has no put accessor"));
        };
        let value = if op == TokenKind::OP_ASS {
            value.must()
        } else {
            if accessors.get.is_none() {
                return Err(self.property_error(location, c"the property has no get accessor"));
            }
            if !access
                .get()
                .base
                .node()
                .is_some_and(|base| self.repeatable_object(base))
            {
                return Err(self.property_error(
                    location,
                    c"updating a property of an object with side effects is not supported",
                ));
            }
            let (op, right) = match value {
                Some(right) => (compound_operator(op), right),
                None => {
                    let int = self.types_.fundamental_ref(FundamentalType::Int).must();
                    let step = if op == TokenKind::OP_INC {
                        TokenKind::OP_PLUS
                    } else {
                        TokenKind::OP_MINUS
                    };
                    (step, self.implicit_constant(int, 1, location)?)
                }
            };
            let mut node = self
                .arena_
                .as_discard_arena()
                .alloc_zeroed::<BinaryExpr>()?;
            node.sub_mut(|e| &e.base_)
                .set(|e| &e.kind, ExprKind::Binary);
            node.sub_mut(|e| &e.base_).set(|e| &e.location, location);
            node.set(|e| &e.op, op);
            node.set_child(|e| &e.left, Some(target));
            node.set_child(|e| &e.right, Some(right));
            node.publish_derived().upcast()
        };
        let call = self.accessor_call(access, put, Some(value))?;
        let facts = self.publish_accessor(expr, call, scope, None)?;
        // `o.p++` is the value before the update, which the call is not.
        if expr.kind == ExprKind::Postfix
            && let Some(facts) = facts
            && !self
                .types_
                .fundamental_ref(FundamentalType::Void)
                .is_some_and(|void| ptr::eq(facts.r#type.get().must().unqualified_type(), void))
        {
            return Err(self.property_error(
                location,
                c"a postfix update of a property whose put accessor returns a value is not supported",
            ));
        }
        Ok(facts)
    }
}
