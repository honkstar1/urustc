//! `unsafe_op_in_unsafe_fn`: an unsafe operation in an unsafe function's
//! body (or one of its closures) outside an explicit `unsafe` block, warn
//! by default in edition 2024; and `ffi_unwind_calls`, allow by default:
//! a call that can let a foreign unwind into a body that can unwind.
//! Typing records the uses in order
//! ([`crate::types::foreign::UnsafeLint`]); each is reported at its
//! node's levels: the function's (its lint parents and its body's inner
//! attributes included), then each attributed node from the body down to
//! the operation. A nested item is a body of its own, whose levels start
//! from its lint parent whatever unsafe block surrounds it.

use super::patterns::node_levels;
use super::{LResult, Lint, LintError, Linter};
use crate::names::FxMap;
use crate::names::walk::parents;
use crate::syntax::{Kind, NodeId};
use crate::types::foreign::{BodyLint, UnsafeLint};

const UNSAFE_OP: &str = "unsafe operation in unsafe function requires an explicit unsafe block";
const LEAKING: &str = "conflicting implementations but for bound lifetimes";
const NEVER_RECEIVER: &str = "method call on a diverging inference variable";
const BODILESS_PATTERN: &str = "patterns aren't allowed in functions without bodies";
const PARAMETER_DEFAULT: &str = "defaults for generic parameters are not allowed here";
const SINGLE_FLOAT: &str =
    "falling back to `f32` as the trait bound `f32: From<f64>` is not satisfied";
const BESIDE_LATE: &str =
    "lifetime arguments for a function that also has late-bound lifetime parameters";
const FFI_FOREIGN: &str = "call to foreign function with FFI-unwind ABI";
const FFI_POINTER: &str = "call to function pointer with FFI-unwind ABI";

/// The parents of the latest reported body's nodes, reused while its
/// uses are reported.
#[derive(Default)]
pub struct Bodies {
    body: Option<((u32, u32), FxMap<u32, u32>)>,
}

/// Reports one use of `kind` at its levels: a warning, or the error
/// under `deny`.
pub fn report(
    linter: &mut Linter<'_>,
    bodies: &mut Bodies,
    kind: BodyLint,
    lint: &UnsafeLint,
) -> LResult<()> {
    let (code, message) = match kind {
        BodyLint::UnsafeOp => (Lint::UnsafeOpInUnsafeFn, UNSAFE_OP),
        BodyLint::FfiUnwind(true) => (Lint::FfiUnwindCalls, FFI_FOREIGN),
        BodyLint::FfiUnwind(false) => (Lint::FfiUnwindCalls, FFI_POINTER),
    };
    // (`Counter::wrapper(..)` with the caller's `Counter` is the macro's call.)
    let ast = &linter.k.files[lint.file as usize].ast;
    let span = ast.node(NodeId::from_index(lint.node)).span;
    if linter.is_foreign_item(code, lint.file, span) {
        return Ok(());
    }
    let levels = site_levels(linter, bodies, lint)?;
    linter.report(
        &levels,
        code,
        LintError::new(lint.file, lint.offset, message),
    )
}

/// Reports `late_bound_lifetime_arguments` at the first lifetime argument
/// of a use whose function also has late-bound lifetimes: which of the
/// two an argument stands for is not settled.
pub fn lifetimes_beside_late(
    linter: &mut Linter<'_>,
    bodies: &mut Bodies,
    site: &UnsafeLint,
) -> LResult<()> {
    let levels = site_levels(linter, bodies, site)?;
    linter.report(
        &levels,
        Lint::LateBoundLifetimeArguments,
        LintError::new(site.file, site.offset, BESIDE_LATE),
    )
}

/// Reports `coherence_leak_check` at an impl that only bound lifetimes keep
/// apart from another of its trait.
pub fn leaking_overlap(
    linter: &mut Linter<'_>,
    bodies: &mut Bodies,
    site: &UnsafeLint,
) -> LResult<()> {
    let levels = site_levels(linter, bodies, site)?;
    let error = LintError::new(site.file, site.offset, LEAKING);
    linter.report(&levels, Lint::CoherenceLeakCheck, error)
}

