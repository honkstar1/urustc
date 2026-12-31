//! The lazy operators of a condition that must branch on their own.
//!
//! `a && b` as a value joins its paths in a merge local, which the condition
//! then tests. That hides on which path `b` ran, and a borrow check that
//! follows the paths needs it when `b`
//!
//! - assigns: what it initializes is so on the edges that evaluated it only
//!   (`if a && { b = 1; true } { b } else { 0 }`);
//! - moves a value whose destruction may use a borrow: the value is not
//!   destroyed where `b` has run (`let r = self.rest(); if a || go(r) {
//!   return; } self.bump()`).
//!
//! Such a condition is built as a chain ([`super::control`]), which goes from
//! each operand to the arms, as every condition does in rustc.

use super::build::Builder;
use crate::names::DefKind;
use crate::syntax::{BinOp, Kind, NodeId, UnOp};
use crate::types::Fact;
use crate::types::closure::CaptureMode;
use crate::types::ty::{TyId, TyKind};

impl Builder<'_> {
    /// Whether a lazy operator of condition `cond` has a right operand that
    /// the module documentation names.
    pub(super) fn branches_lazily(&self, cond: NodeId) -> bool {
        let mut stack = vec![cond];
        while let Some(node) = stack.pop() {
            match self.ast.node(node).kind {
                Kind::Group(inner)
                | Kind::Unary {
                    op: UnOp::Not,
                    operand: inner,
                } => stack.push(inner),
                Kind::Binary {
                    op: BinOp::And | BinOp::Or,
                    left,
                    right,
                } => {
                    if self.changes_paths(right) {
                        return true;
                    }
                    stack.push(left);
                }
                _ => {}
            }
        }
        false
    }

    /// Whether evaluating `operand` assigns, or moves a value whose
    /// destruction may use a borrow. (A pattern's binding by value counts as
    /// a move whatever it matches.)
    fn changes_paths(&self, operand: NodeId) -> bool {
        // Each expression, and whether its value is used: else its place is.
        let mut stack = vec![(operand, true)];
        let mut kids = Vec::new();
        while let Some((node, used)) = stack.pop() {
            match self.ast.node(node).kind {
                Kind::Binary { op, left, right } => match op {
                    BinOp::Assign => return true,
                    BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
                        stack.extend([(left, false), (right, false)]);
                    }
                    op => stack.extend([(left, op.compound_base().is_none()), (right, true)]),
                },
                Kind::Name | Kind::Path { .. } => {
                    if used && self.names_local(node) && self.may_hold_loan(self.ty(node)) {
                        return true;
                    }
                }
                Kind::Binding { by_ref, sub, .. } => {
                    if !by_ref && self.may_hold_loan(self.ty(node)) {
                        return true;
                    }
                    stack.extend(sub.map(|sub| (sub, false)));
                }
                // A place read by value moves out of its base.
                Kind::Field { value, .. }
                | Kind::Unary {
                    op: UnOp::Deref,
                    operand: value,
                } => stack.push((value, used && self.may_hold_loan(self.ty(node)))),
                Kind::Index { value, index } => stack.extend([(value, false), (index, true)]),
                Kind::Unary {
                    op: UnOp::Borrow | UnOp::BorrowMut | UnOp::RawConst | UnOp::RawMut,
                    operand,
                } => stack.push((operand, false)),
                Kind::Group(inner) => stack.push((inner, used)),
                Kind::MethodCall(id) => {
                    let m = *self.ast.method(id);
                    stack.push((m.receiver, self.takes_value(node)));
                    stack.extend(self.ast.list(m.args).iter().map(value));
                }
                Kind::GenericMethodCall { receiver, args, .. } => {
                    stack.push((receiver, self.takes_value(node)));
                    stack.extend(self.ast.list(args).iter().map(value));
                }
                Kind::Call { callee, args } => {
                    stack.push((callee, self.takes_value(node)));
                    stack.extend(self.ast.list(args).iter().map(value));
                }
                Kind::Match { scrutinee, arms } => {
                    stack.push((scrutinee, false));
                    stack.extend(self.ast.list(arms).iter().map(value));
                }
                Kind::LetCondition { pat, value } => {
                    stack.extend([(pat, false), (value, false)]);
                }
                Kind::Closure { .. } => {
                    if self.captures_loan(node) {
                        return true;
                    }
                }
                Kind::Item(_) | Kind::Type { .. } => {}
                _ => {
                    kids.clear();
                    crate::names::walk::children(self.ast, node, &mut kids);
                    stack.extend(kids.iter().map(|&kid| (kid, true)));
                }
            }
        }
        false
    }

    /// Whether path `node` names a local variable or parameter.
    fn names_local(&self, node: NodeId) -> bool {
        (self.typed.value_ref(self.file, node)).is_some_and(|def| {
            let kind = self.k.defs.get(def as usize).map(|d| d.kind);
            matches!(kind, Some(DefKind::Local | DefKind::Parameter))
        })
    }

    /// Whether the call at `node` takes its receiver or callee by value.
    fn takes_value(&self, node: NodeId) -> bool {
        self.facts(node).iter().any(|&(_, fact)| match fact {
            Fact::Method { derefs, borrow, .. } | Fact::Callable { derefs, borrow, .. } => {
                derefs == 0 && borrow == 0
            }
            _ => false,
        })
    }

    /// Whether closure `node` moves a value in whose destruction may use a
    /// borrow.
    fn captures_loan(&self, node: NodeId) -> bool {
        let TyKind::Closure { id, .. } = self.typed.types.kind(self.ty(node)) else {
            return false;
        };
        (self.typed.closures.recs[id as usize].captures.iter())
            .any(|c| c.mode == CaptureMode::ByValue && self.may_hold_loan(c.ty))
    }

    /// Whether destroying a value of type `ty` may use a borrow: a type that
    /// moves and names a lifetime, or one that may hide some.
    fn may_hold_loan(&self, ty: TyId) -> bool {
        let types = &self.typed.types;
        if ty == crate::names::NONE || matches!(types.kind(ty), TyKind::Reference { .. }) {
            return false;
        }
        let mut stack = vec![ty];
        let mut names = false;
        while let Some(t) = stack.pop() {
            names |= match types.kind(t) {
                TyKind::Adt { def, args, targs } => {
                    stack.extend_from_slice(types.list(targs));
                    !types.list(args).is_empty() || !self.typed.generics_of(def).0.is_empty()
                }
                TyKind::Tuple(items) => {
                    stack.extend_from_slice(types.list(items));
                    false
                }
                TyKind::Array { elem, .. }
                | TyKind::ArrayN { elem, .. }
                | TyKind::Slice(elem)
                | TyKind::Pattern { base: elem, .. } => {
                    stack.push(elem);
                    false
                }
                TyKind::Reference { .. }
                | TyKind::Param { .. }
                | TyKind::Projection { .. }
                | TyKind::Opaque { .. }
                | TyKind::Closure { .. }
                | TyKind::Dynamic { .. } => true,
                _ => false,
            };
            if names {
                return !self.typed.adts.is_copy(types, ty);
            }
        }
        false
    }
}

/// An argument or arm, whose value is used.
fn value(raw: &u32) -> (NodeId, bool) {
    (NodeId::from_index(*raw), true)
}
