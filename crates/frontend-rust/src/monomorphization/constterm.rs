//! The value of a const parameter of aggregate type (`adt_const_params`).
//!
//! A scalar argument is written into the copied body that reads it
//! ([`Walk::scalar`]). An aggregate one is a constant of its own, as if the
//! program named `const VALUE: Options = Options { .. };`: a body that
//! builds it from its variant and fields, one per value. What reads
//! constants then reads it, in functions and in other constants, and a
//! borrow of it is a promoted one.

use super::straight::Straight;
use super::{Frame, Walk};
use crate::bodies::{BodyKind, Rvalue};
use crate::lower::{LResult, LowerError};
use crate::names::NONE;
use crate::types::ty::{self, TyId, TyKind};
use crate::types::{Bits, InitKind, Scalar};

impl Walk<'_> {
    /// Lets value `v` of body `body` read const parameter `def`, whose
    /// argument is the aggregate value term `term`.
    pub(super) fn term_constant(
        &mut self,
        body: u32,
        v: usize,
        (def, term): (u32, TyId),
    ) -> LResult<Option<Frame>> {
        let term = self.typed.types.erase_regions(term);
        let sargs = self.typed.types.intern_list(&[term]);
        let ident = (NONE, sargs, false);
        if self.known_constant(v, ident) {
            return Ok(None);
        }
        let (ty, bits) = (self.typed.types.as_value(term)).expect("an argument is a value");
        let source = self.b.bodies[body as usize].source;
        let mut parts = Vec::new();
        self.term_parts((ty, bits), &mut parts)
            .map_err(|e| LowerError::new(e.file, e.offset, e.message))?;
        let kind = BodyKind::Initializer(InitKind::Const);
        let mut maker = Straight::of(self.b, (def, source), (kind, ty));
        // The parts of an aggregate precede it.
        let mut built = Vec::new();
        for (ty, part) in parts {
            let rvalue = match part {
                Part::Scalar(scalar) => {
                    maker.b.scalars.push(scalar);
                    Rvalue::Scalar(maker.b.scalars.len() as u32 - 1)
                }
                Part::Aggregate { fields: 0, .. } if ty == ty::UNIT => Rvalue::Unit,
                Part::Aggregate { variant, fields } => {
                    let fields = built.split_off(built.len() - fields);
                    let args = maker.args(&fields);
                    Rvalue::Aggregate { variant, args }
                }
            };
            let value = maker.value(ty, rvalue);
            built.push(value);
        }
        let at = maker.finish(built[0]);
        let key = self.const_body(def, sargs, at)?;
        self.const_keys.insert(ident, key);
        self.b.values[v].rvalue = Rvalue::Constant(key);
        self.queue_const(at);
        Ok(None)
    }

    /// Appends the scalars and aggregates that the value `bits` of type
    /// `ty` is built of, each after its own parts.
    fn term_parts(
        &mut self,
        (ty, bits): (TyId, u128),
        out: &mut Vec<(TyId, Part)>,
    ) -> crate::types::TResult<()> {
        let fields: Vec<TyId> = match self.typed.types.kind(ty) {
            TyKind::Tuple(items) => self.typed.types.list(items).to_vec(),
            TyKind::Array { elem, .. } => vec![elem],
            TyKind::Adt { .. } => Vec::new(),
            _ => {
                out.push((ty, Part::Scalar(scalar(ty, bits))));
                return Ok(());
            }
        };
        let (variant, values) = self.typed.types.aggregate(bits as u32);
        let values = values.to_vec();
        let mut own = variant;
        if variant != NONE {
            self.typed.instantiate_own_records()?;
            own = self.typed.adts.variant_in(ty, variant);
        }
        for (at, &value) in values.iter().enumerate() {
            let field = match (variant, self.typed.types.kind(ty)) {
                (NONE, TyKind::Array { .. }) => fields[0],
                (NONE, _) => fields[at],
                _ => self.typed.adts.variant_fields(own)[at].ty,
            };
            self.term_parts((field, value), out)?;
        }
        let fields = values.len();
        let variant = own;
        out.push((ty, Part::Aggregate { variant, fields }));
        Ok(())
    }
}

/// One step of building a value: a scalar, or an aggregate of the last
/// `fields` values built.
enum Part {
    Scalar(Scalar),
    Aggregate { variant: u32, fields: usize },
}

/// The scalar of type `ty` with the value `bits`.
pub(super) fn scalar(ty: TyId, bits: u128) -> Scalar {
    match ty {
        ty::BOOL => Scalar::Bool(bits != 0),
        ty::CHAR => Scalar::Char(char::from_u32(bits as u32).unwrap_or('\0')),
        _ => Scalar::Integer(Bits::new(bits)),
    }
}
