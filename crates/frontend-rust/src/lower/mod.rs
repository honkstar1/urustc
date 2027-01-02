//! Procedural LowIR lowering: typed bodies to an owned LowIR program
//! for the CPPGM backend.
//!
//! The phase consumes type checking's canonical types and attribute
//! checking's typed bodies; it parses, resolves and infers nothing. Its
//! checks follow rustc's order: [`entry`] selects the root `main` once
//! the item signatures are elaborated, before any body is type checked
//! (`check_for_entry_fn` ahead of `typeck`), and [`init`] checks scalar
//! initialization on every constructed body (borrowck). Lowering then
//! runs a FIFO worklist that lowers each demanded symbol once, in
//! first-demand order: a procedure is demanded when a call or a reified
//! function pointer names it, the float remainder helpers when `%` needs
//! them, and the runtime `abort` when a function first needs its panic
//! block. The native entry adapter comes last.
//!
//! [`func`] lowers one body: reachable blocks in iterative reverse
//! postorder (checked operations split blocks at their sites), then the
//! remaining blocks and the shared panic block. [`arith`] owns checked
//! arithmetic, comparisons, shifts and casts; [`helper`] builds the fixed
//! remainder CFGs.

mod adapter;
mod aggr;
mod ahead;
mod allocshim;
pub(crate) mod alone;
mod apart;
mod arith;
mod asm;
mod asmmodule;
mod atomicintrinsic;
mod cabi;
mod callable;
mod caller;
mod cleanup;
mod clones;
mod cmpderive;
mod cmplib;
mod cmpseq;
mod compact;
mod constcells;
mod constdrops;
mod consteval;
mod constheap;
mod constpanic;
mod constplace;
mod constptr;
mod constsimd;
mod constsimdlanes;
mod consttable;
mod consttemps;
mod constvalid;
mod constvalue;
mod ctor;
mod data;
mod debuginfo;
pub(crate) mod declintrinsic;
mod direct;
mod drops;
mod evalselect;
mod facts;
mod floatintrinsic;
mod func;
mod generated;
mod held;
mod helper;
mod helperids;
mod image;
mod implcall;
mod initvalid;
mod inside;
mod intintrinsic;
mod intrinsics;
mod library;
mod link;
mod llvmarm;
pub mod llvmwasm;
mod llvmx86;
mod machine;
mod memintrinsic;
mod memkernel;
mod object;
mod promote;
mod ptrcast;
mod returned;
mod runtime;
mod simdhalf;
mod simdintrinsic;
mod simdkernel;
mod simdmemory;
mod simdplan;
mod simdshuffle;
mod simdvector;
mod sliceiter;
mod slotshare;
mod softfloat;
mod spill;
mod srcintrinsic;
pub mod symbolmap;
#[cfg(test)]
mod tests;
mod truth;
pub mod typename;
mod unit;
mod unsize;
mod unwind;
mod views;
mod wide;
mod x86vector;

pub use caller::{ImportedSite, Sites, reified_tracked, settle_roles};
pub use debuginfo::{DebugInfo, capture_name};
pub use declintrinsic::{caller_location, declared_intrinsic, intrinsic_decl};
pub use evalselect::is_eval_select;
pub use runtime::RUNTIME_PANICS;
pub use unit::{
    Provided, Unit, defining_path, kept_symbol, member_path, module_level, nested_static_symbol,
    provided, roots, static_is_mut, symbol_prefix,
};

use std::collections::VecDeque;

use crate::bodies::{Bodies, BodyKind, Rvalue};
use crate::configuration::Platform;
use crate::isa::features::Features;
use crate::lints::explicitlinkage::Definition;
use crate::lowered::places;
use crate::lowered::{
    Block, CallSite, Function, Inst, Operand, Program, SYM_ABORT, SYM_MAIN, SYM_REM_F32,
    SYM_REM_F64, Sym, Term, Ty,
};
use crate::metadata::Decl;
use crate::names::{Crate, DefKind, FxMap, NONE, Ns};
use crate::syntax::{Kind, ListId, NodeId};
use crate::types::ty::{self, Binders, List, TyKind};
use crate::types::{Typed, const_fn_or_assoc_const};
use ahead::Want;

/// A lowering error at a unit offset.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LowerError {
    pub file: u32,
    pub offset: u32,
    pub message: &'static str,
}

impl LowerError {
    pub fn new(file: u32, offset: u32, message: &'static str) -> LowerError {
        LowerError {
            file,
            offset,
            message,
        }
    }

    /// An error at the root of body `at`, or at no position for an
    /// imported one: its nodes are its provider's.
    pub fn at_body(k: &Crate, b: &Bodies, at: usize, message: &'static str) -> LowerError {
        let (file, node) = b.bodies[at].source;
        if file >= crate::bodies::IMPORTED_FILE {
            return LowerError::new(0, 0, message);
        }
        let ast = &k.files[file as usize].ast;
        let offset = ast.node(crate::syntax::NodeId::from_index(node)).span.lo;
        LowerError::new(file, offset, message)
    }
}

impl From<LowerError> for crate::types::TypeError {
    fn from(error: LowerError) -> crate::types::TypeError {
        crate::types::TypeError::new(error.file, error.offset, error.message)
    }
}

pub type LResult<V> = Result<V, LowerError>;

/// The file of an error without a source position, reported against the
/// input as a whole (`ERROR: input: MESSAGE`).
pub const INPUT: u32 = u32::MAX;

pub const UNSUPPORTED: &str = "construct is outside the LowIR profile";
const NO_MAIN: &str = "an executable requires a root main function";
const BAD_MAIN: &str = "main must be safe, parameterless and return () or !";
const MAIN_ASYNC: &str = "main cannot be async";
const MAIN_TRACKED: &str = "main cannot be track_caller";
const MAIN_PARAMS: &str = "main cannot have type or const parameters";
const MAIN_PREDICATES: &str = "main cannot have a where clause";
const MAIN_FUNCTION: &str = "main must name a function";
const MAIN_FOREIGN: &str = "main cannot be declared in a foreign block";

/// The native representation of a Rust type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Native {
    /// No runtime storage: `()`, `!` and function items.
    Zero,
    Scalar(Ty),
    /// Outside the body construction profile (references, aggregates,
    /// f16/f128).
    Other,
}

/// The wide float type `t` is (`f16`, `f128`), if any: a bit object in
/// lowering, not a native scalar.
pub(super) fn wide_float_ty(t: ty::TyId) -> Option<crate::literal::FloatTy> {
    use crate::literal::FloatTy;
    ty::as_float(t).filter(|f| matches!(f, FloatTy::F16 | FloatTy::F128))
}

