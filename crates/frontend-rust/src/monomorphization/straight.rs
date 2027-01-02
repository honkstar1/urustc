//! Bodies that the compiler writes itself: of one block, without a branch.

use crate::bodies::{
    Block, Bodies, BodyKind, BodyRecord, Local, Place, ProjKind, Projection, Role, Rvalue, Stmt,
    StmtKind, Term, Value,
};
use crate::names::NONE;
use crate::types::ty::{self, TyId};

/// A body of one block.
pub(super) struct Straight<'b> {
    pub(super) b: &'b mut Bodies,
    record: BodyRecord,
}

impl<'b> Straight<'b> {
    /// A body of `def` at `source` with signature `signature`, its
    /// parameters `params` the first locals.
    pub(super) fn new(
        b: &'b mut Bodies,
        (def, source): (u32, (u32, u32)),
        (signature, params, result): (TyId, &[TyId], TyId),
    ) -> Self {
        let kind = BodyKind::Function { signature };
        let mut maker = Self::of(b, (def, source), (kind, result));
        for (at, &ty) in (0..).zip(params) {
            maker.parameter(at, ty);
        }
        maker
    }

    /// A body of `kind` of `def` at `source` that gives a `result`.
    pub(super) fn of(
        b: &'b mut Bodies,
        (def, source): (u32, (u32, u32)),
        (kind, result): (BodyKind, TyId),
    ) -> Self {
        let record = BodyRecord {
            kind,
            def,
            result,
            source,
            locals: b.locals.len() as u32,
            values: b.values.len() as u32,
            stmts: b.stmts.len() as u32,
            blocks: b.blocks.len() as u32,
            projections: b.projections.len() as u32,
            closure: NONE,
            inline: NONE,
        };
        Straight { b, record }
    }

    /// The future `result` that owns the async closure of type `closure`
    /// at `place`, over the call's `inputs`.
    pub(super) fn owning(
        &mut self,
        (closure, place): (TyId, Place),
        mut inputs: Vec<u32>,
        result: TyId,
    ) -> u32 {
        inputs.push(self.value(closure, Rvalue::Read(place)));
        let args = self.args(&inputs);
        let variant = NONE;
        self.value(result, Rvalue::Aggregate { variant, args })
    }

    fn push(&mut self, kind: StmtKind) {
        let source = self.record.source.1;
        self.b.stmts.push(Stmt { kind, source });
    }

    fn parameter(&mut self, at: u32, ty: TyId) {
        self.b.locals.push(Local {
            ty,
            role: Role::Parameter(at),
            def: NONE,
            parent: at.checked_sub(1).unwrap_or(NONE),
            source: self.record.source.1,
            mutable: false,
            known: crate::bodies::Known::Defined,
        });
        self.push(StmtKind::Live(at));
    }

    pub(super) fn value(&mut self, ty: TyId, rvalue: Rvalue) -> u32 {
        let id = self.b.values.len() as u32 - self.record.values;
        self.b.values.push(Value { ty, rvalue });
        self.push(StmtKind::Value(id));
        id
    }

    pub(super) fn project(&mut self, ty: TyId, base: Place, kind: ProjKind) -> Place {
        let id = self.b.projections.len() as u32 - self.record.projections;
        self.b.projections.push(Projection { ty, base, kind });
        self.push(StmtKind::Project(id));
        Place::Projection(id)
    }

    pub(super) fn args(&mut self, inputs: &[u32]) -> u32 {
        let at = self.b.args.len() as u32;
        self.b.args.push(inputs.len() as u32);
        self.b.args.extend_from_slice(inputs);
        at
    }

    /// Ends the body, which gives `value`.
    pub(super) fn finish(self, value: u32) -> u32 {
        let term = match self.record.result {
            ty::NEVER => Term::Unreachable,
            _ => Term::Return(value),
        };
        self.b.blocks.push(Block {
            first: self.record.stmts,
            end: self.b.stmts.len() as u32,
            term,
            source: self.record.source.1,
        });
        self.b.bodies.push(self.record);
        self.b.bodies.len() as u32 - 1
    }
}
