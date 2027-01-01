//! The edition of a token (rustc's `Span::edition`): its syntax context's,
//! which is that of the crate whose macro wrote it.
//!
//! - A token a `macro_rules!` rule wrote has the edition of the crate its
//!   definition's token is from, an installed library's included.
//! - One a builtin macro wrote (a derive's `::core::clone::Clone`) has the
//!   library's.
//! - One a procedural macro spelled with its own sites' spans has its
//!   crate's ([`FileInfo::made`]).
//! - Any other is source text of the crate it stands in: an invocation's
//!   input, or an `include!`d file, whose cached text several crates share.

use super::{FileInfo, INHERIT, MacroKind, Session, State, find_origin};
use crate::attr::{AttrInput, AttrKind};
use crate::edition::Edition;
use crate::lexer::{Punct, keyword};
use crate::lints::{Level, Lint};
use crate::names::{Crate, NONE};
use crate::syntax::{Fragment, NodeId, Tok};
use crate::tree::{Delim, ident_name};

const TRAILING_SEMI: &str = "trailing semicolon in macro used in expression position";

/// Where a token's edition comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// The crate of this unit, a `macro_rules!` definition's or the
    /// token's own.
    Unit(u32),
    /// A builtin or procedural macro.
    Macro(Edition),
}

impl State {
    /// Where the edition of position `offset` of unit `file` comes from.
    pub fn edition_source(&self, unit: u32, offset: u32) -> Source {
        let mut at = (unit, offset);
        loop {
            match self.edition_step(unit, at) {
                Ok(source) => return source,
                Err(copied) => at = copied,
            }
        }
    }

    /// Where the edition of `offset` of unit `file` comes from, for a
    /// position of `unit`, or the position that it was copied from.
    fn edition_step(&self, unit: u32, (file, offset): (u32, u32)) -> Result<Source, (u32, u32)> {
        let info = &self.files[file as usize];
        if offset < info.src_len {
            return Ok(Source::Unit(unit));
        }
        if let Some(edition) = info.made_edition(offset) {
            return Ok(Source::Macro(edition));
        }
        let Some(origin) = find_origin(info, offset) else {
            return Ok(Source::Unit(unit));
        };
        if origin.context != INHERIT {
            return Ok(self.context_edition(unit, origin.context));
        }
        let within = (offset - origin.lo).min(origin.src_hi - origin.src_lo);
        Err((origin.file, origin.src_lo + within))
    }

    /// Whether a procedural macro spelled the token at `offset` of unit
    /// `file` with the span of one of its own sites.
    pub(super) fn is_made(&self, mut file: u32, mut at: u32) -> bool {
        loop {
            let info = &self.files[file as usize];
            if at < info.src_len {
                return false;
            }
            if info.made_edition(at).is_some() {
                return true;
            }
            match find_origin(info, at) {
                Some(origin) if origin.context == INHERIT => {
                    let within = (at - origin.lo).min(origin.src_hi - origin.src_lo);
                    (file, at) = (origin.file, origin.src_lo + within);
                }
                _ => return false,
            }
        }
    }

    /// Where the edition of a token of unit `file` with hygiene context
    /// `context` comes from.
    fn context_edition(&self, mut file: u32, mut context: u32) -> Source {
        while context != 0 && context != INHERIT {
            let at = self.invocations[context as usize - 1].mac;
            let mac = &self.macros[at as usize];
            match mac.kind {
                // A library's builtin has rules without a unit.
                MacroKind::Rules { file: NONE, .. }
                | MacroKind::Builtin(_)
                | MacroKind::Attr(_) => return Source::Macro(Edition::LIBRARY),
                MacroKind::Rules { .. } if self.macro_makers.contains_key(&at) => {
                    return Source::Macro(self.macro_makers[&at]);
                }
                MacroKind::Rules { file: def_file, .. } => {
                    (file, context) = (def_file, mac.context);
                }
                MacroKind::Procedural { .. } => break,
            }
        }
        Source::Unit(file)
    }

    /// Notes that macro `mac`, defined at `(file, lo)`, is one that a
    /// procedural macro spelled, if so.
    pub(super) fn note_maker(&mut self, mac: u32, (file, lo): (u32, u32)) {
        if let Some(edition) = self.files[file as usize].made_edition(lo) {
            self.macro_makers.insert(mac, edition);
        }
    }

