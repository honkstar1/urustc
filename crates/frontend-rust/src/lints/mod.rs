//! Lint levels and lint diagnostics.
//!
//! A definition's levels are its lint parent's levels with its own
//! `allow`/`expect`/`warn`/`deny`/`forbid` attributes applied in order; a
//! function's own levels include its body's inner attributes. The lint
//! parent is the function whose body holds the item, or else its module;
//! the crate root starts from the default levels. Levels are memoized per
//! definition. Inside a body, an attributed statement, block or other
//! expression is a lint scope ([`Scope`]) over its parent scope or its
//! definition. Weakening a lint that an attribute (not a group) forbade
//! is an error at the weakening attribute. `expect` suppresses a lint as
//! `allow` does, and an expectation no suppressed lint fulfilled is
//! `unfulfilled_lint_expectations` after the body lints ([`expect`]).
//!
//! A lint at `warn` is written to standard error when it is found, as
//! `warning[LINT]: file FILE: OFFSET: MESSAGE`; at `deny` or `forbid` it
//! is the compilation's error. The item attribute contracts ([`attrs`])
//! run before type checking; body scopes and the discard lints
//! ([`discard`]) run after body construction.

mod asmlabels;
pub mod atomics;
pub mod attrlits;
pub mod attrs;
pub mod autorefs;
mod catalog;
pub mod commandline;
pub mod coroutines;
pub mod deadcode;
pub mod delimiters;
pub mod deprecated;
pub mod discard;
pub mod docattrs;
mod docoptions;
pub mod editions;
pub mod expect;
pub mod explicitlinkage;
pub mod externs;
mod forms;
pub mod globs;
pub mod imports;
pub mod inline;
pub mod interface;
pub mod internal;
pub mod knownpanics;
pub mod lanelimits;
pub mod legacy;
mod libcalls;
pub mod linkage;
pub mod lintattrs;
pub mod longeval;
mod names;
pub mod naming;
pub mod nativelibs;
mod nodes;
pub mod nullargs;
pub mod optimize;
pub mod packed;
pub mod patterns;
pub mod places;
pub mod provenance;
pub mod runtimesymbols;
pub mod staticrefs;
pub mod syntaxgates;
pub mod targetfeatures;
pub mod targets;
mod textflow;
pub mod underscore;
pub mod unimplemented;
pub mod uninhabited;
pub mod unreachable;
pub mod unsafecode;
pub mod unsafeops;
pub mod unusedmut;
pub mod variantnames;

pub use catalog::Lint;
use catalog::{COUNT, named};

use std::borrow::Cow;
use std::sync::Arc;

use crate::attr::{AttrInput, AttrKind};
use crate::configuration::{AttrEffect, Tools};
use crate::expand::{ExpandError, Expanded};
use crate::lexer::{Punct, TokenKind};
use crate::names::{Crate, DefKind, FxMap, NONE, ScopeKind, node_key};
use crate::syntax::{ItemKind, Kind, NodeId};
use crate::tree::{Delim, Forest, NodeKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Allow,
    /// `#[expect]`: suppressed like `allow`.
    Expect,
    Warn,
    Deny,
    Forbid,
}

impl Level {
    pub fn from_attr(name: &str) -> Option<Level> {
        Some(match name {
            "allow" => Level::Allow,
            "expect" => Level::Expect,
            "warn" => Level::Warn,
            "deny" => Level::Deny,
            "forbid" => Level::Forbid,
            _ => return None,
        })
    }

    /// The level as an attribute and an option spell it.
    pub fn name(self) -> &'static str {
        match self {
            Level::Allow => "allow",
            Level::Expect => "expect",
            Level::Warn => "warn",
            Level::Deny => "deny",
            Level::Forbid => "forbid",
        }
    }
}

/// The levels in effect at a definition.
#[derive(Clone, Copy, Debug)]
pub struct Levels {
    levels: [Level; COUNT],
    /// Bitmask: whether a lint's `forbid` came from a group, which rustc lets
    /// an inner attribute weaken (with only a compatibility warning).
    group_forbid: u128,
    /// Bitmask: the lints `--force-warn` keeps at `warn`.
    forced: u128,
    /// The expectation of each lint at `expect`, a frame of
    /// [`Linter::frames`], or [`NONE`].
    expects: u32,
    /// The `warnings` level, which applies to lints at `warn`.
    warnings: Level,
    /// The `--cap-lints` ceiling over every level.
    cap: Level,
}

impl Levels {
    const DEFAULT: Levels = Levels {
        levels: catalog::DEFAULTS,
        group_forbid: 0,
        forced: 0,
        expects: NONE,
        warnings: Level::Warn,
        cap: Level::Forbid,
    };

    /// The default levels for `edition`: before edition 2024,
    /// `unsafe_op_in_unsafe_fn` is `allow` and `static_mut_refs` is `warn`.
    pub fn for_edition(edition: crate::edition::Edition) -> Levels {
        let mut levels = Levels::DEFAULT;
        if !edition.at_least_2024() {
            levels.levels[Lint::StaticMutRefs as usize] = Level::Warn;
            levels.levels[Lint::UnsafeOpInUnsafeFn as usize] = Level::Allow;
        }
        levels
    }

    /// The default levels for `edition`, all allowed when `silent`
    /// (`--cap-lints=allow`).
    pub fn capped(silent: bool, edition: crate::edition::Edition) -> Levels {
        Levels {
            cap: match silent {
                true => Level::Allow,
                false => Level::Forbid,
            },
            ..Levels::for_edition(edition)
        }
    }

    #[inline]
    pub fn level(&self, lint: Lint) -> Level {
        if self.is_forced(lint) {
            return Level::Warn;
        }
        let level = match self.levels[lint as usize] {
            Level::Warn => self.warnings,
            level => level,
        };
        level.min(self.cap)
    }

    /// Whether `--force-warn` decides `lint`'s level.
    pub fn is_forced(&self, lint: Lint) -> bool {
        self.forced & lint.bit() != 0
    }

    /// Whether `lint` is allowed or expected here, so reporting it would
    /// do nothing: an expectation's lint is reported to fulfill it.
    pub fn suppressed(&self, lint: Lint) -> bool {
        match self.level(lint) {
            Level::Allow => true,
            Level::Expect => self.expects == NONE,
            _ => false,
        }
    }
}

/// A lint error before location: an owned message at a unit offset.
#[derive(Clone, Debug)]
pub struct LintError {
    pub file: u32,
    pub offset: u32,
    pub message: Cow<'static, str>,
    /// Whether the error stays at its unit offset, without expansion
    /// notes: the reference's attribute contracts of the edition rules
    /// report expanded attributes where the expansion spelled them.
    pub unit: bool,
}

