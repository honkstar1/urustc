//! Caller locations: the source position a `#[track_caller]` call or a
//! `caller_location` intrinsic passes, as `file!`, `line!` and `column!`
//! give it ([`super::builtins`]): the outermost expansion cause of the
//! syntax (rustc's `expansion_cause`), its requested path, its 1-based
//! line and its 1-based column in characters.

use std::borrow::Cow;
use std::path::{Path, PathBuf};

use super::{INHERIT, MacroKind, State, syntax_context};
use crate::attr::{AttrInput, AttrKind};
use crate::configuration::AttrEffect;
use crate::lexer::{Lexer, Punct, TokenKind};
use crate::names::{Crate, DefKind, FxMap, NONE, node_key};
use crate::session::Collapse;
use crate::syntax::{Ast, Kind, NodeId, UnOp};

/// The line starts of each physical file located so far.
#[derive(Default)]
pub struct Lines {
    starts: FxMap<u32, Vec<u32>>,
    /// The last position found: its file, line start, offset and the
    /// characters before it on its line. Generated source may be one line
    /// of thousands of calls, whose positions follow each other.
    last: (u32, u32, u32, usize),
    /// What [`arms`] finds in each unit that was asked for.
    arms: FxMap<u32, Vec<(u32, u32)>>,
    /// The nodes of the crate's variables, once one was asked for.
    variables: Vec<u64>,
}

/// The pattern of each arm in a unit, by node, and the `match` it is in.
fn arms(ast: &Ast) -> Vec<(u32, u32)> {
    let mut found = Vec::new();
    for (of, node) in (0..).zip(ast.nodes()) {
        let Kind::Match { arms, .. } = node.kind else {
            continue;
        };
        for &arm in ast.list(arms) {
            let mut arm = NodeId::from_index(arm);
            while let Kind::Attributed { owned, .. } = ast.node(arm).kind {
                arm = owned;
            }
            if let Kind::Arm { pat, .. } = ast.node(arm).kind {
                found.push((pat.index(), of));
            }
        }
    }
    found.sort_unstable();
    found
}

/// Whether the pattern at `node` of unit `file` is a variable.
fn is_variable(k: &Crate, (file, node): (u32, NodeId), lines: &mut Lines) -> bool {
    if lines.variables.is_empty() {
        let locals = k.defs.iter().filter(|def| def.kind == DefKind::Local);
        lines.variables = locals.map(|def| node_key(def.file, def.node)).collect();
        lines.variables.sort_unstable();
    }
    let key = node_key(file, node.index());
    lines.variables.binary_search(&key).is_ok()
}

/// The `match` that pattern `node` of unit `file` is in an arm of, if any.
fn matched(ast: &Ast, (file, node): (u32, NodeId), lines: &mut Lines) -> Option<NodeId> {
    let arms = lines.arms.entry(file).or_insert_with(|| arms(ast));
    // The parts of a pattern have lower numbers than the whole.
    let next = arms.partition_point(|&(pat, _)| pat < node.index());
    let &(pat, of) = arms.get(next)?;
    let (part, whole) = (ast.get(node)?.span, ast.node(NodeId::from_index(pat)).span);
    (whole.lo <= part.lo && part.hi <= whole.hi).then(|| NodeId::from_index(of))
}

/// What a location of the expression at `node` is found by: the offset it
/// names, and that of the token which makes the expression what it is. A
/// `call` names a method's name (rustc's `fn_span`) and an overloaded
/// index's opening bracket (rustc's `brackets_span`: `v[i]` and `t[i] = x`
/// name the `[`). Anything else names its start.
fn site(ast: &Ast, text: &str, node: NodeId, call: bool) -> (u32, u32) {
    let n = ast.node(node);
    // The token after `operand`: the operator, `(` or `[`. One that a macro
    // made stands elsewhere, and the macro's call begins `node`: the token
    // after the call's group.
    let after = |operand: NodeId| {
        let at = ast.node(operand).span;
        let inside = n.span.lo <= at.lo && at.hi <= n.span.hi;
        let from = if inside { at.hi } else { n.span.lo };
        let mut lexer = Lexer::at(text, from as usize);
        let (mut depth, mut passed) = (0u32, inside);
        while let Some(Ok(token)) = lexer.next_significant_token() {
            if passed {
                return token.span.lo;
            }
            match token.kind {
                TokenKind::Punct(Punct::OpenParen | Punct::OpenBracket | Punct::OpenBrace) => {
                    depth += 1
                }
                TokenKind::Punct(Punct::CloseParen | Punct::CloseBracket | Punct::CloseBrace) => {
                    depth = depth.saturating_sub(1);
                    passed = depth == 0;
                }
                _ => {}
            }
        }
        n.span.lo
    };
    let own = match n.kind {
        Kind::MethodCall(id) if call => return (ast.method(id).name.lo, n.span.hi - 1),
        Kind::GenericMethodCall { method, .. } if call => {
            return (ast.node(method).span.lo, n.span.hi - 1);
        }
        Kind::Index { value, .. } => {
            let bracket = after(value);
            return (if call { bracket } else { n.span.lo }, bracket);
        }
        Kind::Binary { left, .. } => after(left),
        Kind::Call { callee, .. } => after(callee),
        _ => n.span.lo,
    };
    (n.span.lo, own)
}

