//! Lint attribute forms and forbidden weakenings, as the reference
//! checks them during expansion.
//!
//! Collection checks the lint attributes (`allow`, `expect`, `warn`,
//! `deny`, `forbid`) of every attributed node it reaches, in source
//! order with the `#[deprecated]` contracts, before the unit's
//! invocations expand ([`collection_error`]). Each attribute checks in
//! order, every error at its `#`:
//!
//! - under `--cap-lints`, no `unsafe(..)` wrapper;
//! - a delimited list (a word or `= value` is "lint attribute requires a
//!   parenthesized lint list"; any delimiter is a list);
//! - each element in turn: one starting with the word `reason` (raw or
//!   not) needs `= ` and one token, then a string literal, then a valid
//!   unsuffixed one, then being last; otherwise, under `--cap-lints`, an
//!   identifier path `name` or `tool::name` of a registered tool, and
//!   without it an `expect`'s lint the reference may produce.
//!
//! After name resolution, the lint chain's attributes are applied in
//! collection order; the first weakening of a lint an attribute forbade
//! is the error ([`forbidden`]), before the expansion lints rustc buffers
//! (`duplicate_macro_attributes`) are reported.

use super::docattrs::LayerIndex;
use super::{
    Element, LINT_TOOLS, LResult, Level, Levels, Lint, LintError, LintPath, Linter, apply_to,
    elements, is_reason_name, lint_path,
};
use crate::attr::{AttrInput, AttrItem, AttrKind, Safety, parse_attribute};
use crate::configuration::{AttrEffect, Captured, Effect, Tools};
use crate::expand::attrs::peek_path;
use crate::lexer::{Punct, Token, TokenKind};
use crate::names::{Crate, NONE};
use crate::syntax::generated::OpaqueRoot;
use crate::syntax::{Ast, Fragment, Kind, LitValue, Node, NodeId};
use crate::tree::{Forest, NodeKind};

pub(super) const LIST_REQUIRED: &str = "lint attribute requires a parenthesized lint list";
const ONE_STRING: &str = "lint reason requires one string literal";
const REQUIRES_STRING: &str = "attribute requires a string literal";
const INVALID_STRING: &str = "invalid attribute string literal";
const REASON_LAST: &str = "lint reason must be the last argument";
const CAPPED_UNSAFE: &str = "capped lint attributes cannot use unsafe wrappers";
const CAPPED_PATH: &str = "capped lint attribute requires an identifier path";
const CAPPED_ARGUMENTS: &str = "capped lint attribute has malformed path arguments";
const CAPPED_TOOL_LINT: &str = "capped tool lint requires an identifier";
pub(super) const UNKNOWN_TOOL: &str = "unknown tool in a scoped lint";
pub(super) const CAPPED_TOOL: &str = "unregistered tool in capped lint attribute";

const IDLE_CFG_ATTR: &str = "`#[cfg_attr]` does not expand to any attributes";

/// Whether attributed node `node` may hold a lint attribute: a level word
/// or a substituted fragment (a `meta` one may be the attribute) among
/// its attribute tokens.
pub fn mentions(ast: &Ast, src: &str, node: NodeId) -> bool {
    let Kind::Attributed { first, end, .. } = ast.node(node).kind else {
        return false;
    };
    let forest = ast.attr_forest();
    ast.attr_captures()[first as usize..end as usize]
        .iter()
        .any(|capture| {
            if capture.first < capture.after
                && matches!(
                    forest.node(capture.first).kind,
                    NodeKind::Token(
                        TokenKind::OuterLineDoc
                            | TokenKind::InnerLineDoc
                            | TokenKind::OuterBlockDoc
                            | TokenKind::InnerBlockDoc
                    )
                )
            {
                return false;
            }
            (capture.first..capture.after).any(|at| {
                let node = forest.node(at);
                match node.kind {
                    NodeKind::Token(TokenKind::Ident) => matches!(
                        &src[node.span.range()],
                        "allow" | "expect" | "warn" | "deny" | "forbid"
                    ),
                    NodeKind::Token(TokenKind::Opaque) => true,
                    _ => false,
                }
            })
        })
}