impl LintError {
    pub fn new(file: u32, offset: u32, message: impl Into<Cow<'static, str>>) -> LintError {
        LintError {
            file,
            offset,
            message: message.into(),
            unit: false,
        }
    }

    /// An error at unit offset `offset` as it is ([`LintError::unit`]).
    pub fn at_unit(file: u32, offset: u32, message: &'static str) -> LintError {
        LintError {
            unit: true,
            ..LintError::new(file, offset, message)
        }
    }

    /// The error at its physical location, with expansion notes.
    pub fn locate(self, expanded: &Expanded) -> ExpandError {
        if self.unit {
            return ExpandError {
                file: self.file,
                offset: self.offset,
                message: self.message,
                notes: Vec::new(),
            };
        }
        let mut located = expanded.locate(self.file, self.offset, "");
        located.message = self.message;
        located
    }
}

pub type LResult<V> = Result<V, LintError>;

/// An attributed node's attributes in effect, shared by their readers.
pub type Attrs = Arc<[AttrEffect]>;

/// `first` then `second`: `first` itself where `second` is empty.
fn joined(first: &Attrs, second: &Attrs) -> Attrs {
    if second.is_empty() {
        return Arc::clone(first);
    }
    first.iter().chain(second.iter()).copied().collect()
}

/// A lint scope in a body, recorded by body construction in preorder: an
/// attributed statement, block or other expression of `def`'s body whose
/// attributes may set lint levels or need an owner check.
#[derive(Clone, Copy, Debug)]
pub struct Scope {
    /// The enclosing scope, or [`NONE`] for the definition's levels.
    pub parent: u32,
    pub def: u32,
    pub file: u32,
    /// The attributed node, whose own attributes (not those of an
    /// attributed node it owns) belong to this scope.
    pub node: NodeId,
    /// An attributed macro invocation: rustc ignores its builtin
    /// attributes, so it sets no levels and each one is unused.
    pub invocation: bool,
}

/// Lint tool namespaces: rustc's predefined tools and the two that only
/// lints know (`rustc_lint::context::check_lint_name`).
const LINT_TOOLS: [&str; 7] = [
    "clippy",
    "diagnostic",
    "miri",
    "rust_analyzer",
    "rustc",
    "rustdoc",
    "rustfmt",
];

/// Whether body construction records one level of attributes, `first..end`
/// of an attributed node, as a lint scope: a lint-level, `inline`, `cold`,
/// `optimize`, `must_use`, `repr`, `cfg_attr`, trait-diagnostic,
/// overflow-check or `target_feature` (no function owns it) attribute, or, on a macro
/// `invocation`, any builtin attribute but `cfg`. It is decided from the
/// validated tokens, without parsing the attributes again.
pub fn is_scope(
    ast: &crate::syntax::Ast,
    src: &str,
    first: u32,
    end: u32,
    invocation: bool,
) -> bool {
    use crate::expand::attrs::{is_builtin_attr, peek_name};
    let forest = ast.attr_forest();
    ast.attr_captures()[first as usize..end as usize]
        .iter()
        .any(
            |capture| match peek_name(forest, src, capture.first, capture.after) {
                Some((name, false)) if invocation => name != "cfg" && is_builtin_attr(name),
                Some((name, false)) => matches!(
                    name,
                    "allow"
                        | "expect"
                        | "warn"
                        | "deny"
                        | "forbid"
                        | "inline"
                        | "cold"
                        | "optimize"
                        | "must_use"
                        | "repr"
                        | "cfg_attr"
                        | "rustc_inherit_overflow_checks"
                        | "rustc_on_unimplemented"
                        | "target_feature"
                ),
                Some((name, true)) => !invocation && name == "diagnostic",
                None => false,
            },
        )
}

const LINT_INPUT: &str = "malformed lint attribute input";
const LIST_PARENS: &str = "attribute list requires parentheses";

/// The crate's lint levels and the facts the lints share.
pub struct Linter<'a> {
    pub expanded: &'a Expanded,
    pub k: &'a Crate,
    /// The first denied lint that waits for the evaluation of constants.
    pub after_constants: Option<LintError>,
    /// The attribute owner of each attributed item node.
    wrappers: FxMap<u64, NodeId>,
    /// The levels at each definition asked for, an index into `kept`: most
    /// say nothing of lints and share those around them.
    memo: FxMap<u32, u32>,
    kept: Vec<Levels>,
    /// The file of each module definition whose items are a file root.
    module_files: FxMap<u32, u32>,
    /// Each impl or trait block's scope to its `Self` definition, whose
    /// item carries the block's attributes: its members' lint parent.
    blocks: FxMap<u32, u32>,
    /// The levels at the foreign block last asked for, by its node.
    foreign_block: Option<(u64, Levels)>,
    /// The `#[must_use]` functions, types and traits (a projection's
    /// bound) and their messages.
    pub must_use: FxMap<u32, Option<String>>,
    /// The attributes that their owner does not take, by unit and offset
    /// ([`targets`]): they were reported and have no effect.
    pub misplaced: FxMap<(u32, u32), ()>,
    /// The exported definitions and exact linker names.
    pub linkage: linkage::Linkage,
    /// The features each crate of the graph requests, the root's first
    /// ([`Linter::requests`]).
    features: Vec<Vec<String>>,
    /// The attributes of an item that has none.
    no_attrs: Attrs,
    /// The `--cap-lints` ceiling (`allow` for a capped provider).
    pub cap: Level,
    /// The source language and diagnostic items.
    pub roles: crate::sysroot::roles::Roles,
    /// A staged crate's library feature policies.
    pub stability: crate::sysroot::stability::Stability,
    /// The `#[rustc_comptime]` functions, which metadata marks.
    pub comptime: FxMap<u32, ()>,
    /// The bodies whose known panics depend on constants that lowering
    /// evaluates.
    pub doubtful: Vec<knownpanics::Doubtful>,
    /// The `#[rustc_promotable]` `const fn`s: a call of one with
    /// constant arguments is promotable.
    pub promotable: FxMap<u32, ()>,
    /// The types and traits coherence and specialization read
    /// attributes of, as their published heads' flags
    /// ([`crate::metadata::HEAD_FUNDAMENTAL`]), and the functions once
    /// safe ([`crate::metadata::HEAD_WAS_SAFE`]), checking overflow as
    /// their caller's crate does ([`crate::metadata::HEAD_INHERITS`]) or
    /// taking no implicit reference to a raw pointer's place
    /// ([`crate::metadata::NO_AUTOREF`]).
    pub coherence: FxMap<u32, u8>,
    /// The closures marked `#[rustc_inherit_overflow_checks]`, by file
    /// and offset.
    pub inheriting: FxMap<(u32, u32), ()>,
    /// The `#[rustc_legacy_const_generics]` functions' positions, which
    /// metadata carries.
    pub legacy: FxMap<u32, Vec<u32>>,
    /// Whether the crate is a `--source-core` provider: only its staged
    /// declarations may be promotable.
    pub source_core: bool,
    /// The `#[track_caller]` functions: their callers pass a hidden
    /// `&Location`.
    pub tracked: FxMap<u32, ()>,
    /// The items' `#[target_feature]` attributes in contract order,
    /// checked after the other contracts ([`targetfeatures`]).
    pub target_attrs: Vec<targetfeatures::Pending>,
    /// Whether some item's levels ask for `dead_code`.
    pub asks_dead_code: bool,
    /// Whether a level of the crate may be other than `allow` for
    /// `unsafe_code`.
    asks_unsafe_code: std::cell::Cell<bool>,
    /// Whether the command line or an attribute may ask for
    /// `unreachable_code`.
    pub asks_unreachable: bool,
    /// The crate's lint expectations in report order.
    expectations: Vec<expect::Expectation>,
    /// Each expectation by its list element, `node_key(file, offset)`.
    expectation_at: FxMap<u64, u32>,
    /// The expectation of each expected lint, per [`Levels::expects`].
    frames: Vec<[u32; COUNT]>,
    /// The warnings held back while a pass's order with another's is
    /// decided ([`Linter::hold`]).
    held: std::cell::RefCell<Option<Vec<Held>>>,
    /// Single-pass index of enabled attribute owners for layer scans.
    pub(crate) layer_index: std::cell::OnceCell<docattrs::LayerIndex>,
    /// By unit, the node and the definition of each that is no binding.
    nodes_of_defs: std::cell::OnceCell<FxMap<u32, Vec<(u32, u32)>>>,
    /// Memoized `#[doc(hidden)]` bit per definition.
    doc_hidden: FxMap<u32, bool>,
    /// Where the nodes that lints ask about stand.
    places: places::Places,
}