    /// The edition of position `offset` of unit `file`.
    pub fn edition_at(&self, k: &Crate, file: u32, offset: u32) -> Edition {
        self.edition_of_source(k, self.edition_source(file, offset))
    }

    /// Decides the keywords among tokens `toks` of unit `file` that are
    /// identifiers in some edition by the edition of each token: `gen` of an
    /// edition 2021 crate's derive names a variable in any crate, also in a
    /// `vec![..]` it writes.
    pub(super) fn settle_keywords(&self, k: &Crate, file: u32, toks: &mut [Tok]) {
        for tok in toks {
            let Some(kw) = tok.kw else {
                continue;
            };
            if !kw.reserved_in(Edition::E2015) {
                tok.settled = true;
                if !kw.reserved_in(self.edition_at(k, file, tok.span.lo)) {
                    tok.kw = None;
                }
            }
        }
    }

    /// Whether the edition of the type that starts at `offset` of unit
    /// `file` is 2021 or later: a type that macro parameter `$x` of kind
    /// `path` or `ident` starts begins at the `$x`, so it is the macro's
    /// (`Option<&$x>` of a 2018 crate's `assert_obj_safe!` may name a bare
    /// trait object in any crate); a `ty` or `tt` keeps its tokens'.
    pub fn type_edition_2021(&self, k: &Crate, file: u32, offset: u32) -> bool {
        let (mut unit, mut at) = (file, offset);
        loop {
            let info = &self.files[unit as usize];
            if let Ok(found) = info.type_editions.binary_search_by_key(&at, |e| e.0) {
                return info.type_editions[found].1;
            }
            match find_origin(info, at) {
                Some(origin) if at >= info.src_len && origin.context == INHERIT => {
                    let within = (at - origin.lo).min(origin.src_hi - origin.src_lo);
                    (unit, at) = (origin.file, origin.src_lo + within);
                }
                _ => return self.edition_at(k, file, offset).at_least_2021(),
            }
        }
    }

    /// Reads what [`State::type_edition_2021`] needs of the metavariables of
    /// every unit, which end with expansion.
    pub(super) fn settle_type_editions(&mut self, k: &Crate) {
        let own = k.edition_of(0).at_least_2021();
        let mut crates = 0..k.imported.graph.crates.len() as u32;
        let mixed = !own || crates.any(|c| !k.imported.artifact(c).edition.at_least_2021());
        for file in 0..self.files.len() {
            let vars = std::mem::take(&mut self.files[file].metavars);
            if !mixed {
                continue;
            }
            let info = &self.files[file];
            let mut found = Vec::new();
            // Where those so far are from: most copy an earlier one.
            let mut sources: Vec<Option<Source>> = Vec::with_capacity(vars.len());
            for (i, var) in vars.iter().enumerate() {
                sources.push(None);
                let at = info.opaques.partition_point(|r| r.lo < var.lo);
                let kind = info.opaques.get(at).filter(|r| r.lo == var.lo);
                if var.fragment && !kind.is_some_and(|r| r.fragment == Fragment::Path) {
                    continue;
                }
                let unit = file as u32;
                let mut at = (unit, var.lo);
                let own = loop {
                    match self.edition_step(unit, at) {
                        Ok(source) => break source,
                        Err(copied) => at = copied,
                    }
                    if at.0 == unit
                        && let Ok(known) = vars[..i].binary_search_by_key(&at.1, |v| v.lo)
                        && let Some(source) = sources[known]
                    {
                        break source;
                    }
                };
                sources[i] = Some(own);
                let source = self.context_edition(var.unit, var.context);
                let edition = self.edition_of_source(k, source).at_least_2021();
                if edition != self.edition_of_source(k, own).at_least_2021() {
                    found.push((var.lo, edition));
                }
            }
            self.files[file].type_editions = found;
        }
    }

    fn unit_edition(&self, k: &Crate, unit: u32) -> Edition {
        match self.imported_unit(unit) {
            Some(krate) => k.imported.artifact(krate).edition,
            None => k.edition_of(unit),
        }
    }

