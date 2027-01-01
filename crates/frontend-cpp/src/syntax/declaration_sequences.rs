//! Replay runs of complete, lookup-independent file-scope declarations.
//! One successful parse supplies the shapes. A token ordinal only selects a
//! candidate. Check through its semicolon before consuming anything. All
//! identifiers, positions, scopes, pragmas and arena links belong to the reader.
use super::ast_h::*;
use super::declaration_match::{Token, matches_declaration};
use super::name_scopes_h::{NameBinding, NameCategory, ScopeKind};
use super::parse_token_stream_h::ParseTokenKind;
use super::parser_h::DeclContext;
use super::parser_specifiers::{is_simple_type_keyword, keyword_draft};
use super::parser_stage::{Ps, Staged, StagedParser};
use super::parser_state_h::{ParserFailure, ParserThrown};
use super::parser_unit::UnitDeps;
use super::token_kind_h::TokenKind;
use crate::compat::node::OptRefSlot;
use crate::compat::node::{DraftVal, Node, RefNode};
use crate::compat::scratch_list_h::NodeFrame;
use std::sync::OnceLock;

const WIDTH: usize = 24;
const LIMIT: usize = 4096;
// Stop looking for the first pair in an unproductive translation unit.
// A later client starts its own search until one publishes a nonempty run.
pub(super) const PROBE_LIMIT: usize = 128;

#[derive(Default)]
pub(crate) struct Cache(OnceLock<Vec<Plan>>);

struct Plan {
    start: u64,
    tokens: [TokenKind; WIDTH],
    len: u8,
    name_at: u8,
    name: [u8; 32],
    name_len: u8,
    // Offsets of the comma or right parenthesis after each argument.
    ends: [u8; 4],
    count: u8,
}

impl Plan {
    fn push(&mut self, kind: TokenKind) -> Option<()> {
        *self.tokens.get_mut(self.len as usize)? = kind;
        self.len += 1;
        Some(())
    }

    fn specifiers(&mut self, specs: &[DeclSpecifier]) -> Option<()> {
        let mut fundamental = false;
        for spec in specs {
            let k = spec.keyword;
            if spec.kind != DeclSpecKind::Keyword || spec.quiet_c_extensions {
                return None;
            }
            if is_simple_type_keyword(k) && k != TokenKind::KW_AUTO {
                fundamental = true;
            } else if !matches!(
                k,
                TokenKind::KW_TYPEDEF
                    | TokenKind::KW_STATIC
                    | TokenKind::KW_EXTERN
                    | TokenKind::KW_INLINE
                    | TokenKind::KW_CONST
                    | TokenKind::KW_VOLATILE
            ) {
                return None;
            }
            self.push(k)?;
        }
        fundamental.then_some(())
    }

    fn capture(decl: Node<'_, Decl>, start: u64, end: u64) -> Option<Self> {
        if decl.get().kind != DeclKind::Simple || end - start > WIDTH as u64 {
            return None;
        }
        let decl = decl.cast::<SimpleDecl>().get();
        let [init] = decl.declarators.as_slice() else {
            return None;
        };
        let d = init.declarator.get()?;
        let name = d.name.get()?;
        if decl.decomposition
            || decl.attributes.get().is_some()
            || init.initializer.get().is_some()
            || d.attributes.get().is_some()
            || !d.pointers.empty()
            || d.nested.get().is_some()
            || name.qualified()
            || name.get().last_component().kind != NameComponentKind::Identifier
            || name.get().last_component().has_arguments
        {
            return None;
        }
        let id = name.get().last_component().identifier()?.spelling_bytes();
        if id.starts_with(b"__") {
            return None;
        }
        let mut plan = Self {
            start,
            tokens: [TokenKind(0); WIDTH],
            len: 0,
            name_at: 0,
            name: [0; 32],
            name_len: id.len() as u8,
            ends: [0; 4],
            count: 0,
        };
        plan.name.get_mut(..id.len())?.copy_from_slice(id);
        plan.specifiers(decl.specifiers.as_slice())?;
        plan.name_at = plan.len;
        plan.push(TokenKind(0))?;
        if !d.suffixes.empty() {
            let [suffix] = d.suffixes.as_slice() else {
                return None;
            };
            let clause = suffix.parameters.get()?;
            if suffix.kind != DeclaratorSuffixKind::Function
                || !suffix.qualifiers.empty()
                || clause.ellipsis
                || clause.has_defaults
                || clause.explicit_object
            {
                return None;
            }
            plan.push(TokenKind::OP_LPAREN)?;
            for arg in clause.parameters.iter() {
                let p = arg.get()?;
                if plan.count != 0 {
                    plan.push(TokenKind::OP_COMMA)?;
                }
                plan.specifiers(p.specifiers.as_slice())?;
                if let Some(param) = p.declarator.get() {
                    let [ptr] = param.pointers.as_slice() else {
                        return None;
                    };
                    // The ordinary parameter grammar accepts this without
                    // a name. It leaves the abstract-declarator flag clear.
                    if param.r#abstract
                        || param.name.get().is_some()
                        || param.nested.get().is_some()
                        || !param.suffixes.empty()
                        || param.attributes.get().is_some()
                        || ptr.kind != TokenKind::OP_STAR
                        || !ptr.cv.empty()
                    {
                        return None;
                    }
                    plan.push(TokenKind::OP_STAR)?;
                }
                *plan.ends.get_mut(plan.count as usize)? = plan.len;
                plan.count += 1;
            }
            plan.push(TokenKind::OP_RPAREN)?;
        }
        plan.push(TokenKind::OP_SEMICOLON)?;
        (end - start == u64::from(plan.len)).then_some(plan)
    }

