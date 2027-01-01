//! A checked crate's lowered program, its metadata and what a link with
//! its object needs.

use super::{Compiled, Request, Stopped, report};
use crate::bodies;
use crate::diagnostics;
use crate::drops;
use crate::expand::Expanded;
use crate::lints::knownpanics::Doubtful;
use crate::lints::linkage::{self, Linkage};
use crate::lints::{LResult, LintError, Linter, nativelibs};
use crate::lower;
use crate::lowered::Program;
use crate::metadata::export;
use crate::metadata::inlining;
use crate::metadata::link::Link;
use crate::metadata::profiles::{ROW_ZERO_PROFILE, SourceRole};
use crate::metadata::reach;
use crate::monomorphization;
use crate::names::{FxMap, NONE};
use crate::regions::facts::Retained;
use crate::syntax::NodeId;
use crate::sysroot::deprecation::{self, Deprecations};
use crate::types::Typed;

/// What a library's metadata takes from its lowering.
pub(super) struct KeptBodies {
    /// Its checked bodies, their own count and the constant instances they
    /// read: its templates.
    bodies: bodies::Bodies,
    own: usize,
    constants: Vec<(u32, crate::types::ty::List)>,
    /// The keys of the instances its object defines for its clients
    /// ([`monomorphization::share`]).
    shared: Vec<u64>,
    /// Those of the crate's own whose small calls are expanded.
    expanded: inlining::Expanded,
}

impl KeptBodies {
    /// Expands the small calls of the bodies that an optimized library of a
    /// hosted program publishes ([`inlining`]).
    fn expansion<'a>(
        &'a self,
        (k, typed): (&'a crate::names::Crate, &mut Typed),
        provided: &FxMap<u32, ()>,
        linter: &'a Linter<'_>,
        (promoted, request): (&'a FxMap<u64, ()>, &Request),
    ) -> Option<inlining::Expansion<'a>> {
        if !k.hosted || request.level == 0 {
            return None;
        }
        let inherits = |at: usize| {
            let body = &self.bodies.bodies[at];
            match body.closure {
                NONE => {
                    let marks = linter.coherence.get(&body.def);
                    marks.is_some_and(|marks| marks & crate::metadata::HEAD_INHERITS != 0)
                }
                closure => {
                    let closure = &typed.closures.recs[closure as usize];
                    k.files.get(closure.file as usize).is_some_and(|source| {
                        let node = source.ast.node(NodeId::from_index(closure.node));
                        (linter.inheriting).contains_key(&(closure.file, node.span.lo))
                    })
                }
            }
        };
        let request = inlining::Request {
            count: self.own,
            linkage: &linter.linkage,
            coherence: &linter.coherence,
            inherits: (0..self.own).map(inherits).collect(),
            checks: !request.wrapping,
            staged: linter.expanded.state.staged,
            promoted,
        };
        let hints = &linter.linkage.hints;
        let expected = |typed: &Typed, at: usize| {
            export::expects_body((k, typed), (&self.bodies, at), provided, hints)
        };
        let into = (&self.bodies, &self.expanded);
        Some(inlining::Expansion::new(
            (k, typed),
            into,
            request,
            expected,
        ))
    }
}