    fn edition_of_source(&self, k: &Crate, source: Source) -> Edition {
        match source {
            Source::Unit(unit) => self.unit_edition(k, unit),
            Source::Macro(edition) => edition,
        }
    }

    /// Appends the non-`Edition::LIBRARY` edition runs of `range` in `file`,
    /// shifted to start at `dest_lo`, directly from `FileInfo::made` and
    /// `FileInfo::origins` without re-lexing the range.
    pub(super) fn edition_runs(
        &self,
        k: &Crate,
        file: u32,
        range: std::ops::Range<u32>,
        dest_lo: u32,
        out: &mut Vec<(u32, u32, Edition)>,
    ) {
        self.edition_runs_inner(k, file, file, range, dest_lo, 0, out);
    }

    #[allow(clippy::too_many_arguments)]
    fn edition_runs_inner(
        &self,
        k: &Crate,
        root_unit: u32,
        file: u32,
        range: std::ops::Range<u32>,
        mut dest_lo: u32,
        depth: u8,
        out: &mut Vec<(u32, u32, Edition)>,
    ) {
        let (mut cur_lo, cur_hi) = (range.start, range.end);
        if cur_lo >= cur_hi {
            return;
        }
        let info = &self.files[file as usize];
        let root_ed = self.unit_edition(k, root_unit);
        if cur_lo < info.src_len {
            let end = cur_hi.min(info.src_len);
            if root_ed != Edition::LIBRARY {
                push_edition_run(out, dest_lo, dest_lo + (end - cur_lo), root_ed);
            }
            dest_lo += end - cur_lo;
            cur_lo = end;
            if cur_lo >= cur_hi {
                return;
            }
        }
        if depth >= 64 {
            let ed = self.edition_of_source(k, self.edition_source(root_unit, cur_lo));
            if ed != Edition::LIBRARY {
                push_edition_run(out, dest_lo, dest_lo + (cur_hi - cur_lo), ed);
            }
            return;
        }
        let mut m_idx = info.made.partition_point(|e| e.0.end <= cur_lo);
        let mut o_idx = info.origins.partition_point(|o| o.hi <= cur_lo);
        let mut pos = cur_lo;
        while pos < cur_hi {
            while info.made.get(m_idx).is_some_and(|e| e.0.end <= pos) {
                m_idx += 1;
            }
            if let Some((m_range, m_ed)) = info.made.get(m_idx)
                && m_range.start <= pos
            {
                let end = m_range.end.min(cur_hi);
                if *m_ed != Edition::LIBRARY {
                    let lo = dest_lo + (pos - cur_lo);
                    push_edition_run(out, lo, lo + (end - pos), *m_ed);
                }
                pos = end;
                continue;
            }
            let limit = info
                .made
                .get(m_idx)
                .map_or(cur_hi, |e| e.0.start)
                .min(cur_hi);
            while info.origins.get(o_idx).is_some_and(|o| o.hi <= pos) {
                o_idx += 1;
            }
            match info.origins.get(o_idx) {
                Some(origin) if origin.lo <= pos => {
                    let end = origin.hi.min(limit);
                    let seg_dest = dest_lo + (pos - cur_lo);
                    if origin.context != INHERIT {
                        let ed = self
                            .edition_of_source(k, self.context_edition(root_unit, origin.context));
                        if ed != Edition::LIBRARY {
                            push_edition_run(out, seg_dest, seg_dest + (end - pos), ed);
                        }
                    } else {
                        let src_len = origin.src_hi.saturating_sub(origin.src_lo);
                        let src_lo = origin.src_lo + (pos - origin.lo).min(src_len);
                        let src_hi = origin.src_lo + (end - origin.lo).min(src_len);
                        if src_hi > src_lo && (src_hi - src_lo) == (end - pos) {
                            self.edition_runs_inner(
                                k,
                                root_unit,
                                origin.file,
                                src_lo..src_hi,
                                seg_dest,
                                depth + 1,
                                out,
                            );
                        } else {
                            let ed = self.edition_at(k, origin.file, src_lo);
                            if ed != Edition::LIBRARY {
                                push_edition_run(out, seg_dest, seg_dest + (end - pos), ed);
                            }
                        }
                    }
                    pos = end;
                }
                next => {
                    let end = next.map_or(limit, |o| o.lo).min(limit);
                    if root_ed != Edition::LIBRARY && end > pos {
                        let seg_dest = dest_lo + (pos - cur_lo);
                        push_edition_run(out, seg_dest, seg_dest + (end - pos), root_ed);
                    }
                    pos = end;
                }
            }
        }
    }