/// Checks, for a rustc command line, every lint attribute that the crate's
/// sources have written: rustc's first lint pass reads them before any
/// expansion, so those on syntax that configuration removes too. The macros'
/// output it reads later, and only what configuration keeps of it. A
/// `cfg_attr` without attributes is `unused_attributes` for the crate.
/// Returns the nodes whose lint attributes may name no lint, for
/// [`check_names`].
pub fn check_written(linter: &mut Linter<'_>) -> LResult<Vec<(u32, NodeId)>> {
    let state = &linter.expanded.state;
    let mut named = Vec::new();
    if state.config.session.is_none() {
        return Ok(named);
    }
    let mut idle = Vec::new();
    let mut attributes = Vec::new();
    let index = (linter.layer_index).get_or_init(|| LayerIndex::build(linter));
    let mut owners = index.written.as_slice();
    for (file, source) in (0u32..).zip(&linter.k.files) {
        let written = Written {
            linter,
            file,
            removed: false,
        };
        written.asks(&linter.base_levels(linter.k.crate_of_file(file)));
        let here = owners.partition_point(|owner| owner.0 == file);
        for &(_, node, enabled) in owners.split_off(..here).unwrap_or_default() {
            attributes.clear();
            attributes.extend(written.captures(node));
            if attributes.is_empty() {
                continue;
            }
            let mut suspect = written.idle((node, enabled), &attributes, &mut idle);
            if enabled {
                suspect |= written.check(&attributes)?;
                if suspect {
                    named.push((file, node));
                }
            }
        }
        let written = Written {
            linter,
            file,
            removed: true,
        };
        let output = state.files[file as usize].src_len;
        for removed in &source.configured.disabled {
            for node in removed.clone().map(NodeId::from_index) {
                let around = source.ast.node(node);
                if matches!(around.kind, Kind::Attributed { .. }) && around.span.lo < output {
                    attributes.clear();
                    attributes.extend(written.captures(node));
                    written.check(&attributes)?;
                }
            }
        }
    }
    if !idle.is_empty() {
        let levels = linter.levels(linter.k.root_def)?;
        for (file, at) in idle {
            let error = LintError::new(file, at, IDLE_CFG_ATTR);
            linter.report(&levels, Lint::UnusedAttributes, error)?;
        }
    }
    Ok(named)
}

/// Reports the names that are no lint's, in the command line's options and at
/// the nodes that [`check_written`] lists, once the expectations are known;
/// and the text that the crate's own levels decide about.
pub fn check_names(linter: &mut Linter<'_>, nodes: &[(u32, NodeId)]) -> LResult<()> {
    super::textflow::check(linter)?;
    super::linkage::check_removed_tails(linter)?;
    super::names::check_options(linter)?;
    if linter.silent() {
        return Ok(());
    }
    for &(file, node) in nodes {
        super::names::check(linter, file, node)?;
    }
    Ok(())
}

/// What [`Written::captures`] gives of an attribute.
type Capture = (u32, u32, u32, bool);

/// Reads the attributes that unit `file` has written.
struct Written<'l, 'a> {
    linter: &'l Linter<'a>,
    file: u32,
    /// Whether configuration removes the owners.
    removed: bool,
}

