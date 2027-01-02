//! The types of variables as a debugger is told of them, in the form that
//! its support for Rust reads: a slice reference is a structure of `data_ptr`
//! and `length`, a tuple's fields are `__0`, `__1`, and an enum with data has
//! a part with a variant for each value of its tag. Where the tag is a niche,
//! the variant that holds the niche is the one for every other value.

use super::names::parts;
use crate::lower::Lower;
use crate::lower::generated::{RETURNED, SUSPENDED, UNRESUMED, UNWOUND as RESUMED};
use crate::lower::typename::Closures;
use crate::lowered::places::{DebugEncoding, DebugKind, Record};
use crate::names::{Crate, FxMap, NONE, PRIMITIVES};
use crate::syntax::Shape;
use crate::types::Typed;
use crate::types::adt::Adt;
use crate::types::closure::{Capture, CaptureMode, Step};
use crate::types::layout::{Layout, NULL_CARRIER};
use crate::types::ty::{self, List, TyId, TyKind};
use urc_lowir::lowir_debug_info_h::{DF_ARTIFICIAL, DF_DECLARATION, DF_OTHERWISE, DF_SCOPED_ENUM};

/// What captured place `capture` is called: its variable and the fields on the
/// way from there.
pub fn capture_name(k: &Crate, typed: &Typed, capture: &Capture) -> String {
    let mut name = match k.defs.get(capture.root as usize) {
        Some(root) => k.name(root.name).to_owned(),
        None => String::from("_"),
    };
    let adts = &typed.adts;
    let mut base = capture.root_ty;
    for (step, &ty) in capture.path.iter().zip(&capture.tys) {
        if let &Step::Field(at) = step {
            let declared = adts.template_of_ty(&typed.types, base);
            let first = declared.map(|adt| adts.variants[adts.adts[adt as usize].first as usize]);
            let field = first.filter(|v| v.shape == Shape::Record);
            match field.and_then(|v| adts.field_name(v.first + at)) {
                Some(field) => name.push_str(&format!("__{field}")),
                None => name.push_str(&format!("__{at}")),
            }
        }
        base = ty;
    }
    name
}

/// What the environment of a closure calls the captured `name`.
fn held_name(name: &str, by_reference: bool) -> String {
    match by_reference {
        true => format!("_ref__{name}"),
        false => name.to_owned(),
    }
}

/// A member of a structure: its name, its type's record and its offset.
type Field = (String, u32, u64);

pub(super) struct Types<'l, 'a> {
    lower: &'l Lower<'a>,
    k: &'a Crate,
    typed: &'a Typed,
    closures: &'l Closures,
    records: Vec<Record>,
    known: FxMap<TyId, u32>,
    spaces: FxMap<(u32, String), u32>,
    /// What each variant of an enum's declaration is called.
    variants: FxMap<u32, u32>,
    /// Those that have a number and no record yet.
    pending: Vec<(TyId, u32)>,
    /// The structs, unions and enums by their paths.
    declared: FxMap<String, u32>,
}

impl<'l, 'a> Types<'l, 'a> {
    pub(super) fn new(lower: &'l Lower<'a>, closures: &'l Closures) -> Types<'l, 'a> {
        Types {
            lower,
            k: lower.k,
            typed: lower.typed,
            closures,
            records: vec![Record::new(DebugKind::Unspecified, "")],
            known: FxMap::default(),
            spaces: FxMap::default(),
            variants: FxMap::default(),
            pending: Vec::new(),
            declared: FxMap::default(),
        }
    }

    /// The number of type `t`.
    pub(super) fn of(&mut self, t: TyId) -> u32 {
        let t = self.typed.types.find_erased(t).unwrap_or(t);
        let t = match self.typed.types.kind(t) {
            TyKind::Pattern { base, .. } => base,
            _ => t,
        };
        if let Some(&id) = self.known.get(&t) {
            return id;
        }
        let id = self.add(Record::new(DebugKind::Unspecified, ""));
        self.known.insert(t, id);
        self.pending.push((t, id));
        id
    }

