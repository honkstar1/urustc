//! Caller locations: a procedure that tracks its caller
//! (`#[track_caller]`, [`crate::types::Typed::tracked`]) takes a hidden
//! last `ptr` parameter, the `&Location` of its caller. A call of one
//! passes the caller's own parameter when the caller tracks too, else
//! its call site's location: a read-only global of the `panic_location`
//! struct per call site (a generic body's instances share it), `{ path
//! pointer, path length, line, column }` over the NUL-terminated path
//! text (one text target per path, materialized with the pending ones).
//! `caller_location` is the body's own parameter, or its site's global
//! in an untracked body. The constant machine passes the same values
//! ([`super::machine`]): one object per site, apart from the runtime
//! globals, as the reference keeps them.
//!
//! A site is the call statement's node: an imported template's are
//! located by its provider ([`crate::bodies::Site`]), the crate's own by
//! the expansion state (the cause of a macro's syntax, a method call's
//! name, [`crate::expand::location`]).

use super::ahead::Want;
use super::data::{Permit, Target, Write};
use super::func::Frame;
use super::{LResult, Lower, UNSUPPORTED};
use crate::bodies::{Site, Told};
use crate::lowered::{Inst, Operand, SYM_VIRTUAL, Ty};
use crate::names::NONE;
use crate::types::traits::Lang;
use crate::types::ty::{self, TyKind};
use std::sync::Arc;

/// What locates the call sites of a crate's bodies.
pub struct Sites<'a> {
    /// The crate's own files.
    pub expansion: &'a crate::expand::State,
    /// Per imported template file (`IMPORTED_FILE + n`).
    pub imported: ImportedSites,
}

/// An imported template's graph crate, its sites by node and what a debugger
/// is told of it.
pub type ImportedSite = (u32, Vec<Site>, Option<Arc<Told>>);
pub type ImportedSites = Vec<ImportedSite>;

impl<'a> Sites<'a> {
    /// The sites of the crate's files and of imported `templates`, in
    /// their file order.
    pub fn new(
        expansion: &'a crate::expand::State,
        templates: &[std::sync::Arc<crate::bodies::Template>],
    ) -> Sites<'a> {
        let imported = templates
            .iter()
            .map(|t| (t.origin.0, t.sites.clone(), t.told.clone()))
            .collect();
        Sites {
            expansion,
            imported,
        }
    }
}

/// Settles what lowering asks of a typed crate's language items, `own`
/// ones or its graph's: caller tracking, with the attributed and inherited
/// tracked functions (`tracked` are the attributed) and the `Location`
/// type, the drop glue function and the runtime's panic functions.
pub fn settle_roles(
    k: &crate::names::Crate,
    typed: &mut crate::types::Typed,
    tracked: &crate::names::FxMap<u32, ()>,
    own: impl Fn(&str) -> Option<u32>,
) {
    let role =
        |name: &str| own(name).or_else(|| k.imported.source_role(crate::metadata::LANG_ROLE, name));
    typed.settle_tracked(k, tracked, role("panic_location"));
    typed.drop_glue = role("drop_glue").unwrap_or(NONE);
    typed.runtime_panics = super::RUNTIME_PANICS
        .iter()
        .map(|name| role(name).unwrap_or(NONE))
        .collect();
    // A client of hosted libraries calls their compiled panics, which it
    // names nowhere else.
    if k.hosted {
        for def in typed.runtime_panics.clone() {
            typed.demand_member(def);
        }
    }
}

/// A location's site outside the profile: no `Location` struct of the
/// expected shape, or no recorded position.
const NO_LOCATION: &str = UNSUPPORTED;
/// A reification of an imported tracked function.
const REIFY_IMPORTED: &str = "caller location requires its original source declaration";
/// A reification of the crate's own tracked function.
const REIFY_SOURCE: &str = "source tracked function reification requires its caller-location ABI";

