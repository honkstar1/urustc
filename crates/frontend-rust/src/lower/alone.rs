//! One constant's value while the crate is being typed: the constant and
//! the bodies it calls take the way of the whole crate to the constant
//! machine ([`super::machine`]), and nothing else does.

use super::{LowerError, Sites, UNSUPPORTED, Unit};
use crate::bodies::{self, IMPORTED_FILE};
use crate::expand::State;
use crate::lints::linkage::Linkage;
use crate::monomorphization::{self, Mono, Roots, Session, Share};
use crate::names::Crate;
use crate::regions;
use crate::types::bymachine::{Answer, Reach};
use crate::types::ty::{TyId, TyKind};
use crate::types::{TypeError, Typed};
use urc_common::compat::threads::Threads;

/// The faults that tell of the machine, not of the program.
const GAPS: [&str; 4] = [
    UNSUPPORTED,
    super::data::IMPORTED_VALUE,
    super::consteval::TEXT_PATTERN,
    super::constvalid::LONG_TEXT,
];

/// The value of the constant of scalar type `ty` that `typed` states for
/// definition `root`, which depends on `reach` alone.
pub fn scalar(
    k: &Crate,
    state: &State,
    typed: &mut Typed,
    (root, ty, reach): (u32, TyId, &Reach),
) -> Answer {
    // What stops the way to the machine is the crate's own checks' to say.
    evaluate(k, state, typed, (root, ty, reach)).unwrap_or(Answer::None)
}

fn evaluate(
    k: &Crate,
    state: &State,
    typed: &mut Typed,
    (root, ty, reach): (u32, TyId, &Reach),
) -> Result<Answer, LowerError> {
    let refused = || LowerError::new(0, 0, UNSUPPORTED);
    let checked = regions::check_retained(k, typed, true, Threads::ONE);
    let (mut retained, unmet) = checked.map_err(|_| refused())?;
    if !unmet.is_empty() {
        return Err(refused());
    }
    let mut promoted = retained.promoted();
    let edges = match state.config.unwind {
        true => bodies::Edges::Unwind,
        false => bodies::Edges::Abort,
    };
    let (mut built, _) = bodies::build_crate_with(
        (k, state),
        typed,
        Some(&retained.coercions()),
        (Some(&retained.extended()), &promoted),
        (true, bodies::Outline::All, edges),
    );
    typed.release_node_facts(None);
    monomorphization::reveal_crate(k, typed, &mut built, &[])?;
    let mut plan = crate::drops::plan_crate(k, typed, &built, Some(&mut retained))?;
    built.drop_checked_only();
    for (n, t) in typed.imported_templates.iter().enumerate() {
        built.append(t, IMPORTED_FILE + n as u32);
    }
    let session = Session {
        erased: false,
        unwind: state.config.unwind,
        checks: !state.config.wrapping,
        copies: false,
        share: Share::No,
    };
    let roots = Roots {
        demanded: &[],
        provided: &[],
        start: None,
        checked_only: true,
        constant: root,
    };
    let regions = Some(&mut retained);
    let mut mono =
        monomorphization::instantiate(k, typed, &mut built, &mut plan, regions, session, roots)?;
    if !known(k, typed, &mono, reach) {
        return Err(refused());
    }
    crate::drops::plan_bodies(k, typed, &built, &mut plan, Some(&mut retained))?;
    let frames = crate::frames::build(k, typed, &built, &mut plan, &mut mono, false)?;
    drop(retained);
    let templates = std::mem::take(&mut typed.imported_templates);
    for (n, t) in templates.iter().enumerate() {
        let file = IMPORTED_FILE + n as u32;
        let nodes = t.promoted.iter();
        promoted.extend(nodes.map(|&node| (crate::names::node_key(file, node), ())));
    }
    let sites = Sites::new(state, &templates);
    let linkage = Linkage::default();
    let unit = Unit {
        main: None,
        library: None,
        object: None,
        linkage: &linkage,
        source_core: false,
        provided: Default::default(),
        private: false,
        threads: Threads::ONE,
        sites: Some(&sites),
        platform: state.config.platform,
        features: state.config.features,
        unwind: state.config.unwind,
        overflow_checks: !state.config.wrapping,
        object_view: false,
        values_only: true,
        code: false,
        native: false,
        doubtful: &[],
        debug: None,
    };
    plan.release_liveness();
    let (mut lower, _) = super::begin(k, typed, &built, &unit, &promoted, &plan, (&mono, &frames));
    if let Err(fault) = lower.evaluate(root) {
        return Ok(match GAPS.contains(&fault.message) {
            true => Answer::None,
            false => Answer::Fault(located(&fault, &templates)),
        });
    }
    let value = lower.data.values.get(&root).ok_or_else(refused)?;
    let bits = super::image::scalar_bits(value).ok_or_else(refused)?;
    debug_assert!(typed.layouts.get(ty).size <= 16);
    Ok(Answer::Value(bits))
}

/// Whether every aggregate that an instance's arguments name is in `reach`:
/// the layouts of the others mean nothing.
fn known(k: &Crate, typed: &Typed, mono: &Mono, reach: &Reach) -> bool {
    let types = &typed.types;
    let mut stack: Vec<TyId> = Vec::new();
    let mut seen = crate::names::FxMap::default();
    for instance in &mono.instances {
        if instance.item != crate::names::NONE
            && let TyKind::FnItem { targs, .. } = types.kind(instance.item)
        {
            stack.extend_from_slice(types.list(targs));
        }
        while let Some(ty) = stack.pop() {
            if seen.insert(ty, ()).is_some() {
                continue;
            }
            if let TyKind::Adt { def, .. } = types.kind(ty)
                && !reach.nominals.contains_key(&def)
                && !k.imported.contains(def)
            {
                return false;
            }
            types.parts(ty, &mut stack);
        }
    }
    true
}

/// `fault` where the typer's errors are: one inside another crate's body is
/// at that body in its crate.
fn located(fault: &LowerError, templates: &[std::sync::Arc<bodies::Template>]) -> TypeError {
    match fault.file.checked_sub(IMPORTED_FILE) {
        Some(n) if fault.file != super::INPUT => {
            let (krate, body) = templates[n as usize].origin;
            TypeError::new(IMPORTED_FILE + krate, body, fault.message)
        }
        _ => TypeError::new(fault.file, fault.offset, fault.message),
    }
}