impl<'a> Written<'_, 'a> {
    /// Notes whether `levels`, an attribute's or the options', want the lints
    /// whose search is long and that few crates want.
    fn asks(&self, levels: &Levels) {
        if levels.level(Lint::UnsafeCode) != Level::Allow {
            self.linter.asks_unsafe_code.set(true);
        }
    }

    /// The lint attributes, `cfg`s and `cfg_attr`s of node `owner`, each with
    /// its name's node and the end of its nodes. A path's name is its first
    /// segment, with `true`.
    fn captures(&self, owner: NodeId) -> impl Iterator<Item = Capture> + 'a {
        let k = self.linter.k;
        let source = &k.files[self.file as usize];
        let (ast, src) = (&source.ast, source.text.as_str());
        let captures = match ast.node(owner).kind {
            Kind::Attributed { first, end, .. } => first as usize..end as usize,
            _ => 0..0,
        };
        ast.attr_captures()[captures]
            .iter()
            .filter_map(move |capture| {
                let (first, after) = (capture.first, capture.after);
                let (at, path) = peek_path(ast.attr_forest(), src, first, after)?;
                let word = &src[ast.attr_forest().node(at).span.range()];
                let read = matches!(word, "cfg" | "cfg_attr") || Level::from_attr(word).is_some();
                read.then_some((first, at, after, path))
            })
    }

    /// Lists the `cfg_attr`s among the `attributes` of `owner` that hold no
    /// attribute, unless a `cfg` before them removes it, and says whether one
    /// may hold a lint attribute.
    fn idle(
        &self,
        (owner, enabled): (NodeId, bool),
        attributes: &[Capture],
        idle: &mut Vec<(u32, u32)>,
    ) -> bool {
        let source = &self.linter.k.files[self.file as usize];
        let mut holds = false;
        let forest = source.ast.attr_forest();
        for &(first, at, after, path) in attributes {
            match &source.text[forest.node(at).span.range()] {
                "cfg_attr" if !path && at + 1 < after => {}
                "cfg" if !path && !enabled => break,
                _ => continue,
            }
            let list = forest.children(at + 1);
            let comma = forest.find_sibling(list.start, list.end, Punct::Comma);
            if comma + 1 == list.end {
                idle.push((self.file, forest.node(first).span.lo));
            }
            holds = true;
        }
        holds && mentions(&source.ast, &source.text, owner)
    }

    /// Checks the forms of the lint attributes among a node's `attributes`,
    /// and says whether one has a name that may be no lint's. rustc's first pass
    /// takes no notice of a list that is not one of paths and literals, which
    /// only matters where configuration keeps the syntax.
    fn check(&self, attributes: &[Capture]) -> LResult<bool> {
        let mut suspect = false;
        let (linter, file) = (self.linter, self.file);
        let source = &linter.k.files[file as usize];
        let (forest, src) = (source.ast.attr_forest(), source.text.as_str());
        for &(first, at, after, path) in attributes {
            let word = &src[forest.node(at).span.range()];
            if path
                || Level::from_attr(word).is_none()
                || self.removed
                    && (at + 1 >= after || !super::forms::is_meta_list(forest, src, at + 1))
            {
                continue;
            }
            let parsed = parse_attribute(forest, src, first, after)
                .map_err(|error| LintError::new(file, error.offset, error.kind.message()))?;
            if let Some((attr, _)) = parsed {
                suspect |= matches!(attr.kind, AttrKind::Normal(item)
                    if matches!(item.input, AttrInput::Group(group)
                        if super::names::suspects(forest, src, group)));
                let effect = AttrEffect {
                    attr,
                    parent: None,
                    effect: Effect::Keep,
                };
                let mut levels = linter.base_levels(linter.k.crate_of_file(file));
                let tools = &linter.expanded.state.config.tools;
                // (A forbidden change is an error of the levels, not of a
                // form.)
                levels.levels = [Level::Allow; super::COUNT];
                apply_to(&mut levels, forest, src, file, &effect, tools, None, true)?;
                self.asks(&levels);
            }
        }
        Ok(suspect)
    }
}

/// The first collection-time error of the lint attributes `effects` of
/// an attributed node of unit `file` (the module comment's rules): the
/// attribute's offset and the message.
pub fn collection_error(
    state: &crate::expand::State,
    (ast, src): (&Ast, &str),
    file: u32,
    effects: &[AttrEffect],
) -> Option<(u32, &'static str)> {
    let forest = ast.attr_forest();
    let allowance = |_, _: &str| true;
    let mut ext = state.cfg_ext(file, 0, &allowance);
    if let Some(captured) = &mut ext.captured {
        captured.unit = Some(ast);
    }
    let cap = state.config.cap_lints;
    // (rustc's command line takes every lint: [`super::expect`].)
    let hosted = state.config.session.is_some();
    for effect in effects {
        let AttrKind::Normal(item) = effect.attr.kind else {
            continue;
        };
        let mut segments = item.path.segments(forest, src);
        let (Some(name), None) = (segments.next(), segments.next()) else {
            continue;
        };
        let Some(level) = Level::from_attr(name) else {
            continue;
        };
        let checked = (forest, src, ext.captured.as_ref());
        if let Some(message) = attr_error(
            checked,
            &item,
            level,
            (cap.then_some(&state.config.tools), hosted),
        ) {
            return Some((effect.attr.span.lo, message));
        }
    }
    None
}