/// A requested path with redundant interior `.` components removed; a
/// leading `./`, `..` and symlink aliases stay as requested. So does the kind
/// of its separators, of which Windows has two.
pub fn normalize_requested(path: &Path) -> String {
    let requested = file_name(path);
    let normal = file_name(&path.components().collect::<PathBuf>());
    match cfg!(windows) && requested.len() == normal.len() {
        true => requested,
        false => normal,
    }
}

/// What the file at `path` is called. The sources of the standard library
/// have the names of a release on every system.
pub(super) fn file_name(path: &Path) -> String {
    let name = path.to_string_lossy();
    match cfg!(windows) && path.starts_with("/rustc") {
        true => name.replace('\\', "/"),
        false => name.into_owned(),
    }
}

/// The value of a macro definition's `#[collapse_debuginfo]`.
pub(super) fn collapse(ast: &Ast, src: &str, attrs: &[AttrEffect]) -> Option<Collapse> {
    let forest = ast.attr_forest();
    attrs.iter().find_map(|effect| {
        let AttrKind::Normal(item) = effect.attr.kind else {
            return None;
        };
        let AttrInput::Group(group) = item.input else {
            return None;
        };
        let named = item.path.is_word(forest, src, "collapse_debuginfo");
        let text = named.then(|| &src[forest.node(group).span.range()])?;
        Collapse::of(text.trim_matches(['(', ')', ' ', '\n', '\t', ',']))
    })
}

impl State {
    /// Whether `offset` of unit `file` is in its source text, not in what
    /// an expansion appended to it.
    pub fn is_source(&self, file: u32, offset: u32) -> bool {
        offset < self.files[file as usize].src_len
    }