    /// Whether a macro of another crate than the unit's own, a builtin or
    /// procedural one included, wrote the syntax at `offset` of unit
    /// `file` (rustc's `in_external_macro`).
    pub fn in_foreign_macro(&self, k: &Crate, (file, offset): (u32, u32)) -> bool {
        match self.edition_source(file, offset) {
            Source::Macro(_) => true,
            Source::Unit(unit) => {
                self.imported_unit(unit).is_some()
                    || k.crate_of_file(unit) != k.crate_of_file(file)
                    || self.in_procedural_context(file, offset)
            }
        }
    }

    /// Whether the syntax at `offset` of unit `file` resolves as a
    /// procedural macro's own does.
    fn in_procedural_context(&self, file: u32, offset: u32) -> bool {
        let context = super::syntax_context(&self.files, file, offset);
        let inv = (context.checked_sub(1)).and_then(|at| self.invocations.get(at as usize));
        inv.is_some_and(|inv| {
            let mac = &self.macros[inv.mac as usize];
            matches!(mac.kind, MacroKind::Procedural { .. })
        })
    }

    /// Whether expansion `id`, in place of an expression, may end with the
    /// `;` at `(file, semi_lo)`. One of another crate's `macro_rules!` may,
    /// with a lint of its own, and one of a procedural macro not. For the
    /// crate's own it is `semicolon_in_expressions_from_macros`, an error
    /// by default, whose level under `--cap-lints`, the command line and
    /// the lint attributes around `link` decides.
    pub(super) fn allows_trailing_semi(
        &mut self,
        k: &Crate,
        (file, semi_lo): (u32, u32),
        id: u32,
        link: u32,
    ) -> bool {
        let mac = self.invocations[id as usize].mac;
        match self.macros[mac as usize].kind {
            MacroKind::Rules { file: unit, .. }
                if self.imported_unit(unit).is_some()
                    || k.crate_of_file(unit) != k.crate_of_file(file) =>
            {
                let lint = Lint::SemicolonInExpressionsFromNonLocalMacros;
                self.hold_lint(link, lint, (file, semi_lo), TRAILING_SEMI.into());
                return true;
            }
            MacroKind::Procedural { .. } => return false,
            MacroKind::Rules { .. } => {}
            MacroKind::Builtin(_) | MacroKind::Attr(_) => {
                if self.in_foreign_macro(k, (file, semi_lo)) {
                    return true;
                }
            }
        }
        let krate = k.crate_of_file(file);
        let cap = match &self.config.session {
            Some(session) if session.krate == krate => session.lints.cap,
            _ if self.config.cap_lints => Level::Allow,
            _ => Level::Forbid,
        };
        if cap < Level::Deny {
            return true;
        }
        let mut level = Level::Deny;
        let mut warnings = Level::Warn;
        let mut group_forbid = false;
        let mut forced = false;
        let mut apply = |next: Level, is_forced: bool, name: &str| {
            let group = match name {
                "semicolon_in_expressions_from_macros" => false,
                "future_incompatible" => true,
                "warnings" => {
                    warnings = next;
                    return;
                }
                _ => return,
            };
            let forbidden = level == Level::Forbid && cap == Level::Forbid && !group_forbid;
            if forbidden && next != Level::Forbid {
                return;
            }
            level = next;
            group_forbid = group && next == Level::Forbid;
            if is_forced {
                forced = true;
            }
        };
        if let Some(session) = &self.config.session
            && session.krate == krate
        {
            for &(spec_level, spec_forced, ref raw_name) in &session.lints.specs {
                let name = raw_name.replace('-', "_");
                apply(spec_level, spec_forced, &name);
            }
        }
        for at in self.lint_links(link).iter().rev() {
            let source = &k.files[at.file as usize];
            let Ok(effects) = self.effective_attrs(&source.ast, &source.text, at.file, at.node)
            else {
                continue;
            };
            let forest = source.ast.attr_forest();
            for effect in effects.iter() {
                let AttrKind::Normal(item) = effect.attr.kind else {
                    continue;
                };
                let Some(attr_name) = item.path.word(forest, &source.text) else {
                    continue;
                };
                let Some(attr_level) = Level::from_attr(attr_name) else {
                    continue;
                };
                let AttrInput::Group(group) = item.input else {
                    continue;
                };
                if forest.node(group).group() != Some(Delim::Paren) {
                    continue;
                }
                let range = forest.children(group);
                let mut cur = range.start;
                while cur < range.end {
                    let start = cur;
                    while cur < range.end && !forest.node(cur).is_punct(Punct::Comma) {
                        cur = forest.node(cur).after;
                    }
                    if cur == start + 1
                        && let Some((lint_name, _)) = ident_name(&source.text, forest.node(start))
                    {
                        apply(attr_level, false, lint_name);
                    }
                    if cur < range.end {
                        cur = forest.node(cur).after;
                    }
                }
            }
        }
        let capped = level.min(cap);
        let effective = match capped {
            Level::Warn if forced => Level::Warn,
            Level::Warn => warnings.min(cap),
            other => other,
        };
        effective < Level::Deny
    }
}