/// A warning held back: its unit position and its located text.
pub struct Held {
    pub file: u32,
    pub offset: u32,
    lint: Lint,
    located: ExpandError,
}

impl<'a> Linter<'a> {
    pub fn new(expanded: &'a Expanded) -> Linter<'a> {
        let k = &expanded.krate;
        let mut wrappers = FxMap::default();
        for (file, source) in k.files.iter().enumerate() {
            for (at, node) in source.ast.nodes().iter().enumerate() {
                if let Kind::Attributed { owned, .. } = node.kind {
                    wrappers.insert(
                        node_key(file as u32, owned.index()),
                        NodeId::from_index(at as u32),
                    );
                }
            }
        }
        let module_files = k
            .modules
            .iter()
            .filter(|m| matches!(m.body, crate::names::load::Body::FileRoot))
            .map(|m| (m.def, m.file))
            .collect();
        let blocks = (k
            .own_defs()
            .map(|def| (def as usize, &k.defs[def as usize])))
        .filter(|(_, d)| {
            d.kind == DefKind::SelfType
                && d.members != NONE
                && d.scope == d.members
                && matches!(
                    k.scopes[d.scope as usize].kind,
                    ScopeKind::Impl | ScopeKind::Trait
                )
        })
        .map(|(def, d)| (d.scope, def as u32))
        .collect();
        let features = (0..=k.guests.len() as u32)
            .map(|krate| internal::requested(k, &expanded.state, krate))
            .collect();
        Linter {
            expanded,
            k,
            after_constants: None,
            wrappers,
            memo: FxMap::default(),
            kept: Vec::new(),
            module_files,
            blocks,
            foreign_block: None,
            must_use: FxMap::default(),
            misplaced: FxMap::default(),
            linkage: linkage::Linkage::default(),
            features,
            no_attrs: Arc::from(Vec::new()),
            cap: Level::Forbid,
            roles: Default::default(),
            stability: Default::default(),
            comptime: FxMap::default(),
            doubtful: Vec::new(),
            promotable: FxMap::default(),
            coherence: FxMap::default(),
            inheriting: FxMap::default(),
            legacy: FxMap::default(),
            source_core: false,
            tracked: FxMap::default(),
            target_attrs: Vec::new(),
            asks_dead_code: false,
            asks_unsafe_code: Default::default(),
            asks_unreachable: false,
            expectations: Vec::new(),
            expectation_at: FxMap::default(),
            frames: Vec::new(),
            held: Default::default(),
            layer_index: std::cell::OnceCell::new(),
            nodes_of_defs: std::cell::OnceCell::new(),
            doc_hidden: FxMap::default(),
            places: Default::default(),
        }
    }

    /// Whether the crate of unit `file` requests `feature`: rustc's gates
    /// are per crate, a whole-graph guest's its own.
    pub fn requests(&self, file: u32, feature: &str) -> bool {
        (self.features[self.k.crate_of_file(file) as usize].iter()).any(|word| word == feature)
    }

    /// Holds back the warnings reported from now on.
    pub fn hold(&self) {
        *self.held.borrow_mut() = Some(Vec::new());
    }

    /// The warnings held since [`Linter::hold`]; later ones print again.
    pub fn release(&self) -> Vec<Held> {
        self.held.borrow_mut().take().unwrap_or_default()
    }

    /// Prints held warnings.
    pub fn emit(held: &[Held]) {
        for warning in held {
            let located = &warning.located;
            crate::diagnostics::warning_in(
                warning.lint.name(),
                located.file,
                located.offset,
                &located.message,
            );
            for note in &located.notes {
                crate::diagnostics::note(note);
            }
        }
    }

    /// The levels at attributed node `node` of unit `file` along its lint
    /// chain, those around it without one.
    pub fn node_chain_levels(&mut self, file: u32, node: NodeId) -> LResult<Levels> {
        let state = &self.expanded.state;
        let mut link = state.link_of(file, node);
        if link == NONE {
            let lo = self.k.files[file as usize].ast.node(node).span.lo;
            link = state.link_around(self.k, file, lo);
        }
        match link {
            NONE => self.levels(self.k.root_def),
            link => Ok(self.chain_levels(link)),
        }
    }

    /// The `#[must_use]` message of function, type or trait `def`, if it
    /// has the attribute: an imported declaration's from its metadata.
    pub fn must_use_of(&self, def: u32) -> Option<Option<String>> {
        if let Some(message) = self.must_use.get(&def) {
            return Some(message.clone());
        }
        match self.k.imported.decl(def)?.1 {
            crate::metadata::Decl::Function { must_use, .. }
            | crate::metadata::Decl::Trait { must_use, .. }
            | crate::metadata::Decl::Struct { must_use, .. }
            | crate::metadata::Decl::Enum { must_use, .. } => {
                must_use.map(|message| message.map(str::to_owned))
            }
            _ => None,
        }
    }

    /// The configured attributes of a definition's item.
    /// The attributed nodes of `files` as `(file, node)`.
    pub fn attributed_in(&self, files: &[u32]) -> Vec<(u32, u32)> {
        self.wrappers
            .keys()
            .map(|&key| ((key >> 32) as u32, key as u32))
            .filter(|(file, _)| files.contains(file))
            .collect()
    }

    pub fn item_attrs(&self, def: u32) -> LResult<Attrs> {
        let (attrs, inner) = self.item_attr_files(def)?;
        Ok(match inner {
            Some((_, inner)) => joined(&attrs, &inner),
            None => attrs,
        })
    }

    /// [`Linter::item_attrs`] of `def` as two groups: those of its own
    /// file, then a module file's inner attributes with that file, whose
    /// attribute forest they index.
    pub fn item_attr_files(&self, def: u32) -> LResult<(Attrs, Option<(u32, Attrs)>)> {
        let d = self.k.defs[def as usize];
        if def == self.k.root_def {
            return Ok((self.node_attrs(0, self.k.files[0].ast.root())?, None));
        }
        // A whole-graph guest's root: its root file's attributes.
        if let Some(g) = self.k.guests.iter().find(|g| g.def == def) {
            let file = self.k.modules[g.module as usize].file;
            return Ok((
                self.node_attrs(file, self.k.files[file as usize].ast.root())?,
                None,
            ));
        }
        let attrs = match self.wrappers.get(&node_key(d.file, d.node)) {
            Some(&wrapper) => self.node_attrs(d.file, wrapper)?,
            None => Arc::clone(&self.no_attrs),
        };
        // A module file's own inner attributes follow its `mod` item's.
        if d.kind == DefKind::Module
            && let Some(&file) = self.module_files.get(&def)
            && file != d.file
        {
            let root = self.k.files[file as usize].ast.root();
            return Ok((attrs, Some((file, self.node_attrs(file, root)?))));
        }
        // So do a function body's inner attributes.
        if d.kind == DefKind::Function
            && let Some(body) = self.fn_body(def)
        {
            let inner = self.node_attrs(d.file, body)?;
            return Ok((joined(&attrs, &inner), None));
        }
        Ok((attrs, None))
    }

    /// The configured attributes of the item at `node` of `file`, read
    /// through its attribute wrapper.
    pub fn wrapper_attrs(&self, file: u32, node: u32) -> LResult<Attrs> {
        match self.wrappers.get(&node_key(file, node)) {
            Some(&wrapper) => self.node_attrs(file, wrapper),
            None => Ok(Arc::clone(&self.no_attrs)),
        }
    }

    /// The `Self` definition of an impl or trait block's member scope,
    /// whose node is the block's item.
    pub fn block_self(&self, scope: u32) -> Option<u32> {
        self.blocks.get(&scope).copied()
    }

    /// Whether a derive wrote the impl whose members' scope is `scope`.
    pub fn is_derived(&self, scope: u32) -> LResult<bool> {
        let Some(block) = self.block_self(scope) else {
            return Ok(false);
        };
        let source = &self.k.files[self.k.defs[block as usize].file as usize];
        let forest = source.ast.attr_forest();
        Ok(
            (self.item_attrs(block)?.iter()).any(|effect| match effect.attr.kind {
                AttrKind::Normal(item) => {
                    (item.path).is_word(forest, &source.text, "automatically_derived")
                }
                AttrKind::Doc(_) => false,
            }),
        )
    }

    /// Whether a definition's item is documented (rustc_lint's
    /// `has_doc`): a doc comment, `doc = ".."`, or `doc(hidden)` among its
    /// attributes, a module file's inner ones included.
    pub fn documented(&self, def: u32) -> LResult<bool> {
        let k = self.k;
        if def == k.root_def {
            return self.documented_at(0, k.files[0].ast.root());
        }
        let d = k.defs[def as usize];
        if let Some(&wrapper) = self.wrappers.get(&node_key(d.file, d.node))
            && self.documented_at(d.file, wrapper)?
        {
            return Ok(true);
        }
        if d.kind == DefKind::Function
            && let Some(body) = self.fn_body(def)
        {
            return self.documented_at(d.file, body);
        }
        match self.module_files.get(&def) {
            Some(&file) if d.kind == DefKind::Module && file != d.file => {
                self.documented_at(file, k.files[file as usize].ast.root())
            }
            _ => Ok(false),
        }
    }

    /// Where a report about the whole crate of root file `file` is: at its
    /// first token, or for the course's compiler at the start.
    pub(crate) fn crate_start(&self, file: u32) -> u32 {
        if self.expanded.state.config.session.is_none() {
            return 0;
        }
        let mut lexer = crate::lexer::Lexer::new(&self.k.files[file as usize].text);
        while let Some(Ok(token)) = lexer.next_token() {
            let trivia = matches!(
                token.kind,
                TokenKind::Whitespace | TokenKind::LineComment | TokenKind::BlockComment
            );
            if !trivia {
                return token.span.lo;
            }
        }
        0
    }

    /// [`Linter::documented`] of one attributed node's attributes.
    pub fn documented_at(&self, file: u32, node: NodeId) -> LResult<bool> {
        let source = &self.k.files[file as usize];
        let forest = source.ast.attr_forest();
        let src = source.text.as_str();
        Ok(self
            .node_attrs(file, node)?
            .iter()
            .any(|effect| match effect.attr.kind {
                AttrKind::Doc(_) => true,
                AttrKind::Normal(item) if matches!(item.input, AttrInput::Value { .. }) => {
                    item.path.is_word(forest, src, "doc")
                }
                AttrKind::Normal(_) => self.hides_docs(file, effect),
            }))
    }

    /// Whether `def` itself carries `#[doc(hidden)]`, a module file's
    /// inner attributes included. Result is cached per definition.
    pub fn is_doc_hidden(&mut self, def: u32) -> LResult<bool> {
        if let Some(&hidden) = self.doc_hidden.get(&def) {
            return Ok(hidden);
        }
        let (own, inner) = self.item_attr_files(def)?;
        let file = if def == self.k.root_def {
            0
        } else {
            self.k.defs[def as usize].file
        };
        let hidden = own.iter().any(|e| self.hides_docs(file, e))
            || inner.is_some_and(|(file, attrs)| attrs.iter().any(|e| self.hides_docs(file, e)));
        self.doc_hidden.insert(def, hidden);
        Ok(hidden)
    }

    /// Whether attribute `effect` of `file` is a `doc(hidden)`.
    fn hides_docs(&self, file: u32, effect: &AttrEffect) -> bool {
        let source = &self.k.files[file as usize];
        let (forest, src) = (source.ast.attr_forest(), source.text.as_str());
        let AttrKind::Normal(item) = effect.attr.kind else {
            return false;
        };
        let AttrInput::Group(group) = item.input else {
            return false;
        };
        item.path.is_word(forest, src, "doc")
            && forest.children(group).any(|id| {
                let node = forest.node(id);
                matches!(node.kind, NodeKind::Token(TokenKind::Ident))
                    && &src[node.span.range()] == "hidden"
            })
    }

    /// `levels` under the attributes of node `node` of `file`, which is no
    /// definition: a field or a foreign block.
    pub fn levels_at(&mut self, levels: Levels, file: u32, node: NodeId) -> LResult<Levels> {
        let attrs = self.node_attrs(file, node)?;
        self.apply_each(levels, attrs.iter().map(|effect| (file, effect)))
    }

    /// The levels of the `extern` block of foreign item `def`.
    pub fn block_levels(&mut self, def: u32) -> LResult<Levels> {
        let around = match self.lint_parent(def) {
            NONE => self.k.root_def,
            parent => parent,
        };
        let levels = self.levels(around)?;
        self.foreign_levels(levels, def)
    }

    /// `levels`, those around foreign item `def`, under the attributes of
    /// its `extern` block, which its items share.
    fn foreign_levels(&mut self, levels: Levels, def: u32) -> LResult<Levels> {
        let Some(&block) = self.k.foreign.get(&def) else {
            return Ok(levels);
        };
        let key = node_key(self.k.defs[def as usize].file, block);
        if let Some(&(known, levels)) = self.foreign_block.as_ref()
            && known == key
        {
            return Ok(levels);
        }
        let levels = match self.wrappers.get(&key) {
            Some(&wrapper) => self.levels_at(levels, (key >> 32) as u32, wrapper)?,
            None => levels,
        };
        self.foreign_block = Some((key, levels));
        Ok(levels)
    }

    /// The attributed body of a function, the owner of its inner
    /// attributes.
    pub fn fn_body(&self, def: u32) -> Option<NodeId> {
        let d = self.k.defs[def as usize];
        let ast = &self.k.files[d.file as usize].ast;
        let Kind::Item(id) = ast.node(NodeId::from_index(d.node)).kind else {
            return None;
        };
        match ast.item(id).kind {
            ItemKind::Function(sig) => sig
                .body
                .filter(|&body| matches!(ast.node(body).kind, Kind::Attributed { .. })),
            _ => None,
        }
    }

    /// The attributes in effect of the attributed node `node` of `file`,
    /// shared with expansion's record of them.
    pub fn node_attrs(&self, file: u32, node: NodeId) -> LResult<Attrs> {
        let source = &self.k.files[file as usize];
        let state = &self.expanded.state;
        // Expansion checked the predicates' gates; their values may be
        // substituted fragments.
        state
            .effective_attrs(&source.ast, &source.text, file, node)
            .map_err(|error| LintError::new(file, error.offset, error.message))
    }

    /// The function, impl or trait block, or module whose levels a
    /// definition starts from.
    pub(crate) fn lint_parent(&self, def: u32) -> u32 {
        if def == self.k.root_def || self.is_own_root(def) {
            return NONE;
        }
        self.parent_from(self.k.defs[def as usize].scope, def)
    }

    /// The definition whose lint levels syntax of `scope` starts from: a
    /// function, impl or trait block, enum or module (imports).
    pub(crate) fn scope_owner(&self, scope: u32) -> u32 {
        self.parent_from(scope, NONE)
    }

    /// The declaration that encloses `def`: its module, block, type or
    /// function; the root's is itself.
    pub(crate) fn enclosing(&self, def: u32) -> u32 {
        self.parent_from(self.k.defs[def as usize].scope, def)
    }

    /// The attribute wrapper of item node `(file, node)`.
    pub(crate) fn wrapper(&self, file: u32, node: u32) -> Option<NodeId> {
        self.wrappers.get(&node_key(file, node)).copied()
    }

    /// The file whose root holds module `def`'s items.
    pub(crate) fn module_file(&self, def: u32) -> Option<u32> {
        self.module_files.get(&def).copied()
    }

    /// Reports a lint at `level` ([`Linter::report`]).
    pub fn report_at(&self, level: Level, lint: Lint, error: LintError) -> LResult<()> {
        let mut levels = Levels::DEFAULT;
        levels.levels[lint as usize] = level;
        self.report(&levels, lint, error)
    }

    /// The nearest lint parent from `scope` up that is not `def`.
    fn parent_from(&self, mut scope: u32, def: u32) -> u32 {
        while scope != NONE {
            let sc = self.k.scopes[scope as usize];
            match sc.kind {
                // A function's item scope, or a variant's enum.
                ScopeKind::Item | ScopeKind::AssocItem | ScopeKind::Adt
                    if sc.owner != NONE && sc.owner != def =>
                {
                    return sc.owner;
                }
                ScopeKind::Module => {
                    let module = self.k.modules[sc.module as usize].def;
                    if module != def {
                        return module;
                    }
                }
                // A member's block (`#[deny(..)] impl S { .. }`).
                ScopeKind::Impl | ScopeKind::Trait => {
                    if let Some(&block) = self.blocks.get(&scope)
                        && block != def
                    {
                        return block;
                    }
                }
                _ => {}
            }
            scope = sc.parent;
        }
        self.k.root_def
    }

    /// The levels at a definition, applying (and checking) the lint
    /// attributes of it and its unvisited lint parents, outermost first.
    pub fn levels(&mut self, def: u32) -> LResult<Levels> {
        if let Some(&at) = self.memo.get(&def) {
            return Ok(self.kept[at as usize]);
        }
        let attrs = self.item_attrs(def)?;
        self.levels_with(def, &attrs)
    }

    /// [`Linter::levels`] of a definition whose configured attributes the
    /// caller already holds.
    pub fn levels_with(&mut self, def: u32, attrs: &[AttrEffect]) -> LResult<Levels> {
        if let Some(&at) = self.memo.get(&def) {
            return Ok(self.kept[at as usize]);
        }
        let mut chain = Vec::new();
        let krate = match def == self.k.root_def {
            true => 0,
            false => self.k.crate_of_def(def),
        };
        let mut at = if def == self.k.root_def {
            NONE
        } else {
            self.lint_parent(def)
        };
        let mut levels = loop {
            if at == NONE {
                break self.keep(self.base_levels(krate));
            }
            if let Some(&levels) = self.memo.get(&at) {
                break levels;
            }
            chain.push(at);
            at = self.lint_parent(at);
        };
        while let Some(at) = chain.pop() {
            levels = self.apply_all(levels, at, &self.item_attrs(at)?)?;
        }
        let levels = self.apply_all(levels, def, attrs)?;
        Ok(self.kept[levels as usize])
    }

    /// `around`, the levels of the function that definition `def` is in,
    /// under the attributes of the blocks, statements and arms between the
    /// two (`#[allow(unsafe_code)] { unsafe fn f() {} }`).
    fn body_levels(&mut self, around: u32, def: u32) -> LResult<u32> {
        let d = self.k.defs[def as usize];
        let state = &self.expanded.state;
        let Some(&link) = state.body_items.get(&node_key(d.file, d.node)) else {
            return Ok(around);
        };
        let owner = self.lint_parent(def);
        let owner = (self.k.defs.get(owner as usize)).filter(|o| o.kind == DefKind::Function);
        let body = owner.and_then(|o| Some((o.file, self.fn_body(self.lint_parent(def))?)));
        let mut links = Vec::new();
        for at in state.lint_links(link) {
            let ast = &self.k.files[at.file as usize].ast;
            let mut owned = at.node;
            while let Kind::Attributed { owned: inner, .. } = ast.node(owned).kind {
                owned = inner;
            }
            if at.file == d.file && owned.index() == d.node {
                continue;
            }
            // The function's own attributes, and those around it, are its.
            if matches!(ast.node(owned).kind, Kind::Item(_) | Kind::Crate(_))
                || body == Some((at.file, at.node))
            {
                break;
            }
            links.push(at);
        }
        if links.is_empty() {
            return Ok(around);
        }
        let mut levels = self.kept[around as usize];
        // The body's scopes keep what these expect ([`Linter::scope_levels`]).
        let mut touched = Vec::new();
        for at in links.iter().rev() {
            for effect in self.node_attrs(at.file, at.node)?.iter() {
                self.apply(&mut levels, at.file, effect, &mut touched)?;
            }
        }
        Ok(self.keep(levels))
    }

    fn keep(&mut self, levels: Levels) -> u32 {
        self.kept.push(levels);
        self.kept.len() as u32 - 1
    }

    /// Applies a definition's lint attributes over its parent's levels,
    /// `around`, and memoizes the result.
    fn apply_all(&mut self, around: u32, def: u32, attrs: &[AttrEffect]) -> LResult<u32> {
        let around = self.body_levels(around, def)?;
        // An `extern` block's attributes count for its items.
        let foreign = self.k.foreign.contains_key(&def);
        let plain = |e: &AttrEffect| matches!(e.attr.kind, AttrKind::Doc(_));
        if !foreign && attrs.iter().all(plain) {
            self.memo.insert(def, around);
            return Ok(around);
        }
        let file = if def == self.k.root_def {
            0
        } else {
            self.k.defs[def as usize].file
        };
        // A module file's inner attributes ([`Linter::item_attrs`]) are
        // read from that file (`policies/modules/`).
        let (outer, inner_file) = match self.module_files.get(&def) {
            Some(&inner) if def != self.k.root_def && inner != file => {
                let d = self.k.defs[def as usize];
                let outer = match self.wrappers.get(&node_key(d.file, d.node)) {
                    Some(&wrapper) => self.node_attrs(d.file, wrapper)?.len(),
                    None => 0,
                };
                (outer, inner)
            }
            _ => (attrs.len(), file),
        };
        let effects = attrs.iter().enumerate();
        let effects = effects.map(|(at, e)| (if at < outer { file } else { inner_file }, e));
        let sets = |(file, effect): (u32, &AttrEffect)| self.sets_levels(file, effect);
        let levels = match foreign || effects.clone().any(sets) {
            true => {
                let levels = self.foreign_levels(self.kept[around as usize], def)?;
                let levels = self.apply_each(levels, effects)?;
                self.keep(levels)
            }
            false => around,
        };
        self.memo.insert(def, levels);
        Ok(levels)
    }

    /// Whether attribute `effect` of `file` may change lint levels, as those
    /// of a level's name and `#[doc(hidden)]` do.
    fn sets_levels(&self, file: u32, effect: &AttrEffect) -> bool {
        let AttrKind::Normal(item) = effect.attr.kind else {
            return false;
        };
        let source = &self.k.files[file as usize];
        let word = item.path.word(source.ast.attr_forest(), &source.text);
        word.is_some_and(|word| word == "doc" || Level::from_attr(word).is_some())
    }

    /// `levels` under the attributes of one item, each with its file.
    fn apply_each<'e>(
        &mut self,
        mut levels: Levels,
        effects: impl Iterator<Item = (u32, &'e AttrEffect)> + Clone,
    ) -> LResult<Levels> {
        let mut touched = Vec::new();
        for (file, effect) in effects.clone() {
            self.apply(&mut levels, file, effect, &mut touched)?;
        }
        self.settle_expectations(&touched, &levels);
        // A hidden item owes no documentation, nor does what it holds,
        // whatever its own lint attributes say; what is in it can ask again.
        let owed = &mut levels.levels[Lint::MissingDocs as usize];
        if *owed != Level::Allow && { effects }.any(|(file, e)| self.hides_docs(file, e)) {
            *owed = Level::Allow;
        }
        Ok(levels)
    }

    /// Applies one `allow`/`expect`/`warn`/`deny`/`forbid` attribute: a
    /// parenthesized list of lint paths, optionally ending in `reason =
    /// "..."`, as `rustc_lint::levels` reads it. The expectations it
    /// writes are added to `touched`.
    fn apply(
        &mut self,
        levels: &mut Levels,
        file: u32,
        effect: &AttrEffect,
        touched: &mut Vec<u32>,
    ) -> LResult<()> {
        let source = &self.k.files[file as usize];
        let mut sink = expect::Sink {
            at: &self.expectation_at,
            frames: &mut self.frames,
            touched,
        };
        if let Some(unused) = apply_to(
            levels,
            source.ast.attr_forest(),
            &source.text,
            file,
            effect,
            &self.expanded.state.config.tools,
            Some(&mut sink),
            true,
        )? {
            return self.report(levels, Lint::UnusedAttributes, unused);
        }
        Ok(())
    }
}

impl Linter<'_> {
    /// The levels at the syntax under lint chain link `link`, as
    /// [`chain_level`] finds them, with the chain's expectations, so a
    /// lint it suppresses fulfills them (a deprecated import under
    /// `#[expect(deprecated)]`).
    pub fn chain_levels(&mut self, link: u32) -> Levels {
        let (k, state) = (self.k, &self.expanded.state);
        let outermost = state.lint_links(link).last().map_or(0, |at| at.file);
        let mut levels = self.base_levels(k.crate_of_file(outermost));
        let mut touched = Vec::new();
        for at in state.lint_links(link).iter().rev() {
            let source = &k.files[at.file as usize];
            let Ok(effects) = state.effective_attrs(&source.ast, &source.text, at.file, at.node)
            else {
                continue;
            };
            let mut sink = expect::Sink {
                at: &self.expectation_at,
                frames: &mut self.frames,
                touched: &mut touched,
            };
            for effect in effects.iter() {
                let _ = apply_to(
                    &mut levels,
                    source.ast.attr_forest(),
                    &source.text,
                    at.file,
                    effect,
                    &state.config.tools,
                    Some(&mut sink),
                    false,
                );
            }
        }
        self.settle_expectations(&touched, &levels);
        levels
    }
}