    fn end(&self) -> u64 {
        self.start + u64::from(self.len)
    }
}

#[derive(Default)]
struct Recorder {
    pending: Option<Plan>,
    plans: Vec<Plan>,
}

impl Recorder {
    fn record(&mut self, decl: Node<'_, Decl>, start: u64, end: u64) {
        if self.plans.len() >= LIMIT {
            return;
        }
        let Some(plan) = Plan::capture(decl, start, end) else {
            return;
        };
        if !self.plans.last().is_some_and(|p| p.end() == start) {
            let Some(first) = self.pending.take().filter(|p| p.end() == start) else {
                self.pending = Some(plan);
                return;
            };
            if self.plans.len() + 2 > LIMIT || self.plans.try_reserve(2).is_err() {
                return;
            }
            self.plans.push(first);
        }
        if self.plans.try_reserve(1).is_ok() {
            self.plans.push(plan);
        }
    }
}

#[cfg(test)]
thread_local! {
    pub(super) static HITS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

impl<'a, E: ParserThrown, G: UnitDeps<'a, E>> Staged<'a, E, G> {
    pub(super) fn parse_reusable<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        list: &mut NodeFrame<'_, 's, Decl>,
        cache: &Cache,
    ) -> Result<bool, ParserFailure<E>> {
        let mut rows = cache.0.get().map(Vec::as_slice);
        let mut recorder = Recorder::default();
        let mut probes = 0;
        loop {
            this.st().failed_template_lists_.clear();
            this.st().angle_fences_.clear();
            if this.st().tok(0)?.is_end() {
                if !recorder.plans.is_empty() {
                    let _ = cache.0.set(recorder.plans);
                }
                return Ok(true);
            }
            let start = this.st().tokens().absolute_position();
            if let Some(plans) = rows.as_mut() {
                while plans.first().is_some_and(|p| p.start < start) {
                    *plans = &plans[1..];
                }
                if let Some(plan) = plans.first().filter(|p| p.start == start)
                    && let Some(decl) = Self::replay_declaration(this.rb(), plan)?
                {
                    list.push(Some(decl))?;
                    continue;
                }
            }
            if this.st().gnu_names_.microsoft()
                && let Some(exists) = Self::at_name_condition(this.rb())?
            {
                if !Self::parse_name_condition(this.rb(), list, exists, DeclContext::Namespace)? {
                    return Ok(false);
                }
                continue;
            }
            let Some(decl) = G::parse_declaration(this.rb(), DeclContext::Namespace, None)? else {
                return Ok(false);
            };
            list.push(Some(decl))?;
            if rows.is_none() {
                recorder.record(decl, start, this.st().tokens().absolute_position());
                probes += 1;
                if probes == PROBE_LIMIT && recorder.plans.is_empty() {
                    return Self::parse_declaration_seq(this, list, false, DeclContext::Namespace);
                }
            }
        }
    }

    fn replay_declaration<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        plan: &Plan,
    ) -> Result<Option<Node<'s, Decl>>, ParserFailure<E>> {
        let mut loc = [0; WIDTH];
        let mut identifier = None;
        let name_at = plan.name_at as usize;
        let matched = matches_declaration(
            &plan.tokens[..plan.len as usize],
            name_at,
            &plan.name[..plan.name_len as usize],
            |i| -> Result<_, ParserFailure<E>> {
                let (t, id) = this.st().tokens().tok_ident(i as u32)?;
                loc[i] = t.location;
                Ok(match (t.kind, id) {
                    (ParseTokenKind::Simple, _) => Token::Simple(t.simple),
                    (ParseTokenKind::Identifier, Some(id)) => {
                        identifier = Some(id);
                        Token::Name(id.spelling_bytes())
                    }
                    _ => Token::Other,
                })
            },
        )?;
        if !matched {
            return Ok(None);
        }
        let Some(id) = identifier else {
            return Ok(None);
        };
        for _ in 0..name_at {
            this.st().next();
        }
        let first = this.st().tokens().unit_position() as u32;
        for _ in name_at..plan.len as usize - 1 {
            this.st().next();
        }
        let end = this.st().tokens().unit_position() as u32;
        this.st().next();
        let specs = Self::replay_specs(this.rb(), plan, &loc, 0, name_at)?;
        this.st().function_scope_.set(None);
        let mut d = Self::draft::<Declarator>(&this)?;
        d.set(|d| &d.location, loc[name_at]);
        let name = Self::make_simple_name(&this, Some(id), loc[name_at])?;
        d.set_ref(|d| &d.name, Some(name));
        if plan.tokens[name_at + 1] == TokenKind::OP_LPAREN {
            let clause = Self::replay_parameters(this.rb(), plan, &loc)?;
            let mut suffix = DraftVal::<DeclaratorSuffix>::zeroed();
            suffix.set(|s| &s.kind, DeclaratorSuffixKind::Function);
            suffix.set_ref(|s| &s.parameters, Some(clause));
            let suffixes = this.arena().copy_drafts([suffix])?;
            d.set_list(|d| &d.suffixes, suffixes);
        }
        let category = if plan.tokens[..name_at].contains(&TokenKind::KW_TYPEDEF) {
            NameCategory::Type
        } else {
            NameCategory::Value
        };
        let binding = NameBinding::with_category(category, false, None, false, false);
        let scope = this.st().declaration_scope();
        this.st().scopes().declare_ident(scope, id, binding)?;
        let mut init = DraftVal::<InitDeclarator>::zeroed();
        init.set_ref(|i| &i.declarator, Some(d.publish_ref()));
        init.set(|i| &i.first_token, first);
        init.set(|i| &i.end_token, end);
        let mut decl = Self::node::<SimpleDecl>(&this, DeclKind::Simple, loc[0])?;
        decl.set_list(|d| &d.specifiers, specs);
        decl.set_list(|d| &d.declarators, this.arena().copy_drafts([init])?);
        let visibility = this.st().tokens().visibility_at(plan.start);
        decl.set(|d| &d.base_.pragma_visibility, visibility);
        #[cfg(test)]
        HITS.set(HITS.get() + 1);
        Ok(Some(decl.publish().upcast()))
    }

    fn replay_specs<'s>(
        this: Ps<'_, 's, 'a, E>,
        plan: &Plan,
        loc: &[u32; WIDTH],
        from: usize,
        to: usize,
    ) -> Result<ArenaSlice<'s, DeclSpecifier>, ParserFailure<E>> {
        this.cells().specs_.with_records(|list| {
            for (&kind, &pos) in plan.tokens[from..to].iter().zip(&loc[from..to]) {
                list.push(keyword_draft(kind, pos))?;
            }
            Ok(list.take(&mut this.arena())?)
        })
    }

    fn replay_parameters<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        plan: &Plan,
        loc: &[u32; WIDTH],
    ) -> Result<RefNode<'s, ParameterClause>, ParserFailure<E>> {
        let open = plan.name_at as usize + 1;
        let mut clause = Self::draft::<ParameterClause>(&this)?;
        clause.set(|c| &c.location, loc[open]);
        let outer = this.st().scopes().current();
        let scope = this.st().scopes().push_unnamed(ScopeKind::Function)?;
        let params = this.cells().params_.with_refs(
            |params| -> Result<ArenaSlice<'s, OptRefSlot<ParameterDeclaration>>, ParserFailure<E>> {
                let mut from = open + 1;
                for &end in &plan.ends[..plan.count as usize] {
                    let to = end as usize;
                    let mut p = Self::draft::<ParameterDeclaration>(&this)?;
                    p.set(|p| &p.location, loc[from]);
                    let star = plan.tokens[to - 1] == TokenKind::OP_STAR;
                    let specs =
                        Self::replay_specs(this.rb(), plan, loc, from, to - usize::from(star))?;
                    p.set_list_cell(|p| &p.specifiers, specs);
                    if star {
                        let mut d = Self::draft::<Declarator>(&this)?;

                        d.set(|d| &d.location, loc[to - 1]);
                        let mut ptr = DraftVal::<PtrOperator>::zeroed();
                        ptr.set(|p| &p.kind, TokenKind::OP_STAR);
                        d.set_list(|d| &d.pointers, this.arena().copy_drafts([ptr])?);
                        p.set_ref_cell(|p| &p.declarator, Some(d.publish_ref()));
                    }
                    params.push(Some(p.publish_ref()))?;
                    from = to + 1;
                }
                Ok(params.take_opt_refs(&mut this.arena())?)
            },
        )?;
        this.st().scopes().set_current(outer);
        this.st().parameter_scope_.set(Some(scope));
        this.st().function_scope_.set(Some(scope));
        clause.set_opt_ref_list(|c| &c.parameters, params);
        Ok(clause.publish_ref())
    }
}
