//! Calls the grammar writes without their member access.
use super::ast_h::*;
use super::parser_expressions::ExpressionDeps;
use super::parser_stage::{Ps, Staged, StagedParser as _};
use super::parser_state_h::{ParserFailure, ParserThrown};
use super::token_kind_h::TokenKind;
use crate::compat::node::DraftVal;
use crate::compat::node::{Node, RefNode};

impl<'a, E: ParserThrown, G: ExpressionDeps<'a, E>> Staged<'a, E, G> {
    /// `B::~B` called in a member function of a derived class is
    /// `this->B::~B` (11.4.3).
    #[inline(never)]
    pub(super) fn destructor_member<'s>(
        this: &Ps<'_, 's, 'a, E>,
        name: RefNode<'s, Name>,
        location: u32,
    ) -> Result<Node<'s, Expr>, ParserFailure<E>> {
        let mut object =
            Self::node::<KeywordLiteralExpr>(this, ExprKind::KeywordLiteral, location)?;
        object.set(|o| &o.keyword, TokenKind::KW_THIS);
        let mut member = Self::node::<MemberExpr>(this, ExprKind::Member, location)?;
        member.set(|m| &m.op, TokenKind::OP_ARROW);
        member.set_link_node(|m| &m.base, Some(object.publish().upcast()));
        member.set_ref(|m| &m.member, Some(name));
        Ok(member.publish().upcast())
    }

    /// The rest of a C++23 subscript of other than one argument (7.6.1.2),
    /// after its `first`. Only a member function can take it, so
    /// `base[a, b]` is the call `base.operator[](a, b)`.
    #[inline(never)]
    pub(super) fn parse_subscript_call<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        base: Node<'s, Expr>,
        first: Option<Node<'s, Expr>>,
        mentions: u32,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>> {
        let location = base.location;
        let mut component = DraftVal::<NameComponent>::zeroed();
        component.update_tagged_head(
            |c| &c.head,
            |h| {
                h.kind = NameComponentKind::Operator;
                h.op = TokenKind::OP_LSQUARE;
                h.location = location;
            },
        );
        let components = this.arena().copy_drafts([component])?;
        let mut name = Self::draft::<Name>(&this)?;
        name.set_list(|n| &n.components, components);
        name.set(|n| &n.location, location);
        let mut member = Self::node::<MemberExpr>(&this, ExprKind::Member, location)?;
        member.set(|m| &m.op, TokenKind::OP_DOT);
        member.set_link_node(|m| &m.base, Some(base));
        member.set_ref(|m| &m.member, Some(name.publish_ref()));
        let mut call = Self::node::<CallExpr>(&this, ExprKind::Call, location)?;
        call.set_link_node(|c| &c.callee, Some(member.publish().upcast()));
        let arguments =
            this.cells()
                .exprs_
                .with_nodes(|arguments| -> Result<_, ParserFailure<E>> {
                    if let Some(mut element) = first {
                        if this.st().at(TokenKind::OP_DOTS, 0)? {
                            let mut pack = Self::node::<PackExpansionExpr>(
                                &this,
                                ExprKind::PackExpansion,
                                element.location,
                            )?;
                            pack.set_child(|p| &p.pattern, Some(element));
                            this.st().next();
                            element = pack.publish().upcast();
                            this.st().pack_mentions_.set(mentions);
                        }
                        arguments.push(Some(element))?;
                        if !this.st().accept(TokenKind::OP_COMMA)?
                            && !this.st().at(TokenKind::OP_RSQUARE, 0)?
                        {
                            this.st().fail()?;
                            return Ok(None);
                        }
                    }
                    if !Self::parse_expression_list(this.rb(), arguments, TokenKind::OP_RSQUARE)? {
                        return Ok(None);
                    }
                    Ok(Some(arguments.take_opt_children(&mut this.arena())?))
                })?;
        let Some(arguments) = arguments else {
            return Ok(None);
        };
        call.set_opt_child_list_cell(|c| &c.arguments, arguments);
        Ok(Some(call.publish().upcast()))
    }
}