/// The level of `lint` at the syntax under lint chain link `link`
/// ([`crate::expand::State::lint_link`]): the default levels, then each
/// link's lint attributes, outermost first, over the crate's `levels`.
/// Expansion asks before the crate's levels exist (a deprecated macro's
/// use); collection checked the attributes' forms, and the forbidden
/// weakenings are [`lintattrs::forbidden`]'s to report.
pub fn chain_level(
    k: &Crate,
    state: &crate::expand::State,
    link: u32,
    lint: Lint,
    mut levels: Levels,
) -> Level {
    for at in state.lint_links(link).iter().rev() {
        let source = &k.files[at.file as usize];
        let Ok(effects) = state.effective_attrs(&source.ast, &source.text, at.file, at.node) else {
            continue;
        };
        for effect in effects.iter() {
            let _ = apply_to(
                &mut levels,
                source.ast.attr_forest(),
                &source.text,
                at.file,
                effect,
                &state.config.tools,
                None,
                false,
            );
        }
    }
    levels.level(lint)
}

/// [`Linter::apply`] over one attribute of `forest` and `src`: the
/// `unused_attributes` warning of a list without lints is returned. An
/// `expect` records its expectations in `sink`, when given. Unless
/// `strict`, a malformed form is skipped and only a forbidden weakening
/// is an error.
#[allow(clippy::too_many_arguments)]
fn apply_to(
    levels: &mut Levels,
    forest: &Forest,
    src: &str,
    file: u32,
    effect: &AttrEffect,
    tools: &Tools,
    mut sink: Option<&mut expect::Sink<'_>>,
    strict: bool,
) -> LResult<Option<LintError>> {
    {
        let AttrKind::Normal(item) = effect.attr.kind else {
            return Ok(None);
        };
        let mut segments = item.path.segments(forest, src);
        let (Some(name), None) = (segments.next(), segments.next()) else {
            return Ok(None);
        };
        let Some(level) = Level::from_attr(name) else {
            return Ok(None);
        };
        let at = effect.attr.span.lo;
        let malformed = |error: LintError| match strict {
            true => Err(error),
            false => Ok(None),
        };
        let AttrInput::Group(group) = item.input else {
            return malformed(LintError::new(file, at, lintattrs::LIST_REQUIRED));
        };
        if forest.node(group).group() != Some(Delim::Paren) {
            return malformed(LintError::new(file, at, LIST_PARENS));
        }
        let mut lints = 0;
        for element in elements(forest, group) {
            let source = (forest, src, file, tools);
            match apply_element(levels, source, (level, at), element, sink.as_deref_mut()) {
                Ok(counts) => lints += u32::from(counts),
                Err(Refused::Form(error)) => return malformed(error),
                Err(Refused::Forbidden(error)) => return Err(error),
            }
        }
        if lints == 0 {
            let message = format!("{name} attribute without lints has no effect");
            return Ok(Some(LintError::new(file, at, message)));
        }
        Ok(None)
    }
}

