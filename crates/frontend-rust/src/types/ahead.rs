//! Bodies typed on several threads.
//!
//! Each thread has a copy of the context, in which it types bodies in the
//! crate's order before their turn. The calling thread takes over what they
//! left in the crate's order, and gives it the numbers that it has when one
//! thread types everything ([`super::ty::carry`]).
//!
//! A body whose results depend on another's, or that adds to a table that is
//! not taken over, is typed again in its turn ([`super::extent`]). When that
//! numbers something that all bodies name, such as an imported trait, the
//! threads go on with a new copy.

use super::annotnorm::{AnnotationNorm, NeedRegion};
use super::argtarget::Opening;
use super::asyncfn::AsyncFn;
use super::autotraits::{Leak, Leaks};
use super::body::Scratch;
use super::calleeplace::PlacedCall;
use super::capture::OwedCopy;
use super::clausenorm::ClauseNorm;
use super::closure::{Capture, ClosureRec};
use super::constpat::{CEnd, DeferredConst, DeferredRange};
use super::declregions::RNode;
use super::extent::{Census, Counted, Extent};
use super::fieldnorm::{FieldNorm, SettledFields};
use super::foreign::{UnsafeEntry, UnsafeLint};
use super::generated::ValueRegion;
use super::layout::PlaceBorrow;
use super::opaqueneeds::OpaqueUse;
use super::select::{ArmRec, Check, CondRec, MatchRec, PField, Pat, PatKind, Range, Root};
use super::transmute::TransmuteUse;
use super::ty::carry::{Added, Begin, Carried, Numbers, Renumber};
use super::ty::{ClosureShape, List, Mark, Region, TyId};
use super::useneeds::{ObjectNeeds, UseSig};
use super::{
    Cx, Fact, FnRecord, InitRecord, RegionRecord, Report, SiteLint, SiteLints, TypeError, ref_key,
};
use crate::names::{DefKind, FxMap, NONE, Ns, node_key};
use crate::syntax::NodeId;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex, PoisonError};
use urc_common::compat::threads::Threads;
use urc_common::in_order::in_order;

/// How many bodies a thread should have to be worth its copy.
const BODIES: usize = 128;

/// How many constant/static initializers a thread should have to be worth its
/// copy (most initializers are small expressions like integer literals).
const INIT_BODIES: usize = 512;

/// One in how many bodies are typed before the threads copy the context.
/// The first ones number most of what all of them name.
const FIRST: usize = 32;

/// How many copies the calling thread makes for the others before it goes
/// on alone.
const COPIES: usize = 32;

/// The definitions that nodes name, by [`ref_key`]. While several threads
/// type bodies, their copies share what was named before.
#[derive(Clone, Default)]
pub(super) struct Refs {
    shared: Option<Arc<FxMap<u64, u32>>>,
    since: FxMap<u64, u32>,
}

impl Refs {
    pub(super) fn get(&self, key: &u64) -> Option<&u32> {
        let shared = || self.shared.as_ref()?.get(key);
        self.since.get(key).or_else(shared)
    }

    pub(super) fn insert(&mut self, key: u64, def: u32) {
        self.since.insert(key, def);
    }

    /// Takes all of them.
    pub(super) fn take(&mut self) -> FxMap<u64, u32> {
        let since = std::mem::take(&mut self.since);
        let Some(shared) = self.shared.take() else {
            return since;
        };
        let mut all = Arc::try_unwrap(shared).unwrap_or_else(|shared| (*shared).clone());
        all.extend(since);
        all
    }

    /// Lets the copies from here on share what there is.
    pub(super) fn share(&mut self) {
        self.shared = Some(Arc::new(self.take()));
    }

    /// Shares `since` once it grows large enough to make repeated clones costly.
    pub(super) fn share_if_large(&mut self) {
        if self.since.len() >= 1024 {
            self.share();
        }
    }

    /// What the paths name, in no order.
    pub(super) fn targets(&self) -> impl Iterator<Item = u32> + '_ {
        let shared = self.shared.iter().flat_map(|shared| shared.values());
        shared.chain(self.since.values()).copied()
    }

    /// Ends the sharing.
    fn rejoin(&mut self) {
        self.since = self.take();
    }
}

impl From<FxMap<u64, u32>> for Refs {
    fn from(since: FxMap<u64, u32>) -> Self {
        let shared = None;
        Self { shared, since }
    }
}

impl Extent for Refs {
    fn extent(&self) -> u64 {
        self.shared.as_ref().map_or(0, |shared| shared.extent()) + self.since.extent()
    }
}

/// What a body typed ahead does besides adding to the end of a table.
#[derive(Default)]
pub(super) struct Notes {
    /// Where it stated types, by file and node, and those of its locals.
    pub nodes: Vec<(u32, u32)>,
    locals: Vec<u32>,
    refs: Vec<(u64, u32)>,
    /// The keys it added.
    pub const_uses: Vec<u64>,
    pub use_needs: Vec<u64>,
    pub use_sigs: Vec<u64>,
    pub object_needs: Vec<u64>,
    pub copy_needs: Vec<u64>,
    pub annotation_norms: Vec<u64>,
    pub field_norms: Vec<u64>,
    pub settled_fields: Vec<(u32, TyId)>,
    pub clause_norms: Vec<u32>,
    pub open_inputs: Vec<u32>,
    /// The opaque types whose hidden types it stated, with what they need,
    /// and the async functions whose futures.
    pub hidden: Vec<u32>,
    pub futures: Vec<u32>,
    /// What it found of types that copy under conditions.
    pub copies: Vec<(TyId, bool)>,
    /// It asked for what another body decides.
    refused: AtomicBool,
}

impl Clone for Notes {
    fn clone(&self) -> Self {
        Self {
            nodes: self.nodes.clone(),
            locals: self.locals.clone(),
            refs: self.refs.clone(),
            const_uses: self.const_uses.clone(),
            use_needs: self.use_needs.clone(),
            use_sigs: self.use_sigs.clone(),
            object_needs: self.object_needs.clone(),
            copy_needs: self.copy_needs.clone(),
            annotation_norms: self.annotation_norms.clone(),
            field_norms: self.field_norms.clone(),
            settled_fields: self.settled_fields.clone(),
            clause_norms: self.clause_norms.clone(),
            open_inputs: self.open_inputs.clone(),
            hidden: self.hidden.clone(),
            futures: self.futures.clone(),
            copies: self.copies.clone(),
            refused: AtomicBool::new(self.refused.load(Relaxed)),
        }
    }
}

impl Cx<'_> {
    /// Notes what a body typed ahead does.
    pub(super) fn note(&mut self, note: impl FnOnce(&mut Notes)) {
        if let Some(notes) = &mut self.ahead {
            note(notes);
        }
    }

    /// Whether the body is typed ahead, which it then cannot be: what it
    /// asks for depends on its turn. What the caller goes on with is not
    /// used.
    pub(super) fn refuse(&mut self) -> bool {
        self.note(|notes| notes.refused.store(true, Relaxed));
        self.ahead.is_some()
    }

    /// Shared-borrow version of [`Self::refuse`] for readers of tables
    /// stripped from body-ahead snapshots.
    pub(super) fn refuse_read(&self) -> bool {
        if let Some(notes) = &self.ahead {
            notes.refused.store(true, Relaxed);
            return true;
        }
        false
    }

    /// States the type of the body's local `def`.
    pub(super) fn set_local_type(&mut self, def: u32, ty: TyId) {
        self.out.def_ty.stated()[def as usize] = ty;
        self.note(|notes| notes.locals.push(def));
    }

    /// Records that the node names `def`.
    pub(super) fn set_ref(&mut self, (file, node, ns): (u32, NodeId, Ns), def: u32) {
        let key = ref_key(file, node.index(), ns);
        self.refs.insert(key, def);
        self.note(|notes| notes.refs.push((key, def)));
    }
}