    /// Completes every record asked for and those that they name.
    pub(super) fn settle(&mut self) {
        while let Some((t, id)) = self.pending.pop() {
            let record = self.record(t, id);
            self.records[id as usize] = record;
        }
    }

    pub(super) fn finish(mut self) -> Vec<Record> {
        self.settle();
        self.records
    }

    /// The type with path `path`, which has a record.
    pub(super) fn declared(&self, path: &str) -> Option<u32> {
        self.declared.get(path).copied()
    }

    /// Function `name` of type `of`.
    pub(super) fn method(&mut self, of: u32, name: &str) -> u32 {
        self.add(Record {
            parent: of,
            flags: DF_DECLARATION.0,
            ..Record::new(DebugKind::Method, name)
        })
    }

    fn add(&mut self, record: Record) -> u32 {
        self.records.push(record);
        self.records.len() as u32 - 1
    }

    fn layout(&self, t: TyId) -> Option<&'a Layout> {
        let layout = self.typed.layouts.layouts.get(t as usize)?;
        // (One that no code needs is not laid out.)
        (layout.align != 0).then_some(layout)
    }

    /// The space and the own name of the type with path `path`.
    fn named(&mut self, path: &str) -> (u32, String) {
        let mut parts = parts(path);
        let name = parts.pop().unwrap_or_default().to_owned();
        let mut space = 0;
        for part in parts {
            let key = (space, part.to_owned());
            space = match self.spaces.get(&key) {
                Some(&known) => known,
                None => {
                    let parent = space;
                    let record = Record::new(DebugKind::Namespace, part);
                    let made = self.add(Record { parent, ..record });
                    self.spaces.insert(key, made);
                    made
                }
            };
        }
        (space, name)
    }

    fn base(&self, t: TyId, encoding: DebugEncoding) -> Record {
        Record {
            encoding,
            bytes: self.layout(t).map_or(0, |layout| layout.size),
            ..Record::new(DebugKind::Base, self.name(t))
        }
    }

    fn name(&self, t: TyId) -> String {
        self.closures.item(self.k, self.typed, t)
    }

    /// A structure that is in no space.
    fn structure(&self, name: String, t: TyId) -> Record {
        Record {
            bytes: self.layout(t).map_or(0, |layout| layout.size),
            ..Record::new(DebugKind::Structure, name)
        }
    }

    fn member(&mut self, parent: u32, name: &str, of: u32, offset: u64) -> u32 {
        self.add(Record {
            parent,
            of,
            offset,
            ..Record::new(DebugKind::Member, name)
        })
    }

    fn record(&mut self, t: TyId, id: u32) -> Record {
        let types = &self.typed.types;
        match types.kind(t) {
            TyKind::Prim(_) if t == ty::STR => self.unbounded(ty::U8),
            TyKind::Prim(p) => self.base(
                t,
                match PRIMITIVES[p as usize].as_bytes()[0] {
                    b'b' => DebugEncoding::Boolean,
                    b'c' => DebugEncoding::Unicode,
                    b'i' => DebugEncoding::Signed,
                    b'f' => DebugEncoding::Floating,
                    _ => DebugEncoding::Unsigned,
                },
            ),
            TyKind::Never => self.base(t, DebugEncoding::Unsigned),
            TyKind::Tuple(items) if types.list(items).is_empty() => {
                self.base(t, DebugEncoding::Unsigned)
            }
            TyKind::Tuple(items) => {
                self.fields(id, t, types.list(items));
                self.structure(self.name(t), t)
            }
            TyKind::Reference { referent, .. } => self.pointer(t, id, referent, self.name(t)),
            TyKind::Pointer { pointee, .. } => self.pointer(t, id, pointee, self.name(t)),
            TyKind::Array {
                elem,
                len_lo,
                len_hi,
            } => Record {
                of: self.of(elem),
                count: u64::from(len_hi) << 32 | u64::from(len_lo),
                ..Record::new(DebugKind::Array, "")
            },
            TyKind::Slice(elem) => self.unbounded(elem),
            TyKind::Function { params, result, .. } => {
                let procedure = self.of(result);
                let procedure = self.add(Record {
                    of: procedure,
                    ..Record::new(DebugKind::Subroutine, "")
                });
                for &param in types.list(params) {
                    let of = self.of(param);
                    self.add(Record {
                        parent: procedure,
                        of,
                        ..Record::new(DebugKind::Parameter, "")
                    });
                }
                Record {
                    of: procedure,
                    bytes: self.layout(t).map_or(0, |layout| layout.size),
                    ..Record::new(DebugKind::Pointer, self.name(t))
                }
            }
            TyKind::Closure {
                id: closure, targs, ..
            } => {
                let (parent, name) = self.named(&self.name(t));
                match self.lower.generated_of(t) {
                    Some(body) => self.states(id, t, (closure, targs), body),
                    None => self.captures(id, t, (closure, types.closure_env(closure, targs))),
                }
                Record {
                    parent,
                    ..self.structure(name, t)
                }
            }
            TyKind::Adt { def, targs, .. } => {
                let targs = types.list(targs);
                let path = self.name(t);
                if def == self.k.owned_box_def()
                    && let Some((&pointee, rest)) = targs.split_first()
                    && (rest.iter()).all(|&t| self.layout(t).is_some_and(|l| l.size == 0))
                {
                    return self.pointer(t, id, pointee, path);
                }
                let (parent, name) = self.named(&path);
                self.declared.insert(path, id);
                let record = self.aggregate(t, id, name);
                let is_enum = (self.typed.adts.template_of_ty(types, t))
                    .is_some_and(|adt| self.typed.adts.adts[adt as usize].is_enum);
                for &of in targs {
                    // (LLDB would call an enum by its arguments' C names.)
                    if is_enum || matches!(types.kind(of), TyKind::ConstValue { .. }) {
                        continue;
                    }
                    let of = self.of(of);
                    self.add(Record {
                        parent: id,
                        of,
                        ..Record::new(DebugKind::TypeArgument, "T")
                    });
                }
                Record { parent, ..record }
            }
            // What is only behind pointers, or nothing.
            _ => Record::new(DebugKind::Structure, self.name(t)),
        }
    }

    /// Elements of type `of`, as many as a pointer to them says.
    fn unbounded(&mut self, of: TyId) -> Record {
        Record {
            of: self.of(of),
            flags: DF_DECLARATION.0,
            ..Record::new(DebugKind::Array, "")
        }
    }

    /// What decides the size of a value of type `t`: its last field's last
    /// field, and so on.
    fn tail(&self, mut t: TyId) -> TyId {
        let (types, adts) = (&self.typed.types, &self.typed.adts);
        while !types.is_sized(t) {
            let last = match types.kind(t) {
                TyKind::Tuple(items) => types.list(items).last().copied(),
                TyKind::Adt { .. } => adts.of_ty(types, t).and_then(|adt| {
                    let fields = adts.variants[adts.adts[adt as usize].first as usize];
                    let last = fields.count.checked_sub(1)?;
                    Some(adts.fields[(fields.first + last) as usize].ty)
                }),
                _ => None,
            };
            let Some(last) = last else {
                break;
            };
            t = last;
        }
        t
    }

    /// A pointer of type `t`, called `name`, to `to`.
    fn pointer(&mut self, t: TyId, id: u32, to: TyId, name: String) -> Record {
        let types = &self.typed.types;
        let bytes = self.layout(t).map_or(0, |layout| layout.size);
        if types.is_thin(to) {
            return Record {
                of: self.of(to),
                bytes,
                ..Record::new(DebugKind::Pointer, name)
            };
        }
        let word = bytes / 2;
        let object = matches!(types.kind(self.tail(to)), TyKind::Dynamic { .. });
        let element = match types.kind(to) {
            TyKind::Slice(elem) => self.of(elem),
            TyKind::Prim(_) => self.of(ty::U8),
            _ => self.of(to),
        };
        let data = self.add(Record {
            of: element,
            bytes: word,
            ..Record::new(DebugKind::Pointer, "")
        });
        let length = self.of(ty::USIZE);
        let (first, second, meta) = match object {
            true => {
                // Destructor, size and alignment; methods follow.
                let table = self.add(Record {
                    of: length,
                    count: 3,
                    ..Record::new(DebugKind::Array, "")
                });
                let table = self.add(Record {
                    of: table,
                    bytes: word,
                    ..Record::new(DebugKind::Pointer, "&[usize; 3]")
                });
                ("pointer", "vtable", table)
            }
            false => ("data_ptr", "length", length),
        };
        self.member(id, first, data, 0);
        self.member(id, second, meta, word);
        self.structure(name, t)
    }

    /// The fields `fields` of tuple `t`.
    fn fields(&mut self, id: u32, t: TyId, fields: &[TyId]) {
        for (at, &field) in (0..).zip(fields) {
            let of = self.of(field);
            let offset = self.offset(t, at);
            self.member(id, &format!("__{at}"), of, offset);
        }
    }

    fn offset(&self, t: TyId, at: u32) -> u64 {
        match self.layout(t) {
            Some(_) => self.typed.layouts.offset(t, at),
            None => 0,
        }
    }

    /// The environment `fields` of closure `closure`, of type `t`: each is
    /// called what it is a part of.
    fn captures(&mut self, id: u32, t: TyId, (closure, fields): (u32, Option<&[TyId]>)) {
        let (Some(fields), Some(rec)) = (fields, self.typed.closures.recs.get(closure as usize))
        else {
            return;
        };
        for (at, (&field, capture)) in (0..).zip(fields.iter().zip(&rec.captures)) {
            let name = capture_name(self.k, self.typed, capture);
            let name = held_name(&name, capture.mode != CaptureMode::ByValue);
            let of = self.of(field);
            let offset = self.offset(t, at);
            self.member(id, &name, of, offset);
        }
    }

    /// What future (or other generated type) `t`, which `body` resumes, is
    /// made of: what it captures, or the parameters of its function.
    fn environment(&mut self, t: TyId, (closure, targs): (u32, List), body: usize) -> Vec<Field> {
        let (lower, typed) = (self.lower, self.typed);
        let captured = |closure: u32| -> Vec<String> {
            match lower.told_captures(body) {
                Some(told) => (told.iter())
                    .map(|(name, by_reference)| held_name(name, *by_reference))
                    .collect(),
                None => (typed.closures.recs.get(closure as usize).iter())
                    .flat_map(|rec| &rec.captures)
                    .map(|c| {
                        let name = capture_name(lower.k, typed, c);
                        held_name(&name, c.mode != CaptureMode::ByValue)
                    })
                    .collect(),
            }
        };
        let fields = typed.types.closure_env(closure, targs).unwrap_or_default();
        let shape = typed.types.closures[closure as usize];
        // The future of an async closure's call holds the closure last.
        let held = (fields.split_last()).filter(|_| shape.is_call_future());
        let of_params = held.map_or(fields, |(_, params)| params);
        let mut names = match held {
            Some(_) => Vec::new(),
            None => captured(closure),
        };
        if names.is_empty() {
            names = lower.held_params(body, of_params.len());
        }
        let mut out = Vec::new();
        for (at, (name, &field)) in (0..).zip(names.into_iter().zip(of_params)) {
            out.push((name, self.of(field), self.offset(t, at)));
        }
        if let Some((&closure, params)) = held {
            let start = self.offset(t, params.len() as u32);
            let fields = typed.types.product(closure);
            for (at, (name, &field)) in (0..).zip(captured(shape.maker).into_iter().zip(fields)) {
                let offset = start + self.offset(closure, at);
                out.push((name, self.of(field), offset));
            }
        }
        out
    }

    /// The future `t`, which `body` resumes: what it holds depends on its
    /// state. It has its [`Self::environment`] in all of them, and the
    /// variables that are needed again in a suspended one.
    fn states(&mut self, id: u32, t: TyId, closure: (u32, List), body: usize) {
        let lower = self.lower;
        let environment = self.environment(t, closure, body);
        let (Some(saves), Some(offsets)) = (
            lower.frames.bodies.get(&(body as u32)),
            self.typed.layouts.frame_offsets.get(&t),
        ) else {
            return self.members(id, &environment);
        };
        let bytes = self.layout(t).map_or(0, |layout| layout.size);
        let part = self.add(Record {
            parent: id,
            ..Record::new(DebugKind::VariantPart, "")
        });
        let of = self.of(ty::U32);
        let state = self.add(Record {
            parent: part,
            of,
            offset: offsets.state,
            flags: DF_ARTIFICIAL.0,
            ..Record::new(DebugKind::Member, "__state")
        });
        self.records[part as usize].of = state;
        let suspended = (0..).zip(&saves.held);
        let suspended =
            suspended.map(|(at, held)| (SUSPENDED + at, format!("Suspend{at}"), held.as_slice()));
        let others = [
            (UNRESUMED, "Unresumed"),
            (RETURNED, "Returned"),
            (RESUMED, "Resumed"),
        ];
        let others = others.map(|(state, name)| (state, name.to_owned(), [].as_slice()));
        for (state, name, held) in others.into_iter().chain(suspended) {
            let variant = self.add(Record {
                parent: part,
                constant: u64::from(state),
                ..Record::new(DebugKind::Variant, "")
            });
            let fields = self.add(Record {
                parent: id,
                bytes,
                ..Record::new(DebugKind::Structure, name.as_str())
            });
            for &local in held {
                let Some((name, ty)) = lower.saved_variable(body, local as usize) else {
                    continue;
                };
                let of = self.of(ty);
                let offset = offsets.saved[saves.locals[&local] as usize];
                self.member(fields, &name, of, offset);
            }
            self.members(fields, &environment);
            self.member(variant, &name, fields, 0);
        }
    }

    fn members(&mut self, id: u32, fields: &[Field]) {
        for (name, of, offset) in fields {
            self.member(id, name, *of, *offset);
        }
    }

    /// The struct, union or enum `t`, called `name`.
    fn aggregate(&mut self, t: TyId, id: u32, name: String) -> Record {
        let adts = &self.typed.adts;
        let known = adts.of_ty(&self.typed.types, t);
        let known = known.filter(|_| !adts.awaits_record(&self.typed.types, t));
        let (Some(at), Some(layout)) = (known, self.layout(t)) else {
            return Record {
                flags: DF_DECLARATION.0,
                ..Record::new(DebugKind::Structure, name)
            };
        };
        let adt = adts.adts[at as usize];
        let record = self.structure(name, t);
        if adt.is_enum {
            return self.variants(t, id, (adt, layout), record);
        }
        self.variant_fields(id, t, adt.first, adt.first);
        let fields = adts.variants[adt.first as usize].count;
        if !self.typed.types.is_sized(t)
            && let Some(last) = fields.checked_sub(1)
        {
            // (Of the part that has a size.)
            let bytes = self.offset(t, last);
            let bytes = bytes.next_multiple_of(u64::from(layout.align));
            return Record { bytes, ..record };
        }
        match adt.is_union {
            true => Record {
                kind: DebugKind::Union,
                ..record
            },
            false => record,
        }
    }

    /// The fields of variant `variant` of aggregate `t`, whose first is
    /// `first`.
    fn variant_fields(&mut self, id: u32, t: TyId, variant: u32, first: u32) {
        let adts = &self.typed.adts;
        let from = adts.variants[first as usize].first;
        let v = adts.variants[variant as usize];
        for at in 0..v.count {
            let field = v.first + at;
            let of = self.of(adts.fields[field as usize].ty);
            let offset = self.offset(t, field - from);
            let name = match adts.field_name(field) {
                Some(name) if v.shape == Shape::Record => name.to_owned(),
                _ => format!("__{at}"),
            };
            self.member(id, &name, of, offset);
        }
    }

    /// The names of the variants of enum `t`.
    fn variant_names(&mut self, t: TyId) -> Vec<String> {
        let adts = &self.typed.adts;
        if self.variants.is_empty() {
            let named = adts
                .variant_of
                .iter()
                .map(|(&def, &variant)| (variant, def));
            self.variants = named.collect();
        }
        let Some(declared) = adts.template_of_ty(&self.typed.types, t) else {
            return Vec::new();
        };
        let declared = adts.adts[declared as usize];
        let name = |variant| {
            let def = *self.variants.get(&variant)?;
            Some(self.k.name(self.k.defs[def as usize].name).to_owned())
        };
        let all = declared.first..declared.first + declared.count;
        all.map(|variant| name(variant).unwrap_or_default())
            .collect()
    }

    fn variants(
        &mut self,
        t: TyId,
        id: u32,
        (adt, layout): (Adt, &Layout),
        record: Record,
    ) -> Record {
        let adts = &self.typed.adts;
        let all = adt.first..adt.first + adt.count;
        let niche = layout.flags & NULL_CARRIER != 0;
        let names = self.variant_names(t);
        let name = |v: u32| {
            names
                .get((v - adt.first) as usize)
                .cloned()
                .unwrap_or_default()
        };
        let tagged = layout.tag != NONE;
        let plain = all.clone().all(|v| adts.variants[v as usize].count == 0);
        if plain && tagged && !niche {
            for v in all {
                let constant = self.discriminant(layout.tag, adts.discrs[v as usize]);
                self.add(Record {
                    parent: id,
                    constant,
                    ..Record::new(DebugKind::Enumerator, name(v))
                });
            }
            let of = self.of(layout.tag);
            return Record {
                kind: DebugKind::Enumeration,
                flags: DF_SCOPED_ENUM.0,
                of,
                ..record
            };
        }
        let part = self.add(Record {
            parent: id,
            ..Record::new(DebugKind::VariantPart, "")
        });
        if tagged {
            let of = self.of(layout.tag);
            let tag = self.add(Record {
                parent: part,
                of,
                offset: u64::from(layout.tag_offset),
                flags: DF_ARTIFICIAL.0,
                ..Record::new(DebugKind::Member, "")
            });
            self.records[part as usize].of = tag;
        }
        let carrier = self.typed.layouts.carrier(t).filter(|_| niche);
        for v in all {
            let (flags, constant) = match carrier {
                Some(carrier) if v - adt.first == carrier.payload => (DF_OTHERWISE.0, 0),
                Some(carrier) => match carrier.value(v - adt.first) {
                    Some(value) => (0, self.discriminant(layout.tag, value)),
                    None => continue,
                },
                None if tagged => (0, self.discriminant(layout.tag, adts.discrs[v as usize])),
                None => (DF_OTHERWISE.0, 0),
            };
            let name = name(v);
            let variant = self.add(Record {
                parent: part,
                flags,
                constant,
                ..Record::new(DebugKind::Variant, "")
            });
            let fields = self.add(Record {
                parent: id,
                bytes: layout.size,
                ..Record::new(DebugKind::Structure, name.as_str())
            });
            self.variant_fields(fields, t, v, adt.first);
            self.member(variant, &name, fields, 0);
        }
        record
    }

    /// The bits `bits` of a tag of type `tag`, extended as its type is.
    fn discriminant(&self, tag: TyId, bits: u128) -> u64 {
        let bytes = self.layout(tag).map_or(8, |layout| layout.size).clamp(1, 8) as u32;
        let shift = 64 - 8 * bytes;
        let bits = (bits as u64) << shift;
        match ty::as_int(tag).is_some_and(crate::literal::IntTy::is_signed) {
            true => ((bits as i64) >> shift) as u64,
            false => bits >> shift,
        }
    }
}
