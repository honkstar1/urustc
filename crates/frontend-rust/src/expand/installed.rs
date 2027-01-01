//! The output of an expansion in the place of its call: parsed, joined to
//! the tree with the modules it declares, and collected.

use super::*;

impl Session<'_> {
    /// Parses the listed tokens of expansion `id` as `grammar`, installs
    /// the output in the invocation's slot and collects it.
    pub(super) fn install(
        &mut self,
        p: &Pending,
        id: u32,
        grammar: Grammar,
    ) -> Result<(), ExpandError> {
        let file = p.ctx.file;
        let toks = std::mem::take(&mut self.toks);
        let refs = std::mem::take(&mut self.opaque_refs);
        let (k, state) = self.parts();
        let edition = k.edition_of(file);
        let grammar = match (grammar, toks.last()) {
            (Grammar::Expr, Some(last))
                if last.is(crate::lexer::Punct::Semi)
                    && state.allows_trailing_semi(k, (file, last.span.lo), id, p.ctx.lint) =>
            {
                Grammar::ExprAllowSemi
            }
            _ => grammar,
        };
        let source = &mut k.files[file as usize];
        let lo = toks
            .first()
            .map_or(source.text.len() as u32, |tok| tok.span.lo);
        let image_lo = if toks.is_empty() {
            source.text.len() as u32
        } else {
            lo
        };
        let eof = source.text.len() as u32;
        let owners_from = source.ast.owner_count();
        let first_node = source.ast.nodes().len() as u32;
        let slot_lo = source.ast.node(p.node).span.lo;
        let opaques = Opaques {
            source: Some(state.engine.macros.fragments.source()),
            refs: &refs,
            meta_toks: &state.engine.macros.meta_toks,
            whole_statements: state.engine.macros.fragments.whole_statements,
            platform: state.config.platform,
        };
        let parsed = parse_generated(
            &source.text,
            &toks,
            image_lo,
            eof,
            &mut source.ast,
            grammar,
            Some(&opaques),
            edition,
            state.config.skip_docs,
        );
        let configured = parsed.map_err(SourceError::from).and_then(|root| {
            let allowance = |offset, feature: &str| state.allows_cfg(file, offset, feature);
            let ext = state.cfg_ext(file, slot_lo, &allowance);
            config::configure_more(
                &mut source.ast,
                &source.text,
                &state.config,
                &mut source.configured,
                owners_from,
                Some(ext),
            )
            .map(|()| root)
        });
        self.toks = toks;
        self.opaque_refs = refs;
        let root = match configured {
            Ok(root) => root,
            Err(mut error) => {
                // What the output lacks, no token of it being there, is the
                // invocation's.
                let after = self.toks.partition_point(|tok| tok.span.lo <= error.offset);
                let ended = after == 0 || self.toks[after - 1].span.hi <= error.offset;
                if error.offset == eof || error.offset >= image_lo && ended {
                    error.offset = slot_lo;
                }
                return Err(self.config_error(id, file, error));
            }
        };
        let generated = Span {
            lo: if self.toks.is_empty() { eof } else { image_lo },
            hi: eof,
        };
        self.place(p, id, root, generated, first_node, None)
    }

    /// Puts the installed output `root` of expansion `id` in the
    /// invocation's slot, retires the invocation path and the appended
    /// root, and collects the output.
    pub(super) fn place(
        &mut self,
        p: &Pending,
        id: u32,
        root: NodeId,
        generated: Span,
        first_node: u32,
        include: Option<std::path::PathBuf>,
    ) -> Result<(), ExpandError> {
        let file = p.ctx.file;
        self.pattern_literal(p, id, root)?;
        let (k, state) = self.parts();
        let source = &mut k.files[file as usize];
        let slot = *source.ast.node(p.node);
        if let Kind::Macro { path, .. } = slot.kind {
            let first = subtree_first(&source.ast, path);
            state.files[file as usize]
                .retired
                .push(first..path.index() + 1);
        }
        let root_node = *source.ast.node(root);
        source.ast.set_node(p.node, root_node);
        state.files[file as usize].open_output |= source.ast.ends_open(root_node.kind);
        state.files[file as usize]
            .retired
            .push(root.index()..root.index() + 1);
        state.invocations[id as usize].generated = generated;
        self.load_modules(p, first_node, include)?;
        self.collect_output(p, id + 1)
    }

    /// Plans the modules an installed output declares and loads their
    /// files, before collection reaches them. Included sources declare
    /// theirs beside the included file (`include`, its directory).
    pub(super) fn load_modules(
        &mut self,
        p: &Pending,
        first_node: u32,
        include: Option<std::path::PathBuf>,
    ) -> Result<(), ExpandError> {
        let file = p.ctx.file;
        let ast = &self.c.krate.files[file as usize].ast;
        let declares = ast.nodes()[first_node as usize..].iter().any(|node| {
            matches!(node.kind, Kind::Item(item)
                if matches!(ast.item(item).kind, ItemKind::Module { .. }))
        });
        if !declares {
            return Ok(());
        }
        let dir = match include {
            Some(dir) => names::load::ModDir {
                dir,
                relative: None,
            },
            None => self.call_dir(p),
        };
        let at = names::load::GeneratedAt {
            module: p.ctx.module,
            file,
            unit: p.ctx.unit,
            dir,
            in_block: !matches!(p.pos, InvPos::Items(_)),
        };
        let files_before = self.c.krate.files.len();
        let state = self.c.pa8.take().expect("expansion state");
        // Expansion checked the gates of the generated attributes.
        let allowance = |_, _: &str| true;
        let ext = state.cfg_ext(file, 0, &allowance);
        let loaded = self.c.load_generated(
            &mut *self.provider,
            &state.config,
            at,
            p.node,
            ext,
            self.threads,
        );
        self.c.pa8 = Some(state);
        for id in files_before..self.c.krate.files.len() {
            let path = self
                .c
                .resume
                .paths
                .get(id)
                .map_or_else(String::new, |path| normalize_requested(path));
            let src_len = self.c.krate.files[id].text.len() as u32;
            self.state().files.push(FileInfo {
                src_len,
                path,
                ..FileInfo::default()
            });
        }
        loaded.map_err(|error| {
            let (k, state) = self.parts();
            if error.file as usize >= state.files.len() {
                // The module file failed before it entered the registry.
                let lo = k.files[file as usize].ast.node(p.node).span.lo;
                let mut notes = Vec::new();
                state.frames(k, cause_context(&state.files, file, lo), &mut notes);
                return ExpandError {
                    file: error.file,
                    offset: error.offset,
                    message: error.message,
                    notes,
                };
            }
            error_with_token(k, state, error)
        })
    }

    /// Installs a copy of the cached included source `template` in the
    /// slot of expansion `id`: its spelling is appended verbatim to the
    /// receiving image, with one origin back to the template unit.
    pub(super) fn install_include(
        &mut self,
        p: &Pending,
        id: u32,
        template: u32,
        path: String,
    ) -> Result<(), ExpandError> {
        let file = p.ctx.file;
        let (k, state) = self.parts();
        debug_assert_ne!(file, template, "a template unit receives no expansion");
        let (receiving, cached) = if file < template {
            let (a, b) = k.files.split_at_mut(template as usize);
            (&mut a[file as usize], &b[0])
        } else {
            let (a, b) = k.files.split_at_mut(file as usize);
            (&mut b[0], &a[template as usize])
        };
        receiving.text.push('\n');
        let lo = receiving.text.len() as u32;
        receiving.text.push_str(&cached.text);
        let eof = receiving.text.len() as u32;
        let owners_from = receiving.ast.owner_count();
        let first_node = receiving.ast.nodes().len() as u32;
        let slot_lo = receiving.ast.node(p.node).span.lo;
        let root = crate::syntax::generated::install_template(
            &cached.ast,
            &mut receiving.ast,
            i64::from(lo),
            eof,
        );
        let info = &mut state.files[file as usize];
        info.origins.push(OriginRec {
            lo,
            hi: eof,
            file: template,
            src_lo: 0,
            src_hi: cached.text.len() as u32,
            context: INHERIT,
        });
        let dir = included::directory_of(&path);
        info.includes.push(IncludeRange {
            lo,
            hi: eof,
            cause: id + 1,
            path,
        });
        if let Some(at) = state.files[template as usize].rest {
            let lint = crate::lints::Lint::IncompleteInclude;
            state.hold_lint(
                p.ctx.lint,
                lint,
                (file, lo + at),
                builtins::INCOMPLETE.into(),
            );
        }
        let allowance = |offset, feature: &str| state.allows_cfg(file, offset, feature);
        let ext = state.cfg_ext(file, slot_lo, &allowance);
        let configured = config::configure_more(
            &mut receiving.ast,
            &receiving.text,
            &state.config,
            &mut receiving.configured,
            owners_from,
            Some(ext),
        );
        if let Err(error) = configured {
            return Err(self.config_error(id, file, error));
        }
        self.place(p, id, root, Span { lo, hi: eof }, first_node, Some(dir))
    }

    /// Collects an installed output in the invocation's scope and queues
    /// the invocations it holds.
    pub(super) fn collect_output(&mut self, p: &Pending, context: u32) -> Result<(), ExpandError> {
        let state = self.state();
        state.depth = p.depth + 1;
        state.parent_override = NONE;
        state.waiter = p.waiter;
        state.intro = context;
        let (k, state) = self.parts();
        state.output_starts(k, p);
        let after = self
            .c
            .collect_fragment(p.ctx, p.node, p.textual)
            .map_err(|error| self.name_error(error));
        let after = after?;
        let (k, state) = self.parts();
        state.output_ends(k);
        if p.text_node != NONE {
            if let TextNode::Inv { output, .. } = &mut state.textual[p.text_node as usize] {
                *output = after;
            }
            state.unexpanded[p.ctx.module as usize] -= 1;
        }
        self.take_found()?;
        let state = self.state();
        state.waiter = NONE;
        self.finished(p.waiter)
    }
}