/// Lowers a checked program's bodies to its LowIR program: the
/// source-core templates the crate calls join its bodies, its instances
/// follow every template proof, and a source core publishing metadata
/// keeps its bodies. Its symbol map follows, if it is asked for.
pub(super) fn lower_program(
    expanded: &Expanded,
    typed: &mut Typed,
    mut built: bodies::Bodies,
    (entry, linkage): (Option<lower::Entry>, &Linkage),
    (roles, doubtful): (&[u32], &[Doubtful]),
    request: &Request,
    (plan, promoted, mut retained): (Option<drops::Plan>, &mut FxMap<u64, ()>, Option<Retained>),
) -> Compiled<(Program, Option<KeptBodies>, Option<String>)> {
    let k = &expanded.krate;
    expanded.state.release_effects();
    // The source-core templates the crate calls are template bodies,
    // each with a source file of its own.
    let checked_only = request.until == super::Until::Checked;
    let mut unit = lower::Unit {
        main: entry.filter(|_| !checked_only),
        library: request.library(),
        object: (request.object.as_ref()).map(|(name, d)| (name.as_str(), d.as_str())),
        linkage,
        source_core: request.source.provides() && request.source.profile().is_some(),
        provided: Default::default(),
        private: false,
        threads: request.threads,
        sites: None,
        platform: request.platform,
        features: expanded.state.config.features,
        unwind: expanded.state.config.unwind,
        overflow_checks: !request.wrapping,
        object_view: request.wants.program || request.wants.object_view,
        values_only: checked_only,
        code: request.wants.program,
        native: request.wants.program && !request.wants.text,
        doubtful,
    };
    let mut plan = plan.unwrap_or_default();
    // The templates typing decoded for its constant evaluator; the
    // instances demand the others' ([`crate::monomorphization`]).
    for (n, t) in typed.imported_templates.iter().enumerate() {
        built.append(t, bodies::IMPORTED_FILE + n as u32);
    }
    let own_bodies = built.bodies.len();
    // Concrete instances follow every template proof.
    let roots = lower::roots(k, &unit);
    // A source core compiles its concrete functions for its clients:
    // each a root after the unit's own.
    let providing = request
        .source
        .profile()
        .is_some_and(crate::metadata::is_providing);
    if let Some((name, disambiguator)) = unit.library
        && providing
        && request.wants.metadata
    {
        let own = &built.bodies[..own_bodies];
        let inline = (request.session.as_ref()).is_none_or(|session| session.installed);
        let kind = (inline, request.level > 0);
        unit.provided = lower::provided(k, typed, own, linkage, kind);
        typed.identity_word = crate::metadata::import::identity_word(name, disambiguator);
        // An installed library's clients are told of all of it.
        let reached = (k.hosted && !inline && reach::limits(k)).then(|| {
            // (Whether it defines those offered is not known yet.)
            let provided = unit.provided.roots.iter();
            let templates = reach::Templates {
                bodies: &built,
                count: own_bodies,
                provided: &provided.map(|&def| (def, ())).collect(),
                hints: &linkage.hints,
                optimized: request.level > 0,
            };
            reach::reached(k, typed, templates, roles.iter().copied())
        });
        // An optimized unit keeps to itself what no client reaches: it
        // compiles such a function where it calls it, under no symbol.
        if request.level > 0 {
            unit.private = true;
            if let Some(reached) = &reached {
                (unit.provided.roots).retain(|&def| reached[def as usize]);
            }
        }
        crate::metadata::numbers::settle(k, typed, reached.as_deref());
    }
    // A source crate's instances are keyed by their erased types: the
    // reference merges `find::<&u32>` across bodies and with a provider
    // template's use.
    let erased = !matches!(request.source, SourceRole::None);
    let mono = monomorphization::instantiate(
        k,
        typed,
        &mut built,
        &mut plan,
        retained.as_mut(),
        monomorphization::Session {
            erased,
            unwind: unit.unwind,
            checks: unit.overflow_checks,
            copies: request.level > 0,
            share: match unit.library {
                _ if !k.separate() || request.level > 0 => monomorphization::Share::No,
                Some((name, d)) => monomorphization::Share::Library(name, d),
                None => monomorphization::Share::Program,
            },
        },
        monomorphization::Roots {
            demanded: &roots,
            provided: &unit.provided.roots,
            start: entry.and_then(lower::Entry::start_root),
            checked_only,
            constant: NONE,
        },
    )
    .and_then(|mono| {
        drops::plan_bodies(k, typed, &built, &mut plan, retained.as_mut())?;
        Ok(mono)
    })
    .and_then(|mut mono| {
        let frames = crate::frames::build(k, typed, &built, &mut plan, &mut mono)?;
        Ok((mono, frames))
    });
    // The region facts have no consumer after the instances and their
    // drop plans: release them before lowering and writing.
    drop(retained);
    // Every imported body the instances demanded is decoded: each has a
    // source file of its own, its provider's sites and promoted borrows.
    let templates = std::mem::take(&mut typed.imported_templates);
    let sites = lower::Sites::new(&expanded.state, &templates);
    unit.sites = Some(&sites);
    let origins: Vec<(u32, u32)> = templates.iter().map(|t| t.origin).collect();
    for (n, t) in templates.iter().enumerate() {
        let file = bodies::IMPORTED_FILE + n as u32;
        promoted.extend(
            t.promoted
                .iter()
                .map(|&node| (crate::names::node_key(file, node), ())),
        );
    }
    let (mono, frames) =
        mono.map_err(|error| report::lowering(expanded, (&origins, &sites), &error))?;
    (unit.provided.roots).retain(|def| !mono.uncallable.contains(def));
    // An aggregate const argument's value is a type-level term the
    // instances cannot yet build (`adt_const_params`); a crate that
    // only declares such parameters lowers (core's `atomic_*`
    // intrinsics take `const ORD: AtomicOrdering`).
    if mono.aggregate_const
        || mono
            .instances
            .iter()
            .any(|i| monomorphization::aggregate_const_arg(&typed.types, i))
    {
        return Err(report::unimplemented(
            "LowIR instances of aggregate const parameters",
        ));
    }
    plan.release_liveness();
    let lowered = lower::lower_crate(k, typed, &built, &unit, promoted, &plan, (&mono, &frames));
    let lowered =
        lowered.map_err(|error| report::lowering(expanded, (&origins, &sites), &error))?;
    let symbols =
        (request.wants.symbols).then(|| lower::symbolmap::render(k, typed, &mono, &lowered));
    // An ordinary library keeps them too (row version zero).
    let row_zero = matches!(request.source, SourceRole::None) && unit.library.is_some();
    if !request.wants.metadata || !(unit.source_core || row_zero) {
        return Ok((lowered, None, symbols));
    }
    typed.imported_templates = templates;
    let defined = lowered.defined();
    let shared = (mono.keys.iter())
        .map(|&(key, i)| (key, crate::lowered::SYM_INST + i))
        .filter(|(_, sym)| lowered.symbols.shared.contains_key(sym) && defined.contains_key(sym))
        .map(|(key, _)| key)
        .collect();
    let kept = KeptBodies {
        bodies: built,
        own: own_bodies,
        constants: mono.const_instances(),
        shared,
        expanded: Default::default(),
    };
    Ok((lowered, Some(kept), symbols))
}