/// The source core's check of checked body `at` of `b`: a reification
/// of one of the crate's tracked functions (a coercion or a cast of its
/// item to a function pointer) is rejected, as the reference's, after
/// the body's loan check and before the next body's: at the body's
/// root, or at the input for a body over type or const parameters. A
/// client's reification of an imported one is its lowering's
/// ([`Lower::reify_tracked`]). A whole graph (a source core with
/// guests) reifies through a shim instead ([`Lower::reified_shim`]).
pub fn reified_tracked(
    k: &crate::names::Crate,
    typed: &crate::types::Typed,
    b: &crate::bodies::Bodies,
    at: usize,
) -> crate::types::TResult<()> {
    use crate::bodies::Rvalue;
    if typed.callers.tracked.is_empty() || k.hosted {
        return Ok(());
    }
    let [_, values, ..] = b.ranges(at);
    let base = values.start;
    let reified = b.values[values].iter().any(|v| match v.rvalue {
        Rvalue::Reify(item) | Rvalue::Cast { value: item, .. } => matches!(
            typed.types.kind(b.values[base + item as usize].ty),
            TyKind::FnItem { def, .. } if typed.callers.tracked.contains_key(&def) && !k.imported.contains(def)
        ),
        _ => false,
    });
    if !reified {
        return Ok(());
    }
    let record = &b.bodies[at];
    if !typed.params_of(record.def).is_empty() {
        return Err(crate::types::TypeError::new(super::INPUT, 0, REIFY_SOURCE));
    }
    let (file, node) = record.source;
    let offset = k.files[file as usize]
        .ast
        .node(crate::syntax::NodeId::from_index(node))
        .span
        .lo;
    Err(crate::types::TypeError::new(file, offset, REIFY_SOURCE))
}