/// Why [`apply_element`] applies nothing.
enum Refused {
    /// The element has no form that rustc reads.
    Form(LintError),
    /// It weakens a lint that a `forbid` holds.
    Forbidden(LintError),
}

/// Applies `element` of a lint attribute at `at` that sets `level`, and says
/// whether it names a lint, as all but a reason do.
fn apply_element(
    levels: &mut Levels,
    (forest, src, file, tools): (&Forest, &str, u32, &Tools),
    (level, at): (Level, u32),
    element: Element,
    sink: Option<&mut expect::Sink<'_>>,
) -> Result<bool, Refused> {
    let offset = forest.offset(element.start);
    // A final `reason = "..."` explains the attribute; the
    // reference rejects any other `reason` at the attribute
    // ([`lintattrs`]). The word alone is a lint's name.
    if is_reason_name(forest, src, element) && element.end > element.start + 1 {
        return match lintattrs::reason_error(forest, src, element, None) {
            Some(message) => Err(Refused::Form(LintError::new(file, at, message))),
            None => Ok(false),
        };
    }
    // A substituted fragment is not read as a lint (the
    // reference takes `#[allow($p)]`).
    if element.end == element.start + 1
        && forest.node(element.start).kind == NodeKind::Token(TokenKind::Opaque)
    {
        return Ok(true);
    }
    let Some(path) = lint_path(forest, src, element) else {
        return Err(Refused::Form(LintError::new(file, offset, LINT_INPUT)));
    };
    let lint_name = match path {
        LintPath::Name(lint_name) => lint_name,
        // A tool lint `tool::name` is not ours.
        LintPath::Tool(tool) if LINT_TOOLS.contains(&tool) || tools.lints(tool) => {
            return Ok(true);
        }
        LintPath::Tool(_) => {
            let (at, message) = match levels.cap {
                Level::Forbid => (offset, lintattrs::UNKNOWN_TOOL),
                _ => (at, lintattrs::CAPPED_TOOL),
            };
            return Err(Refused::Form(LintError::new(file, at, message)));
        }
    };
    if level == Level::Expect
        && let Some(sink) = sink
        && sink.expect(levels, node_key(file, offset), lint_name)
    {
        return Ok(true);
    }
    if lint_name == "warnings" {
        levels.warnings = level;
        return Ok(true);
    }
    // A group is any name that is not its one lint's own name.
    let group = !matches!(named(lint_name), [only] if only.name() == lint_name);
    for &lint in named(lint_name) {
        let slot = lint as usize;
        let bit = lint.bit();
        // Under `--cap-lints` the old level is capped first
        // (rustc's `reveal_actual_level`), so no forbid holds; nor does one
        // of a lint that `--force-warn` keeps.
        let forbidden = levels.levels[slot] == Level::Forbid
            && levels.cap == Level::Forbid
            && (levels.forced & bit) == 0
            && (levels.group_forbid & bit) == 0;
        // A `deny` inside a `forbid` is ignored (rustc's
        // `LintLevelsBuilder::insert_spec`; `forbid-deny`).
        if forbidden && level == Level::Deny {
            continue;
        }
        if forbidden && level != Level::Forbid {
            return Err(Refused::Forbidden(LintError::new(
                file,
                at,
                format!("forbidden {} lint cannot be weakened", lint.display()),
            )));
        }
        levels.levels[slot] = level;
        if group && level == Level::Forbid {
            levels.group_forbid |= bit;
        } else {
            levels.group_forbid &= !bit;
        }
    }
    Ok(true)
}