/// A library's metadata artifact, exported from its checked, lowered
/// `program` with a source core's templates, whose small calls it expands.
pub(super) fn library_artifact(
    expanded: &Expanded,
    typed: &mut Typed,
    (program, identity): (&Program, (&str, &str)),
    linter: &Linter<'_>,
    (deprecations, link): (Option<&Deprecations>, &Link),
    request: &Request,
    (kept, promoted): (Option<KeptBodies>, &FxMap<u64, ()>),
) -> Compiled<Vec<u8>> {
    let expansion = kept.as_ref().and_then(|kept| {
        let of = (&expanded.krate, &mut *typed);
        kept.expansion(of, &program.provided, linter, (promoted, request))
    });
    let lowered = export::Lowered {
        platform: request.platform,
        constants: &program.constants,
        pointers: &program.static_pointers,
        link,
        provided: &program.provided,
        named: &program.symbols.named,
        linkage: &linter.linkage,
        must_use: Some(&linter.must_use),
        source: match request.source.profile() {
            Some(profile) => Some((profile, &linter.roles)),
            None if kept.is_some() && request.source == SourceRole::None => {
                Some((ROW_ZERO_PROFILE, &linter.roles))
            }
            None => None,
        },
        stability: Some(&linter.stability),
        legacy: Some(&linter.legacy),
        comptime: Some(&linter.comptime),
        promotable: Some(&linter.promotable),
        coherence: Some(&linter.coherence),
        inheriting: Some(&linter.inheriting),
        templates: kept.as_ref().map(|kept| {
            let (bodies, constants) = (&kept.bodies, &kept.constants);
            let bodies = (bodies, &kept.expanded);
            let statics = (&program.statics, &program.unnumbered);
            export::Templates::new(bodies, kept.own, promoted, constants, statics)
        }),
        shared: kept.as_ref().map_or(&[], |kept| &kept.shared),
        expansion: &expanded.state,
        deprecations,
    };
    export_artifact(
        expanded,
        typed,
        identity,
        (&lowered, expansion),
        request.source.provides(),
    )
}