impl Session<'_> {
    /// Name `name`, written at `offset` of unit `file`, as a path in a
    /// string shows it: one that is a keyword in the edition there with its
    /// `r#` (rustc's `Ident::guess_print_mode`).
    pub(super) fn shown_name(&self, name: &str, (file, offset): (u32, u32)) -> String {
        let name = name.strip_prefix("r#").unwrap_or(name);
        let state = self.c.pa8.as_deref().expect("expansion state");
        let raw = keyword(name.as_bytes()).is_some_and(|kw| {
            kw.can_be_raw() && kw.reserved_in(state.edition_at(&self.c.krate, file, offset))
        });
        format!("{}{name}", if raw { "r#" } else { "" })
    }

    /// The root of module `module`'s crate, and the names from there to the
    /// module, outermost first ([`Self::shown_name`]).
    pub(super) fn module_names(&self, module: u32) -> (u32, Vec<String>) {
        let k = &self.c.krate;
        let mut names = Vec::new();
        let mut at = module;
        loop {
            let m = &k.modules[at as usize];
            if m.parent == NONE {
                break;
            }
            let d = &k.defs[m.def as usize];
            let ast = &k.files[d.file as usize].ast;
            let place = ast.node(NodeId::from_index(d.node)).span.lo;
            names.push(self.shown_name(k.name(m.name), (d.file, place)));
            at = m.parent;
        }
        names.reverse();
        (at, names)
    }
}

impl FileInfo {
    /// The edition of the procedural macro that made the image token at
    /// `offset`, if one did.
    pub(super) fn made_edition(&self, offset: u32) -> Option<Edition> {
        let at = self.made.partition_point(|e| e.0.end <= offset);
        let (range, edition) = self.made.get(at)?;
        range.contains(&offset).then_some(*edition)
    }

    /// Notes that a procedural macro of `edition` made the image tokens
    /// `tokens`, spelled last.
    pub(super) fn note_made(&mut self, tokens: Vec<(u32, u32)>, edition: Edition) {
        for (lo, hi) in tokens {
            self.note_made_range(lo, hi, edition);
        }
    }

    /// Notes that the image range `lo..hi`, spelled last, has `edition`.
    pub(super) fn note_made_range(&mut self, lo: u32, hi: u32, edition: Edition) {
        if lo >= hi {
            return;
        }
        match self.made.last_mut() {
            // Merge touching or single-space-separated ranges of the same edition.
            Some((range, e)) if (lo == range.end || lo == range.end + 1) && *e == edition => {
                range.end = hi;
            }
            _ => self.made.push((lo..hi, edition)),
        }
    }
}

/// Appends `(lo, hi, edition)` to `out`, coalescing touching or
/// single-space-separated runs of the same edition.
fn push_edition_run(out: &mut Vec<(u32, u32, Edition)>, lo: u32, hi: u32, edition: Edition) {
    if lo >= hi {
        return;
    }
    match out.last_mut() {
        Some((_, end, e)) if (lo == *end || lo == *end + 1) && *e == edition => {
            *end = hi;
        }
        _ => out.push((lo, hi, edition)),
    }
}