/// The error of one lint attribute `item` at `level`.
fn attr_error(
    (forest, src, captured): (&Forest, &str, Option<&Captured<'_>>),
    item: &AttrItem,
    level: Level,
    (cap, hosted): (Option<&Tools>, bool),
) -> Option<&'static str> {
    if cap.is_some() && item.safety == Safety::Unsafe {
        return Some(CAPPED_UNSAFE);
    }
    let AttrInput::Group(group) = item.input else {
        return Some(LIST_REQUIRED);
    };
    for element in elements(forest, group) {
        let word = hosted && element.end == element.start + 1;
        if is_reason_name(forest, src, element) && !word {
            match reason_error(forest, src, element, captured) {
                Some(message) => return Some(message),
                None => continue,
            }
        }
        if let Some(tools) = cap {
            if let Some(message) = capped_path_error(forest, src, element, captured, tools) {
                return Some(message);
            }
        } else if level == Level::Expect && !hosted && !expectable(forest, src, element) {
            return Some(super::expect::UNSUPPORTED);
        }
    }
    None
}

/// Whether an `expect` element names a lint or group the reference may
/// find ([`super::expect`]).
fn expectable(forest: &Forest, src: &str, element: Element) -> bool {
    matches!(lint_path(forest, src, element),
        Some(LintPath::Name(name)) if super::expect::EXPECTABLE.binary_search(&name).is_ok())
}

/// The error of a lint list element under `--cap-lints`: an identifier,
/// or a registered tool's `tool::name`.
fn capped_path_error(
    forest: &Forest,
    src: &str,
    element: Element,
    captured: Option<&Captured<'_>>,
    tools: &Tools,
) -> Option<&'static str> {
    let ident =
        |id: u32| id < element.end && crate::tree::ident_name(src, forest.node(id)).is_some();
    if element.end > element.start
        && forest.node(element.start).kind == NodeKind::Token(TokenKind::Opaque)
    {
        let fragment = captured.and_then(|c| opaque(c, forest.node(element.start).span.lo));
        return match (fragment, element.end == element.start + 1) {
            (Some((Fragment::Path | Fragment::Meta, _)), true) => None,
            _ => Some(CAPPED_PATH),
        };
    }
    if !ident(element.start) {
        return Some(CAPPED_PATH);
    }
    let next = element.start + 1;
    if next == element.end {
        return None;
    }
    if !forest.node(next).is_punct(Punct::PathSep) || next + 1 == element.end {
        return Some(CAPPED_ARGUMENTS);
    }
    if !ident(next + 1) {
        return Some(CAPPED_TOOL_LINT);
    }
    if next + 2 != element.end {
        return Some(CAPPED_ARGUMENTS);
    }
    let tool = crate::tree::ident_name(src, forest.node(element.start)).map(|(name, _)| name);
    match tool {
        Some(tool) if LINT_TOOLS.contains(&tool) || tools.lints(tool) => None,
        _ => Some(CAPPED_TOOL),
    }
}

/// The substituted fragment whose opaque token starts at `lo`: its kind
/// and the root node of its syntax in `captured.fragments`, if any,
/// spelled in the unit.
fn opaque(captured: &Captured<'_>, lo: u32) -> Option<(Fragment, Option<Node>)> {
    let at = captured.refs.partition_point(|r| r.lo < lo);
    let found = captured.refs.get(at).filter(|r| r.lo == lo)?;
    let root = match found.root {
        OpaqueRoot::Nodes { last, .. } => {
            let root = *captured.fragments.node(NodeId::from_index(last));
            Some(Node {
                span: found.spelled(root.span),
                ..root
            })
        }
        _ => None,
    };
    Some((found.fragment, root))
}