/// Encodes a library's metadata, reporting why it cannot: a deprecation
/// travels in a source core's metadata only (`core`), an exported macro's
/// doc comment in none; another refusal is unimplemented.
fn export_artifact(
    expanded: &Expanded,
    typed: &mut Typed,
    identity: (&str, &str),
    (lowered, mut expansion): (&export::Lowered<'_>, Option<inlining::Expansion<'_>>),
    core: bool,
) -> Compiled<Vec<u8>> {
    let deprecated = lowered.deprecations.and_then(|d| d.first_attr());
    let deprecated = deprecated.into_iter().chain(expanded.state.deprecated_attr);
    if let (false, Some((file, at))) = (core, deprecated.min()) {
        let error = (file, at, deprecation::TRANSPORT);
        return Err(report::located(expanded, error));
    }
    if core && lowered.has_unsupported_generated(typed) {
        diagnostics::error(format_args!("input: {}", export::GENERATED_STORAGE));
        return Err(Stopped::Error);
    }
    let written = loop {
        let written = export::artifact(&expanded.krate, typed, identity, lowered);
        // Bodies that it asked for in vain are expanded, and it starts again.
        if !(expansion.as_mut()).is_some_and(|expansion| expansion.catch_up(typed)) {
            break written;
        }
    };
    written.map_err(report::unimplemented)
}

/// What the crate's metadata and its link state of its object: its
/// `#[link]` libraries, then the command line's, the definitions it
/// exports by name, the crates it names and the statics it keeps.
pub(super) fn link_contract(
    expanded: &Expanded,
    linter: &Linter<'_>,
    request: &Request,
    unnumbered: &export::Unnumbered,
) -> LResult<Link> {
    let session = request.session.as_deref();
    let k = &expanded.krate;
    let linkage = &linter.linkage;
    let passed = session.map_or(&[][..], |session| &session.libraries);
    let libraries = nativelibs::joined(nativelibs::named(linter)?, passed)
        .map_err(|why| LintError::new(0, 0, why))?;
    let krate = session.map_or(0, |session| session.krate);
    let own = |&&def: &&u32| k.crate_of_def(def) == krate;
    let exports = linkage.exported.iter().filter(own);
    let kept = linkage.used.iter().filter(own);
    let object = request.object.as_ref();
    let identity = (request.library()).or(object.map(|(name, d)| (name.as_str(), d.as_str())));
    Ok(Link {
        unwind: expanded.state.config.unwind,
        checks: !request.wrapping,
        libraries,
        exports: exports
            .map(|&def| linkage.symbol(k, def).to_owned())
            .collect(),
        uses: k.imported.named(),
        kept: kept
            .map(|&def| lower::kept_symbol(k, identity, linkage, unnumbered, def))
            .collect(),
    })
}

/// The manifest of the native libraries the crate links.
pub(super) fn native_links(expanded: &Expanded, linter: &Linter<'_>) -> LResult<String> {
    let libraries: Vec<_> = (nativelibs::named(linter)?.into_iter())
        .map(|named| named.library)
        .collect();
    let unwind = expanded.state.config.unwind;
    Ok(linkage::native_manifest(&libraries, unwind))
}