impl Linter<'_> {
    /// Evaluates every body scope in order: its levels over its parent's
    /// (lint attributes checked as on items), then the owner checks of its
    /// other attributes. Returns the levels of each scope.
    pub fn scope_levels(&mut self, scopes: &[Scope]) -> LResult<Vec<Levels>> {
        let mut out: Vec<Levels> = Vec::with_capacity(scopes.len());
        for scope in scopes {
            let mut levels = match scope.parent {
                NONE => self.levels(scope.def)?,
                parent => out[parent as usize],
            };
            let k = self.k;
            let source = &k.files[scope.file as usize];
            let effects = self
                .expanded
                .state
                .effective_attrs(&source.ast, &source.text, scope.file, scope.node)
                .map_err(|error| LintError::new(scope.file, error.offset, error.message))?;
            if scope.invocation {
                attrs::check_invocation(self, scope.file, &effects, &levels)?;
            } else {
                let mut touched = Vec::new();
                for effect in effects.iter() {
                    self.apply(&mut levels, scope.file, effect, &mut touched)?;
                }
                self.settle_expectations(&touched, &levels);
                let owner = match source.ast.node(scope.node).kind {
                    Kind::Attributed { owned, .. } => owned,
                    _ => scope.node,
                };
                let at = source.ast.node(owner).span.lo;
                let closure = match source.ast.node(owner).kind {
                    Kind::Closure { .. } | Kind::ConstClosure(_) => true,
                    Kind::Block { flavor, .. } => flavor.is_coroutine(),
                    _ => false,
                };
                attrs::check_expression(self, scope.file, &effects, &levels, (at, closure))?;
            }
            out.push(levels);
        }
        Ok(out)
    }

    /// Reports a lint at `levels`: a warning now, or the error at `deny`.
    pub fn report(&self, levels: &Levels, lint: Lint, error: LintError) -> LResult<()> {
        if self.is_foreign(lint, (error.file, error.offset)) {
            return Ok(());
        }
        match levels.level(lint) {
            Level::Allow => Ok(()),
            Level::Expect => {
                self.fulfill(levels, lint);
                Ok(())
            }
            Level::Warn => {
                let (file, offset) = (error.file, error.offset);
                let located = error.locate(self.expanded);
                if let Some(held) = self.held.borrow_mut().as_mut() {
                    held.push(Held {
                        file,
                        offset,
                        lint,
                        located,
                    });
                    return Ok(());
                }
                crate::diagnostics::warning_in(
                    lint.name(),
                    located.file,
                    located.offset,
                    &located.message,
                );
                for note in &located.notes {
                    crate::diagnostics::note(note);
                }
                Ok(())
            }
            Level::Deny | Level::Forbid => Err(error),
        }
    }
}