/// A row of a table that a body adds to: the numbers in it that differ
/// between a thread's context and the crate's.
trait Row {
    fn numbers(&mut self, _: &mut impl Numbers) {}
    /// The rows of the pattern tables that it names.
    fn moved(&mut self, _: &Moved) {}
}

/// The first row of a body in a table, there and here.
#[derive(Clone, Copy, Default)]
struct Move {
    from: usize,
    to: usize,
}

impl Move {
    fn row(self, row: &mut u32) {
        if *row != NONE {
            *row = *row - self.from as u32 + self.to as u32;
        }
    }

    fn rows(self, first: &mut u32, end: &mut u32) {
        self.row(first);
        self.row(end);
    }
}

/// The tables whose rows others name.
#[derive(Clone, Copy, Default)]
struct Moved {
    pats: Move,
    fields: Move,
    alts: Move,
    ranges: Move,
    matches: Move,
    arms: Move,
    /// Of the constants that patterns name, those after the definitions.
    constants: Move,
}

impl Moved {
    fn constant(&self, def: &mut u32) {
        if *def as usize >= self.constants.from {
            self.constants.row(def);
        }
    }
}

macro_rules! listed {
    ($($name:ident: $row:ty = $($path:ident).+;)*) => {
        /// The rows of a body in the tables that it adds to at their end.
        #[derive(Default)]
        struct Listed {
            $($name: Vec<$row>,)*
        }

        #[derive(Clone, Copy, Default)]
        struct Lengths {
            $($name: usize,)*
        }

        impl Lengths {
            fn of(cx: &Cx<'_>) -> Self {
                Lengths { $($name: cx.$($path).+.len(),)* }
            }
        }

        impl Listed {
            fn split(cx: &mut Cx<'_>, from: Lengths) -> Self {
                Listed { $($name: cx.$($path).+.split_off(from.$name),)* }
            }

            fn append(&mut self, cx: &mut Cx<'_>) {
                $(cx.$($path).+.append(&mut self.$name);)*
            }

            fn numbers(&mut self, to: &mut impl Numbers) {
                $(self.$name.iter_mut().for_each(|row| row.numbers(to));)*
            }

            fn moved(&mut self, by: &Moved) {
                $(self.$name.iter_mut().for_each(|row| row.moved(by));)*
            }
        }
    };
}
listed! {
    functions: FnRecord = out.functions;
    initializers: InitRecord = out.initializers;
    facts: (u64, Fact) = out.facts;
    regions: RegionRecord = out.regions;
    openings: (u64, Opening) = out.openings;
    needs: (u32, u8, u32, u32) = out.closures.needs;
    calls: (u64, u32) = out.closures.calls;
    placed: PlacedCall = out.closures.placed;
    pats: Pat = out.patterns.pats;
    roots: Root = out.patterns.roots;
    fields: PField = out.patterns.fields;
    alts: u32 = out.patterns.alts;
    ranges: Range = out.patterns.ranges;
    checks: Check = out.patterns.checks;
    matches: MatchRec = out.patterns.matches;
    arms: ArmRec = out.patterns.arms;
    conditions: CondRec = out.patterns.conditions;
    pattern_ranges: DeferredRange = pattern_ranges;
    pattern_consts: DeferredConst = pattern_consts;
    pattern_keys: u64 = consts.pattern_keys;
    operand_consts: Operand = operand_consts;
    place_borrows: PlaceBorrow = place_borrows;
    transmute_uses: TransmuteUse = transmute_uses;
    unsafe_uses: UnsafeEntry = unsafety.report.entries;
    opaque_uses: OpaqueUse = closure_owed.opaques;
    closure_goals: Leak = closure_owed.goals;
    closure_asked: (u32, u32) = closure_owed.asked;
    closure_copies: OwedCopy = closure_owed.copies;
    field_norm_sets: FieldNorm = out.field_norm_sets;
}

impl Row for Leak {
    fn numbers(&mut self, to: &mut impl Numbers) {
        self.targs.iter_mut().for_each(|ty| to.ty(ty));
    }
}

impl Row for (u32, u32) {
    fn numbers(&mut self, to: &mut impl Numbers) {
        to.closure(&mut self.0);
    }
}

impl Row for OwedCopy {
    fn numbers(&mut self, to: &mut impl Numbers) {
        to.ty(&mut self.ty);
        self.aliases.iter_mut().for_each(|r| to.region(r));
    }
}

impl Row for FieldNorm {
    fn numbers(&mut self, to: &mut impl Numbers) {
        for (_, ty) in &mut self.fields {
            to.ty(ty);
        }
    }
}

/// A constant that an operand names ([`Cx::operand_consts`]).
#[derive(Clone, Copy)]
pub(super) struct Operand(pub u32);

impl Row for (u64, Opening) {}
impl Row for Range {}
impl Row for u64 {}
impl Row for Operand {}
impl Row for PlaceBorrow {}
impl Row for UnsafeEntry {}
impl Row for OpaqueUse {}

impl Row for TransmuteUse {
    fn numbers(&mut self, to: &mut impl Numbers) {
        to.ty(&mut self.src);
        to.ty(&mut self.dst);
    }
}

impl Row for FnRecord {
    fn numbers(&mut self, to: &mut impl Numbers) {
        to.ty(&mut self.signature);
        to.ty(&mut self.body_signature);
    }
}

impl Row for InitRecord {
    fn numbers(&mut self, to: &mut impl Numbers) {
        to.ty(&mut self.ty);
        to.ty(&mut self.storage);
    }
}

impl Row for (u64, Fact) {
    fn numbers(&mut self, to: &mut impl Numbers) {
        match &mut self.1 {
            Fact::Binding(_)
            | Fact::Control(_)
            | Fact::Scalar(_)
            | Fact::Field(_)
            | Fact::Aggregate(_)
            | Fact::AutoDeref(_)
            | Fact::Uncoerced
            | Fact::OpenReferent
            | Fact::FreshOperands(_)
            | Fact::FreshTarget(_)
            | Fact::OpenOperand
            | Fact::OpenElement
            | Fact::FreeElement
            | Fact::WrittenArgs(_) => {}
            Fact::Unary { operand: ty, .. }
            | Fact::Call { signature: ty }
            | Fact::Adjust { target: ty, .. }
            | Fact::Reborrow { borrow: ty, .. }
            | Fact::Inherited { ty, .. }
            | Fact::Method { callee: ty, .. }
            | Fact::Callable { receiver: ty, .. }
            | Fact::Invoked { callee: ty }
            | Fact::OffsetStep { callee: ty, .. }
            | Fact::Asm { signature: ty, .. } => to.ty(ty),
            Fact::Binary { left, right, .. } | Fact::Assign { left, right, .. } => {
                to.ty(left);
                to.ty(right);
            }
            Fact::Cast { source, target, .. } => {
                to.ty(source);
                to.ty(target);
            }
            Fact::Residual { callee, signature }
            | Fact::Poll { callee, signature }
            | Fact::AsyncCall { callee, signature }
            | Fact::DerefStep {
                callee, signature, ..
            }
            | Fact::CoerceStep {
                callee, signature, ..
            } => {
                to.ty(callee);
                to.ty(signature);
            }
        }
    }
}