pub fn native(types: &ty::Types, t: ty::TyId) -> Native {
    let ty = match t {
        ty::NEVER | ty::UNIT => return Native::Zero,
        2 => Ty::I1,
        3 => Ty::U32,
        5 => Ty::I8,
        6 => Ty::I16,
        7 => Ty::I32,
        ty::ISIZE if types.platform.word() == 4 => Ty::I32,
        ty::USIZE if types.platform.word() == 4 => Ty::U32,
        8 | ty::ISIZE | 14 | ty::USIZE => Ty::I64,
        9 | 15 => Ty::I128,
        11 => Ty::U8,
        12 => Ty::U16,
        13 => Ty::U32,
        17 => Ty::F32,
        18 => Ty::F64,
        _ => {
            return match types.kind(t) {
                TyKind::FnItem { .. } => Native::Zero,
                TyKind::Function { .. } => Native::Scalar(Ty::Ptr),
                // A pattern type is its base.
                TyKind::Pattern { base, .. } => native(types, base),
                // A reference to a sized referent is a thin pointer (an
                // unsized one: a slice, `str` or a struct with such a
                // tail), as is one to an extern type.
                TyKind::Reference { referent, .. } if types.is_thin(referent) => {
                    Native::Scalar(Ty::Ptr)
                }
                // So is a raw pointer to one.
                TyKind::Pointer { pointee, .. } if types.is_thin(pointee) => {
                    Native::Scalar(Ty::Ptr)
                }
                _ => Native::Other,
            };
        }
    };
    Native::Scalar(ty)
}

/// The demanded symbols, in first-demand order.
#[derive(Default)]
struct Demand {
    queue: VecDeque<Sym>,
    /// Per definition, whether it was demanded.
    procs: Vec<bool>,
    rem32: bool,
    rem64: bool,
    abort: bool,
    trap: bool,
    unwind_resume: bool,
    /// Per glue recipe, whether it was demanded.
    glue: Vec<bool>,
    /// The custom destructors glue calls, lowered one at a time once
    /// the queue drains.
    deferred: VecDeque<Sym>,
    /// Per generic instance, whether it was demanded.
    instances: Vec<bool>,
    /// Per closure, whether its body was demanded.
    closures: Vec<bool>,
    /// Per raw memory lowering intrinsic procedure, whether it was
    /// demanded.
    intrinsics: Vec<bool>,
    /// Per float kernel, whether it was demanded.
    floats: u64,
    /// Per soft-float function, whether it was demanded ([`softfloat`]).
    soft: u64,
    /// Per memory kernel, whether the unit may call it
    /// ([`memkernel`]).
    memory: [u8; crate::lowered::MEMORY_KERNELS.len()],
}

/// The lowering state: the program under construction, the worklist and
/// the current function's emission cursor.
pub(crate) struct Lower<'a> {
    k: &'a Crate,
    typed: &'a Typed,
    b: &'a Bodies,
    p: Program,
    demand: Demand,
    /// Per definition, its body index or [`NONE`].
    body_of: Vec<u32>,
    /// Per constant or static definition, its initializer body or [`NONE`].
    init_of: Vec<u32>,
    /// The definitions with one, in definition order: the crate's own, and
    /// the imported statics whose value a constant reads.
    initialized: Vec<u32>,
    /// Per closure, its concrete body or [`NONE`].
    closure_body: Vec<u32>,
    /// The materialized constants.
    data: data::Data,
    f: func::Scratch,
    /// The region check's borrows of promoted constant storage, by node
    /// key.
    promoted: &'a FxMap<u64, ()>,
    /// The destruction plans.
    plan: &'a crate::drops::Plan,
    /// The concrete instances.
    mono: &'a crate::monomorphization::Mono,
    /// The generated instances' frames.
    frames: &'a crate::frames::Frames,
    /// The vtables and virtual call shims.
    objects: object::Objects,
    /// The intrinsic helpers it names.
    helpers: helperids::Helpers,
    /// A library's published statics, made before its procedures.
    published_statics: Vec<u32>,
    /// A source core's other module-level statics, made after the
    /// published ones when its machine evaluates them.
    source_statics: Vec<u32>,
    /// The taken linker names ([`link`]), the foreign declarations
    /// already linked, and a conflict met where no node is at hand.
    linker: FxMap<String, link::Entry>,
    linked: FxMap<u32, ()>,
    link_error: Option<LowerError>,
    /// A foreign function whose linker name a definition or an earlier
    /// foreign declaration has: that procedure.
    foreign_alias: FxMap<u32, u32>,
    /// Those of them, and the runtime's functions, that have another
    /// signature than that procedure.
    clashing: FxMap<u32, ()>,
    /// Each classified C boundary type, and each checked C struct's
    /// fields ([`cabi`]).
    c_reprs: FxMap<ty::TyId, cabi::CRepr>,
    /// The representation of each type asked for ([`compact`]).
    reprs: compact::Reprs,
    /// The types found to be `Unpin`, or not, and whether that was asked below
    /// a type that is so by its own impl ([`facts`]).
    unpinned: std::cell::RefCell<FxMap<(ty::TyId, bool), bool>>,
    /// The types whose impls pin them or free them, once asked for ([`facts`]).
    pinned: std::cell::OnceCell<facts::Pinned>,
    c_checked: FxMap<u32, Result<(), &'static str>>,
    /// What locates call sites for caller locations ([`Sites`]), and the
    /// line starts located so far.
    sites: Option<&'a caller::ImportedSites>,
    /// What the attributes of this unit's own functions ask of the backend.
    hints: &'a FxMap<u32, u8>,
    expansion: Option<&'a crate::expand::State>,
    lines: crate::expand::location::Lines,
    /// What the procedure being made is for, if a debugger is told.
    trace: debuginfo::Trace,
    platform: Platform,
    /// The target features of all the unit's code.
    features: Features,
    /// The integer of a pointer's size: `usize`, a wide pointer's length,
    /// the size and the alignment in a table.
    word: Ty,
    /// [`Unit::unwind`].
    unwind: bool,
    /// The imported slice length language item, if the program uses a source core.
    slice_len: Option<u32>,
    /// Whether the unit is the core library itself.
    core: bool,
    /// Whether the unit has no overflow checks ([`Unit::overflow_checks`]).
    unchecked: bool,
    /// Whether integer arithmetic wraps in the body being lowered
    /// ([`Lower::wraps`]).
    wrapping: bool,
    /// A source core's provided functions are being lowered
    /// ([`Lower::provide`]): a procedure the profile refuses is
    /// recorded in `failed` and left out, with the data items its
    /// failure left unresolved in `broken`.
    tolerant: bool,
    /// The inline constants' instances whose evaluation failed: an error
    /// of the functions that name them ([`Lower::check_named`]).
    faulty: FxMap<u32, LowerError>,
    /// The instances of other crates declared so far, by the names of
    /// [`crate::lowered::Symbols::shared`].
    external: FxMap<(u32, u64), ()>,
    failed: Vec<Sym>,
    broken: Vec<u32>,
    /// What the body being lowered ahead of its turn asks for ([`ahead`]),
    /// and the bodies that were.
    ahead: Option<Box<ahead::Ahead>>,
    early: Option<Box<ahead::Early>>,
    /// The globals of promoted values that the body being lowered got when
    /// what it wanted ahead was given in vain, in the order asked for.
    given: std::collections::VecDeque<u32>,
}

