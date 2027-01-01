//! Types as the rows of the semantic view and the records write them.

use super::{Conv, List, ParamNames, Region, TyId, TyKind, Types};

impl Types {
    /// One generic argument of a record: `region:R`, `type:ID`,
    /// `const:TYPE:0xBITS` or `const-parameter:OWNER:INDEX`.
    pub fn write_argument(&self, arg: TyId, names: &ParamNames, out: &mut String) {
        use std::fmt::Write;
        let _ = match self.kind(arg) {
            TyKind::ConstValue { ty, value } => {
                write!(out, "const:{}:0x{:032x}", names.id(ty), self.value(value))
            }
            TyKind::ConstParam { def, index, .. } => {
                let (owner, index) = names.param(def, index);
                write!(out, "const-parameter:{owner}:{index}")
            }
            _ => write!(out, "type:{}", names.id(arg)),
        };
    }

    /// The generic arguments of an aggregate or function item: with type
    /// or const arguments, ` arguments=[...]` holding the regions first;
    /// else ` regions=[...]` (`identity` lists an aggregate's own
    /// parameters).
    fn write_arguments(
        &self,
        regions: &[Region],
        targs: &[TyId],
        names: &ParamNames,
        out: &mut String,
    ) {
        if targs.is_empty() {
            if !regions.is_empty() {
                out.push_str(" regions=[");
                for (i, r) in regions.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    let _ = r.write(out);
                }
                out.push(']');
            }
            return;
        }
        out.push_str(" arguments=[");
        for (i, r) in regions.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push_str("region:");
            let _ = r.write(out);
        }
        for (i, &t) in targs.iter().enumerate() {
            if i + regions.len() > 0 {
                out.push(',');
            }
            self.write_argument(t, names, out);
        }
        out.push(']');
    }

    /// Writes the `type ID ...` record of `ty`; `names` names generic
    /// parameters by owner and prints a generic aggregate's reserved
    /// identity with its own parameters.
    /// Writes `regions` then `types` as comma-separated arguments.
    pub(in crate::types) fn write_mixed(
        &self,
        regions: &[Region],
        types: &[TyId],
        names: &ParamNames,
        out: &mut String,
    ) {
        for (i, r) in regions.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push_str("region:");
            let _ = r.write(out);
        }
        for (i, &t) in types.iter().enumerate() {
            if i + regions.len() > 0 {
                out.push(',');
            }
            self.write_argument(t, names, out);
        }
    }

    /// The argument items `ty`'s row prints
    /// ([`crate::constants::argids`]): an aggregate's (a reserved
    /// identity's own parameters) and a projection's trait arguments
    /// after `Self`; `None` for other types.
    pub fn row_arguments(&self, ty: TyId, names: &ParamNames) -> Option<(Vec<Region>, Vec<TyId>)> {
        match self.kind(ty) {
            TyKind::Adt { def, args, targs } => {
                if args == List::EMPTY
                    && targs == List::EMPTY
                    && let Some((lifetimes, params)) = names.adts.get(&def)
                {
                    let regions = (0..*lifetimes).map(|i| Region::bound(0, i)).collect();
                    return Some((regions, params.clone()));
                }
                let regions = self.list(args).iter().map(|&r| Region::from_raw(r));
                Some((regions.collect(), self.list(targs).to_vec()))
            }
            TyKind::Projection {
                def, args, targs, ..
            } => {
                let (rs, ts) = self.family_split(def, args, targs);
                let regions = self.list(args)[..rs].iter().map(|&r| Region::from_raw(r));
                let rest = self.list(targs).get(1..ts.max(1)).unwrap_or(&[]);
                Some((regions.collect(), rest.to_vec()))
            }
            _ => None,
        }
    }

    pub fn write_record(&self, ty: TyId, names: &ParamNames, out: &mut String) {
        use std::fmt::Write;
        let _ = write!(out, "type {} ", names.id(ty));
        let id = |ty: TyId| names.id(ty);
        let list = |out: &mut String, items: &[u32]| {
            out.push('[');
            for (i, &item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                let _ = write!(out, "{}", names.id(item));
            }
            out.push(']');
        };
        match self.kind(ty) {
            TyKind::Never => out.push_str("never"),
            TyKind::Tuple(items) => {
                out.push_str("tuple ");
                list(out, self.list(items));
            }
            TyKind::Prim(index) => {
                let _ = write!(
                    out,
                    "primitive {}",
                    crate::names::PRIMITIVES[index as usize]
                );
            }
            TyKind::Array {
                elem,
                len_lo,
                len_hi,
            } => {
                let len = u64::from(len_lo) | u64::from(len_hi) << 32;
                let _ = write!(out, "array element={} length={len}", id(elem));
            }
            TyKind::Slice(elem) => {
                let _ = write!(out, "slice element={}", id(elem));
            }
            TyKind::Pattern { base, .. } => {
                let _ = write!(out, "pattern base={} not-null", id(base));
            }
            TyKind::Pointer { mutable, pointee } => {
                let _ = write!(out, "pointer mutable={mutable} pointee={}", id(pointee));
            }
            TyKind::Foreign { def } => {
                let _ = write!(out, "foreign def={def}");
            }
            TyKind::Reference {
                mutable,
                region,
                referent,
            } => {
                let _ = write!(out, "reference mutable={mutable} region=");
                let _ = region.write(out);
                let _ = write!(out, " referent={}", id(referent));
            }
            TyKind::Function {
                binders,
                is_unsafe,
                c_abi,
                params,
                result,
            } => {
                let count = self.binder_count(binders);
                let _ = write!(out, "function binders={count} parameters=");
                list(out, self.list(params));
                let _ = write!(out, " result={} unsafe={is_unsafe}", id(result));
                if c_abi != Conv::Rust {
                    let _ = write!(
                        out,
                        " abi={} variadic={}",
                        c_abi.name(),
                        c_abi.is_variadic()
                    );
                }
            }
            TyKind::FnItem {
                def,
                sig,
                args,
                targs,
            } => {
                let _ = write!(out, "function-item def={def} signature={}", id(sig));
                // A declared item (its written or normalized signature)
                // carries the item marker.
                let declared = self.item_marker != List::EMPTY && args == self.item_marker;
                let identity = declared
                    || names.fns.get(&def) == Some(&ty)
                    || names.written_fns.get(&def) == Some(&ty);
                let regions = args != List::EMPTY && args != self.item_marker;
                if (targs != List::EMPTY || regions) && !identity {
                    let regions: Vec<Region> = self
                        .list(args)
                        .iter()
                        .map(|&r| Region::from_raw(r))
                        .collect();
                    self.write_arguments(&regions, self.list(targs), names, out);
                }
            }
            TyKind::Adt { def, args, targs } => {
                let _ = write!(out, "aggregate def={def}");
                let identity = (args == List::EMPTY && targs == List::EMPTY)
                    .then(|| names.adts.get(&def))
                    .flatten();
                match identity {
                    Some((lifetimes, params)) => {
                        let regions: Vec<Region> =
                            (0..*lifetimes).map(|i| Region::bound(0, i)).collect();
                        self.write_arguments(&regions, params, names, out);
                    }
                    None => {
                        let regions: Vec<Region> = self
                            .list(args)
                            .iter()
                            .map(|&r| Region::from_raw(r))
                            .collect();
                        self.write_arguments(&regions, self.list(targs), names, out);
                    }
                }
            }
            // The reference's form: `Self`, then the trait's other
            // arguments, then the family's own arguments.
            TyKind::Projection {
                def,
                owner,
                args,
                targs,
            } => {
                let items = self.list(targs);
                let self_id = items.first().map_or(0, |&t| id(t));
                let _ = write!(out, "projection def={def} self={self_id} trait={owner}");
                let regions: Vec<Region> = self
                    .list(args)
                    .iter()
                    .map(|&r| Region::from_raw(r))
                    .collect();
                let (rs, ts) = self.family_split(def, args, targs);
                let rest = items.get(1..ts.max(1)).unwrap_or(&[]);
                out.push_str(" arguments=[");
                self.write_mixed(&regions[..rs], rest, names, out);
                out.push_str("] family arguments=[");
                self.write_mixed(
                    &regions[rs..],
                    items.get(ts.max(1)..).unwrap_or(&[]),
                    names,
                    out,
                );
                out.push(']');
            }
            // A closure's record names its signature and environment
            // (the tuple of its captures' fields) over the enclosing
            // generics (`ffi-unwind/boundary`).
            TyKind::Closure {
                id: closure, targs, ..
            } => {
                let none = crate::names::NONE;
                let shape = self.closures.get(closure as usize);
                if shape.is_some_and(|s| s.generated.is_some()) {
                    self.write_generated(closure, targs, names, out);
                    out.push('\n');
                    return;
                }
                let sig = shape.map_or(none, |s| s.sig);
                let fields = shape.map_or(List::EMPTY, |s| s.fields);
                let env = self.find(TyKind::Tuple(fields)).unwrap_or(none);
                let _ = write!(
                    out,
                    "closure id={closure} signature={} environment={} arguments=[",
                    id(sig),
                    id(env)
                );
                self.write_mixed(&[], self.list(targs), names, out);
                out.push(']');
            }
            // Bound checking's form: the captured lifetimes, then the
            // types.
            TyKind::Opaque { id, args, targs } => {
                let _ = write!(out, "opaque id={id} arguments=[");
                let regions: Vec<Region> = self
                    .list(args)
                    .iter()
                    .map(|&r| Region::from_raw(r))
                    .collect();
                for (i, r) in regions.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    out.push_str("region:");
                    let _ = r.write(out);
                }
                let items = self.list(targs);
                let order: Vec<TyId> = match self.opaque_order.get(&id) {
                    Some(&(parent, rotate)) if parent as usize <= items.len() => {
                        let (theirs, own) = items.split_at(parent as usize);
                        let mut v = own.to_vec();
                        match (rotate, theirs.split_first()) {
                            (true, Some((&first, rest))) => {
                                v.extend_from_slice(rest);
                                v.push(first);
                            }
                            _ => v.extend_from_slice(theirs),
                        }
                        v
                    }
                    _ => items.to_vec(),
                };
                for (i, &t) in order.iter().enumerate() {
                    if i + regions.len() > 0 {
                        out.push(',');
                    }
                    self.write_argument(t, names, out);
                }
                out.push(']');
            }
            TyKind::Dynamic {
                shape,
                args,
                targs,
                region,
            } => {
                let shape = self.dyn_shape(shape);
                // The principal's own arguments, regions and types (the
                // view: the arguments before the bindings' values).
                let types = self.list(targs).len();
                let own = self.list(args).len() + types - shape.assoc.len().min(types);
                let _ = write!(
                    out,
                    "dynamic principal={} trait-arguments={own} auto=",
                    shape.principal as i64
                );
                list(out, shape.autos);
                out.push_str(" bindings=");
                list(out, shape.assoc);
                let _ = write!(out, " binders={} region=", shape.binders);
                let _ = region.write(out);
                out.push_str(" arguments=[");
                let regions: Vec<Region> = self
                    .list(args)
                    .iter()
                    .map(|&r| Region::from_raw(r))
                    .collect();
                self.write_mixed(&regions, self.list(targs), names, out);
                out.push(']');
            }
            TyKind::Param { def, index } => {
                let (owner, index) = names.param(def, index);
                let _ = write!(out, "parameter def={owner} index={index}");
            }
            TyKind::ConstParam { def, index, ty } => {
                let _ = write!(
                    out,
                    "const-parameter def={def} index={index} type={}",
                    id(ty)
                );
            }
            TyKind::ConstValue { ty, value } => {
                let _ = write!(
                    out,
                    "const-value type={} bits={}",
                    id(ty),
                    self.value(value)
                );
            }
            TyKind::ArrayN { elem, len } => match self.kind(len) {
                TyKind::ConstParam { def, index, .. } => {
                    let (owner, index) = names.param(def, index);
                    let _ = write!(
                        out,
                        "array element={} length=parameter:{owner}:{index}",
                        id(elem)
                    );
                }
                _ => {
                    let _ = write!(out, "array element={} length-term={}", id(elem), id(len));
                }
            },
        }
        out.push('\n');
    }
}
