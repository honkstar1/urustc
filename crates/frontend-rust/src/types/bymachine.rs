//! Const arguments that the typer's evaluator leaves to the constant
//! machine.
//!
//! A type needs the value of `[u8; f()]` before the crate is typed, and the
//! machine ([`crate::lower::alone`]) runs the lowered bodies of a typed one.
//! The evaluator that walks the typed syntax ([`super::constframe`]) knows
//! what most lengths need. For another one a copy of the context is
//! completed with nothing but the constant and the bodies it can reach, as
//! the crate is after its last body, and taken to the machine alone.
//!
//! What the value can depend on is found first ([`Reach`]): the crate's own
//! bodies, and the aggregates its types name, whose fields and
//! discriminants may not be known yet while declarations are elaborated.
//! They are made known in the context itself, once for every constant, and
//! one that cannot be, because it needs this very value, leaves the
//! argument its error, as does whatever else stops the way there. The rest
//! of the crate is not looked at: its layouts in the copy mean nothing.

use super::consttype::MTy;
use super::discr::{Dep, Eval, Value, is_machine_value};
use super::ty::{List, TyId, TyKind};
use super::{Cx, Fact, InitKind, InitRecord, TResult, TypeError, Typed};
use crate::bodies::{IMPORTED_FILE, Place, ProjKind, Rvalue, StmtKind, Template, Term};
use crate::names::{DefKind, FxMap, NONE, node_key};
use crate::syntax::{ItemKind, Kind, NodeId, UnOp};

/// The deepest type searched for a pointer.
const TYPE_DEPTH: u32 = 32;

/// What the constant machine said of a constant.
pub enum Answer {
    /// Its bits.
    Value(u128),
    /// The program is wrong.
    Fault(TypeError),
    /// What it depends on is wrong or needs the constant itself.
    Stopped(TypeError),
    /// It is outside the machine or cannot be taken there.
    None,
}

/// What a constant's value can depend on.
#[derive(Default)]
pub struct Reach {
    /// The crate's own bodies: functions, constants, statics and enums.
    bodies: FxMap<u32, ()>,
    /// The aggregates its types name.
    pub nominals: FxMap<u32, ()>,
    types: FxMap<TyId, ()>,
    /// The nodes of its bodies, by key.
    nodes: FxMap<u64, ()>,
    /// The trait members it names, each with the impls whose own was taken.
    members: Vec<u32>,
    taken: FxMap<(u32, u32), ()>,
    /// Whether everything that it names is found, and what is left is what
    /// another crate's code may name ([`Cx::reach_members`]).
    guessed: bool,
    /// The definitions of those that cannot be known now.
    unknown: FxMap<u32, ()>,
}

/// What is still to be looked at.
#[derive(Default)]
struct Work {
    nodes: Vec<(u32, NodeId)>,
    types: Vec<TyId>,
    defs: Vec<u32>,
}

/// The value `bits` of scalar type `ty`.
pub(super) fn scalar(ty: TyId, bits: u128) -> Value {
    match (ty, super::ty::as_int(ty)) {
        (_, Some(int)) => Value::Int(bits, int),
        (super::ty::BOOL, _) => Value::Bool(bits != 0),
        _ => Value::Char(bits as u32),
    }
}

impl Eval<'_, '_> {
    /// Finds the unsafe operations on pointers in the unsafe code at
    /// `node`, a block or a function's body, before it runs. The evaluator
    /// copies what is borrowed, so it does not see a pointer outlive its
    /// referent, or one of a stricter alignment, which safe code cannot
    /// make: a value that depends on such an operation is confirmed by the
    /// machine. The standard library's own code is trusted, as its
    /// templates are ([`Self::note_template`]).
    pub(super) fn scan_unsafe(&self, file: u32, node: NodeId) {
        if self.cx.out.over_source_core(self.cx.k) {
            return;
        }
        let key = node_key(file, node.index());
        self.trust(key, || self.cx.trusted_types(file, node));
    }

    /// Notes that the scanned code at `node`, if it is unsafe, runs in the
    /// innermost body.
    pub(super) fn note_unsafe(&self, file: u32, node: NodeId) {
        self.note_trusted(node_key(file, node.index()));
    }