/// The reference's error for a lint attribute's `reason` element: `=`
/// and exactly one token, a string literal (a substituted literal or
/// expression one too), an unsuffixed one that decodes, then the last
/// element. Without `captured`, a substituted value passes.
pub(super) fn reason_error(
    forest: &Forest,
    src: &str,
    element: Element,
    captured: Option<&Captured<'_>>,
) -> Option<&'static str> {
    let value = element.start + 2;
    let one = element.end == value + 1
        && forest.node(element.start + 1).is_punct(Punct::Eq)
        && forest.node(value).group().is_none();
    if !one {
        return Some(ONE_STRING);
    }
    let node = forest.node(value);
    let error = match node.kind {
        NodeKind::Token(kind @ (TokenKind::Str | TokenKind::RawStr)) => {
            let text = &src[node.span.range()];
            let token = Token {
                span: node.span,
                kind,
            };
            let valid = text.ends_with(['"', '#'])
                && crate::literal::decode(src, token, &mut Vec::new()).is_ok();
            (!valid).then_some(INVALID_STRING)
        }
        NodeKind::Token(TokenKind::Opaque) => match captured {
            Some(captured) => captured_reason(captured, src, node.span.lo),
            None => None,
        },
        _ => Some(REQUIRES_STRING),
    };
    error.or_else(|| (!element.last).then_some(REASON_LAST))
}

/// [`reason_error`] of a substituted `literal` or `expr` fragment value.
fn captured_reason(captured: &Captured<'_>, src: &str, lo: u32) -> Option<&'static str> {
    let Some((Fragment::Literal | Fragment::Expr, Some(root))) = opaque(captured, lo) else {
        return Some(REQUIRES_STRING);
    };
    match root.kind {
        Kind::DeferredLiteral(kind @ (TokenKind::Str | TokenKind::RawStr)) => {
            let token = Token {
                span: root.span,
                kind,
            };
            let text = &src[root.span.range()];
            let valid = text.ends_with(['"', '#'])
                && crate::literal::decode(src, token, &mut Vec::new()).is_ok();
            (!valid).then_some(INVALID_STRING)
        }
        Kind::Literal(lit) => match captured.fragments.literal(lit) {
            LitValue::Str(_) => None,
            _ => Some(REQUIRES_STRING),
        },
        _ => Some(REQUIRES_STRING),
    }
}

/// Each weakening of a forbidden lint along the lint chain of the
/// resolved crate, as `(link, error)`, the first of each link in
/// collection order. Malformed forms are left to the item and body
/// checks.
pub fn forbidden(k: &Crate, state: &crate::expand::State) -> Vec<(u32, LintError)> {
    let mut errors = Vec::new();
    if state.config.cap_lints {
        return errors;
    }
    let chain = state.lint_chain();
    // Each link's nearest link with lint levels of its own, and those
    // levels.
    let mut nearest: Vec<u32> = Vec::with_capacity(chain.len());
    let mut levels: Vec<Levels> = Vec::new();
    for (at, link) in chain.iter().enumerate() {
        let parent = match link.parent {
            NONE => NONE,
            parent => nearest[parent as usize],
        };
        let source = &k.files[link.file as usize];
        let (ast, src) = (&source.ast, source.text.as_str());
        let effects = match mentions(ast, src, link.node) {
            true => state.effective_attrs(ast, src, link.file, link.node).ok(),
            false => None,
        };
        let Some(effects) = effects.filter(|effects| !effects.is_empty()) else {
            nearest.push(parent);
            continue;
        };
        let mut current = match parent {
            // (With the options of a command line, `--cap-lints` among them.)
            NONE => match &state.config.session {
                Some(session) => state.outer_levels(k, Some(session.krate)),
                None => Levels::for_edition(k.edition_of(link.file)),
            },
            parent => levels[parent as usize],
        };
        let forest = ast.attr_forest();
        for effect in effects.iter() {
            let tools = &state.config.tools;
            if let Err(error) = apply_to(
                &mut current,
                forest,
                src,
                link.file,
                effect,
                tools,
                None,
                false,
            ) {
                errors.push((at as u32, error));
                break;
            }
        }
        levels.push(current);
        nearest.push(levels.len() as u32 - 1);
    }
    errors
}