/// A region that a record holds by its words.
fn raw_region(raw: &mut u32, to: &mut impl Numbers) {
    let mut region = Region::from_raw(*raw);
    to.region(&mut region);
    *raw = region.raw();
}

impl Row for RegionRecord {
    fn numbers(&mut self, to: &mut impl Numbers) {
        match self {
            RegionRecord::Var { .. } => {}
            RegionRecord::Coercion {
                actual, expected, ..
            } => {
                to.ty(actual);
                to.ty(expected);
            }
            RegionRecord::Equal {
                left: a, right: b, ..
            }
            | RegionRecord::RegionOutlives {
                longer: a,
                shorter: b,
                ..
            } => {
                raw_region(a, to);
                raw_region(b, to);
            }
            RegionRecord::TypeOutlives { ty, shorter, .. } => {
                to.ty(ty);
                raw_region(shorter, to);
            }
        }
    }
}

impl Row for (u32, u8, u32, u32) {
    fn numbers(&mut self, to: &mut impl Numbers) {
        to.closure(&mut self.0);
    }
}

impl Row for (u64, u32) {
    fn numbers(&mut self, to: &mut impl Numbers) {
        to.closure(&mut self.1);
    }
}

impl Row for PlacedCall {
    fn numbers(&mut self, to: &mut impl Numbers) {
        to.closure(self.closure());
    }
}

impl Row for Pat {
    fn numbers(&mut self, to: &mut impl Numbers) {
        to.ty(&mut self.input);
        if let PatKind::Bind { local, .. } = &mut self.kind {
            to.ty(local);
        }
    }

    fn moved(&mut self, by: &Moved) {
        match &mut self.kind {
            PatKind::Wildcard | PatKind::Text(_) => {}
            PatKind::Range(range) => by.ranges.row(range),
            PatKind::Bind { sub: pat, .. } | PatKind::Deref { pat, .. } => by.pats.row(pat),
            PatKind::Product { first, end, .. } | PatKind::Slice { first, end, .. } => {
                by.fields.rows(first, end);
            }
            PatKind::Or { first, end } => by.alts.rows(first, end),
        }
    }
}

impl Row for Root {
    fn moved(&mut self, by: &Moved) {
        by.pats.row(&mut self.pat);
    }
}

impl Row for PField {
    fn moved(&mut self, by: &Moved) {
        by.pats.row(&mut self.pat);
    }
}

/// An alternative of a pattern.
impl Row for u32 {
    fn moved(&mut self, by: &Moved) {
        by.pats.row(self);
    }
}

impl Row for Check {
    fn moved(&mut self, by: &Moved) {
        match self {
            Check::Match(at) => by.matches.row(at),
            Check::Binding { pat, .. } => by.pats.row(pat),
        }
    }
}

impl Row for MatchRec {
    fn moved(&mut self, by: &Moved) {
        by.arms.rows(&mut self.first, &mut self.end);
    }
}

impl Row for ArmRec {
    fn moved(&mut self, by: &Moved) {
        by.pats.row(&mut self.pat);
    }
}

impl Row for CondRec {
    fn moved(&mut self, by: &Moved) {
        by.pats.row(&mut self.pat);
    }
}

impl Row for DeferredRange {
    fn moved(&mut self, by: &Moved) {
        by.ranges.row(&mut self.range);
        for end in [&mut self.lo, &mut self.hi] {
            if let CEnd::Const(def) = end {
                by.constant(def);
            }
        }
    }
}

impl Row for DeferredConst {
    fn numbers(&mut self, to: &mut impl Numbers) {
        to.ty(&mut self.input);
    }

    fn moved(&mut self, by: &Moved) {
        by.pats.row(&mut self.pat);
        by.constant(&mut self.def);
    }
}

impl Row for UseSig {
    fn numbers(&mut self, to: &mut impl Numbers) {
        to.types(&mut self.params);
        to.ty(&mut self.result);
        to.types(&mut self.applied);
    }
}

impl Row for (RNode, RNode, u8) {
    fn numbers(&mut self, to: &mut impl Numbers) {
        self.0.numbers(to);
        self.1.numbers(to);
    }
}

impl Row for RNode {
    fn numbers(&mut self, to: &mut impl Numbers) {
        match self {
            RNode::Region(region) => to.region(region),
            RNode::Param(ty) | RNode::Held(ty) => to.ty(ty),
            RNode::Meets(_) => {}
        }
    }
}

/// What an opaque type's body states about it.
struct Hidden {
    id: u32,
    /// The fields of [`super::opaque::Opaque`] of these names.
    hidden: TyId,
    bound_hidden: TyId,
    view_hidden: TyId,
    /// [`super::Typed::hidden_needs`].
    needs: Option<(u32, Vec<(RNode, RNode)>)>,
}

impl Row for Hidden {
    fn numbers(&mut self, to: &mut impl Numbers) {
        to.ty(&mut self.hidden);
        to.ty(&mut self.bound_hidden);
        to.ty(&mut self.view_hidden);
        for (long, short) in self.needs.iter_mut().flat_map(|(_, needs)| needs) {
            long.numbers(to);
            short.numbers(to);
        }
    }
}

impl Row for AsyncFn {
    fn numbers(&mut self, to: &mut impl Numbers) {
        to.ty(&mut self.output);
        to.ty(&mut self.value);
        to.ty(&mut self.body_value);
        to.closure(&mut self.closure);
    }
}

impl Row for Capture {
    fn numbers(&mut self, to: &mut impl Numbers) {
        to.ty(&mut self.root_ty);
        self.tys.iter_mut().for_each(|ty| to.ty(ty));
        to.ty(&mut self.ty);
    }
}

impl Row for ClosureRec {
    fn numbers(&mut self, to: &mut impl Numbers) {
        let captures = self.captures.iter_mut().chain(&mut self.fake_reads);
        captures.for_each(|capture| capture.numbers(to));
        to.ty(&mut self.expected);
        to.ty(&mut self.written);
    }
}

impl Row for ClosureShape {
    fn numbers(&mut self, to: &mut impl Numbers) {
        for ty in [
            &mut self.sig,
            &mut self.ty,
            &mut self.call,
            &mut self.yields,
        ] {
            to.ty(ty);
        }
        to.types(&mut self.fields);
        to.types(&mut self.identity);
        if let Some(witnesses) = &mut self.witnesses {
            to.types(witnesses);
        }
        if let Some(futures) = &mut self.futures {
            to.closure(&mut futures.called);
            to.closure(&mut futures.owning);
        }
        to.closure(&mut self.maker);
    }
}

impl Row for ValueRegion {
    fn numbers(&mut self, to: &mut impl Numbers) {
        match self {
            ValueRegion::Own { id, .. } => to.closure(id),
            ValueRegion::Held { environment } => {
                environment.iter_mut().for_each(|region| to.region(region));
            }
        }
    }
}