/// Reports `method_call_on_diverging_infer_var` at a method call whose
/// receiver is a value of `!`.
pub fn never_receiver(
    linter: &mut Linter<'_>,
    bodies: &mut Bodies,
    site: &UnsafeLint,
) -> LResult<()> {
    let levels = site_levels(linter, bodies, site)?;
    let error = LintError::new(site.file, site.offset, NEVER_RECEIVER);
    linter.report(&levels, Lint::MethodCallOnDivergingInferVar, error)
}

/// Reports `never_type_fallback_flowing_into_unsafe` at an unsafe operation
/// on a type that only a diverging expression decides.
pub fn never_into_unsafe(
    linter: &mut Linter<'_>,
    bodies: &mut Bodies,
    site: &UnsafeLint,
    message: &'static str,
) -> LResult<()> {
    let levels = site_levels(linter, bodies, site)?;
    let error = LintError::new(site.file, site.offset, message);
    linter.report(&levels, Lint::NeverTypeFallbackFlowingIntoUnsafe, error)
}

/// Reports `patterns_in_fns_without_body` at a `mut` parameter of a method
/// without a body.
pub fn bodiless_pattern(
    linter: &mut Linter<'_>,
    bodies: &mut Bodies,
    site: &UnsafeLint,
) -> LResult<()> {
    let levels = site_levels(linter, bodies, site)?;
    let error = LintError::new(site.file, site.offset, BODILESS_PATTERN);
    linter.report(&levels, Lint::PatternsInFnsWithoutBody, error)
}

/// Reports `invalid_type_param_default` at a type parameter of a function or
/// an impl.
pub fn parameter_default(
    linter: &mut Linter<'_>,
    bodies: &mut Bodies,
    site: &UnsafeLint,
) -> LResult<()> {
    let levels = site_levels(linter, bodies, site)?;
    let error = LintError::new(site.file, site.offset, PARAMETER_DEFAULT);
    linter.report(&levels, Lint::InvalidTypeParamDefault, error)
}

/// Reports `ambiguous_associated_items` at a type path through `Self`, which
/// may be anywhere in an item.
pub fn variant_or_associated(linter: &mut Linter<'_>, site: &UnsafeLint) -> LResult<()> {
    let node = NodeId::from_index(site.node);
    let levels = super::nodes::Nodes::default().levels(linter, site.file, node)?;
    let error = LintError::new(site.file, site.offset, "ambiguous associated item");
    linter.report(&levels, Lint::AmbiguousAssociatedItems, error)
}

/// Reports `float_literal_f32_fallback` at an unsuffixed float.
pub fn single_float(
    linter: &mut Linter<'_>,
    bodies: &mut Bodies,
    site: &UnsafeLint,
) -> LResult<()> {
    let levels = site_levels(linter, bodies, site)?;
    let error = LintError::new(site.file, site.offset, SINGLE_FLOAT);
    linter.report(&levels, Lint::FloatLiteralF32Fallback, error)
}

/// Where the expression at `site` starts for rustc: at the outermost of the
/// parentheses around it, but for those another crate's macro wrote. The
/// site's body is the one whose levels were asked for last
/// ([`site_levels`]).
pub fn grouped_start(linter: &Linter<'_>, bodies: &Bodies, site: &UnsafeLint) -> u32 {
    let ast = &linter.k.files[site.file as usize].ast;
    let state = &linter.expanded.state;
    let mut node = NodeId::from_index(site.node);
    if let Some((_, parent)) = &bodies.body {
        while let Some(&outer) = parent.get(&node.index())
            && let outer = NodeId::from_index(outer)
            && let around = ast.node(outer)
            && matches!(around.kind, Kind::Group(_))
            && !state.in_foreign_macro(linter.k, (site.file, around.span.lo))
        {
            node = outer;
        }
    }
    ast.node(node).span.lo
}

/// The levels at a body node: its definition's, then each attributed node
/// from the body down (a deprecated declaration's use shares them).
pub fn site_levels(
    linter: &mut Linter<'_>,
    bodies: &mut Bodies,
    lint: &UnsafeLint,
) -> LResult<super::Levels> {
    let key = (lint.file, lint.root);
    let root = NodeId::from_index(lint.root);
    if bodies.body.as_ref().is_none_or(|b| b.0 != key) {
        let ast = &linter.k.files[lint.file as usize].ast;
        bodies.body = Some((key, parents(ast, root)));
    }
    let parent = &bodies.body.as_ref().expect("the use's body").1;
    node_levels(
        linter,
        lint.def,
        lint.file,
        (root, parent),
        NodeId::from_index(lint.node),
    )
}
