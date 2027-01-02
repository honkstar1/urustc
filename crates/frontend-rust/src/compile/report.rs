//! Errors as diagnostics at their places. Each leaves its crate stopped.

use super::Stopped;
use crate::bodies::{IMPORTED_FILE, Site};
use crate::diagnostics;
use crate::expand::{ExpandError, Expanded};
use crate::lints::LintError;
use crate::lower::{INPUT, ImportedSite, LowerError, Sites};
use crate::names::Crate;
use crate::types::TypeError;

pub(super) fn expansion(error: &ExpandError) -> Stopped {
    diagnostics::error_in(error.file, error.offset, &error.message);
    for note in &error.notes {
        diagnostics::note(note);
    }
    Stopped::Error
}

pub(super) fn located(
    expanded: &Expanded,
    (file, offset, message): (u32, u32, &'static str),
) -> Stopped {
    expansion(&expanded.locate(file, offset, message))
}

pub(super) fn lint(expanded: &Expanded, error: LintError) -> Stopped {
    expansion(&error.locate(expanded))
}

/// A typing error: one at the input without a position (specialization's
/// order checks), a fault of the typer's constant machine in an imported
/// template at its provider body (graph crate `file - IMPORTED_FILE`, body
/// `offset`), else at its source.
pub(super) fn typing(expanded: &Expanded, error: &TypeError) -> Stopped {
    if error.file == INPUT {
        diagnostics::error(format_args!("input: {}", error.message));
    } else if error.file >= IMPORTED_FILE {
        let origin = (error.file - IMPORTED_FILE, error.offset);
        template(&expanded.krate, origin, error.message);
    } else {
        return located(expanded, (error.file, error.offset, error.message));
    }
    Stopped::Error
}

/// A lowering error: an input fault, a fault inside an imported template
/// at its provider body (`origins` has each template's, `sites` the places
/// that the provider recorded), or one at its source.
pub(super) fn lowering(
    expanded: &Expanded,
    (origins, sites): (&[(u32, u32)], &Sites),
    error: &LowerError,
) -> Stopped {
    if error.file == INPUT {
        diagnostics::error(format_args!("input: {}", error.message));
    } else if error.file >= IMPORTED_FILE {
        let at = (error.file - IMPORTED_FILE) as usize;
        let k = &expanded.krate;
        match k.hosted {
            true => provided(k, &sites.imported[at], error),
            false => template(k, origins[at], error.message),
        }
    } else {
        return located(expanded, (error.file, error.offset, error.message));
    }
    Stopped::Error
}

/// A fault in `body` of graph crate `krate`.
fn template(k: &Crate, (krate, body): (u32, u32), message: &str) {
    let a = k.imported.artifact(krate);
    diagnostics::error(format_args!(
        "file crate {}[{}] body {body} site 0: 0: {message}",
        a.name, a.disambiguator
    ));
}

/// The fault `error` in a body of the graph crate `krate`, whose places are
/// `sites` by node.
fn provided(k: &Crate, (krate, sites, _): &ImportedSite, error: &LowerError) {
    let a = k.imported.artifact(*krate);
    diagnostics::error(error.message);
    let site = (sites.binary_search_by_key(&error.offset, |s| s.node).ok()).map(|at| sites[at]);
    let path = |s: Site| Some((a.site_files().get(s.file as usize)?, s));
    match site.and_then(path) {
        Some((path, s)) => diagnostics::note(format_args!("in {path}:{}:{}", s.line, s.column)),
        None => diagnostics::note(format_args!("in crate `{}`", a.name)),
    }
}

pub(super) fn unimplemented(what: &str) -> Stopped {
    diagnostics::unimplemented(what);
    Stopped::Unimplemented
}
