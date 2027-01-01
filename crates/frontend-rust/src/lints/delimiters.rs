//! `unused_parens` and `unused_braces`: parentheses and braces that the syntax
//! around them makes needless, after rustc's `UnusedDelimLint`: around a
//! condition, a value or an argument, and for parentheses a subpattern or a
//! type. A macro's own around a value are left alone.
//!
//! What stands around decides where they do something, too: they keep a
//! struct literal or a `return` from running into the block of an `if`, a
//! block at the start of a value from ending its statement, and an `|` or a
//! `mut` in a pattern apart from what precedes it. Braces end the life of
//! temporaries, too.

use super::nodes::{Nodes, units, visit_unit};
use super::{LResult, Lint, LintError, Linter};
use crate::edition::Edition;
use crate::expand::syntax_context;
use crate::names::walk::active;
use crate::names::{Crate, FxMap};
use crate::syntax::{
    Ast, BinOp, BlockFlavor, Fragment, ItemId, ItemKind, Kind, ListId, NodeId, PatFlavor, TyFlavor,
    UnOp,
};

/// Where a value stands.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Place {
    Argument,
    Assigned,
    /// The value of a `let` with an `else`.
    BeforeElse,
    Condition,
    /// What a `let` in a condition takes apart.
    Scrutinee,
    Returned,
    /// A constant that names nothing but for the length in an array type.
    Constant,
    Other,
}

/// What of a type can follow it: whether `dyn A + B` and `impl A + B`, or
/// even `dyn A`, take parentheses there.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Bounds {
    One,
    None,
}

/// Delimiters found: the unit, the node whose attributes hold for them, where
/// they start and which lint reports them.
type Found = (u32, NodeId, u32, Lint);

/// Reports the needless parentheses and braces of the crate that a rustc
/// command line compiles.
pub fn check(linter: &mut Linter<'_>) -> LResult<()> {
    if linter.silent() {
        return Ok(());
    }
    let mut finder = Finder {
        linter,
        k: linter.k,
        file: 0,
        needed: FxMap::default(),
        bounds: FxMap::default(),
        subjects: FxMap::default(),
        types: FxMap::default(),
        members: FxMap::default(),
        found: Vec::new(),
    };
    for file in units(linter) {
        finder.file = file;
        if finder.is_suspect() {
            visit_unit(linter, file, |node| finder.node(node));
        }
        finder.forget();
    }
    let mut found = finder.found;
    found.sort_unstable_by_key(|&(file, node, at, _)| (file, at, node.index()));
    found.dedup_by_key(|&mut (file, _, at, _)| (file, at));
    let mut around = Nodes::default();
    for (file, node, at, lint) in found {
        let levels = around.levels(linter, file, node)?;
        let message = match lint {
            Lint::UnusedBraces => "unnecessary braces",
            _ => "unnecessary parentheses",
        };
        linter.report(&levels, lint, LintError::new(file, at, message))?;
    }
    Ok(())
}

struct Finder<'l, 'a> {
    linter: &'l Linter<'a>,
    k: &'a Crate,
    file: u32,
    /// The types of casts before a `<`, which would start their arguments.
    needed: FxMap<NodeId, ()>,
    /// The types where a `+` belongs to what is around them.
    bounds: FxMap<NodeId, Bounds>,
    /// The types that a `where` predicate without a binder is about.
    subjects: FxMap<NodeId, ()>,
    /// The types in parentheses.
    types: FxMap<NodeId, ()>,
    /// The constants of traits and implementations, whose values rustc does
    /// not look at.
    members: FxMap<NodeId, ()>,
    found: Vec<Found>,
}