/// The selected Rust entry: the root `main` and whether it returns `!`.
/// With std's start function, the C entry calls `start`
/// (`lang_start::<T>`) with `main` and its result type `result` as `T`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry {
    pub def: u32,
    pub never: bool,
    /// std's `start` language item, or [`NONE`].
    pub start: u32,
    pub result: ty::TyId,
    /// std's `Termination` trait (the `termination` language item), or
    /// [`NONE`].
    pub termination: u32,
}

impl Entry {
    /// The entry of a program of the crate `k` whose result has to implement
    /// `Termination`. `()` and `!` do. (`use other::run as main;` has no place
    /// here.)
    pub fn program(self, k: &Crate) -> Option<crate::types::Program> {
        let known = matches!(self.result, ty::UNIT | ty::NEVER) || k.imported.contains(self.def);
        (self.termination != NONE && !known).then_some(crate::types::Program {
            main: self.def,
            result: self.result,
            termination: self.termination,
        })
    }

    /// The start function instance the entry roots: std's `start` at
    /// `main`'s result type, which must implement `termination`.
    pub fn start_root(self) -> Option<crate::monomorphization::StartRoot> {
        (self.start != NONE).then_some(crate::monomorphization::StartRoot {
            start: self.start,
            result: self.result,
            termination: self.termination,
        })
    }
}

/// Whether the crate root declares `#![no_main]`: a binary without the
/// Rust entry, whose exported functions are its roots.
pub fn no_main(k: &Crate, config: &crate::configuration::Config) -> bool {
    // A whole-graph build's program is its last guest.
    let root = &k.files[k.modules[k.top_root() as usize].file as usize];
    let attrs = crate::names::walk::effective_attrs(&root.ast, &root.text, config, root.ast.root())
        .unwrap_or_default();
    crate::names::walk::has_word_attr(&root.ast, &root.text, &attrs, "no_main")
}

/// Resolves the root value binding `name`, `main` or a test harness's
/// entry (an imported binding included) and checks its elaborated
/// signature: a safe function without generic parameters, parameters or
/// predicates, returning `()` or `!`. `def_ty` holds each definition's
/// type; a function's is its item type. With std's start function (the
/// `start` language item of the crate or of an imported one) any result
/// is the start's `T`. A function that enables `target_features` is no
/// safe entry (rustc's `TargetFeatureOnMain`). The runtime passes no
/// location to one that tracks its caller and polls none that is `async`.
pub fn entry(
    k: &Crate,
    name: &str,
    types: &ty::Types,
    def_ty: &[ty::TyId],
    linter: Option<&crate::lints::Linter<'_>>,
    target_features: &dyn Fn(u32) -> bool,
) -> LResult<Entry> {
    let role = |name| {
        let local = linter.and_then(|linter| linter.roles.lang_item(name));
        local
            .or_else(|| k.imported.source_role(crate::metadata::LANG_ROLE, name))
            .unwrap_or(NONE)
    };
    let (start, termination) = (role("start"), role("termination"));
    let root = k.modules[k.top_root() as usize].scope;
    let def = k
        .names
        .find(name)
        .and_then(|name| k.binding(root, Ns::Value, name))
        .map(|binding| binding.def)
        .filter(|&def| (def as usize) < k.defs.len());
    let Some(def) = def else {
        return Err(LowerError::new(0, 0, NO_MAIN));
    };
    // A value that is no function, or a foreign declaration, is no entry.
    // Entry errors are the unit's, at its start, as the reference reports
    // them wherever `main` is declared.
    if k.defs[def as usize].kind != DefKind::Function {
        return Err(LowerError::new(0, 0, MAIN_FUNCTION));
    }
    if k.foreign.contains_key(&def) {
        return Err(LowerError::new(0, 0, MAIN_FOREIGN));
    }
    let d = &k.defs[def as usize];
    // An unused lifetime parameter leaves no binder in the signature, but
    // `main` must not declare generic parameters at all (E0131).
    let ast = (d.node != NONE && d.file != NONE).then(|| &k.files[d.file as usize].ast);
    let item = ast.and_then(|ast| match ast.node(NodeId::from_index(d.node)).kind {
        Kind::Item(item) => Some((ast, ast.item(item))),
        _ => None,
    });
    let generic = item.is_some_and(|(_, item)| item.generics != ListId::EMPTY);
    // A type or const parameter has its own diagnostic.
    let typed_params = item.is_some_and(|(ast, item)| {
        ast.list(item.generics).iter().any(|&raw| {
            matches!(ast.node(NodeId::from_index(raw)).kind, Kind::Generic(g)
                if ast.generic(g).kind != crate::syntax::GenericKind::Lifetime)
        })
    });
    // Any predicate, even `where i32:` or `where 'static: 'static`, is
    // rejected after the signature (rustc's E0646); an empty `where` is not.
    let predicates = item.is_some_and(|(ast, item)| !ast.list(item.where_clause).is_empty());
    // Another crate's function has no source here, but a declaration.
    let declared = match k.imported.decl(def) {
        Some((
            _,
            Decl::Function {
                tracked,
                params,
                preds,
                ..
            },
        )) => (tracked, !params.is_empty(), !preds.is_empty()),
        _ => (false, false, false),
    };
    let typed_params = typed_params || declared.1;
    let predicates = predicates || declared.2;
    // rustc checks the attributes before the signature and generics.
    if target_features(def) {
        return Err(LowerError::new(0, 0, BAD_MAIN));
    }
    if declared.0 || linter.is_some_and(|linter| linter.tracked.contains_key(&def)) {
        return Err(LowerError::new(0, 0, MAIN_TRACKED));
    }
    if item.is_some_and(
        |(_, item)| matches!(item.kind, crate::syntax::ItemKind::Function(sig) if sig.is_async),
    ) {
        return Err(LowerError::new(0, 0, MAIN_ASYNC));
    }
    if typed_params {
        return Err(LowerError::new(0, 0, MAIN_PARAMS));
    }
    let item = def_ty.get(def as usize).copied();
    let sig = item
        .filter(|&item| item != NONE && !generic)
        .and_then(|item| match types.kind(item) {
            TyKind::FnItem { sig, .. } => Some(types.kind(sig)),
            _ => None,
        });
    let Some(TyKind::Function {
        binders: Binders::NONE,
        is_unsafe: false,
        c_abi: ty::Conv::Rust,
        params,
        result,
    }) = sig
    else {
        return Err(LowerError::new(0, 0, BAD_MAIN));
    };
    if !types.list(params).is_empty() || start == NONE && !matches!(result, ty::UNIT | ty::NEVER) {
        return Err(LowerError::new(0, 0, BAD_MAIN));
    }
    if predicates {
        return Err(LowerError::new(0, 0, MAIN_PREDICATES));
    }
    Ok(Entry {
        def,
        never: result == ty::NEVER,
        start,
        result,
        termination,
    })
}