/// What a use needs ([`super::Typed::use_needs`]).
type Needs = Vec<(RNode, RNode, u8)>;

/// What a body leaves in the context.
struct Results {
    listed: Listed,
    nodes: Vec<(u32, u32, TyId)>,
    locals: Vec<(u32, TyId)>,
    refs: Vec<(u64, u32)>,
    const_uses: Vec<(u64, (u32, List))>,
    /// Those uses with their owners and roots.
    const_owners: Vec<(u64, u32, u32, u32)>,
    use_needs: Vec<(u64, Needs)>,
    use_sigs: Vec<(u64, UseSig)>,
    object_needs: Vec<(u64, ObjectNeeds)>,
    copy_needs: Vec<(u64, ObjectNeeds)>,
    annotation_norms: Vec<(u64, AnnotationNorm)>,
    field_norms: Vec<(u64, u32)>,
    settled_fields: Vec<((u32, TyId), SettledFields)>,
    clause_norms: Vec<(u32, Vec<ClauseNorm>)>,
    open_inputs: Vec<(u32, Vec<Vec<u32>>)>,
    hidden: Vec<Hidden>,
    futures: Vec<(u32, AsyncFn)>,
    copies: Vec<(TyId, bool)>,
    closures: Vec<ClosureRec>,
    shapes: Vec<ClosureShape>,
    values: Vec<ValueRegion>,
    chains: u64,
    lints: Vec<(UnsafeLint, SiteLint)>,
    next_region: u32,
}

impl Results {
    /// Takes them out of a thread's context. Closures and marks keep their
    /// places there, for those are their numbers.
    fn take(
        cx: &mut Cx<'_>,
        start: &Start,
        notes: Notes,
        lints: Vec<(UnsafeLint, SiteLint)>,
    ) -> Self {
        let listed = Listed::split(cx, start.lengths);
        let out = &cx.out;
        let begin = start.begin;
        Results {
            listed,
            nodes: (notes.nodes.into_iter())
                .map(|(file, node)| (file, node, out.node_types[file as usize][node as usize]))
                .collect(),
            locals: (notes.locals.into_iter())
                .map(|def| (def, out.def_ty[def as usize]))
                .collect(),
            refs: notes.refs,
            const_uses: (notes.const_uses.into_iter())
                .map(|key| (key, out.const_uses[&key]))
                .collect(),
            const_owners: cx.consts.uses_from(start.const_uses).to_vec(),
            use_needs: (notes.use_needs.into_iter())
                .map(|key| (key, out.use_needs[&key].clone()))
                .collect(),
            use_sigs: (notes.use_sigs.into_iter())
                .map(|key| (key, out.use_sigs[&key]))
                .collect(),
            object_needs: (notes.object_needs.into_iter())
                .map(|key| (key, out.object_needs[&key].clone()))
                .collect(),
            copy_needs: (notes.copy_needs.into_iter())
                .map(|key| (key, (*out.copy_needs[&key]).clone()))
                .collect(),
            annotation_norms: (notes.annotation_norms.into_iter())
                .map(|key| (key, out.annotation_norms[&key].clone()))
                .collect(),
            field_norms: (notes.field_norms.into_iter())
                .map(|key| (key, out.field_norms[&key]))
                .collect(),
            settled_fields: (notes.settled_fields.into_iter())
                .map(|key| (key, out.settled_fields[&key].clone()))
                .collect(),
            clause_norms: (notes.clause_norms.into_iter())
                .map(|def| (def, out.clause_norms[&def].clone()))
                .collect(),
            open_inputs: (notes.open_inputs.into_iter())
                .map(|id| (id, out.closures.open_inputs[&id].clone()))
                .collect(),
            hidden: (notes.hidden.into_iter())
                .map(|id| {
                    let decl = &out.opaques.decls[id as usize];
                    Hidden {
                        id,
                        hidden: decl.hidden,
                        bound_hidden: decl.bound_hidden,
                        view_hidden: decl.view_hidden,
                        needs: out.hidden_needs.get(&id).cloned(),
                    }
                })
                .collect(),
            futures: (notes.futures.into_iter())
                .map(|def| (def, out.async_fns[&def]))
                .collect(),
            copies: notes.copies,
            closures: out.closures.recs[begin.closure as usize..].to_vec(),
            shapes: out.types.closures[begin.closure as usize..].to_vec(),
            values: out.value_regions.from(begin.value).to_vec(),
            chains: out.patterns.chains - start.chains,
            lints,
            next_region: cx.next_region,
        }
    }

    fn numbers(&mut self, to: &mut impl Numbers) {
        self.listed.numbers(to);
        self.nodes.iter_mut().for_each(|(.., ty)| to.ty(ty));
        self.locals.iter_mut().for_each(|(_, ty)| to.ty(ty));
        for (_, (_, args)) in &mut self.const_uses {
            to.types(args);
        }
        for (_, needs) in &mut self.use_needs {
            needs.iter_mut().for_each(|need| need.numbers(to));
        }
        self.use_sigs
            .iter_mut()
            .for_each(|(_, sig)| sig.numbers(to));
        for (_, needs) in &mut self.object_needs {
            needs.needs.iter_mut().for_each(|need| need.numbers(to));
        }
        for (_, needs) in &mut self.copy_needs {
            needs.needs.iter_mut().for_each(|need| need.numbers(to));
        }
        for (_, norm) in &mut self.annotation_norms {
            to.ty(&mut norm.ty);
            for (a, b, _) in &mut norm.needs {
                if let NeedRegion::Free(r) = a {
                    to.region(r);
                }
                if let NeedRegion::Free(r) = b {
                    to.region(r);
                }
            }
            for (id, _) in &mut norm.aliased {
                let mut r = Region::var(*id);
                to.region(&mut r);
                if let Some(new_id) = r.as_var() {
                    *id = new_id;
                }
            }
        }
        for ((_, ty), settled) in &mut self.settled_fields {
            to.ty(ty);
            for fty in &mut settled.fields {
                to.ty(fty);
            }
        }
        for (_, norms) in &mut self.clause_norms {
            for norm in norms {
                to.ty(&mut norm.of);
                for (subj, form) in &mut norm.forms {
                    to.ty(subj);
                    to.ty(form);
                }
            }
        }
        for (id, _) in &mut self.open_inputs {
            to.closure(id);
        }
        self.hidden.iter_mut().for_each(|opaque| opaque.numbers(to));
        self.futures
            .iter_mut()
            .for_each(|(_, future)| future.numbers(to));
        self.copies.iter_mut().for_each(|(ty, _)| to.ty(ty));
        self.closures.iter_mut().for_each(|rec| rec.numbers(to));
        self.shapes.iter_mut().for_each(|shape| shape.numbers(to));
        self.values.iter_mut().for_each(|value| value.numbers(to));
    }