    /// Scans and notes template `t` as it runs, whose unsafe code is not
    /// told apart; the standard library's is trusted.
    pub(super) fn note_template(&self, t: &Template) {
        let (krate, body) = t.origin;
        if self.cx.anon.doubtful.get() || self.cx.k.imported.is_staged(krate) {
            return;
        }
        let key = node_key(IMPORTED_FILE + krate, body);
        self.trust(key, || self.cx.template_trusts(t));
        self.note_trusted(key);
    }

    /// Keeps the types that the code of `key` trusts, once, without those
    /// that can hold no pointer.
    fn trust(&self, key: u64, scan: impl FnOnce() -> Vec<TyId>) {
        let anon = &self.cx.anon;
        if anon.unsafe_code.borrow().contains_key(&key) {
            return;
        }
        let types = &self.cx.out.types;
        let mut trusted = scan();
        trusted.sort_unstable();
        trusted.dedup();
        // A type without parameters is judged once.
        let points =
            |&ty: &TyId| ty == NONE || !types.has_params(ty) && self.may_point(MTy::closed(ty), 0);
        match trusted.iter().any(points) {
            true => trusted = vec![NONE],
            false => trusted.retain(|&ty| types.has_params(ty)),
        }
        anon.unsafe_code.borrow_mut().insert(key, trusted);
    }

    fn note_trusted(&self, key: u64) {
        let anon = &self.cx.anon;
        if anon.doubtful.get() {
            return;
        }
        if let Some(trusted) = anon.unsafe_code.borrow().get(&key)
            && (trusted.iter()).any(|&ty| ty == NONE || self.may_point(self.here(ty), 0))
        {
            anon.doubtful.set(true);
        }
    }

    /// Whether a value of `m` may hold a pointer or a reference.
    fn may_point(&self, m: MTy, depth: u32) -> bool {
        let Some(m) = self.resolve(m).filter(|_| depth < TYPE_DEPTH) else {
            return true;
        };
        let any = |list: List| {
            (self.cx.out.types.list(list).iter())
                .any(|&ty| self.may_point(MTy { ty, env: m.env }, depth + 1))
        };
        match self.cx.out.types.kind(m.ty) {
            TyKind::Prim(_) | TyKind::Never | TyKind::FnItem { .. } => false,
            TyKind::Tuple(list) => any(list),
            TyKind::Slice(ty)
            | TyKind::Array { elem: ty, .. }
            | TyKind::ArrayN { elem: ty, .. }
            | TyKind::Pattern { base: ty, .. } => self.may_point(MTy { ty, env: m.env }, depth + 1),
            TyKind::Adt { def, targs, .. } if !self.cx.pending_fields.contains_key(&def) => {
                let mark = self.env_mark();
                let fields = self.all_fields(def, targs, m.env);
                let points = fields.is_none_or(|fields| {
                    (fields.into_iter()).any(|field| self.may_point(field, depth + 1))
                });
                self.env_release(mark);
                points
            }
            _ => true,
        }
    }
}

/// Whether template `t` names an associated constant beyond the blocks that
/// each of its calls runs: those from the entry to the first branch.
fn may_skip_constant(t: &Template) -> bool {
    let constant = |v: u32| matches!(t.values[v as usize].rvalue, Rvalue::Assoc { .. });
    let named = (0..t.values.len() as u32).filter(|&v| constant(v)).count();
    if named == 0 {
        return false;
    }
    let (mut run, mut at) = (0, 0);
    let mut seen = vec![false; t.blocks.len()];
    while !std::mem::replace(&mut seen[at as usize], true) {
        let block = t.blocks[at as usize];
        let stmts = &t.stmts[block.first as usize..block.end as usize];
        run += (stmts.iter())
            .filter(|stmt| matches!(stmt.kind, StmtKind::Value(v) if constant(v)))
            .count();
        at = match block.term {
            Term::Jump(next)
            | Term::FalseEdge { real: next, .. }
            | Term::Unwind { next, .. }
            | Term::Cleanup { next, .. } => next,
            _ => break,
        };
    }
    run < named
}