/// The state before anything of the program is lowered, and the definitions
/// with an initializer body in their order.
pub(super) fn begin<'a>(
    k: &'a Crate,
    typed: &'a Typed,
    b: &'a Bodies,
    unit: &Unit<'a>,
    promoted: &'a FxMap<u64, ()>,
    plan: &'a crate::drops::Plan,
    (mono, frames): (&'a crate::monomorphization::Mono, &'a crate::frames::Frames),
) -> (Lower<'a>, Vec<u32>) {
    let mut body_of = vec![NONE; k.defs.len()];
    let mut init_of = Vec::with_capacity(k.defs.len() + mono.const_inits.len());
    init_of.resize(k.defs.len(), NONE);
    let mut closure_body = vec![NONE; typed.closures.recs.len()];
    // The definitions with an initializer body, in definition order: a
    // client reads these and not every declaration its providers publish.
    let mut initialized: Vec<u32> = Vec::new();
    for (at, body) in b.bodies.iter().enumerate() {
        // Templates, instances and outlined inline constants are no
        // definition's ordinary body.
        if (body.def as usize) >= body_of.len()
            || body.inline != NONE
            || mono.template.get(at).is_none_or(|&template| template)
        {
            continue;
        }
        // A closure's body is its own.
        if body.closure != NONE {
            closure_body[body.closure as usize] = at as u32;
            continue;
        }
        match body.kind {
            BodyKind::Function { .. } => body_of[body.def as usize] = at as u32,
            BodyKind::Initializer(_) => {
                init_of[body.def as usize] = at as u32;
                initialized.push(body.def);
            }
        }
    }
    initialized.sort_unstable();
    initialized.dedup();
    // A generic associated constant's instance reads as the constant
    // after the definitions.
    init_of.extend(mono.const_inits.iter().map(|&(_, at)| at));
    let mut with_statics = initialized.clone();
    for (&def, &at) in &mono.static_inits {
        init_of[def as usize] = at;
        with_statics.push(def);
    }
    with_statics.sort_unstable();
    let lower = Lower {
        k,
        typed,
        b,
        p: Program {
            platform: unit.platform,
            // Elsewhere only the list of a shared library's symbols matters.
            hidden: unit.platform.is_macos()
                && unit
                    .library
                    .is_some_and(|(name, _)| name == "compiler_builtins"),
            ..Program::default()
        },
        demand: Demand {
            procs: vec![false; k.defs.len()],
            glue: vec![false; plan.recipes.list.len()],
            instances: vec![false; mono.instances.len()],
            closures: vec![false; typed.closures.recs.len()],
            intrinsics: Vec::new(),
            ..Demand::default()
        },
        body_of,
        init_of,
        initialized: with_statics,
        closure_body,
        data: data::Data::default(),
        f: func::Scratch::default(),
        promoted,
        plan,
        mono,
        frames,
        objects: object::Objects::default(),
        helpers: helperids::Helpers::default(),
        published_statics: Vec::new(),
        source_statics: Vec::new(),
        linker: FxMap::default(),
        linked: FxMap::default(),
        link_error: None,
        foreign_alias: FxMap::default(),
        clashing: FxMap::default(),
        c_reprs: FxMap::default(),
        reprs: compact::Reprs::new(typed.types.len()),
        unpinned: Default::default(),
        pinned: Default::default(),
        c_checked: FxMap::default(),
        sites: unit.sites.map(|sites| &sites.imported),
        hints: &unit.linkage.hints,
        expansion: unit.sites.map(|sites| sites.expansion),
        lines: Default::default(),
        trace: Default::default(),
        platform: unit.platform,
        features: unit.features,
        word: Ty::word(unit.platform),
        unwind: unit.unwind,
        slice_len: k
            .imported
            .source_role(crate::metadata::LANG_ROLE, "slice_len_fn"),
        core: k.no_core && unit.library.is_some_and(|(name, _)| name == "core"),
        unchecked: !unit.overflow_checks,
        wrapping: !unit.overflow_checks,
        tolerant: false,
        faulty: FxMap::default(),
        external: FxMap::default(),
        failed: Vec::new(),
        broken: Vec::new(),
        ahead: None,
        early: None,
        given: Default::default(),
    };
    (lower, initialized)
}