impl Lower<'_> {
    /// Whether procedure `sym` (a definition or an instance) tracks its
    /// caller.
    pub(super) fn tracks(&self, sym: u32) -> bool {
        if self.typed.callers.tracked.is_empty()
            || crate::lowered::is_closure(sym)
            || crate::lowered::is_intrinsic(sym)
        {
            return false;
        }
        if crate::lowered::is_virtual(sym) {
            return self.objects.tracked.contains_key(&(sym - SYM_VIRTUAL));
        }
        self.typed.callers.tracked.contains_key(&self.sym_def(sym))
    }

    /// The definition of procedure `sym`: a definition, an instance or a
    /// tracked trait method's object shim.
    fn sym_def(&self, sym: u32) -> u32 {
        if crate::lowered::is_virtual(sym) {
            return self.objects.tracked[&(sym - SYM_VIRTUAL)];
        }
        match crate::lowered::is_instance(sym) {
            true => self.mono.instances[(sym - crate::lowered::SYM_INST) as usize].def,
            false => sym,
        }
    }

    /// The vtable entry of slot callable `sym` whose trait method does not
    /// track its caller: its reification shim when the impl's does, as
    /// rustc's vtables have.
    pub(super) fn reified_slot(&mut self, sym: u32) -> u32 {
        if !self.tracks(sym) {
            return sym;
        }
        let item = self.mono.tracked_slots.get(&sym).copied();
        let shim = item.and_then(|item| self.reified_shim(sym, item));
        shim.unwrap_or(sym)
    }

    /// Rejects a reification of procedure `sym` in `frame`'s body when
    /// it tracks its caller: a function pointer passes no location. As
    /// the reference's, the error is the reifying body's.
    pub(super) fn reify_tracked(&self, frame: Frame, sym: u32) -> LResult<()> {
        if !self.tracks(sym) {
            return Ok(());
        }
        let message = match self.k.imported.contains(self.sym_def(sym)) {
            true => REIFY_IMPORTED,
            false => REIFY_SOURCE,
        };
        Err(self.error(frame, self.b.bodies[self.f.body].source.1, message))
    }

    /// The procedure a whole graph's function pointer to tracked
    /// procedure `target` (function item type `item`) names (std's
    /// `EMPTY_PANIC = begin_panic::<&str> as fn(..)`): its reification
    /// shim `rg.reified.N` (numbered in demand order, one per target),
    /// which passes the location of the target's definition, as rustc's
    /// `ReifyShim` and the reference's. `None` outside a whole graph or
    /// for an untracked target.
    pub(super) fn reified_shim(&mut self, target: u32, item: ty::TyId) -> Option<u32> {
        if !self.k.hosted || !self.tracks(target) || self.refuse() {
            return None;
        }
        if let Some(&sym) = self.objects.reified.get(&target) {
            return Some(sym);
        }
        let TyKind::FnItem { sig, .. } = self.typed.types.kind(item) else {
            return None;
        };
        let n = self.p.symbols.virtuals.len() as u32;
        let sym = crate::lowered::SYM_VIRTUAL + n;
        let number = self.objects.reified.len() as u32;
        self.p
            .symbols
            .virtuals
            .push((crate::lowered::REIFIED, number));
        // Every virtual shim has its signature and depth entries: later
        // object and callable shims are numbered by these (std's
        // `catch_unwind` after `fn() = tracked`, an upstream graph
        // audit probe `tracked-reify/s2c.rs`).
        self.objects.signatures.push((sig, NONE));
        self.objects.depths.push(NONE);
        self.objects.reified.insert(target, sym);
        self.objects.reified_of.insert(n, (target, sig));
        self.demand.queue.push_back(sym);
        Some(sym)
    }

    /// Lowers reification shim `n` ([`Lower::reified_shim`]): its
    /// signature's inputs (after an aggregate result's out pointer), then
    /// the definition's location, passed to the target.
    pub(super) fn reified_procedure(&mut self, n: u32) -> LResult<()> {
        let unsupported = || super::LowerError::new(0, 0, UNSUPPORTED);
        let (target, sig) = self.objects.reified_of[&n];
        let TyKind::Function { params, result, .. } = self.typed.types.kind(sig) else {
            return Err(unsupported());
        };
        let result_repr = self.repr(result).ok_or_else(unsupported)?;
        let mut kinds = Vec::new();
        for &p in self.typed.types.list(params) {
            kinds.push(self.repr(p).ok_or_else(unsupported)?.abi());
        }
        let def = self.sym_def(target);
        self.begin();
        let first = self.p.types.len() as u32;
        let out = result_repr.out_pointer();
        if out {
            self.push_result_place();
        }
        self.p.types.extend(kinds.into_iter().flatten());
        let count = self.p.types.len() as u32 - first;
        let location = self.definition_location(def)?;
        self.p.args.extend((0..count).map(Operand::Param));
        self.p.args.push(location);
        self.demand_proc(target);
        let call = self.call_site(Operand::Sym(target), count + 1, u32::MAX, false);
        let noreturn = result == ty::NEVER;
        let ret = match out {
            true => Ty::Void,
            false => result_repr.abi().unwrap_or(Ty::Void),
        };
        let dst = if ret == Ty::Void { 0 } else { self.temp() };
        self.emit(Inst::Call { dst, ret, call });
        self.terminate(match (noreturn, ret) {
            (true, _) => crate::lowered::Term::Unreachable,
            (false, Ty::Void) => crate::lowered::Term::ReturnVoid,
            (false, ty) => crate::lowered::Term::Return {
                ty,
                value: Operand::Temp(dst),
            },
        });
        self.finish(
            crate::lowered::SYM_VIRTUAL + n,
            first,
            count,
            ret,
            noreturn,
            false,
        );
        Ok(())
    }

    /// The definition whose location destructor method `def` takes when it
    /// tracks its caller: core's `drop_glue`, which rustc's drop shims are
    /// placed at; without one, the method's own.
    pub(super) fn glue_caller(&self, def: u32) -> u32 {
        match self.typed.drop_glue {
            NONE => self.sym_def(def),
            glue => glue,
        }
    }

    /// The address of definition `def`'s location global (its item's
    /// site), shared with calls located there.
    pub(super) fn definition_location(&mut self, def: u32) -> LResult<Operand> {
        let global = match self.ask(|| Want::DefinitionSite(def)) {
            Some(global) => global,
            None => self.definition_site(def)?,
        };
        let dst = self.temp();
        self.emit(Inst::DataAddr { dst, data: global });
        Ok(Operand::Temp(dst))
    }

    /// The location global of definition `def`.
    pub(super) fn definition_site(&mut self, def: u32) -> LResult<u32> {
        let key = self.definition_key(def);
        if let Some(&global) = self.data.site_globals.get(&key) {
            return Ok(global);
        }
        let writes = self
            .definition_value(key)
            .map_err(|m| super::LowerError::new(0, 0, m))?;
        let value = super::consteval::Value::new(writes);
        let global = self.shared_global(value, self.typed.callers.location);
        self.data.site_globals.insert(key, global);
        Ok(global)
    }

    /// The site that stands for definition `def`: an imported one's is its
    /// provider's, by its definition.
    fn definition_key(&self, def: u32) -> (u32, u32) {
        let d = &self.k.defs[def as usize];
        match self.k.imported.contains(def) {
            true => (NONE, def),
            false => (d.file, d.node),
        }
    }

    /// The `Location` value of the definition at site `key`
    /// ([`Self::definition_key`]).
    fn definition_value(&mut self, key: (u32, u32)) -> Result<Vec<Write>, &'static str> {
        let at = match key {
            (NONE, def) => self.k.imported.definition_site(def),
            (file, node) => self.locate(file, node, true),
        };
        self.located_value(at)
    }

    /// Whether function item type `item` is the `caller_location`
    /// intrinsic's.
    pub(super) fn is_caller_location(&self, item: ty::TyId) -> bool {
        matches!(self.typed.types.kind(item), TyKind::FnItem { def, .. } if self.k.name(self.k.defs[def as usize].name) == "caller_location")
    }

    /// Whether function body `at` tracks its caller.
    pub(super) fn body_tracks(&self, at: usize) -> bool {
        let record = &self.b.bodies[at];
        record.closure == NONE && self.typed.callers.tracked.contains_key(&record.def)
    }

    /// The member of a callable trait that the call at `node` of value
    /// `callee` runs, when it is through a callable bound: its body is
    /// generic over the callee. A tracked function called so reports
    /// that member's definition, as rustc's `FnPtrShim` does.
    pub(super) fn callable_member(&self, frame: Frame, callee: u32, node: u32) -> Option<u32> {
        use crate::bodies::Rvalue;
        if matches!(
            self.b.values[frame.values + callee as usize].rvalue,
            Rvalue::Function(_)
        ) {
            return None;
        }
        let types = &self.typed.types;
        // One that is still a reference is called by a callable trait.
        let ty = self.b.values[frame.values + callee as usize].ty;
        if let Some(lang) = self.borrowed_as(ty) {
            return self.callable_trait_member(lang);
        }
        let bound = if frame.file >= crate::bodies::IMPORTED_FILE {
            // Its provider places every other call that may track.
            let (_, sites, _) =
                (self.sites?).get((frame.file - crate::bodies::IMPORTED_FILE) as usize)?;
            sites.binary_search_by_key(&node, |s| s.node).is_err()
        } else {
            let copied = &self.mono.copied;
            let at = self.f.body as u32;
            let Ok(found) = copied.binary_search_by_key(&at, |c| c.0) else {
                return None;
            };
            let template = copied[found].1;
            let [_, values, ..] = self.b.ranges(template as usize);
            let mut ty = self.b.values[values.start + callee as usize].ty;
            while let TyKind::Reference { referent, .. } = types.kind(ty) {
                ty = referent;
            }
            !matches!(types.kind(ty), TyKind::FnItem { .. })
        };
        if !bound {
            return None;
        }
        self.callable_trait_member(Lang::FnOnce)
    }

    /// The callable trait by which the innermost reference of `ty` calls
    /// what it refers to: every reference around it forwards its calls
    /// to the next.
    pub(super) fn borrowed_as(&self, mut ty: ty::TyId) -> Option<Lang> {
        let mut lang = None;
        while let TyKind::Reference {
            referent, mutable, ..
        } = self.typed.types.kind(ty)
        {
            lang = Some(match mutable {
                true => Lang::FnMut,
                false => Lang::Fn,
            });
            ty = referent;
        }
        lang
    }

    /// Callable trait `lang`'s own method.
    pub(super) fn callable_trait_member(&self, lang: Lang) -> Option<u32> {
        let traits = &self.typed.traits;
        let &at = traits.of_def.get(&traits.lang_trait(lang)?)?;
        traits.decls[at as usize].members.first().copied()
    }

    /// The location a call at `node` of `frame`'s body passes: the
    /// body's own when it tracks, else its site's global.
    pub(super) fn location_operand(&mut self, frame: Frame, node: u32) -> LResult<Operand> {
        self.site_operand(frame, node, true)
    }

    /// The location a failed check of the expression at `node` reports:
    /// the expression's start (an index's bound names the whole `a[i]`,
    /// rustc's `Assert` span), the body's own when it tracks. A node is
    /// a check's or a call's site, never both, so they share the cache.
    pub(super) fn check_location(&mut self, frame: Frame, node: u32) -> LResult<Operand> {
        self.site_operand(frame, node, false)
    }

    fn site_operand(&mut self, frame: Frame, node: u32, call: bool) -> LResult<Operand> {
        if let Some(param) = self.f.location {
            return Ok(Operand::Param(param));
        }
        let key = (frame.file, node);
        let global = match self.ask(|| Want::Site(key, call)) {
            Some(global) => global,
            None => self
                .site_global(key, call)
                .map_err(|m| self.error(frame, node, m))?,
        };
        let dst = self.temp();
        self.emit(Inst::DataAddr { dst, data: global });
        Ok(Operand::Temp(dst))
    }

    /// The location global of the call, or else the check, at site `key`.
    pub(super) fn site_global(&mut self, key: (u32, u32), call: bool) -> Result<u32, &'static str> {
        if let Some(&global) = self.data.site_globals.get(&key) {
            return Ok(global);
        }
        let writes = self.location_value(key.0, key.1, call)?;
        let value = super::consteval::Value::new(writes);
        let global = self.shared_global(value, self.typed.callers.location);
        self.data.site_globals.insert(key, global);
        Ok(global)
    }

    /// The constant machine's location of the call at `node` of `file`:
    /// a pointer to its site's object, one per site.
    pub(super) fn location_pointer(
        &mut self,
        file: u32,
        node: u32,
    ) -> Result<Vec<Write>, &'static str> {
        self.object_pointer((file, node), |me| me.location_value(file, node, true))
    }

    /// [`Self::location_pointer`] for what destructor method `def` takes
    /// ([`Self::glue_caller`]).
    pub(super) fn glue_pointer(&mut self, def: u32) -> Result<Vec<Write>, &'static str> {
        let key = self.definition_key(self.glue_caller(def));
        self.object_pointer(key, |me| me.definition_value(key))
    }

    fn object_pointer(
        &mut self,
        key: (u32, u32),
        value: impl FnOnce(&mut Self) -> Result<Vec<Write>, &'static str>,
    ) -> Result<Vec<Write>, &'static str> {
        if self.refuse() {
            return Err(UNSUPPORTED);
        }
        let target = match self.data.site_objects.get(&key) {
            Some(&target) => target,
            None => {
                let value = value(self)?;
                let target = self.target(Target::Object(
                    super::consteval::Value::new(value),
                    self.typed.callers.location,
                ));
                self.data.site_objects.insert(key, target);
                target
            }
        };
        Ok(vec![
            Write::reloc(0, target, 0, self.platform).permitted(Permit::NONE),
        ])
    }

    /// The `Location` value of the call at `node` of `file`: its path
    /// text's address and length, line and column at the struct's
    /// field offsets.
    fn location_value(
        &mut self,
        file: u32,
        node: u32,
        call: bool,
    ) -> Result<Vec<Write>, &'static str> {
        let at = self.locate(file, node, call);
        self.located_value(at)
    }

    /// The `Location` value of path, line and column `at`.
    fn located_value(
        &mut self,
        at: Option<(String, u32, u32)>,
    ) -> Result<Vec<Write>, &'static str> {
        let t = self.typed.callers.location;
        let offsets = self.location_offsets(t).ok_or(NO_LOCATION)?;
        let word = self.word_size();
        let (path, line, column) = at.ok_or(NO_LOCATION)?;
        let mut text = path.into_bytes();
        let len = text.len() as u128;
        text.push(0);
        let target = self.target(Target::Text(text.into_boxed_slice()));
        let mut writes = vec![Write::reloc(offsets[0], target, 0, self.platform)];
        let scalar = |offset, bytes, bits| Write {
            offset,
            bytes,
            bits,
        };
        writes.extend(
            [
                scalar(offsets[0] + word, word as u8, len),
                scalar(offsets[1], 4, u128::from(line)),
                scalar(offsets[2], 4, u128::from(column)),
            ]
            .into_iter()
            .filter(|w| w.bits != 0),
        );
        Ok(writes)
    }

    /// The offsets of `Location` type `t`'s path, line and column
    /// fields, when its first three fields are a wide pointer and two
    /// `u32`s.
    fn location_offsets(&self, t: ty::TyId) -> Option<[u64; 3]> {
        if t == NONE {
            return None;
        }
        let TyKind::Adt { def, .. } = self.typed.types.kind(t) else {
            return None;
        };
        let adts = &self.typed.adts;
        let adt = adts.adts[*adts.of_def.get(&def)? as usize];
        let v = adts.variants[adt.first as usize];
        let field = |i: u32| adts.fields[(v.first + i) as usize].ty;
        if adt.count != 1
            || v.count < 3
            || field(1) != ty::U32
            || field(2) != ty::U32
            || self.typed.layouts.get(field(0)).size != self.wide_shape().0
        {
            return None;
        }
        Some([0, 1, 2].map(|i| self.typed.layouts.offset(t, i)))
    }

    /// The path, line and column of the call (else the check) at `node`
    /// of `file`.
    fn locate(&mut self, file: u32, node: u32, call: bool) -> Option<(String, u32, u32)> {
        if self.refuse() {
            return None;
        }
        if file >= crate::bodies::IMPORTED_FILE {
            let (krate, list, _) =
                (self.sites?).get((file - crate::bodies::IMPORTED_FILE) as usize)?;
            let site = list[list.binary_search_by_key(&node, |s| s.node).ok()?];
            let path = self
                .k
                .imported
                .artifact(*krate)
                .site_files()
                .get(site.file as usize)?;
            return Some((path.to_string(), site.line, site.column));
        }
        self.k.files.get(file as usize)?;
        let node = crate::syntax::NodeId::from_index(node);
        let (path, line, column) =
            self.expansion?
                .caller_location(self.k, (file, node), call, &mut self.lines);
        Some((path.into_owned(), line, column))
    }
}
