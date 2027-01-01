//! The constant arguments in a type's name.

use super::Names;
use crate::names::{NONE, PRIMITIVES};
use crate::syntax::Shape;
use crate::types::ty::{self, TyId, TyKind};

impl Names<'_> {
    /// A constant argument's value of type `ty`: its bits, or the number of
    /// its aggregate. rustc spells the values as an expression would, each
    /// integer type's last (and first negative) value by its name and an
    /// array of bytes as the string it is.
    pub(super) fn constant(&mut self, ty: TyId, bits: u128) {
        let types = &self.typed.types;
        let TyKind::Prim(p) = types.kind(ty) else {
            return self.aggregate(ty, bits);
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

    /// The value of aggregate type `ty` with the number `index`.
    fn aggregate(&mut self, ty: TyId, index: u128) {
        let typed = self.typed;
        let (variant, values) = typed.types.aggregate(index as u32);
        match typed.types.kind(ty) {
            TyKind::Array { elem: ty::U8, .. } => {
                let bytes: Vec<u8> = values.iter().map(|&bits| bits as u8).collect();
                self.out
                    .push_str(&format!("*b\"{}\"", bytes.escape_ascii()));
            }
            TyKind::Array { elem, .. } => {
                self.out.push('[');
                self.values(values.iter().map(|&bits| (elem, bits)));
                self.out.push(']');
            }
            TyKind::Tuple(items) => {
                self.out.push('(');
                let items = typed.types.list(items);
                self.values(items.iter().copied().zip(values.iter().copied()));
                self.out
                    .push_str(if values.len() == 1 { ",)" } else { ")" });
            }
            TyKind::Adt { .. } if variant != NONE => self.variant(ty, variant, values),
            _ => self.out.push('_'),
        }
    }

    /// The values of `items`, separated by commas.
    fn values(&mut self, items: impl Iterator<Item = (TyId, u128)>) {
        for (at, (ty, bits)) in items.enumerate() {
            self.out.push_str(if at > 0 { ", " } else { "" });
            self.constant(ty, bits);
        }
    }

    /// The variant `variant` of `ty`, a struct or an enum, with `values`.
    fn variant(&mut self, ty: TyId, variant: u32, values: &[u128]) {
        let adts = &self.typed.adts;
        let record = adts.variants[variant as usize];
        self.ty(ty, &[]);
        if adts.adts[record.adt as usize].is_enum {
            // (Its definition and its constructor's have the same name.)
            let named = adts.variant_of.iter().filter(|&(_, &at)| at == variant);
            let def = named.map(|(&def, _)| def).min();
            let name = def.map_or("_", |def| self.k.name(self.k.defs[def as usize].name));
            self.out.push_str("::");
            self.out.push_str(name);
        }
        let own = adts.variant_in(ty, variant);
        let fields = adts.variant_fields(own).iter().map(|field| field.ty);
        let fields = fields.zip(values.iter().copied());
        match record.shape {
            Shape::Unit => {}
            Shape::Tuple => {
                self.out.push('(');
                self.values(fields);
                self.out.push(')');
            }
            Shape::Record => {
                self.out.push_str(" { ");
                for (at, (ty, bits)) in fields.enumerate() {
                    let name = adts.field_name(record.first + at as u32).unwrap_or("_");
                    self.out.push_str(if at > 0 { ", " } else { "" });
                    self.out.push_str(name);
                    self.out.push_str(": ");
                    self.constant(ty, bits);
                }
                self.out.push_str(" }");
            }
        }
    }
}