    /// Adds them to the crate's context, whose numbers they have.
    fn add(mut self, cx: &mut Cx<'_>, from: Lengths, begin: Begin) {
        let to = Lengths::of(cx);
        let by = |from, to| Move { from, to };
        let defs = cx.k.defs.len();
        let field_norm_move = by(from.field_norm_sets, to.field_norm_sets);
        self.listed.moved(&Moved {
            pats: by(from.pats, to.pats),
            fields: by(from.fields, to.fields),
            alts: by(from.alts, to.alts),
            ranges: by(from.ranges, to.ranges),
            matches: by(from.matches, to.matches),
            arms: by(from.arms, to.arms),
            constants: by(defs + from.pattern_keys, defs + to.pattern_keys),
        });
        let out = &mut cx.out;
        for root in &self.listed.roots {
            (out.patterns.root_of).insert(node_key(root.file, root.node), root.pat);
        }
        for (at, found) in (to.matches as u32..).zip(&self.listed.matches) {
            (out.patterns.match_of).insert(node_key(found.file, found.node), at);
        }
        out.patterns.chains += self.chains;
        for g in &self.listed.closure_goals {
            cx.closure_owed
                .keys
                .insert((g.body, g.def, g.targs.clone().into_boxed_slice()), ());
        }
        self.listed.append(cx);
        let out = &mut cx.out;
        for (file, node, ty) in self.nodes {
            out.node_types[file as usize].set(node as usize, ty);
        }
        let locals = out.def_ty.stated();
        for (def, ty) in self.locals {
            locals[def as usize] = ty;
        }
        cx.refs.since.extend(self.refs);
        out.const_uses.extend(self.const_uses);
        out.use_needs.extend(self.use_needs);
        out.use_sigs.extend(self.use_sigs);
        out.object_needs.extend(self.object_needs);
        out.copy_needs
            .extend(self.copy_needs.into_iter().map(|(k, v)| (k, Arc::new(v))));
        out.annotation_norms.extend(self.annotation_norms);
        for (key, mut set) in self.field_norms {
            field_norm_move.row(&mut set);
            out.field_norms.insert(key, set);
        }
        for (key, mut settled) in self.settled_fields {
            field_norm_move.row(&mut settled.norm);
            out.settled_fields.insert(key, settled);
        }
        out.clause_norms.extend(self.clause_norms);
        out.closures.open_inputs.extend(self.open_inputs);
        for opaque in self.hidden {
            let decl = &mut out.opaques.decls.stated()[opaque.id as usize];
            decl.hidden = opaque.hidden;
            decl.bound_hidden = opaque.bound_hidden;
            decl.view_hidden = opaque.view_hidden;
            out.hidden_needs
                .extend(opaque.needs.map(|needs| (opaque.id, needs)));
        }
        out.async_fns.extend(self.futures);
        for (ty, holds) in self.copies {
            out.records.note_copy(ty, holds);
        }
        for (key, owner, file, root) in self.const_owners {
            cx.consts.record(key, owner, file, root);
        }
        for ((id, rec), shape) in (begin.closure..).zip(self.closures).zip(&self.shapes) {
            // (An async closure's futures have its node, which is its own.)
            if !shape.is_call_future() {
                (out.closures.of_node).insert(node_key(rec.file, rec.node), id);
            }
            out.closures.recs.push(rec);
        }
        out.types.closures.truncate(begin.closure as usize);
        out.types.closures.extend(self.shapes);
        self.values
            .into_iter()
            .for_each(|value| out.value_regions.add(value));
        cx.next_region = self.next_region;
        if let Some(lints) = &mut cx.deprecated {
            lints.add(self.lints);
        }
    }
}

/// A context as the typing of a body begins.
struct Start {
    types: Mark,
    begin: Begin,
    lengths: Lengths,
    const_uses: usize,
    chains: u64,
}

impl Start {
    fn of(cx: &Cx<'_>) -> Self {
        Start {
            types: cx.out.types.mark(),
            begin: begin(cx),
            lengths: Lengths::of(cx),
            const_uses: cx.consts.use_count(),
            chains: cx.out.patterns.chains,
        }
    }
}

fn begin(cx: &Cx<'_>) -> Begin {
    Begin {
        closure: cx.out.closures.recs.len() as u32,
        value: cx.out.value_regions.len(),
    }
}

/// A body typed ahead.
struct Body {
    /// Its thread's copy, by its place in [`Ahead::copies`], and whether the
    /// thread types others in it.
    copy: usize,
    kept: bool,
    start: Start,
    types: Added,
    /// What it leaves, unless it is typed again.
    results: Option<Results>,
}

/// What the threads have in common.
struct Ahead<'a> {
    /// The context that they copy.
    latest: Mutex<Arc<Cx<'a>>>,
    /// For each copy the numbers of its types in the crate.
    copies: Mutex<Vec<Carried>>,
    alone: AtomicBool,
}

/// A thread's context.
struct Copy<'a> {
    cx: Cx<'a>,
    scratch: Scratch,
    at: usize,
    census: Census,
}

fn census(cx: &Cx<'_>) -> Census {
    let mut census = Census::default();
    cx.count(&mut census);
    census
}

impl<'a> Ahead<'a> {
    fn copy(&self) -> Copy<'a> {
        let latest = Arc::clone(&self.latest.lock().unwrap_or_else(PoisonError::into_inner));
        let mut cx = (*latest).clone();
        cx.ahead = Some(Box::default());
        let mut copies = self.copies.lock().unwrap_or_else(PoisonError::into_inner);
        copies.push(Carried::new(&cx.out.types, begin(&cx)));
        Copy {
            census: census(&cx),
            cx,
            scratch: Scratch::default(),
            at: copies.len() - 1,
        }
    }

    /// Has the threads go on with the context `cx`, in which the bodies
    /// before `next` are typed.
    fn publish(&self, cx: &mut Cx<'a>, next: u32) {
        cx.refs.share_if_large();
        let mut cx = cx.clone_for_body_ahead();
        cx.leaks.next = next;
        *self.latest.lock().unwrap_or_else(PoisonError::into_inner) = Arc::new(cx);
    }
}

impl Copy<'_> {
    fn body(&mut self, def: u32) -> Body {
        let cx = &mut self.cx;
        let start = Start::of(cx);
        let typed = cx.check_item(&mut self.scratch, def);
        self.finish(start, typed)
    }

    fn initializer(&mut self, def: u32) -> Body {
        let cx = &mut self.cx;
        let start = Start::of(cx);
        cx.out.library_types.body = cx.out.types.len() as u32;
        let typed = super::body::check_initializer(cx, &mut self.scratch, def);
        self.finish(start, typed)
    }

    fn finish(&mut self, start: Start, typed: Result<(), TypeError>) -> Body {
        let cx = &mut self.cx;
        let notes = cx.ahead.as_deref_mut().map(std::mem::take);
        let notes = notes.unwrap_or_default();
        let lints = (cx.deprecated.as_mut()).map_or(Vec::new(), SiteLints::take);
        let before = std::mem::replace(&mut self.census, census(cx));
        // An imported closure has the number that its first use gives it.
        let own = &cx.out.closures.recs[start.begin.closure as usize..];
        let imports = own.iter().any(|rec| rec.origin.is_some());
        let kept = typed.is_ok() && self.census.numbers == before.numbers && !imports;
        let ok = kept && self.census == before && !notes.refused.load(Relaxed);
        let types = cx.out.types.added(start.types);
        let results = ok.then(|| Results::take(cx, &start, notes, lints));
        if results.is_none() {
            cx.leaks.settle();
        }
        Body {
            copy: self.at,
            kept,
            start,
            types,
            results,
        }
    }
}