/// The node range of one comma-separated element of a group.
#[derive(Clone, Copy, Debug)]
struct Element {
    start: u32,
    end: u32,
    /// Only a trailing comma, if anything, follows it.
    last: bool,
}

/// The comma-separated elements of `group`'s direct children; a final
/// comma ends no element. An empty element is an empty range.
fn elements(forest: &Forest, group: u32) -> impl Iterator<Item = Element> + '_ {
    let children = forest.children(group);
    let mut start = children.start;
    std::iter::from_fn(move || {
        if start >= children.end {
            return None;
        }
        let end = forest.find_sibling(start, children.end, Punct::Comma);
        let element = Element {
            start,
            end,
            last: end + 1 >= children.end,
        };
        start = end + 1;
        Some(element)
    })
}

/// What a lint list element names.
enum LintPath<'a> {
    Name(&'a str),
    /// A path under a tool namespace.
    Tool(&'a str),
}

/// The lint path an element spells: `name` or `tool::name...`.
fn lint_path<'a>(forest: &Forest, src: &'a str, element: Element) -> Option<LintPath<'a>> {
    let ident = |id: u32| {
        (id < element.end)
            .then(|| crate::tree::ident_name(src, forest.node(id)))
            .flatten()
            .map(|(name, _)| name)
    };
    let first = ident(element.start)?;
    let mut id = element.start + 1;
    while id < element.end {
        if !forest.node(id).is_punct(Punct::PathSep) {
            return None;
        }
        ident(id + 1)?;
        id += 2;
    }
    Some(if id == element.start + 1 {
        LintPath::Name(first)
    } else {
        LintPath::Tool(first)
    })
}