/// Lowers the crate rooted at the unit's `main` and exported functions.
pub fn lower_crate(
    k: &Crate,
    typed: &Typed,
    b: &Bodies,
    unit: &Unit<'_>,
    promoted: &FxMap<u64, ()>,
    plan: &crate::drops::Plan,
    (mono, frames): (&crate::monomorphization::Mono, &crate::frames::Frames),
) -> LResult<Program> {
    let (mut lower, initialized) = begin(k, typed, b, unit, promoted, plan, (mono, frames));
    lower.p.symbols.instances = mono.instances.iter().map(|i| (i.def, i.index)).collect();
    // An imported function's instance takes its provider's symbol.
    for i in &mono.instances {
        if let Some(Ok(symbol)) = k.imported.symbol(i.def).map(std::str::from_utf8) {
            lower.p.symbols.imported.insert(i.def, symbol.to_owned());
        }
    }
    lower.p.unnumbered = crate::metadata::export::Unnumbered::of(k, typed);
    lower.p.symbols.declarations = crate::metadata::numbers::in_symbols(k, typed).cloned();
    // A providing crate numbers the closures of each function.
    let shared = typed.declarations.is_some() || k.imported.shares_identities();
    lower.p.symbols.closures = match shared {
        true => (0..typed.closures.recs.len() as u32).collect(),
        false => typed.closures.recs.iter().map(|r| r.index).collect(),
    };
    lower.name_shared(unit);
    let roots = lower.unit_roots(unit)?;
    lower.reserve_exact_names(unit);
    lower.p.hints.clone_from(&unit.linkage.hints);
    lower.p.sections.clone_from(&unit.linkage.sections);
    lower.p.linkages.clone_from(&unit.linkage.definitions);
    lower.p.alignments.clone_from(&unit.linkage.alignments);
    // Its instances and copies of a provider's functions have the
    // provider's hints.
    let imported = (b.bodies[..mono.first_body as usize].iter())
        .map(|body| body.def)
        .filter(|&def| k.imported.contains(def));
    for def in (mono.instances.iter().map(|i| i.def)).chain(imported) {
        let hints = k.imported.hints(def);
        lower.take_hints(def, hints, k.imported.features(def));
    }
    lower.widen_own();
    lower.hint_closures(unit.linkage);
    lower.p.object_view = unit.object_view;
    lower.p.private = unit.private;
    lower.p.native = unit.native.then(Box::default);
    lower.p.places = (unit.debug.as_ref())
        .filter(|_| unit.native)
        .map(|debug| Box::new(places::Log::new(debug.detail)));
    lower.check_exported_c(&unit.linkage.exported)?;
    lower.link_exports(&unit.linkage.exported, |def| {
        unit.linkage.symbol(k, def).to_owned()
    })?;
    let module_asms = lower.closed_values_ahead(initialized, unit.threads)?;
    lower.inherent_constants(unit);
    if let Err((def, message)) = lower.check_deferred() {
        return Err(lower.value_error(def, message));
    }
    lower.inline_constants(unit)?;
    if !unit.doubtful.is_empty() {
        lower.settle_doubts(unit);
    }
    // What functions ask of generic types' constants is the program's.
    if unit.values_only {
        return Ok(lower.p);
    }
    let first = k.defs.len() as u32;
    // Every inline constant's instance an instance demanded is evaluated,
    // used or not (rustc's required constants: `[const { .. }; N]` with
    // `N = 0` still faults; `inline-specialized/zero-repeat`).
    let inline = first..first + b.inlines.len() as u32;
    for (i, &(selected, _)) in mono.const_inits.iter().enumerate() {
        if i >= b.inlines.len() && (inline.contains(&selected) || k.imported.inline_const(selected))
        {
            match lower.evaluate(first + i as u32) {
                Err(error)
                    if error.message == UNSUPPORTED || error.message == data::IMPORTED_VALUE => {}
                // (The function naming it may only run in constants, which
                // have evaluated what they need.)
                Err(error) => {
                    lower.faulty.insert(first + i as u32, error);
                }
                Ok(()) => {}
            }
        }
    }
    // A library's published statics precede its procedures, a source
    // core's others follow when evaluated (its templates' tables,
    // `fmt::num`'s `DEC_DIGITS_LUT`).
    lower.publish_reached_statics(unit);
    for def in std::mem::take(&mut lower.published_statics) {
        lower.def_global(def)?;
        lower.p.statics.insert(def, ());
    }
    for def in std::mem::take(&mut lower.source_statics) {
        match lower.def_global(def) {
            Ok(_) => {
                lower.p.statics.insert(def, ());
            }
            Err(error) if error.message == UNSUPPORTED || error.message == data::IMPORTED_VALUE => {
                lower.data.static_names.remove(&def);
            }
            Err(error) => return Err(error),
        }
    }
    // Any client links a foreign static by its name. (A weak one's holder
    // is this unit's own.)
    if unit.library.is_some() {
        let foreign = k.foreign.keys().filter(|def| {
            k.defs[**def as usize].kind == DefKind::Static && !lower.data.weak.contains_key(*def)
        });
        lower.p.statics.extend(foreign.map(|&def| (def, ())));
    }
    if let Some(Entry { def, .. }) = unit.main {
        // A `main` defining an opaque result is its instance.
        let main = match mono.entry_main {
            NONE => def,
            i => crate::lowered::SYM_INST + i,
        };
        if main == def && lower.body_of[main as usize] == NONE && !k.imported.contains(main) {
            return Err(LowerError::new(0, 0, BAD_MAIN));
        }
        lower.demand_proc(main);
        // std's start function follows.
        if mono.entry_start != NONE {
            lower.demand_proc(crate::lowered::SYM_INST + mono.entry_start);
        }
    }
    for def in roots {
        lower.demand_proc(def);
    }
    // The module blocks' symbols follow the roots (the reference's order).
    for def in module_asms {
        lower.global_asm(def)?;
    }
    lower.p.finish_bodies();
    lower.lower_ahead(unit.threads);
    lower.drain(mono)?;
    lower.provide(unit, mono)?;
    lower.renumber();
    lower.bind_weak();
    if unit.library.is_some() {
        lower.constant_images();
    }
    // The entry's `main` takes its linker name last.
    if unit.main.is_some() {
        lower.link_entry()?;
    }
    match unit.main {
        Some(Entry { start, .. }) if start != NONE => {
            lower.start_adapter(unit.main.expect("an entry"))?
        }
        Some(Entry { def, never, .. }) => lower.adapter(def, never),
        // Only an entry stores runtime relocations.
        None if lower.has_runtime_relocs() => return Err(LowerError::new(0, 0, UNSUPPORTED)),
        None => {}
    }
    lower.p.finish_bodies();
    if let Some(debug) = &unit.debug {
        let main = unit.main.map(|entry| match mono.entry_main {
            NONE => entry.def,
            i => crate::lowered::SYM_INST + i,
        });
        lower.debug_tables(debug, main);
    }
    Ok(lower.p)
}