impl<'a> Cx<'a> {
    /// The threads to type `bodies` functions with.
    pub(super) fn body_threads(&self, bodies: usize, threads: Threads) -> Threads {
        // The views show the order of what the bodies do.
        let view = self.semantics
            || self.types_view
            || self.constants_view
            || self.patterns_view
            || self.generic_semantics;
        match view {
            true => Threads::ONE,
            false => threads.for_load(bodies, BODIES),
        }
    }

    /// Whether constant/static initializer `def` is a single trivial literal or
    /// path expression that takes microseconds to type-check and is not worth
    /// cloning the context across worker threads.
    fn is_trivial_initializer(&self, def: u32) -> bool {
        if self.k.foreign.contains_key(&def) {
            return true;
        }
        let (file, _, item) = self.item_of(def);
        let value = match item.kind {
            crate::syntax::ItemKind::Const { value, .. }
            | crate::syntax::ItemKind::Static { value, .. } => value,
            _ => return false,
        };
        let Some(value) = value else {
            return true;
        };
        let ast = &self.k.files[file as usize].ast;
        match ast.node(value).kind {
            crate::syntax::Kind::Literal(_)
            | crate::syntax::Kind::Name
            | crate::syntax::Kind::Path { .. } => true,
            crate::syntax::Kind::Unary { operand, .. } => {
                matches!(ast.node(operand).kind, crate::syntax::Kind::Literal(_))
            }
            crate::syntax::Kind::Group(inner) => {
                matches!(ast.node(inner).kind, crate::syntax::Kind::Literal(_))
            }
            _ => false,
        }
    }

    /// The threads to type `defs` constant and static initializers with.
    pub(super) fn init_threads(&self, defs: &[u32], threads: Threads) -> Threads {
        let view = self.semantics
            || self.types_view
            || self.constants_view
            || self.patterns_view
            || self.generic_semantics;
        if view {
            return Threads::ONE;
        }
        let non_trivial = defs
            .iter()
            .filter(|&&def| !self.is_trivial_initializer(def))
            .count();
        threads.for_load(non_trivial, INIT_BODIES)
    }

    /// Types the bodies of `defs`, all that are left, on several threads.
    /// An error comes with the definition it is found in.
    pub(super) fn check_ahead(
        &mut self,
        scratch: &mut Scratch,
        defs: &[u32],
        (threads, report): (Threads, &mut Report<'_>),
    ) -> Result<(), (u32, TypeError)> {
        let fail = |def| move |error| (def, error);
        let (first, rest) = defs.split_at(defs.len() / FIRST);
        for &def in first {
            let checked = self.check_item(scratch, def);
            report(self).and(checked).map_err(fail(def))?;
        }
        let Some(&next) = rest.first() else {
            return Ok(());
        };
        self.refs.share();
        let mut latest = self.clone_for_body_ahead();
        latest.leaks.next = next;
        let ahead = Ahead {
            latest: Mutex::new(Arc::new(latest)),
            copies: Mutex::default(),
            alone: AtomicBool::new(false),
        };
        let k = self.k;
        let mut copies = 0;
        let res = in_order(
            threads,
            rest.len(),
            || None,
            |copy: &mut Option<Copy<'a>>, at, body: &mut Option<Body>| {
                let def = rest[at];
                if k.defs[def as usize].kind == DefKind::Function && !ahead.alone.load(Relaxed) {
                    let c = copy.get_or_insert_with(|| ahead.copy());
                    let typed = c.body(def);
                    if !typed.kept {
                        *copy = None;
                    }
                    *body = Some(typed);
                }
            },
            |at, body| {
                let def = rest[at];
                let mut body = body.take();
                // An earlier body's proof or constant may have had this one
                // typed.
                if !self.leaks.early.contains_key(&def)
                    && let Some(body) = &mut body
                    && self.settle(&ahead, body)
                {
                    return report(self).map_err(fail(def));
                }
                let numbers = census(self).numbers;
                let closures = self.out.closures.recs.len();
                let checked = self.check_item(scratch, def);
                report(self).and(checked).map_err(fail(def))?;
                let Some(body) = body else {
                    return Ok(());
                };
                if body.kept {
                    let mut all = ahead.copies.lock().unwrap_or_else(PoisonError::into_inner);
                    all[body.copy].typed_again(&mut self.out.types, &body.types);
                }
                let imports = |cx: &Self| {
                    let new = &cx.out.closures.recs[closures..];
                    new.iter().any(|rec| rec.origin.is_some())
                };
                if numbers != census(self).numbers || imports(self) {
                    copies += 1;
                    match copies <= COPIES {
                        true => ahead.publish(self, def + 1),
                        false => ahead.alone.store(true, Relaxed),
                    }
                }
                Ok(())
            },
        );
        drop(ahead);
        self.refs.rejoin();
        res
    }

    /// Types the constant and static initializers `defs` on several threads.
    pub(super) fn check_initializers_ahead(
        &mut self,
        scratch: &mut Scratch,
        defs: &[u32],
        (threads, report): (Threads, &mut Report<'_>),
    ) -> Result<(), TypeError> {
        let (first, rest) = defs.split_at(defs.len() / FIRST);
        for &def in first {
            if !self.anon.checked.contains_key(&def) {
                self.out.library_types.body = self.out.types.len() as u32;
                let checked = super::body::check_initializer(self, scratch, def);
                report(self).and(checked)?;
                self.anon.checked.insert(def, ());
            }
        }
        let Some(&next) = rest.first() else {
            return Ok(());
        };
        self.refs.share();
        let mut latest = self.clone_for_body_ahead();
        latest.leaks.next = next;
        let ahead = Ahead {
            latest: Mutex::new(Arc::new(latest)),
            copies: Mutex::default(),
            alone: AtomicBool::new(false),
        };
        let mut copies = 0;
        let res = in_order(
            threads,
            rest.len(),
            || None,
            |copy: &mut Option<Copy<'a>>, at, body: &mut Option<Body>| {
                let def = rest[at];
                if !ahead.alone.load(Relaxed) {
                    let c = copy.get_or_insert_with(|| ahead.copy());
                    if c.cx.anon.checked.contains_key(&def) {
                        *body = None;
                        return;
                    }
                    let typed = c.initializer(def);
                    if !typed.kept {
                        *copy = None;
                    }
                    *body = Some(typed);
                }
            },
            |at, body| {
                let def = rest[at];
                let mut body = body.take();
                if self.anon.checked.contains_key(&def) {
                    return Ok(());
                }
                if !self.leaks.early.contains_key(&def)
                    && let Some(body) = &mut body
                    && self.settle(&ahead, body)
                {
                    self.anon.checked.insert(def, ());
                    return report(self);
                }
                let numbers = census(self).numbers;
                let closures = self.out.closures.recs.len();
                self.out.library_types.body = self.out.types.len() as u32;
                let checked = super::body::check_initializer(self, scratch, def);
                report(self).and(checked)?;
                self.anon.checked.insert(def, ());
                let Some(body) = body else {
                    return Ok(());
                };
                if body.kept {
                    let mut all = ahead.copies.lock().unwrap_or_else(PoisonError::into_inner);
                    all[body.copy].typed_again(&mut self.out.types, &body.types);
                }
                let imports = |cx: &Self| {
                    let new = &cx.out.closures.recs[closures..];
                    new.iter().any(|rec| rec.origin.is_some())
                };
                if numbers != census(self).numbers || imports(self) {
                    copies += 1;
                    match copies <= COPIES {
                        true => ahead.publish(self, def + 1),
                        false => ahead.alone.store(true, Relaxed),
                    }
                }
                Ok(())
            },
        );
        drop(ahead);
        self.refs.rejoin();
        res
    }