    /// The caller location of the `call` (else the check or definition) at
    /// `node` of unit `file`: its cause's requested path, line and column.
    pub fn caller_location<'s>(
        &'s self,
        k: &Crate,
        (file, node): (u32, NodeId),
        call: bool,
        lines: &mut Lines,
    ) -> (Cow<'s, str>, u32, u32) {
        let unit = &k.files[file as usize];
        let (file, at) = self.site_of(&unit.ast, &unit.text, (file, node), call);
        let (cause_file, cause_lo) = self.cause_site(file, at);
        let (physical, offset) = self.physical(cause_file, cause_lo);
        let (line, column) = self.position(k, physical, offset, lines);
        (self.shown_path(cause_file, cause_lo), line, column)
    }

    /// Where a debugger shows the code of the expression at `node` of unit
    /// `file`: its file, line and column. Code of a macro is at its call or
    /// where the macro has it ([`Collapse`]), a method's call at the method's
    /// name, and what a block does itself, such as to drop its variables,
    /// where it ends. The tests of an arm's pattern are at the `match`, since
    /// those of an arm that is not taken run too. A variable is where it is
    /// written.
    pub fn debug_location(
        &self,
        k: &Crate,
        (file, mut node): (u32, NodeId),
        begins: bool,
        lines: &mut Lines,
    ) -> (u32, u32, u32) {
        let unit = &k.files[file as usize];
        if let Some(of) = matched(&unit.ast, (file, node), lines)
            && !is_variable(k, (file, node), lines)
        {
            node = of;
        }
        let block = unit
            .ast
            .get(node)
            .filter(|n| !begins && matches!(n.kind, Kind::Block { .. }));
        let brace = block.and_then(|block| block.span.hi.checked_sub(1));
        let brace = brace.filter(|&at| unit.text.as_bytes().get(at as usize) == Some(&b'}'));
        // An `.await` is where that stands, as a method's call is at its name.
        let awaits = (unit.ast.get(node))
            .filter(|n| {
                matches!(
                    n.kind,
                    Kind::Unary {
                        op: UnOp::Await,
                        ..
                    }
                )
            })
            .filter(|n| unit.text[..n.span.hi as usize].ends_with("await"));
        let word = awaits.map(|n| n.span.hi - "await".len() as u32);
        let (file, offset) = match brace.or(word) {
            Some(at) => (file, at),
            None => self.site_of(&unit.ast, &unit.text, (file, node), true),
        };
        let (file, offset) = self.debug_site(file, offset);
        let (file, offset) = self.physical(file, offset);
        let (line, column) = self.position(k, file, offset, lines);
        (file, line, column)
    }

    /// The call of the outermost macro whose code a debugger shows at its
    /// call, of those that the syntax at `offset` of unit `file` came from, or
    /// that syntax itself.
    fn debug_site(&self, mut file: u32, mut offset: u32) -> (u32, u32) {
        let mut shown = (file, offset);
        loop {
            let context = syntax_context(&self.files, file, offset);
            if context == 0 || context == INHERIT {
                return shown;
            }
            let inv = &self.invocations[context as usize - 1];
            (file, offset) = (inv.file, inv.original.lo);
            if self.collapsed(inv.mac) {
                shown = (file, offset);
            }
        }
    }

    /// Whether a debugger shows the code of macro `mac` at its calls. The
    /// source of another crate's is not known, nor is there one of the
    /// compiler's.
    fn collapsed(&self, mac: u32) -> bool {
        match self.macros[mac as usize].kind {
            MacroKind::Rules { node, .. } if node != NONE => {
                let option = (self.config.session.as_deref()).map(|session| session.collapse);
                let own = self.collapses.get(&mac).copied();
                option.unwrap_or_default().includes(own)
            }
            _ => true,
        }
    }

    /// What a debugger is told of the path of physical file `file`.
    pub fn debug_path(&self, file: u32) -> Cow<'_, str> {
        let path = &self.files[file as usize].path;
        match self.config.session.as_deref() {
            Some(session) => session.renames.in_debug(path),
            None => Cow::Borrowed(path),
        }
    }

    /// What the crate's code sees as the path of the source that holds
    /// `offset` of unit `file`.
    pub(super) fn shown_path(&self, file: u32, offset: u32) -> Cow<'_, str> {
        let path = super::requested_path(&self.files, file, offset);
        match self.config.session.as_deref() {
            Some(session) => session.renames.in_code(path),
            None => Cow::Borrowed(path),
        }
    }

    /// What tells the cause of the expression at `node` of unit `file`. An operand a
    /// macro got from its call does not make the expression the call's:
    /// `$a / $b` is the macro's by its operator. The parentheses around an
    /// expression are part of it if they were written with it.
    fn site_of(
        &self,
        ast: &Ast,
        text: &str,
        (file, node): (u32, NodeId),
        call: bool,
    ) -> (u32, u32) {
        let context = |at: u32| match syntax_context(&self.files, file, at) {
            INHERIT => 0,
            context => context,
        };
        let (start, own) = site(ast, text, node, call);
        let mut at = start;
        let mut found = context(start);
        if own != start && found == 0 {
            (at, found) = match context(own) {
                0 => (start, 0),
                context => (own, context),
            };
        }
        // A group is numbered right after what it holds.
        let mut inner = node;
        while start == ast.node(node).span.lo
            && let Some(outer) = ast.get(NodeId::from_index(inner.index() + 1))
            && outer.kind == Kind::Group(inner)
            && context(outer.span.lo) == found
        {
            at = outer.span.lo;
            inner = NodeId::from_index(inner.index() + 1);
        }
        (file, at)
    }

    /// The line and column of `offset` in physical file `physical`.
    pub(super) fn position(
        &self,
        k: &Crate,
        physical: u32,
        offset: u32,
        lines: &mut Lines,
    ) -> (u32, u32) {
        let text = &k.files[physical as usize].text;
        let cached = &self.files[physical as usize].line_starts;
        let starts: &[u32] = if !cached.is_empty() {
            cached
        } else {
            let src_len = (self.files[physical as usize].src_len as usize).min(text.len());
            lines
                .starts
                .entry(physical)
                .or_insert_with(|| crate::source::line_starts(&text.as_bytes()[..src_len]))
        };
        let line = starts.partition_point(|&start| start <= offset);
        let start = starts[line - 1];
        let (from, before) = match lines.last {
            (file, on, at, before) if (file, on) == (physical, start) && at <= offset => {
                (at, before)
            }
            _ => (start, 0),
        };
        let Some(passed) = text.get(from as usize..offset as usize) else {
            return (line as u32, 1);
        };
        let before = before + passed.chars().count();
        lines.last = (physical, start, offset, before);
        (line as u32, before as u32 + 1)
    }
}
