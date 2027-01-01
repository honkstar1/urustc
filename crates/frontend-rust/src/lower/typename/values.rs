//! The constant arguments in a type's name.

use super::Names;
use crate::names::PRIMITIVES;
use crate::types::ty::{TyId, TyKind};

impl Names<'_> {
    /// A constant argument's value of type `ty`, as rustc spells it: each
    /// integer type's last (and first negative) value by its name.
    pub(super) fn constant(&mut self, ty: TyId, bits: u128) {
        let types = &self.typed.types;
        let TyKind::Prim(p) = types.kind(ty) else {
            return self.out.push('_');
        };
        let name = PRIMITIVES[p as usize];
        let text = match name {
            "bool" => (bits != 0).to_string(),
            "char" => match char::from_u32(bits as u32) {
                Some(c) => format!("{c:?}"),
                None => "_".to_owned(),
            },
            _ => {
                let unused = 128 - 8 * self.typed.layouts.get(ty).size as u32;
                let most = u128::MAX >> unused;
                let signed = name.starts_with('i');
                match bits & most {
                    last if last == if signed { most >> 1 } else { most } => format!("{name}::MAX"),
                    first if signed && first == (most >> 1) + 1 => format!("{name}::MIN"),
                    bits if signed => ((bits << unused) as i128 >> unused).to_string(),
                    bits => bits.to_string(),
                }
            }
        };
        self.out.push_str(&text);
    }
}