    /// Takes over what `body` left on its thread. Returns false, with
    /// nothing done, if it has to be typed here.
    fn settle(&mut self, ahead: &Ahead<'_>, body: &mut Body) -> bool {
        let Some(mut results) = body.results.take() else {
            return false;
        };
        let mut copies = ahead.copies.lock().unwrap_or_else(PoisonError::into_inner);
        let carried = &mut copies[body.copy];
        let to = begin(self);
        let types = &mut self.out.types;
        // The flags of a closure's type are derived from its shape.
        types.closures.extend_from_slice(&results.shapes);
        let known = carried.carry(types, &body.types, (body.start.begin, to), &mut |known| {
            results.numbers(known);
        });
        if !known {
            types.closures.truncate(to.closure as usize);
            return false;
        }
        results.numbers(&mut Renumber(carried, types));
        drop(copies);
        results.add(self, body.start.lengths, to);
        #[cfg(test)]
        tests::TAKEN.set(tests::TAKEN.get() + 1);
        true
    }
}

impl Leaks {
    /// Ends what a body typed ahead left open.
    fn settle(&mut self) {
        self.active.clear();
        self.found.clear();
        self.records.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::configuration::Config;
    use crate::expand::expand_crate;
    use crate::expand::tests::Memory;
    use crate::names::RootSource;
    use crate::types::{Typed, check_crate};

    thread_local! {
        /// How many bodies this thread took over from others.
        pub(super) static TAKEN: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    }

    /// The declarations that the bodies share.
    const SHARED: &str = "#[derive(Clone, Copy)] pub struct Pair<T>(pub T, pub T);
pub trait Wide { type Unit; const WIDTH: usize; fn wide(&self) -> usize { Self::WIDTH } }
pub struct Held<'a, T: Wide + 'a>(pub &'a T, pub T::Unit);
pub struct By<'a>(pub &'a u8);
pub trait Reads<'a> {}
impl<'a, 'b: 'a> Reads<'a> for By<'b> {}
fn unit<'a, T: Wide + 'a>(v: &'a T, unit: T::Unit) -> (&'a T, T::Unit) { (v, unit) }
pub trait Show { fn show(&self) -> usize; }
fn call<F: Fn(usize) -> usize>(f: F, v: usize) -> usize { f(v) }
";

    /// Bodies whose results are of every kind, some of which ask for what
    /// another decides.
    const BODIES: &str = "pub struct Row@(pub u8, pub [u8; @ + 1]);
impl Wide for Row@ { type Unit = [u16; @ + 1]; const WIDTH: usize = @ + 1; }
pub const LOW@: usize = @ + 1;
pub fn closes@(row: &mut Row@, v: usize) -> usize {
    let twice = |v: usize| v * 2 + row.wide();
    let add = move |by| v + by;
    call(&twice, 1) + call(add, v) + call(|v| v + twice(v), Row@::WIDTH)
}
pub fn matches@(more: Option<(usize, u8)>) -> usize {
    let Some((held, _)) = more else { return 0 };
    if let Some((v, _)) = more && let 3..=9 = v + held { return LOW@; }
    match more {
        Some((LOW@, _)) => 1,
        Some((LOW#..=900, _)) => 2,
        Some((v @ (1000..=2000 | 3000), _)) if v != 1500 => v,
        Some((_, last)) => last as usize,
        None => <Row# as Wide>::WIDTH,
    }
}
pub fn copies@(pair: Pair<&u8>, text: &str) -> *const u8 {
    let copy = pair;
    let Pair(a, _) = copy;
    if *a == *pair.1 { a } else { text as *const str as *const u8 }
}
pub fn holds@<'a>(row: &'a Row@, of: [u16; @ + 1]) -> Held<'a, Row@> {
    let (row, unit) = unit(row, of);
    Held(row, unit)
}
pub fn reads@<'a>(row: &'a Row@) -> impl Reads<'a> { By(&row.0) }
pub fn lends@<'a, T: Wide>(row: &'a T) -> impl Fn() -> usize + 'a { move || row.wide() }
pub fn hidden@() -> impl Fn(usize) -> usize + Copy { let by = @; move |v| v + by }
pub fn asks@(v: usize) -> usize { let f = hidden#(); let g = f; call(f, v) + call(g, v) }
pub fn sized@() -> usize { let list = [const { @ + 2usize }; size#()]; list[0] }
pub const fn size@() -> usize { @ + 1 }
";

    /// What one body alone has.
    const LAST: &str = "pub fn last<T: Clone>(pair: Pair<T>) -> Pair<T> {
    let _none: Option<&dyn Show> = None;
    pair
}
";

    fn typed(source: &str, threads: Threads) -> Result<Typed, String> {
        let root = RootSource {
            text: source.into(),
            path: "<stdin>".into(),
            identity: None,
        };
        let expanded = expand_crate(
            root,
            "<anon>".into(),
            &mut Memory::default(),
            &Config::course(&[]),
            None,
            Default::default(),
            &[],
        )
        .map_err(|error| error.message.to_string())?;
        let views = (false, false, false, false);
        let expanded = Box::leak(Box::new(expanded));
        let lints = &mut |_, _: &_| Ok(());
        check_crate(
            expanded,
            (false, true),
            views,
            |_, _, _, _, _| Ok(None),
            lints,
            (None, (false, false)),
            threads,
        )
        .map(|(typed, _)| typed)
        .map_err(|error| format!("{}: {}", error.offset, error.message))
    }

    /// The crate of `count` bodies of each kind.
    fn source(count: usize) -> String {
        let body = |n: usize| {
            let other = (n * 7 + 5) % count;
            (BODIES
                .replace("v @ (", "v \0 (")
                .replace('@', &n.to_string()))
            .replace('\0', "@")
            .replace('#', &other.to_string())
        };
        SHARED.to_owned() + &(0..count).map(body).collect::<String>() + LAST
    }

    /// Whatever is no cache holds as much, however many threads type the
    /// bodies: nothing that one leaves is forgotten.
    #[test]
    fn every_table_holds_what_one_thread_leaves() {
        let source = source(40);
        let sizes = |threads| {
            let typed = typed(&source, threads).expect("the crate types");
            let mut sizes = Vec::new();
            typed.sizes(&mut sizes);
            let types = &typed.types;
            let kinds: Vec<_> = (0..types.len() as TyId).map(|ty| types.kind(ty)).collect();
            (sizes, kinds)
        };
        let one = sizes(Threads::ONE);
        for threads in [2, 5] {
            TAKEN.set(0);
            let several = sizes(Threads::exactly(threads));
            let taken = TAKEN.get();
            // The others ask for constants and hidden types of later bodies.
            assert!(taken > 150, "{taken} bodies with {threads} threads");
            for (one, several) in one.0.iter().zip(&several.0) {
                assert_eq!(one, several, "with {threads} threads");
            }
            assert!(one.1 == several.1, "types with {threads} threads");
        }
    }

    #[test]
    fn the_first_error_is_that_of_one_thread() {
        let mut source = source(20);
        for (at, wrong) in [(12, "true"), (15, "'c'")] {
            let size = format!("size{at}() -> usize {{ ");
            source = source.replace(&size, &format!("{size}let _: usize = {wrong}; "));
        }
        let error = |threads| typed(&source, threads).err().expect("an error");
        let one = error(Threads::ONE);
        let wrong = source.find("true; ").expect("the first wrong value");
        assert!(one.starts_with(&format!("{wrong}: ")), "{one}");
        for threads in [2, 5] {
            assert_eq!(error(Threads::exactly(threads)), one);
        }
    }

    #[test]
    fn initializers_ahead_and_first_error_match_one_thread() {
        use std::fmt::Write;
        let mut src = String::from(
            "pub struct Card { pub a: usize, pub b: u32, pub name: &'static str }\n\
             pub const BASE: Card = Card { a: 7, b: 11, name: \"base\" };\n",
        );
        for i in 0..80usize {
            let _ = writeln!(
                src,
                "pub const C{i}: usize = {i} * 3 + 1;\n\
                 pub static S{i}: Card = Card {{ a: C{i}, b: {i}u32, ..BASE }};"
            );
        }
        let sizes = |threads| {
            let typed = typed(&src, threads).expect("initializers type");
            let mut sizes = Vec::new();
            typed.sizes(&mut sizes);
            let types = &typed.types;
            let kinds: Vec<_> = (0..types.len() as TyId).map(|ty| types.kind(ty)).collect();
            (sizes, kinds)
        };
        let one = sizes(Threads::ONE);
        for threads in [2, 5] {
            let several = sizes(Threads::exactly(threads));
            assert_eq!(one.0, several.0, "sizes with {threads} threads");
            assert!(one.1 == several.1, "types with {threads} threads");
        }
        let bad = src
            .replace("C55: usize = 55 * 3 + 1;", "C55: usize = true;")
            .replace("C60: usize = 60 * 3 + 1;", "C60: usize = 'x';");
        let err_one = typed(&bad, Threads::ONE).err().expect("type error");
        let at = bad.find("true;").expect("first error");
        assert!(err_one.starts_with(&format!("{at}: ")), "{err_one}");
        for threads in [2, 5] {
            assert_eq!(
                typed(&bad, Threads::exactly(threads)).err().unwrap(),
                err_one
            );
        }
    }

    #[test]
    fn initializers_use_parallel_threads_without_functions() {
        use std::fmt::Write;
        let mut src = String::from(
            "pub struct Item { pub a: usize, pub b: u32 }\n\
             pub const BASE: Item = Item { a: 7, b: 11 };\n",
        );
        for i in 0..600usize {
            let _ = writeln!(
                src,
                "pub const C{i}: usize = {i} * 3 + 1;\n\
                 pub static S{i}: Item = Item {{ a: C{i}, b: {i}u32, ..BASE }};"
            );
        }
        let sizes = |threads| {
            let typed = typed(&src, threads).expect("initializer-only crate types");
            let mut sizes = Vec::new();
            typed.sizes(&mut sizes);
            let types = &typed.types;
            let kinds: Vec<_> = (0..types.len() as TyId).map(|ty| types.kind(ty)).collect();
            (sizes, kinds)
        };
        let one = sizes(Threads::ONE);
        TAKEN.set(0);
        // Non-exact `up_to(4)` previously got shadowed to `Threads::ONE` when
        // the crate had fewer than `BODIES` functions.
        let par = sizes(Threads::up_to(4));
        let taken = TAKEN.get();
        assert!(taken > 400, "expected parallel initializers, took {taken}");
        assert_eq!(one.0, par.0);
        assert!(one.1 == par.1);
    }

    #[test]
    fn carried_tables_and_dropped_caches_match_one_thread() {
        use std::fmt::Write;
        // Exercises projected fields (`field_norm_sets`/`field_norms`/
        // `settled_fields`), projected lifetime clauses (`clause_norms`),
        // closures with open inputs and deferred `Owed` obligations,
        // trait-object unsizing (`object_needs` / `Objects::containers`),
        // conditional `Copy` (`copy_needs`), `let` annotation projection
        // normalization (`annotation_norms`), `ItemBounds`, and `DeclProofs`.
        let mut src = String::from(
            "pub trait Base { fn base(&self) -> usize; }\n\
             pub trait Sub: Base { type Out; fn sub(&self) -> Self::Out; }\n\
             pub struct Wrap<T: Sub> { pub out: T::Out }\n\
             #[derive(Clone, Copy)] pub struct CopyBox<T>(pub T);\n\
             fn use_dyn(x: &dyn Base) -> usize { x.base() }\n\
             fn apply_open<F: Fn(usize) -> usize>(f: F, x: usize) -> usize { f(x) }\n\
             fn need_outlives<'a, T: Sub>(x: &'a T::Out) -> &'a T::Out where T::Out: 'a { x }\n",
        );
        for i in 0..48usize {
            let _ = writeln!(
                src,
                "pub struct Item{i}(pub usize);\n\
                 impl Base for Item{i} {{ fn base(&self) -> usize {{ self.0 + {i} }} }}\n\
                 impl Sub for Item{i} {{ type Out = usize; fn sub(&self) -> usize {{ self.0 }} }}\n\
                 pub fn check_proj_{i}<'a>(w: &'a Wrap<Item{i}>, it: &'a Item{i}) -> usize {{\n\
                     let ann: <Item{i} as Sub>::Out = w.out;\n\
                     let out_ref = need_outlives::<Item{i}>(&w.out);\n\
                     let cb = CopyBox(ann);\n\
                     let cb2 = cb;\n\
                     let obj: &dyn Base = it;\n\
                     let closed = apply_open(|x| x + cb.0 + cb2.0 + *out_ref, {i});\n\
                     closed + use_dyn(obj)\n\
                 }}\n\
                 pub fn check_opaque_{i}(v: usize) -> impl Base {{\n\
                     Item{i}(v + {i})\n\
                 }}\n\
                 pub fn check_clause_{i}<'a, T: Sub<Out = usize>>(x: &'a T, v: &'a T::Out) -> usize where T::Out: 'a {{\n\
                     let r = need_outlives::<T>(v);\n\
                     use_dyn(x) + *r + {i}\n\
                 }}"
            );
        }
        let sizes = |threads| {
            let typed = typed(&src, threads).expect("extended ahead crate types");
            let mut sizes = Vec::new();
            typed.sizes(&mut sizes);
            let types = &typed.types;
            let kinds: Vec<_> = (0..types.len() as TyId).map(|ty| types.kind(ty)).collect();
            (sizes, kinds)
        };
        let one = sizes(Threads::ONE);
        for threads in [2, 5] {
            TAKEN.set(0);
            let several = sizes(Threads::exactly(threads));
            let taken = TAKEN.get();
            assert!(
                taken > 100,
                "expected most bodies to settle in parallel, took {taken} with {threads} threads"
            );
            assert_eq!(one.0, several.0, "sizes with {threads} threads");
            assert!(one.1 == several.1, "types with {threads} threads");
        }
    }
}