impl Lower<'_> {
    /// Every closed constant and static initializer of `initialized` is
    /// evaluated, used or not, in definition order (an unused one's fault
    /// is an error). One outside the machine (a pattern's constant the
    /// typer evaluated) waits for a use. A `global_asm!` constant is its
    /// block instead, lowered before the functions' blocks: these are
    /// returned.
    fn closed_values(&mut self, initialized: Vec<u32>) -> LResult<Vec<u32>> {
        let mut module_asms = Vec::new();
        for def in initialized {
            if !matches!(
                self.k.defs[def as usize].kind,
                DefKind::Const | DefKind::Static
            ) || self.init_of[def as usize] == NONE
                || self.typed.is_assoc_const(self.k, def)
            {
                continue;
            }
            if self.is_global_asm(def) {
                module_asms.push(def);
                continue;
            }
            match self.evaluate(def) {
                Err(error)
                    if error.message == UNSUPPORTED || error.message == data::IMPORTED_VALUE => {}
                evaluated => evaluated?,
            }
            self.custom_section(def)?;
        }
        Ok(module_asms)
    }

    /// Evaluates the inline constants of functions without type and const
    /// parameters, called or not. A failed one is an error where the walk
    /// of [`crate::lints::knownpanics`] comes by it, and of a function that
    /// is lowered.
    fn inline_constants(&mut self, unit: &Unit<'_>) -> LResult<()> {
        let first = self.k.defs.len() as u32;
        for (i, inline) in self.b.inlines.iter().enumerate() {
            let def = first + i as u32;
            // A suppressed one's value is never read but as a zero-length
            // repeat's operand: empty.
            if inline.suppressed {
                let empty = constvalue::Value::default();
                self.data.values.insert(def, empty);
            } else if !self.mono.template[inline.body as usize]
                && (unit.code || const_fn_or_assoc_const(self.k, self.typed, inline.holder))
                && let Err(error) = self.evaluate(def)
                && error.message != UNSUPPORTED
                && error.message != data::IMPORTED_VALUE
            {
                self.faulty.insert(def, error);
            }
        }
        if self.faulty.is_empty() {
            return Ok(());
        }
        let compiles = crate::lints::knownpanics::Compiles {
            checks: unit.overflow_checks,
            code: unit.code,
        };
        let bodies = (self.k, self.typed, self.b);
        let asked = |def| self.faulty.contains_key(&def);
        match crate::lints::knownpanics::first_reached(bodies, self.platform, compiles, asked) {
            Some(def) => Err(self.faulty[&def].clone()),
            None => Ok(()),
        }
    }

    /// Follows the unit's doubtful bodies again, with the values of the
    /// constants that they ask for.
    #[cold]
    fn settle_doubts(&mut self, unit: &Unit<'_>) {
        let mut settled = FxMap::default();
        for doubt in unit.doubtful {
            let first = self.b.bodies[doubt.body as usize].values;
            for &v in &doubt.asked {
                let def = match self.b.values[(first + v) as usize].rvalue {
                    Rvalue::Constant(def) => def,
                    Rvalue::Assoc { def, args }
                        if args == List::EMPTY
                            && !self.typed.traits.member_of.contains_key(&def) =>
                    {
                        def
                    }
                    _ => continue,
                };
                let init = self.init_of.get(def as usize).copied().unwrap_or(NONE);
                // (The body of an instance follows those that may be templates.)
                let template = self.mono.template.get(init as usize);
                if init == NONE || template == Some(&true) || self.evaluate(def).is_err() {
                    continue;
                }
                if let Some(bits) = self
                    .data
                    .values
                    .get(&def)
                    .and_then(|value| image::scalar_bits(value))
                {
                    settled.insert((doubt.body, v), bits);
                }
            }
        }
        self.p.late = crate::lints::knownpanics::settle(
            (self.k, self.typed, self.b),
            (self.platform, unit.overflow_checks),
            unit.doubtful,
            settled,
        );
    }

    /// Lowers the demanded procedures until none is left. Pending data
    /// relocations are materialized after the last procedure; a
    /// procedure their values name is lowered after them.
    fn drain(&mut self, mono: &crate::monomorphization::Mono) -> LResult<()> {
        loop {
            while let Some(sym) =
                (self.demand.queue.pop_front()).or_else(|| self.demand.deferred.pop_front())
            {
                let made = self.procedure(sym, mono);
                self.end_tables();
                match made.and_then(|()| self.link_error.take().map_or(Ok(()), Err)) {
                    Ok(()) => {}
                    // A provided function outside the profile is left
                    // out of the unit.
                    Err(_) if self.tolerant => {
                        self.link_error = None;
                        self.failed.push(sym);
                    }
                    Err(error) => return Err(error),
                }
                // A procedure may have added helper declarations and set
                // the ABI of its last definition after its final block.
                self.p.finish_bodies();
            }
            // Tables are built once the procedures drain; their callables
            // are lowered after them.
            self.build_tables();
            if !self.demand.queue.is_empty() {
                continue;
            }
            let more = self.resolve_pending()?;
            if let Some(error) = self.link_error.take() {
                return Err(error);
            }
            self.end_tables();
            self.build_tables();
            self.demand_named();
            if self.demand.queue.is_empty() && !more {
                break;
            }
        }
        Ok(())
    }

    /// Makes demanded procedure `sym`.
    fn procedure(&mut self, sym: Sym, mono: &crate::monomorphization::Mono) -> LResult<()> {
        let k = self.k;
        match sym {
            SYM_ABORT => self.declare_abort(),
            crate::lowered::SYM_UNWIND_RESUME => self.declare_unwind_resume(),
            crate::lowered::SYM_TRAP => self.declare_trap(),
            SYM_REM_F32 => self.remainder(Ty::F32),
            SYM_REM_F64 => self.remainder(Ty::F64),
            glue if crate::lowered::is_glue(glue) => self.glue(glue - crate::lowered::SYM_DROP)?,
            intrinsic if crate::lowered::is_intrinsic(intrinsic) => {
                self.intrinsic_procedure(intrinsic)?
            }
            float if crate::lowered::is_float(float) => self.float_kernel(float),
            memory if crate::lowered::is_memory(memory) => self.memory_kernel(memory),
            soft if crate::lowered::is_soft(soft) => self.soft_kernel(soft),
            shim if crate::lowered::is_virtual(shim) => {
                let n = shim - crate::lowered::SYM_VIRTUAL;
                if self.objects.reified_of.contains_key(&n) {
                    self.reified_procedure(n)?;
                } else {
                    match self.objects.target_of.get(&n).copied() {
                        Some(concrete) => self.callable_target(n, concrete)?,
                        None => self.shim(n)?,
                    }
                }
            }
            closure if crate::lowered::is_closure(closure) => {
                let at = self.closure_body[(closure - crate::lowered::SYM_CLOSURE) as usize];
                self.body_in_turn(at as usize)?;
            }
            inst if let Some(external) =
                (mono.external).get(&inst.wrapping_sub(crate::lowered::SYM_INST)) =>
            {
                self.declare_external(inst - crate::lowered::SYM_INST, external.sig)?;
            }
            inst if crate::lowered::is_instance(inst) => {
                let instance = mono.instances[(inst - crate::lowered::SYM_INST) as usize];
                match instance.body {
                    NONE if mono
                        .adapters
                        .contains_key(&(inst - crate::lowered::SYM_INST)) =>
                    {
                        self.adapter_instance(inst - crate::lowered::SYM_INST)?;
                    }
                    NONE if self.is_library_instance(inst - crate::lowered::SYM_INST) => {
                        self.library_instance(inst - crate::lowered::SYM_INST)?;
                    }
                    NONE => self.constructor_instance(inst - crate::lowered::SYM_INST)?,
                    at => self.body_in_turn(at as usize)?,
                }
            }
            def => match self.body_of[def as usize] {
                NONE if k.foreign.contains_key(&def) => {
                    if !self.allocator_shim(def)? {
                        self.declare_foreign(def)?;
                    }
                }
                NONE if k.imported.contains(def) => self.declare_imported(def)?,
                NONE => self.constructor(def)?,
                _ if self.p.linkages.get(&def) == Some(&Definition::Elsewhere)
                    && self.p.symbols.named.contains_key(&def) =>
                {
                    self.declare_own(def)?
                }
                at => self.body_in_turn(at as usize)?,
            },
        }
        Ok(())
    }

    /// Lowers a source core's provided functions after the unit's own
    /// procedures: one the profile refuses, and every function and
    /// global that names it, is left out of the unit, and the functions
    /// the unit then defines are its clients' to call.
    fn provide(&mut self, unit: &Unit<'_>, mono: &crate::monomorphization::Mono) -> LResult<()> {
        let Provided { roots, offered } = &unit.provided;
        self.tolerant = true;
        for &def in roots {
            self.demand_proc(def);
        }
        self.drain(mono)?;
        self.tolerant = false;
        let failed = std::mem::take(&mut self.failed);
        let broken = std::mem::take(&mut self.broken);
        if !failed.is_empty() || !broken.is_empty() {
            self.p.remove_users(&failed, &broken);
        }
        let defined = self.p.defined();
        let provided = (roots.iter().chain(offered)).filter(|def| defined.contains_key(def));
        self.p.provided = provided.map(|&def| (def, ())).collect();
        Ok(())
    }

    fn demand_proc(&mut self, def: u32) {
        if self.wants(Want::Procedure(def)) {
            return;
        }
        // A foreign declaration takes its linker name first (a call's,
        // reification's or constant's was taken at its node): a
        // static's relocation names it, and a conflict is the first
        // function body's. An alias is its name's procedure.
        let exact = |lower: &Self| {
            lower.k.foreign.contains_key(&def)
                || lower.k.imported.contains(def)
                    && !lower.demand.procs[def as usize]
                    && (lower.imported_declaration(def).is_some() || lower.imports_c_function(def))
        };
        if exact(self) && !self.linked.contains_key(&def) {
            let message = match self.link_foreign_fn(def) {
                Ok(Err(message)) => Some(message),
                Err(error) => Some(error.message),
                Ok(Ok(())) => None,
            };
            if let Some(message) = message
                && self.link_error.is_none()
            {
                self.link_error = Some(self.first_body_error(message));
            }
        }
        let def = self.foreign_alias.get(&def).copied().unwrap_or(def);
        if def == SYM_ABORT {
            self.demand_special(SYM_ABORT);
            return;
        }
        if crate::lowered::is_intrinsic(def) {
            self.demand_intrinsic(def);
            return;
        }
        if crate::lowered::is_float(def) {
            self.demand_float(def);
            return;
        }
        if crate::lowered::is_memory(def) {
            self.demand_memory(def);
            return;
        }
        if crate::lowered::is_soft(def) {
            self.demand_soft(def);
            return;
        }
        // A shim is queued when made (a reification shim a constant's
        // data names).
        if crate::lowered::is_virtual(def) {
            return;
        }
        let seen = match def {
            inst if crate::lowered::is_instance(inst) => {
                &mut self.demand.instances[(inst - crate::lowered::SYM_INST) as usize]
            }
            closure if crate::lowered::is_closure(closure) => {
                &mut self.demand.closures[(closure - crate::lowered::SYM_CLOSURE) as usize]
            }
            def => &mut self.demand.procs[def as usize],
        };
        if !*seen {
            *seen = true;
            self.demand.queue.push_back(def);
        }
    }

    /// Demands a custom destructor a glue procedure calls.
    fn demand_destructor(&mut self, def: u32) {
        if self.wants(Want::Destructor(def)) {
            return;
        }
        let seen = match def {
            inst if crate::lowered::is_instance(inst) => {
                &mut self.demand.instances[(inst - crate::lowered::SYM_INST) as usize]
            }
            closure if crate::lowered::is_closure(closure) => {
                &mut self.demand.closures[(closure - crate::lowered::SYM_CLOSURE) as usize]
            }
            def => &mut self.demand.procs[def as usize],
        };
        if !*seen {
            *seen = true;
            self.demand.deferred.push_back(def);
        }
    }

    /// Demands glue; `deferred` from another glue procedure.
    fn demand_glue(&mut self, recipe: u32, deferred: bool) {
        if self.wants(Want::Glue(recipe, deferred)) {
            return;
        }
        let seen = &mut self.demand.glue[recipe as usize];
        if !*seen {
            *seen = true;
            let sym = crate::lowered::SYM_DROP + recipe;
            if deferred {
                self.demand.deferred.push_back(sym);
            } else {
                self.demand.queue.push_back(sym);
            }
        }
    }

    fn demand_special(&mut self, sym: Sym) {
        if self.wants(Want::Special(sym)) {
            return;
        }
        let seen = match sym {
            SYM_ABORT => &mut self.demand.abort,
            crate::lowered::SYM_UNWIND_RESUME => &mut self.demand.unwind_resume,
            crate::lowered::SYM_TRAP => &mut self.demand.trap,
            SYM_REM_F32 => &mut self.demand.rem32,
            _ => &mut self.demand.rem64,
        };
        if !*seen {
            *seen = true;
            // The runtime `abort` and the unwinder's function take their
            // linker names: a compatible declaration or definition
            // already provides them.
            let declared = match sym {
                SYM_ABORT => self.link_abort(),
                crate::lowered::SYM_UNWIND_RESUME => self.link_resume(),
                _ => true,
            };
            if declared {
                self.demand.queue.push_back(sym);
            }
        }
    }

    /// `declare function @_Unwind_Resume(%p0 : ptr) -> void
    /// [return=noreturn]`.
    fn declare_unwind_resume(&mut self) {
        let at = self.p.types.len() as u32;
        self.p.types.push(Ty::Ptr);
        self.p.functions.push(Function {
            sym: crate::lowered::SYM_UNWIND_RESUME,
            params: at,
            param_count: 1,
            slots: at + 1,
            slot_count: 0,
            ret: Ty::Void,
            objs: self.p.objs.len() as u32,
            noreturn: true,
            entry: false,
            blocks: self.p.blocks.len() as u32,
            blocks_end: self.p.blocks.len() as u32,
            declare: true,
            abi: u32::MAX,
            weak: false,
        });
        self.state_c_style();
    }

    fn declare_abort(&mut self) {
        self.declare_ending(SYM_ABORT);
        self.state_c_style();
    }

    /// `declare function @rg.trap() -> void [unwind=no] [return=noreturn]
    /// [object="cppgm_builtin_trap"]`.
    fn declare_trap(&mut self) {
        let sym = crate::lowered::SYM_TRAP;
        self.declare_ending(sym);
        let bits = crate::lowered::BOUNDARY_NO_UNWIND;
        self.p.boundaries.insert(sym, bits);
    }

    /// Declares function `sym`, which takes nothing and does not return.
    fn declare_ending(&mut self, sym: Sym) {
        let at = self.p.types.len() as u32;
        self.p.functions.push(Function {
            sym,
            params: at,
            param_count: 0,
            slots: at,
            slot_count: 0,
            ret: Ty::Void,
            objs: self.p.objs.len() as u32,
            noreturn: true,
            entry: false,
            blocks: self.p.blocks.len() as u32,
            blocks_end: self.p.blocks.len() as u32,
            declare: true,
            abi: u32::MAX,
            weak: false,
        });
    }

    /// States that the last function, whose parameters are scalars, is called
    /// as C's are.
    pub(super) fn state_c_style(&mut self) {
        self.record_fn_abi(self.p.abi_objs.len() as u32, None, self.c_style());
    }

    /// The native entry: calls the Rust main, then returns zero (or
    /// nothing after a never-returning main).
    fn adapter(&mut self, main: u32, never: bool) {
        // A Wasm function has the exact type that its callers expect.
        let status = match self.platform.is_wasm() {
            true => Ty::I32,
            false => Ty::I64,
        };
        self.begin();
        self.runtime_relocs();
        let call = self.p.calls.len() as u32;
        self.p.calls.push(CallSite {
            callee: Operand::Sym(main),
            args: self.p.args.len() as u32,
            count: 0,
            sig: u32::MAX,
            noreturn: false,
        });
        self.emit(Inst::Call {
            dst: 0,
            ret: Ty::Void,
            call,
        });
        self.terminate(if never {
            Term::Unreachable
        } else {
            Term::Return {
                ty: status,
                value: Operand::Int(0),
            }
        });
        let at = self.p.types.len() as u32;
        self.finish(SYM_MAIN, at, 0, status, false, true);
        self.state_c_style();
    }

    /// The C entry of a program with std's start function: `main(argc,
    /// argv)` calls `lang_start::<T>(main, argc as isize, argv, 0)`
    /// (rustc's `create_entry_fn`, with the default `sigpipe`) and
    /// returns its result as the C `int`, as the reference's does. One
    /// without parameters ([`Platform::entry`]) passes zeros.
    fn start_adapter(&mut self, entry: Entry) -> LResult<()> {
        if self.mono.entry_start == NONE {
            return Err(LowerError::new(0, 0, UNSUPPORTED));
        }
        let start = crate::lowered::SYM_INST + self.mono.entry_start;
        let sym = match self.mono.entry_main {
            NONE => entry.def,
            i => crate::lowered::SYM_INST + i,
        };
        self.begin();
        self.runtime_relocs();
        let main = self.temp();
        self.emit(Inst::Addr { dst: main, sym });
        let isize = match self.word {
            Ty::U32 => Ty::I32,
            word => word,
        };
        let (argc, argv, params): (_, _, &[Ty]) = match self.platform {
            Platform::Wasm32Wasi => (Operand::Int(0), Operand::Int(0), &[]),
            _ => (Operand::Param(0), Operand::Param(1), &[Ty::I32, Ty::Ptr]),
        };
        let argc = self.resize(Ty::I32, true, isize, argc);
        let sigpipe = self.p.int(0);
        self.p
            .args
            .extend([Operand::Temp(main), argc, argv, sigpipe]);
        let call = self.call_site(Operand::Sym(start), 4, u32::MAX, false);
        let status = self.temp();
        self.emit(Inst::Call {
            dst: status,
            ret: isize,
            call,
        });
        let code = self.resize(isize, true, Ty::I32, Operand::Temp(status));
        self.terminate(Term::Return {
            ty: Ty::I32,
            value: code,
        });
        let at = self.p.types.len() as u32;
        self.p.types.extend(params);
        self.finish(SYM_MAIN, at, params.len() as u32, Ty::I32, false, true);
        self.state_c_style();
        Ok(())
    }

    // Emission primitives for the current function.

    /// Starts a function: block `^b0` is current and IDs restart.
    fn begin(&mut self) {
        let f = &mut self.f;
        f.temps = 0;
        f.abi = Default::default();
        f.variadic = None;
        f.c_objs = 0;
        f.labels = 1;
        f.panic = NONE;
        f.location = None;
        f.any_stored = false;
        f.direct.reset();
        f.parts.reset();
        f.merges = None;
        f.ret_drops.clear();
        f.skip_blocks.clear();
        f.slot_types.clear();
        f.slot_objs.clear();
        f.blocks = self.p.blocks.len() as u32;
        f.cur = 0;
        f.first = self.p.insts.len() as u32;
        self.trace_begin();
    }

    /// Ends the current function with its slots and records it.
    fn finish(&mut self, sym: Sym, params: u32, count: u32, ret: Ty, noreturn: bool, entry: bool) {
        self.p.rooted |= entry;
        let slots = self.p.types.len() as u32;
        self.p.types.extend_from_slice(&self.f.slot_types);
        let objs = self.p.objs.len() as u32;
        self.p.objs.extend_from_slice(&self.f.slot_objs);
        self.p.functions.push(Function {
            sym,
            params,
            param_count: count,
            slots,
            slot_count: self.f.slot_types.len() as u32,
            ret,
            objs,
            noreturn,
            entry,
            blocks: self.f.blocks,
            blocks_end: self.p.blocks.len() as u32,
            declare: false,
            abi: u32::MAX,
            weak: false,
        });
    }

    fn emit(&mut self, inst: Inst) {
        if self.in_activation() {
            return self.emit_framed(inst);
        }
        let inst = self.in_param(inst);
        let inst = self.in_part(inst);
        self.push_inst(inst);
    }

    fn temp(&mut self) -> u32 {
        let t = self.f.temps;
        self.f.temps += 1;
        t
    }

    fn label(&mut self) -> u32 {
        let l = self.f.labels;
        self.f.labels += 1;
        l
    }

    fn slot(&mut self, ty: Ty) -> u32 {
        self.f.slot_types.push(ty);
        (self.f.slot_types.len() - 1) as u32
    }

    /// A fresh object slot of `size` bytes at `align`.
    fn obj_slot(&mut self, size: u64, align: u32) -> u32 {
        let size = self.held_size(size);
        self.exact_slot(size, align)
    }

    /// A fresh object slot of just `size` bytes: a C object's, which
    /// passes whole.
    fn exact_slot(&mut self, size: u64, align: u32) -> u32 {
        self.f.slot_objs.push((size, align));
        self.slot(Ty::Obj)
    }

    /// A fresh slot holding wide float `t`'s bits `bits` (the reference
    /// stores an `f16` or `f128` value as its bits).
    fn wide_float_slot(&mut self, t: ty::TyId, bits: u128) -> u32 {
        let (bytes, ty) = match wide_float_ty(t) {
            Some(crate::literal::FloatTy::F16) => (2, Ty::U16),
            _ => (16, Ty::I128),
        };
        let slot = self.obj_slot(bytes, bytes as u32);
        let value = self.p.int(bits);
        self.emit(Inst::Store { ty, value, slot });
        slot
    }

    /// Ends the current block with `term`.
    fn terminate(&mut self, term: Term) {
        self.trace_end();
        self.p.blocks.push(Block {
            label: self.f.cur,
            first: self.f.first,
            end: self.p.insts.len() as u32,
            term,
        });
    }

    /// Makes `label` the current block.
    fn start(&mut self, label: u32) {
        self.f.cur = label;
        self.f.first = self.p.insts.len() as u32;
    }

    /// Continues in a new block when `cond` is zero; a nonzero `cond`
    /// branches to the function's shared panic block.
    fn guard(&mut self, cond: Operand, check: runtime::Check) {
        if self.runtime_guard(cond, check) {
            return;
        }
        if self.f.panic == NONE {
            self.f.panic = self.label();
        }
        let next = self.label();
        self.terminate(Term::Branch {
            cond,
            then: self.f.panic,
            els: next,
        });
        self.start(next);
    }
}