impl Cx<'_> {
    /// The types that the unsafe operations below `root` trust to hold good
    /// pointers: the inputs and results of called unsafe functions and the
    /// unions in use; [`NONE`] for a dereferenced raw pointer.
    fn trusted_types(&self, file: u32, root: NodeId) -> Vec<TyId> {
        let ast = &self.k.files[file as usize].ast;
        let types = &self.out.types;
        let mut trusted = Vec::new();
        let mut stack = vec![root];
        let mut children = Vec::new();
        while let Some(node) = stack.pop() {
            // An item in a block does not run with it.
            if node != root && matches!(ast.node(node).kind, Kind::Item(_)) {
                continue;
            }
            let of_node = |node: NodeId| {
                let ty = self.out.node_types[file as usize][node.index() as usize];
                (ty != NONE).then(|| (ty, types.kind(ty)))
            };
            if let Kind::Unary {
                op: UnOp::Deref,
                operand,
            } = ast.node(node).kind
                && let Some((_, TyKind::Pointer { .. })) = of_node(operand)
            {
                trusted.push(NONE);
            }
            if let Some((ty, kind)) = of_node(node)
                && self.is_union(kind)
            {
                trusted.push(ty);
            }
            for &(_, fact) in self.facts_at(file, node) {
                if let Fact::Call { signature } = fact {
                    self.trusted_call(signature, &mut trusted);
                }
            }
            children.clear();
            crate::names::walk::children(ast, node, &mut children);
            stack.extend_from_slice(&children);
        }
        trusted
    }

    /// [`Cx::trusted_types`] of imported template `t`, or [`NONE`] for one
    /// that may name a constant on a path it does not take, which the
    /// machine evaluates.
    fn template_trusts(&self, t: &Template) -> Vec<TyId> {
        let mut trusted = Vec::new();
        if may_skip_constant(t) {
            trusted.push(NONE);
        }
        for p in &t.projections {
            let base = match p.base {
                Place::Local(at) => t.locals[at as usize].ty,
                Place::Temporary(at) => t.values[at as usize].ty,
                Place::Projection(at) => t.projections[at as usize].ty,
                Place::Static(def) => self.out.def_ty[def as usize],
            };
            match (p.kind, self.out.types.kind(base)) {
                (ProjKind::Deref { .. }, TyKind::Pointer { .. }) => trusted.push(NONE),
                (ProjKind::Field(_), kind) if self.is_union(kind) => trusted.push(base),
                _ => {}
            }
        }
        for value in &t.values {
            if let Rvalue::Call { signature, .. } = value.rvalue {
                self.trusted_call(signature, &mut trusted);
            }
        }
        trusted
    }

    /// Adds what a call of `signature` trusts to `trusted`.
    fn trusted_call(&self, signature: TyId, trusted: &mut Vec<TyId>) {
        let types = &self.out.types;
        if let TyKind::Function {
            is_unsafe: true,
            params,
            result,
            ..
        } = types.kind(signature)
        {
            trusted.extend_from_slice(types.list(params));
            trusted.push(result);
        }
    }

    fn is_union(&self, kind: TyKind) -> bool {
        let records = &self.out.records;
        matches!(kind, TyKind::Adt { def, .. }
            if (records.of_def.get(&def)).is_some_and(|&at| records.adts[at as usize].is_union))
    }

    /// The value of const argument expression `expr` of type `ty` by the
    /// constant machine. The expression is typed.
    pub(super) fn machine_value(&mut self, (file, expr): (u32, NodeId), ty: TyId) -> Answer {
        let scalar =
            matches!(ty, super::ty::BOOL | super::ty::CHAR) || super::ty::as_int(ty).is_some();
        if !self.k.hosted || self.semantics || !scalar || self.anon.alone || self.refuse() {
            return Answer::None;
        }
        let key = node_key(file, expr.index());
        if self.anon.handed.insert(key, ()).is_some() {
            return Answer::None;
        }
        let reach = self.reach((file, expr)).and_then(|reach| {
            if let Some(reach) = &reach {
                self.settle_patterns(reach)?;
            }
            Ok(reach)
        });
        self.anon.handed.remove(&key);
        let reach = match reach {
            Ok(Some(reach)) => reach,
            Ok(None) => return Answer::None,
            Err(error) => return Answer::Stopped(error),
        };
        let Some(mut typed) =
            self.clone_for_alone((file, expr), &reach)
                .completed((file, expr), ty, &reach)
        else {
            return Answer::None;
        };
        let root = self.k.root_def;
        crate::lower::alone::scalar(self.k, self.expansion, &mut typed, (root, ty, &reach))
    }

    /// The value of `dep`, a scalar constant or static or an explicit
    /// discriminant, that the typer's evaluator does not know or is not sure
    /// of: the constant machine's, or else the evaluator's `known`.
    pub(super) fn machine_dep(&mut self, dep: Dep, known: TResult<Value>) -> TResult<Value> {
        let (expr, ty) = match dep {
            _ if matches!(&known, Err(error) if !is_machine_value(error.message)) => return known,
            Dep::Variant(v) if self.out.records.variants[v as usize].discr_node != NONE => {
                let variant = self.out.records.variants[v as usize];
                let file = self.out.records.adts[variant.adt as usize].file;
                let ty = super::ty::int_ty(self.out.records.discr_ty(variant.adt));
                ((file, NodeId::from_index(variant.discr_node)), ty)
            }
            Dep::Def(def) if self.is_item_def(def) => {
                let (file, _, item) = self.item_of(def);
                match super::discr::initializer(&item.kind) {
                    Some(value) => ((file, value), self.out.def_ty[def as usize]),
                    None => return known,
                }
            }
            _ => return known,
        };
        match self.machine_value(expr, ty) {
            Answer::Value(bits) => Ok(scalar(ty, bits)),
            Answer::Fault(fault) => Err(fault),
            Answer::Stopped(error) => known.or(Err(error)),
            Answer::None => known,
        }
    }

    /// What the value of typed expression `expr` can depend on, each body
    /// typed and each aggregate's fields elaborated, or `None` where that
    /// is not known.
    fn reach(&mut self, expr: (u32, NodeId)) -> TResult<Option<Reach>> {
        let mut reach = Reach::default();
        let mut work = Work::default();
        // Its calls are `const` ones; a function's are checked with it.
        self.scan(expr.0, expr.1, &mut Vec::new())?;
        // It is in no function: a parameter it names has no value, nor does
        // one that its `Self` has.
        if self.first_param_use_at(expr.0, expr.1).is_some() {
            return Ok(None);
        }
        self.reach_body(expr, &mut reach, &mut work);
        if (work.types.iter()).any(|&ty| self.out.types.has_params(ty)) {
            return Err(self.error(expr.0, expr.1, super::generics::CONST_GENERIC));
        }
        loop {
            if let Some(body) = work.nodes.pop() {
                self.reach_body(body, &mut reach, &mut work);
            } else if let Some(def) = work.defs.pop() {
                self.reach_named(def, &mut reach, &mut work)?;
            } else if let Some(ty) = work.types.pop() {
                if !self.reach_type(ty, &mut reach, &mut work)? {
                    return Ok(None);
                }
            } else if !self.reach_members(&mut reach, &mut work)? {
                break;
            }
        }
        Ok(Some(reach))
    }

    /// Notes what the typed body at `root` names.
    fn reach_body(&self, (file, root): (u32, NodeId), reach: &mut Reach, work: &mut Work) {
        let source = &self.k.files[file as usize];
        let mut stack = vec![root];
        let mut children = Vec::new();
        while let Some(node) = stack.pop() {
            if node != root && matches!(source.ast.node(node).kind, Kind::Item(_)) {
                continue;
            }
            let key = node_key(file, node.index());
            reach.nodes.insert(key, ());
            if let Some(&(def, args)) = self.out.const_uses.get(&key) {
                work.defs.push(def);
                work.types.extend_from_slice(self.out.types.list(args));
            } else if let Some(def) = self.reference(file, node, crate::names::Ns::Value) {
                work.defs.push(def);
            }
            for &(_, fact) in self.facts_at(file, node) {
                if let Fact::Method { callee, .. }
                | Fact::Residual { callee, .. }
                | Fact::DerefStep { callee, .. }
                | Fact::CoerceStep { callee, .. } = fact
                {
                    work.types.push(callee);
                }
            }
            let ty = self.out.node_types[file as usize][node.index() as usize];
            work.types.push(ty);
            children.clear();
            crate::names::walk::children(&source.ast, node, &mut children);
            stack.extend_from_slice(&children);
        }
        work.types
            .retain(|&ty| ty != NONE && !reach.types.contains_key(&ty));
    }

    /// [`Self::reach_def`] for `def`, or what is guessed without it: the
    /// constant that names the argument under evaluation is often one of an
    /// impl of another crate's trait. The machine stops where it does need it.
    fn reach_named(&mut self, def: u32, reach: &mut Reach, work: &mut Work) -> TResult<()> {
        if !reach.guessed {
            return self.reach_def(def, reach, work);
        }
        if reach.unknown.contains_key(&def) {
            return Ok(());
        }
        let failed = self.anon.failed.clone();
        if self.reach_def(def, reach, work).is_err() {
            // What failed only for that is evaluated in its turn.
            self.anon.failed = failed;
            reach.bodies.remove(&def);
            reach.unknown.insert(def, ());
        }
        Ok(())
    }

    /// Types definition `def`'s body, if it is the crate's own and may run.
    fn reach_def(&mut self, def: u32, reach: &mut Reach, work: &mut Work) -> TResult<()> {
        if self.k.imported.contains(def) {
            return Ok(());
        }
        let traits = &self.out.traits;
        if traits.member_of.contains_key(&def) && !reach.members.contains(&def) {
            reach.members.push(def);
        }
        if !self.is_item_def(def) || reach.bodies.contains_key(&def) {
            return Ok(());
        }
        let (file, node, item) = self.item_of(def);
        let body = match item.kind {
            ItemKind::Function(sig) if super::constfn::is_const_fn(self.k, &self.out, def) => {
                sig.body
            }
            ItemKind::Const { .. } | ItemKind::Static { .. } => {
                super::discr::initializer(&item.kind)
            }
            ItemKind::Enum { .. } => Some(node),
            _ => None,
        };
        let Some(body) = body else {
            return Ok(());
        };
        reach.bodies.insert(def, ());
        self.check_dependency(def)?;
        match item.kind {
            ItemKind::Function(_) => self.const_check(file, def, body)?,
            ItemKind::Enum { .. } => {}
            _ => self.scan(file, body, &mut Vec::new())?,
        }
        if let ItemKind::Enum { .. } = item.kind {
            self.settle_discriminants(def)?;
        }
        work.nodes.push((file, body));
        let ty = self.out.def_ty[def as usize];
        if ty != NONE {
            work.types.push(ty);
        }
        Ok(())
    }

    /// Evaluates enum `def`'s explicit discriminants for the copy, which
    /// lays the enum out.
    fn settle_discriminants(&mut self, def: u32) -> TResult<()> {
        let a = self.out.records.adts[self.out.records.of_def[&def] as usize];
        for v in a.first..a.first + a.count {
            if self.out.records.variants[v as usize].discr_node == NONE {
                continue;
            }
            self.settle_dep(Dep::Variant(v))?;
        }
        Ok(())
    }

    /// Evaluates the constants that the patterns of the bodies in `reach`
    /// name for the copy, which tests them.
    fn settle_patterns(&mut self, reach: &Reach) -> TResult<()> {
        let within = |file: u32, node: u32| reach.nodes.contains_key(&node_key(file, node));
        let mut defs: Vec<u32> = (self.pattern_ranges.iter())
            .filter(|d| within(d.file, d.node.index()))
            .flat_map(|d| [d.lo, d.hi])
            .filter_map(|end| match end {
                super::constpat::CEnd::Const(def) => Some(def),
                super::constpat::CEnd::Rank(_) => None,
            })
            .collect();
        let consts = self.pattern_consts.iter();
        defs.extend(consts.filter(|d| within(d.file, d.node)).map(|d| d.def));
        for def in defs {
            if def == NONE || self.k.imported.contains(def) {
                continue;
            }
            let dep = match (def as usize) < self.k.defs.len() {
                true => Dep::Def(def),
                false => self.pattern_dep(def)?,
            };
            self.settle_dep(dep)?;
        }
        Ok(())
    }

    /// Evaluates `dep` for a copy, which starts with its value.
    fn settle_dep(&mut self, dep: Dep) -> TResult<()> {
        let value = match self.anon.early.is_some() {
            true => self.early_value(dep),
            false => {
                let mut solved = std::mem::take(&mut self.anon.solved);
                let value = self.demand_root(&mut solved, dep);
                if value.is_err() {
                    solved.reopen();
                }
                self.anon.solved = solved;
                value
            }
        };
        if value.is_err() {
            let value = self.machine_dep(dep, value)?;
            self.anon.solved.settle(dep, value);
        }
        Ok(())
    }

    /// Notes what type `ty` is made of; whether all of it is known.
    fn reach_type(&mut self, ty: TyId, reach: &mut Reach, work: &mut Work) -> TResult<bool> {
        if ty == NONE || reach.types.insert(ty, ()).is_some() {
            return Ok(true);
        }
        self.out.types.parts(ty, &mut work.types);
        match self.out.types.kind(ty) {
            TyKind::Adt { def, .. } if reach.nominals.insert(def, ()).is_none() => {
                self.ready_fields(def)?;
                if self.pending_fields.contains_key(&def) {
                    return Ok(false);
                }
                let fields = self.field_types(def);
                work.types.extend(fields);
                if self.k.defs[def as usize].kind == DefKind::Enum {
                    work.defs.push(def);
                }
            }
            TyKind::FnItem {
                def, sig, targs, ..
            } => {
                work.defs.push(def);
                work.types.push(sig);
                work.types.extend_from_slice(self.out.types.list(targs));
            }
            // A closure's captures and an opaque result's type are known
            // once every body is typed.
            TyKind::Closure { .. } | TyKind::Opaque { .. } => return Ok(false),
            _ => {}
        }
        Ok(true)
    }

    /// Notes the own members of the crate's impls that the named trait
    /// members can select, for types the value has, and after them any member
    /// of an impl of another crate's trait, whose generic code may name it;
    /// whether there are more.
    fn reach_members(&mut self, reach: &mut Reach, work: &mut Work) -> TResult<bool> {
        let mut at = 0;
        while at < reach.members.len() {
            let member = reach.members[at];
            at += 1;
            let decl = self.out.traits.member_of[&member] as usize;
            let trait_def = self.out.traits.decls[decl].def;
            self.ready_trait(trait_def)?;
            for i in 0..self.out.traits.impls.len() as u32 {
                let imp = &self.out.traits.impls[i as usize];
                if imp.tref.def != trait_def
                    || self.is_library_impl(i)
                    || self.k.imported.contains(imp.self_def)
                    || reach.taken.contains_key(&(member, i))
                    || !self.names_only(imp.tref.targs, reach)
                {
                    continue;
                }
                reach.taken.insert((member, i), ());
                let name = self.k.defs[member as usize].name;
                let own = (imp.defined.iter().chain(&imp.consts_defined))
                    .find(|&&own| self.k.defs[own as usize].name == name);
                work.defs.extend(own);
            }
        }
        if !work.defs.is_empty() {
            return Ok(true);
        }
        reach.guessed = true;
        for i in 0..self.out.traits.impls.len() as u32 {
            let imp = &self.out.traits.impls[i as usize];
            if self.k.imported.contains(imp.tref.def)
                && !self.is_library_impl(i)
                && !self.k.imported.contains(imp.self_def)
                && !reach.taken.contains_key(&(NONE, i))
            {
                let (trait_def, self_def) = (imp.tref.def, imp.self_def);
                // Its header may wait for the first goal on its trait.
                if !self.impl_frames.contains_key(&self_def) {
                    self.ready_trait(trait_def)?;
                }
                let imp = &self.out.traits.impls[i as usize];
                if self.names_only(imp.tref.targs, reach) {
                    reach.taken.insert((NONE, i), ());
                    work.defs
                        .extend(imp.defined.iter().chain(&imp.consts_defined));
                }
            }
        }
        Ok(!work.defs.is_empty())
    }

    /// Whether every aggregate the types `list` name is in `reach`.
    fn names_only(&self, list: List, reach: &Reach) -> bool {
        let types = &self.out.types;
        let mut stack = types.list(list).to_vec();
        while let Some(ty) = stack.pop() {
            if let TyKind::Adt { def, .. } = types.kind(ty)
                && !reach.nominals.contains_key(&def)
            {
                return false;
            }
            types.parts(ty, &mut stack);
        }
        true
    }

    /// Clones this context for one constant's isolated evaluation, leaving out
    /// the rest of the crate's bodies, facts, write-only caches and unreached
    /// imported templates (which are attached via [`super::DeferredTemplates`]
    /// for on-demand activation).
    ///
    /// The copy of a crate whose impl headers are not ready makes them ready
    /// itself ([`Self::ready_impls`]). Their types and constants may use any
    /// body of the crate, so that copy keeps all of them.
    fn clone_for_alone(&mut self, expr: (u32, NodeId), reach: &Reach) -> Self {
        self.refs.share_if_large();
        let deferred = match &self.anon.deferred_cache {
            Some((count, cached)) if *count == self.out.imported_templates.len() => {
                std::sync::Arc::clone(cached)
            }
            _ => {
                let closure_templates = self
                    .out
                    .imported_templates
                    .iter()
                    .filter(|t| t.closure != NONE)
                    .cloned()
                    .collect();
                let built = std::sync::Arc::new(super::DeferredTemplates {
                    templates: self.out.imported_templates.clone(),
                    template_of: self.out.template_of.clone(),
                    closure_templates,
                });
                self.anon.deferred_cache = Some((
                    self.out.imported_templates.len(),
                    std::sync::Arc::clone(&built),
                ));
                built
            }
        };
        let mut reach_files: FxMap<u32, ()> = FxMap::default();
        reach_files.insert(expr.0, ());
        for &key in reach.nodes.keys() {
            reach_files.insert((key >> 32) as u32, ());
        }
        for &def in reach.bodies.keys() {
            let file = self.k.defs[def as usize].file;
            if file != NONE {
                reach_files.insert(file, ());
            }
        }
        let every = !self.ready.indexed;
        let facts = if every {
            self.out.facts.clone()
        } else if self.anon.facts_sorted {
            let mut out = Vec::new();
            let mut files: Vec<u32> = reach_files.keys().copied().collect();
            files.sort_unstable();
            for f in files {
                let lo = self.out.facts.partition_point(|&(k, _)| k < node_key(f, 0));
                let hi = match f.checked_add(1) {
                    Some(next) => self
                        .out
                        .facts
                        .partition_point(|&(k, _)| k < node_key(next, 0)),
                    None => self.out.facts.len(),
                };
                out.extend_from_slice(&self.out.facts[lo..hi]);
            }
            out
        } else {
            self.out
                .facts
                .iter()
                .copied()
                .filter(|&(k, _)| reach_files.contains_key(&((k >> 32) as u32)))
                .collect()
        };
        let reach_functions: Vec<_> = self
            .out
            .functions
            .iter()
            .copied()
            .filter(|f| every || reach.bodies.contains_key(&f.def))
            .collect();
        let reach_initializers: Vec<_> = self
            .out
            .initializers
            .iter()
            .copied()
            .filter(|init| every || reach.bodies.contains_key(&init.def))
            .collect();

        let imported_templates = std::mem::take(&mut self.out.imported_templates);
        let template_of = std::mem::take(&mut self.out.template_of);
        let all_facts = std::mem::take(&mut self.out.facts);
        let functions = std::mem::take(&mut self.out.functions);
        let initializers = std::mem::take(&mut self.out.initializers);
        let anon_typed = std::mem::take(&mut self.out.anon_typed);
        let early = self.anon.early.take();
        let deferred_cache = self.anon.deferred_cache.take();
        let unsafe_entries = std::mem::take(&mut self.unsafety.report.entries);
        let unsafe_seen = std::mem::take(&mut self.unsafety.seen);
        let dep_saved = self
            .deprecated
            .as_mut()
            .map(|d| (std::mem::take(&mut d.found), std::mem::take(&mut d.seen)));
        let object_refs = std::mem::take(&mut self.out.object_refs);
        let inhabited_memo = std::mem::take(&mut self.out.inhabited_memo);
        let region_heads = std::mem::take(&mut self.out.region_heads);
        let auto_frontiers = std::mem::take(&mut self.auto_frontiers);
        let tail_memo = std::mem::take(&mut self.tail_memo);
        let privacy = std::mem::take(&mut self.privacy);
        let storage_projected = std::mem::take(&mut self.storage_projected);
        let scope_traits = std::mem::take(&mut self.scope_traits);
        let lazy_glob_traits = std::mem::take(&mut self.lazy_glob_traits);
        let env_direct = std::mem::take(&mut self.env_direct);
        let pin_memo = std::mem::take(&mut self.pin_memo);
        let env_cache = std::mem::take(&mut self.env_cache);

        let mut copy = self.clone();

        self.out.imported_templates = imported_templates;
        self.out.template_of = template_of;
        self.out.facts = all_facts;
        self.out.functions = functions;
        self.out.initializers = initializers;
        self.out.anon_typed = anon_typed;
        self.anon.early = early;
        self.anon.deferred_cache = deferred_cache;
        self.unsafety.report.entries = unsafe_entries;
        self.unsafety.seen = unsafe_seen;
        if let (Some(d), Some((found, seen))) = (self.deprecated.as_mut(), dep_saved) {
            d.found = found;
            d.seen = seen;
        }
        self.out.object_refs = object_refs;
        self.out.inhabited_memo = inhabited_memo;
        self.out.region_heads = region_heads;
        self.auto_frontiers = auto_frontiers;
        self.tail_memo = tail_memo;
        self.privacy = privacy;
        self.storage_projected = storage_projected;
        self.scope_traits = scope_traits;
        self.lazy_glob_traits = lazy_glob_traits;
        self.env_direct = env_direct;
        self.pin_memo = pin_memo;
        self.env_cache = env_cache;

        copy.out.imported_templates = deferred.closure_templates.clone();
        copy.out.deferred_templates = Some(deferred);
        copy.out.facts = facts;
        copy.out.functions = reach_functions;
        copy.out.initializers = reach_initializers;
        copy
    }

    /// The typed crate of a copy that has the bodies of one constant alone:
    /// what follows the bodies' typing in [`super::check_crate`].
    fn completed(mut self, expr: (u32, NodeId), ty: TyId, reach: &Reach) -> Option<Typed> {
        let cx = &mut self;
        // Nothing here asks the machine again: each copy would in turn.
        cx.anon.alone = true;
        cx.ready_impls().ok()?;
        cx.anon.early = None;
        let out = &mut cx.out;
        out.functions.retain(|f| reach.bodies.contains_key(&f.def));
        out.functions.sort_by_key(|f| f.def);
        out.initializers
            .retain(|init| reach.bodies.contains_key(&init.def));
        out.anon_typed.clear();
        out.closures = super::closure::Closures {
            recs: std::mem::take(&mut out.closures.recs),
            ..Default::default()
        };
        let source = (expr.0, expr.1.index());
        out.initializers.push(InitRecord {
            kind: InitKind::Const,
            def: cx.k.root_def,
            ty,
            storage: ty,
            source,
            value: source,
        });
        out.initializers.sort_by_key(|init| init.def);
        out.facts
            .sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.rank().cmp(&b.1.rank())));
        cx.anon.facts_sorted = true;
        cx.forget_discriminants(reach);
        cx.pattern_ranges
            .retain(|d| reach.nodes.contains_key(&node_key(d.file, d.node.index())));
        cx.pattern_consts
            .retain(|d| reach.nodes.contains_key(&node_key(d.file, d.node)));
        cx.resolve_const_uses().ok()?;
        let mut solved = cx.discriminants().ok()?;
        cx.check_inline_constants().ok()?;
        cx.finish_pattern_ranges(&mut solved).ok()?;
        cx.expand_pattern_constants(&mut solved).ok()?;
        cx.operand_values(&mut solved);
        cx.imply_outlives();
        let mut typed = super::finish_crate(cx, false).ok()?;
        let tracked = (reach.bodies.keys())
            .filter(|&&def| cx.has_attr_word(def, "track_caller"))
            .map(|&def| (def, ()))
            .collect();
        crate::lower::settle_roles(cx.k, &mut typed, &tracked, |_| None);
        Some(typed)
    }

    /// Makes every trait impl selectable, with its members by name, before
    /// the impl check has.
    fn ready_impls(&mut self) -> TResult<()> {
        if self.ready.indexed {
            return Ok(());
        }
        self.ready_every_trait()?;
        let own: Vec<u32> = (0..self.out.traits.impls.len() as u32)
            .filter(|&at| !self.is_library_impl(at))
            .collect();
        for &at in &own {
            self.name_members(at);
        }
        self.register_source_drops();
        Ok(())
    }

    /// Leaves only the discriminants in `reach` to be evaluated: the
    /// others' expressions may not be typed.
    fn forget_discriminants(&mut self, reach: &Reach) {
        let records = &mut *self.out.records;
        for (&def, &at) in &records.of_def {
            if !reach.bodies.contains_key(&def) {
                let a = records.adts[at as usize];
                for v in &mut records.variants[a.first as usize..(a.first + a.count) as usize] {
                    v.discr_node = NONE;
                }
            }
        }
    }
}