/// Whether an element is `reason = ...`.
fn is_reason(forest: &Forest, src: &str, element: Element) -> bool {
    is_reason_name(forest, src, element)
        && element.end > element.start + 1
        && forest.node(element.start + 1).is_punct(Punct::Eq)
}

/// Whether lint attribute element `element` starts with the word
/// `reason`, raw or not (`r#reason = "x"` explains).
fn is_reason_name(forest: &Forest, src: &str, element: Element) -> bool {
    element.end > element.start
        && matches!(
            crate::tree::ident_name(src, forest.node(element.start)),
            Some(("reason", _))
        )
}

/// Whether `group` is `#[inline(...)]`'s list naming `always`.
pub fn is_inline_always(forest: &Forest, src: &str, group: u32) -> bool {
    is_inline_list(forest, src, group)
        && forest
            .children(group)
            .next()
            .is_some_and(|id| &src[forest.node(id).span.range()] == "always")
}

/// Whether `group` is a parenthesized list of exactly one element, the
/// word `always` or `never` (`#[inline(...)]`, trailing comma allowed).
pub fn is_inline_list(forest: &Forest, src: &str, group: u32) -> bool {
    if forest.node(group).group() != Some(Delim::Paren) {
        return false;
    }
    let mut list = elements(forest, group);
    match (list.next(), list.next()) {
        (Some(only), None) if only.end == only.start + 1 => {
            let node = forest.node(only.start);
            matches!(node.kind, NodeKind::Token(TokenKind::Ident))
                && matches!(&src[node.span.range()], "always" | "never")
        }
        _ => false,
    }
}

/// Whether `group` is delimited by parentheses.
pub fn is_paren(forest: &Forest, group: u32) -> bool {
    forest.node(group).group() == Some(Delim::Paren)
}