impl<'a> Finder<'_, 'a> {
    fn ast(&self) -> &'a Ast {
        &self.k.files[self.file as usize].ast
    }

    fn kind(&self, node: NodeId) -> Kind {
        self.ast().node(node).kind
    }

    fn lo(&self, node: NodeId) -> u32 {
        self.ast().node(node).span.lo
    }

    fn list(&self, list: ListId) -> impl Iterator<Item = NodeId> + use<'a> {
        self.ast()
            .list(list)
            .iter()
            .map(|&raw| NodeId::from_index(raw))
    }

    /// The hygiene context of the first token of `node`, or of the last if
    /// that is of source text: a macro's if it is not 0.
    fn context(&self, node: NodeId) -> u32 {
        let files = &self.linter.expanded.state.files;
        let span = self.ast().node(node).span;
        match syntax_context(files, self.file, span.lo) {
            0 => syntax_context(files, self.file, span.hi.max(span.lo + 1) - 1),
            context => context,
        }
    }

    fn edition(&self, node: NodeId) -> Edition {
        let state = &self.linter.expanded.state;
        state.edition_at(self.k, self.file, self.lo(node))
    }

    /// Whether a macro wrote `node`.
    fn is_expanded(&self, node: NodeId) -> bool {
        self.context(node) != 0
    }

    /// What parentheses `node` hold, if it is a pair with something in it.
    fn inside(&self, node: NodeId) -> Option<NodeId> {
        match self.kind(node) {
            // (A statement that became a value is a group as well.)
            Kind::Group(inner) if self.lo(inner) > self.lo(node) => Some(inner),
            _ => None,
        }
    }

    /// `node` without its attributes and the macro call that it came from.
    fn plain(&self, mut node: NodeId) -> NodeId {
        loop {
            node = match self.kind(node) {
                Kind::Attributed { owned, .. } => owned,
                Kind::Expansion {
                    items,
                    tail: Some(tail),
                } if self.ast().list(items).is_empty() => tail,
                Kind::Group(inner) if self.lo(inner) == self.lo(node) => inner,
                _ => return node,
            };
        }
    }

    /// Notes the parentheses or braces `node`, below `around`. (What a
    /// procedural macro makes in the place of other text has none there.)
    fn report(&mut self, around: NodeId, node: NodeId) {
        let lo = self.lo(node);
        let (file, at) = self.linter.expanded.state.physical(self.file, lo);
        let lint = match self.k.files[file as usize].text.as_bytes().get(at as usize) {
            Some(b'(') => Lint::UnusedParens,
            Some(b'{') => Lint::UnusedBraces,
            _ => return,
        };
        self.found.push((self.file, around, lo, lint));
    }

    /// Whether a walk of the unit may find something, by a pass over the
    /// storage of its nodes, which takes a fraction of the steps. What
    /// [`Self::node`] finds is directly below a node, but for a type: that
    /// depends on what is around, which the storage has later, so that one in
    /// parentheses is worth a walk.
    fn is_suspect(&mut self) -> bool {
        let before = self.found.len();
        let is_suspect = (0..).zip(self.ast().nodes()).any(|(at, node)| {
            // (Most nodes are of these kinds, for which there is no rule.)
            let is_idle = matches!(
                node.kind,
                Kind::Name
                    | Kind::Path { .. }
                    | Kind::Literal(_)
                    | Kind::Field { .. }
                    | Kind::Unary { .. }
                    | Kind::Group(_)
                    | Kind::Attributed { .. }
                    | Kind::Statement { semi: true, .. }
                    | Kind::Block { tail: None, .. }
                    | Kind::Binding { sub: None, .. }
                    | Kind::Wildcard
                    | Kind::Tuple(_)
                    | Kind::Array(_)
                    | Kind::Struct { .. }
                    | Kind::FieldInit { .. }
                    | Kind::StructPattern { .. }
                    | Kind::Bound { .. }
                    | Kind::Expansion { .. }
                    | Kind::MethodName { .. }
                    | Kind::Receiver { .. }
            );
            if !is_idle {
                self.node(NodeId::from_index(at));
            }
            self.found.len() > before || !self.types.is_empty()
        });
        self.found.truncate(before);
        self.forget();
        is_suspect
    }

    /// Forgets what the notes say of a unit's nodes.
    fn forget(&mut self) {
        self.needed.clear();
        self.bounds.clear();
        self.subjects.clear();
        self.types.clear();
        self.members.clear();
    }

    /// Looks for parentheses and braces directly below `node`; what is around
    /// a node comes first.
    fn node(&mut self, node: NodeId) {
        match self.kind(node) {
            Kind::Item(id) => self.item(node, id),
            Kind::Let(id) => {
                let local = self.ast().let_stmt(id);
                self.pattern(node, local.pat, true, false);
                local.ty.into_iter().for_each(|ty| self.note(ty));
                if let Some(value) = local.init {
                    let expanded = |inner| self.context(inner) != self.context(value);
                    let place = match local.els {
                        // (`(m!{}) else`)
                        Some(_) if self.inside(value).is_some_and(expanded) => return,
                        Some(_) => Place::BeforeElse,
                        None => Place::Assigned,
                    };
                    self.value(node, value, place, false);
                }
            }
            Kind::Block {
                tail: Some(tail), ..
            } => {
                let tail = match self.kind(tail) {
                    Kind::Group(inner) if self.lo(inner) == self.lo(tail) => inner,
                    _ => tail,
                };
                self.value(node, tail, Place::Other, false);
                self.braces(node, tail, Place::Other, false);
            }
            Kind::Statement { expr, semi: false } => self.braces(node, expr, Place::Other, false),
            Kind::Arm { pat, body, .. } => {
                let or = self.context(pat) != self.context(node);
                self.pattern(node, pat, or, false);
                self.value(node, body, Place::Other, false);
            }
            Kind::Parameter { pat, ty } => {
                self.pattern(node, pat, true, false);
                ty.into_iter().for_each(|ty| self.note(ty));
            }
            Kind::If { cond, .. } | Kind::While { cond, .. } => {
                self.value(node, cond, Place::Condition, true);
                self.braces(node, cond, Place::Condition, true);
            }
            Kind::LetCondition { pat, .. } => {
                let or = self.context(pat) != self.context(node);
                self.pattern(node, pat, or, false);
            }
            Kind::For { pat, iter, .. } => {
                let or = self.context(pat) != self.context(node);
                self.pattern(node, pat, or, false);
                self.value(node, iter, Place::Condition, true);
                // (A guard in the braces is gone before the loop starts.)
                if self.edition(iter) != Edition::E2024 {
                    self.braces(node, iter, Place::Condition, true);
                }
            }
            Kind::Match { scrutinee, .. } => self.value(node, scrutinee, Place::Condition, true),
            Kind::Return(Some(value)) => {
                self.value(node, value, Place::Returned, false);
                self.braces(node, value, Place::Returned, false);
            }
            Kind::Break {
                label,
                value: Some(value),
            } => {
                let block = (self.inside(value)).is_some_and(|inner| self.is_block(inner));
                if !(label.get().is_some() && block) {
                    self.value(node, value, Place::Returned, false);
                    self.braces(node, value, Place::Returned, false);
                }
            }
            Kind::Index { index, .. } => {
                self.value(node, index, Place::Other, false);
                self.braces(node, index, Place::Other, false);
            }
            Kind::Repeat { count, .. } => self.braces(node, count, Place::Constant, false),
            Kind::Variant(id) => {
                if let Some(value) = self.ast().variant(id).discriminant {
                    self.braces(node, value, Place::Constant, false);
                }
            }
            Kind::Binary {
                op: BinOp::Lt | BinOp::Shl,
                left,
                ..
            } => self.cast_before(left),
            Kind::Binary { op, right, .. } if !is_operator(op) => {
                self.value(node, right, Place::Assigned, false);
                self.braces(node, right, Place::Assigned, false);
            }
            Kind::Call { callee, args } => {
                self.arguments(node, args, |finder| finder.is_expanded(callee));
            }
            Kind::GenericMethodCall { method, args, .. } => {
                self.arguments(node, args, |finder| finder.is_expanded(method));
            }
            Kind::MethodCall(id) => {
                let call = self.ast().method(id);
                self.arguments(node, call.args, |finder| {
                    let files = &finder.linter.expanded.state.files;
                    syntax_context(files, finder.file, call.name.lo) != 0
                });
            }
            Kind::Closure { ret: Some(ty), .. } | Kind::Cast { ty, .. } => self.note(ty),
            Kind::Closure { body, .. } if !self.is_nested(node) => {
                self.value(node, body, Place::Other, false);
            }
            Kind::Pattern { children, .. } => {
                for pat in self.list(children) {
                    let or = self.context(pat) != self.context(node);
                    self.pattern(node, pat, or, false);
                }
            }
            Kind::PatternField { pat, .. } => {
                let or = self.context(pat) != self.context(node);
                self.pattern(node, pat, or, false);
            }
            Kind::Binding { sub: Some(pat), .. } => self.pattern(node, pat, true, false),
            Kind::ReferencePattern { mutable, pat } => self.pattern(node, pat, true, !mutable),
            _ => self.ty(node),
        }
    }

    fn item(&mut self, node: NodeId, id: ItemId) {
        let value = match self.ast().item(id).kind {
            ItemKind::Trait { items, .. } => return self.member(items),
            ItemKind::Impl { ty, items, .. } => {
                self.note(ty);
                return self.member(items);
            }
            ItemKind::Function(sig) => {
                return sig.result.into_iter().for_each(|ty| self.note(ty));
            }
            ItemKind::TypeAlias { ty: Some(ty), .. } => return self.note(ty),
            ItemKind::Const { ty, value } | ItemKind::Static { ty, value, .. } => {
                self.note(ty);
                value
            }
            _ => None,
        };
        if let Some(value) = value
            && !self.members.contains_key(&node)
        {
            self.value(node, value, Place::Assigned, false);
            self.braces(node, value, Place::Assigned, false);
        }
    }

    /// Notes the items of a trait or an implementation.
    fn member(&mut self, items: ListId) {
        for item in self.list(items) {
            let item = self.plain(item);
            match self.kind(item) {
                Kind::Expansion { items, .. } => self.member(items),
                Kind::Item(id) => match self.ast().item(id).kind {
                    ItemKind::MacroInvocation(call) => {
                        if let Kind::Expansion { items, .. } = self.kind(self.plain(call)) {
                            self.member(items);
                        }
                    }
                    _ => {
                        self.members.insert(item, ());
                    }
                },
                _ => {}
            }
        }
    }

    /// Whether call or closure `node` comes from a macro call that another
    /// macro made, whose authors need not care.
    fn is_nested(&self, node: NodeId) -> bool {
        let state = &self.linter.expanded.state;
        (self.context(node).checked_sub(1))
            .and_then(|at| state.invocations.get(at as usize))
            .is_some_and(|call| syntax_context(&state.files, call.file, call.original.lo) != 0)
    }

    /// Looks at the arguments `args` of call `node`, of something that a macro
    /// names if `is_expanded`.
    fn arguments(&mut self, node: NodeId, args: ListId, is_expanded: impl Fn(&Self) -> bool) {
        let ast = self.ast();
        let is_pair = |&arg: &u32| {
            let kind = &ast.node(NodeId::from_index(arg)).kind;
            matches!(kind, Kind::Group(_) | Kind::Block { .. })
        };
        if !ast.list(args).iter().any(is_pair) || self.is_nested(node) {
            return;
        }
        let expanded = is_expanded(self);
        for arg in self.list(args) {
            self.value(node, arg, Place::Argument, false);
            // Another arm of the macro may take what has no braces.
            if !(expanded && (self.within(arg)).is_some_and(|inner| self.is_expanded(inner))) {
                self.braces(node, arg, Place::Argument, false);
            }
        }
    }

    /// The type of a cast that ends `left`, before a `<` or `<<`.
    fn cast_before(&mut self, mut left: NodeId) {
        while let Kind::Binary { right, .. } = self.kind(left) {
            left = right;
        }
        if let Kind::Cast { ty, .. } = self.kind(left) {
            self.needed.insert(ty, ());
        }
    }

    /// Value `value` at `place` of `around`, before a block if `block`.
    fn value(&mut self, around: NodeId, value: NodeId, place: Place, block: bool) {
        if let Kind::LetCondition { value, .. } = self.kind(value) {
            return self.value(around, value, Place::Scrutinee, block);
        }
        let Some(inner) = self.inside(value) else {
            return;
        };
        let inner = self.plain(inner);
        let assigns = matches!(
            self.kind(inner),
            Kind::Binary {
                op: BinOp::Assign,
                ..
            }
        );
        if !(place == Place::Returned && assigns)
            && !(place == Place::Scrutinee && self.is_lazy(inner))
            && !matches!(self.kind(inner), Kind::LetCondition { .. })
            && !self.is_expanded(value)
            && !self.keeps(inner, place, block)
        {
            self.report(around, value);
        }
    }

    /// The only expression that plain block `node` holds.
    fn within(&self, node: NodeId) -> Option<NodeId> {
        let Kind::Block {
            flavor: BlockFlavor::Plain,
            stmts,
            tail: Some(tail),
        } = self.kind(node)
        else {
            return None;
        };
        let source = &self.k.files[self.file as usize];
        let kept = |node| match active(&source.ast, &source.configured, node) {
            Some(node) => match self.kind(node) {
                Kind::Statement { expr, .. } => {
                    active(&source.ast, &source.configured, expr).is_some()
                }
                _ => true,
            },
            None => false,
        };
        let is_all = !self.list(stmts).any(kept) && kept(tail);
        is_all.then(|| self.plain(tail))
    }

    /// Looks at the block `value` at `place` of `around`, before another block
    /// if `block`.
    fn braces(&mut self, around: NodeId, value: NodeId, place: Place, block: bool) {
        let Some(inner) = self.within(value) else {
            return;
        };
        // (rustc gives a `$b:block` argument the macro's place.)
        let state = &self.linter.expanded.state;
        if state.was_fragment(self.file, self.lo(value), Fragment::Block) {
            return;
        }
        let literal = matches!(
            self.kind(inner),
            Kind::Literal(_) | Kind::DeferredLiteral(_)
        );
        if !self.keeps(inner, place, block)
            && !(place == Place::Argument
                && self.edition(value) == Edition::E2024
                && self.has_temporaries(inner))
            && (place != Place::Constant || literal && !self.is_expanded(inner))
            && !self.is_expanded(value)
            && self.is_one_line(value)
        {
            self.report(around, value);
        }
    }

    /// Whether source text has all of `node` on one line.
    fn is_one_line(&self, node: NodeId) -> bool {
        let state = &self.linter.expanded.state;
        let span = self.ast().node(node).span;
        let (file, from) = state.physical(self.file, span.lo);
        let (end, to) = state.physical_end(self.file, span.hi);
        let text = self.k.files[file as usize].text.as_bytes();
        file == end
            && (text.get(from as usize..to as usize)).is_some_and(|text| !text.contains(&b'\n'))
    }

    /// Whether `node` may make temporaries that end with the block around it
    /// (what rustc's `expr_allows_remove_arg_block` does not let pass).
    fn has_temporaries(&self, node: NodeId) -> bool {
        let any = |list| (self.list(list)).any(|node| self.has_temporaries(self.plain(node)));
        let ends = |ends: [Option<NodeId>; 2]| {
            (ends.into_iter().flatten()).any(|node| self.has_temporaries(self.plain(node)))
        };
        match self.kind(node) {
            Kind::Call { .. }
            | Kind::MethodCall(_)
            | Kind::GenericMethodCall { .. }
            | Kind::LetCondition { .. }
            | Kind::Field { .. }
            | Kind::Wildcard => true,
            Kind::Unary { operand, .. } => ends([Some(operand), None]),
            Kind::Cast { value, .. }
            | Kind::Repeat { value, .. }
            | Kind::FieldInit { value, .. } => ends([Some(value), None]),
            Kind::Array(items) | Kind::Tuple(items) => any(items),
            Kind::Binary { left, right, .. } => ends([Some(left), Some(right)]),
            Kind::Index { value, index } => ends([Some(value), Some(index)]),
            Kind::Range { start, end, .. } => ends([start, end]),
            Kind::Struct { fields, base, .. } => any(fields) || ends([base, None]),
            _ => false,
        }
    }

    fn is_lazy(&self, node: NodeId) -> bool {
        matches!(
            self.kind(node),
            Kind::Binary {
                op: BinOp::And | BinOp::Or,
                ..
            }
        )
    }

    /// Whether the delimiters around `inner` do something (rustc's
    /// `is_expr_delims_necessary`).
    fn keeps(&self, inner: NodeId, place: Place, block: bool) -> bool {
        let kind = self.kind(inner);
        if place == Place::BeforeElse && (self.is_lazy(inner) || self.ends_with_brace(inner))
            || place == Place::Scrutinee && matches!(kind, Kind::Range { .. })
            // They come and go with a method call.
            || matches!(
                kind,
                Kind::Unary {
                    op: UnOp::RawConst | UnOp::RawMut,
                    ..
                }
            )
        {
            return true;
        }
        let mut first = inner;
        loop {
            first = match self.kind(first) {
                Kind::Binary { op, left, .. } if is_operator(op) => self.plain(left),
                Kind::Call { callee, .. } => self.plain(callee),
                Kind::Cast { value, .. } | Kind::Index { value, .. } => self.plain(value),
                _ => break,
            };
            if self.is_complete(first) {
                return true;
            }
        }
        block && (self.runs_into(inner) || self.has_struct(self.borrowed(inner)))
    }

    /// What the borrows in `node` borrow.
    fn borrowed(&self, mut node: NodeId) -> NodeId {
        while let Kind::Unary {
            op: UnOp::Borrow | UnOp::BorrowMut,
            operand,
        } = self.kind(node)
        {
            node = self.plain(operand);
        }
        node
    }

    /// Whether the end of `node` would take a block after it for its own.
    fn runs_into(&self, node: NodeId) -> bool {
        let mut last = node;
        loop {
            last = match self.kind(last) {
                Kind::Unary {
                    op: UnOp::Negate | UnOp::Not | UnOp::Deref,
                    operand,
                } => self.plain(operand),
                Kind::Binary { right, .. } => self.plain(right),
                Kind::Return(_) | Kind::Yield(_) => return true,
                Kind::Break { value: None, .. } => return false,
                Kind::Break {
                    value: Some(value), ..
                } => {
                    let value = self.plain(value);
                    return self.is_block(value)
                        || matches!(
                            self.kind(value),
                            Kind::Path { .. } | Kind::Name | Kind::Applied { .. }
                        );
                }
                Kind::Range { end: Some(end), .. } => {
                    return self.is_block(self.plain(end));
                }
                _ => return self.has_struct(node),
            };
        }
    }

    fn is_block(&self, node: NodeId) -> bool {
        matches!(
            self.kind(node),
            Kind::Block {
                flavor: BlockFlavor::Plain | BlockFlavor::Unsafe,
                ..
            }
        )
    }

    /// Whether `node` is a statement without a `;`.
    fn is_complete(&self, node: NodeId) -> bool {
        match self.kind(node) {
            Kind::Block {
                flavor: BlockFlavor::Const,
                ..
            } => true,
            Kind::Block { .. } => self.is_block(node),
            Kind::Label { .. }
            | Kind::If { .. }
            | Kind::Match { .. }
            | Kind::While { .. }
            | Kind::Loop(_)
            | Kind::For { .. }
            | Kind::TryBlock(_) => true,
            _ => false,
        }
    }

    /// Whether a struct literal in `node` is in no brackets of its own.
    fn has_struct(&self, node: NodeId) -> bool {
        let inner = match self.kind(node) {
            Kind::Struct { .. } => return true,
            Kind::Binary { left, right, .. } => {
                return self.has_struct(self.plain(left)) || self.has_struct(self.plain(right));
            }
            Kind::Unary {
                op: UnOp::Negate | UnOp::Not | UnOp::Deref | UnOp::Await,
                operand,
            } => operand,
            Kind::Cast { value, .. } | Kind::Field { value, .. } | Kind::Index { value, .. } => {
                value
            }
            Kind::MethodCall(id) => self.ast().method(id).receiver,
            Kind::GenericMethodCall { receiver, .. } => receiver,
            _ => return false,
        };
        self.has_struct(self.plain(inner))
    }

    /// Whether the last token of `node` is a `}`.
    fn ends_with_brace(&self, node: NodeId) -> bool {
        let last = match self.kind(node) {
            Kind::Unary {
                op: UnOp::Try | UnOp::Await,
                ..
            } => return false,
            Kind::Unary { operand, .. } => operand,
            Kind::Binary { right, .. } => right,
            Kind::Break {
                value: Some(value), ..
            }
            | Kind::Return(Some(value))
            | Kind::Yield(Some(value))
            | Kind::Range {
                end: Some(value), ..
            } => value,
            Kind::Closure { body, .. } => body,
            Kind::Struct { .. } | Kind::Block { .. } => return true,
            _ => return self.is_complete(node),
        };
        self.ends_with_brace(self.plain(last))
    }

    /// Pattern `pat` of `around`; an `|` in it is left alone if `or`, and a
    /// binding with `mut` if `mutable`.
    fn pattern(&mut self, around: NodeId, pat: NodeId, or: bool, mutable: bool) {
        let Some(inner) = self.inside(pat) else {
            return;
        };
        let keeps = match self.kind(self.plain(inner)) {
            Kind::PatternRange { .. } => true,
            Kind::Pattern {
                flavor: PatFlavor::Or,
                ..
            } => or,
            Kind::Binding {
                mutable: true,
                by_ref: false,
                ..
            } => mutable,
            _ => false,
        };
        if !keeps {
            self.report(around, pat);
        }
    }

    /// Notes the type `ty`, if it has parentheses.
    fn note(&mut self, ty: NodeId) {
        let ty = self.plain(ty);
        if self.inside(ty).is_some() {
            self.types.insert(ty, ());
        }
    }

    /// Notes the types directly below `node`, and looks at `node` itself if it
    /// is one.
    fn ty(&mut self, node: NodeId) {
        let ast = self.ast();
        match self.kind(node) {
            Kind::Group(_) if self.types.contains_key(&node) => self.grouped(node),
            Kind::TraitType { is_impl, bounds } => self.traits(node, is_impl, bounds),
            Kind::Type { flavor, children } => {
                let below: Vec<NodeId> = self.list(children).collect();
                match (flavor, &below[..]) {
                    (TyFlavor::Array, &[element, len]) => {
                        self.note(element);
                        self.value(node, len, Place::Other, false);
                        self.braces(node, len, Place::Other, false);
                    }
                    (TyFlavor::NotNull | TyFlavor::PatRange, _) => {}
                    (
                        TyFlavor::Ref
                        | TyFlavor::RefMut
                        | TyFlavor::PointerConst
                        | TyFlavor::PointerMut,
                        &[.., target],
                    ) => {
                        let bounds = self.bounds.get(&node).copied();
                        self.bounds.insert(target, bounds.unwrap_or(Bounds::One));
                        self.note(target);
                    }
                    _ => below.into_iter().for_each(|ty| self.note(ty)),
                }
            }
            Kind::Where {
                has_binder,
                subject,
                ..
            } => {
                if !has_binder {
                    self.subjects.insert(subject, ());
                }
                self.note(subject);
            }
            Kind::Applied { args, output, .. } => {
                for ty in self.list(args).chain(output) {
                    self.note(ty);
                    self.braces(node, ty, Place::Constant, false);
                }
            }
            Kind::Qualified { ty, .. } | Kind::OffsetOf { ty, .. } => self.note(ty),
            Kind::Constraint { eq: Some(ty), .. } => self.note(ty),
            Kind::Generic(id) => {
                let param = ast.generic(id);
                for ty in param.ty.into_iter().chain(param.default) {
                    self.note(ty);
                }
            }
            Kind::FunctionType(id) => {
                if let Some(ty) = ast.fn_type(id).result {
                    self.note(ty);
                }
            }
            Kind::FieldDef(id) => self.note(ast.field(id).ty),
            _ => {}
        }
    }

    /// Looks at type `node`, one in parentheses.
    fn grouped(&mut self, node: NodeId) {
        let Some(inner) = self.inside(node) else {
            return;
        };
        self.note(inner);
        let needless = match self.kind(self.plain(inner)) {
            Kind::TraitType { bounds, .. } => match self.bounds.get(&node) {
                Some(Bounds::None) => false,
                Some(Bounds::One) => self.ast().list(bounds).len() <= 1,
                None => true,
            },
            Kind::FunctionType(id) => {
                !self.subjects.contains_key(&node)
                    || self.ast().list(self.ast().fn_type(id).binders).is_empty()
            }
            _ => true,
        };
        if needless && !self.needed.contains_key(&node) {
            self.report(node, node);
        }
    }

    /// Looks at the bounds of `impl` or `dyn` type `node`: at their own
    /// parentheses, and for what a function trait returns.
    fn traits(&mut self, node: NodeId, is_impl: bool, bounds: ListId) {
        let count = self.ast().list(bounds).len();
        for (at, bound) in self.list(bounds).enumerate() {
            let Kind::Bound { value, .. } = self.kind(bound) else {
                continue;
            };
            let is_last = at + 1 == count;
            let mut path = value;
            let mut absolute = false;
            while let Kind::Path {
                absolute: global,
                segments,
            } = self.kind(path)
                && let Some(last) = self.list(segments).last()
            {
                absolute = global;
                path = last;
            }
            let output = match self.kind(path) {
                Kind::Applied {
                    output,
                    paren: true,
                    ..
                } => output,
                _ => None,
            };
            if let Some(output) = output {
                let limit = if is_last { Bounds::One } else { Bounds::None };
                self.bounds.insert(output, limit);
            }
            // (`dyn::a::B` is a path in edition 2015.)
            let is_path = absolute && !is_impl && at == 0 && self.edition(bound) == Edition::E2015;
            if (is_last || output.is_none()) && !is_path && !self.is_expanded(bound) {
                self.report(node, bound);
            }
        }
    }
}

/// Whether `op` is no assignment.
fn is_operator(op: BinOp) -> bool {
    op != BinOp::Assign && op.compound_base().is_none()
}
