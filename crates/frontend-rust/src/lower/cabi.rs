//! The C calling convention's boundary.
//!
//! A C-ABI signature (an `extern "C"` definition, a declaration in an
//! `unsafe extern "C"` block, or an `extern "C" fn` pointer type) passes
//! a scalar as itself, a zero-sized value (`()`, `!`, an empty struct or
//! array) as nothing, and a scalar-like object as its scalar: a
//! null-carrying option, a fieldless enum with an integer or `C`
//! representation (its tag), a transparent wrapper of a scalar. Any other
//! sized value (a struct, union or enum of any representation, packed or
//! not, a tuple, array, closure or wide pointer) travels whole, as an
//! `obj<SIZExALIGN>` parameter or result.
//! A parameter of a struct declared
//! `#[rustc_pass_indirectly_in_non_rustic_abis]` (the core's x86-64
//! `va_list`, which C declares an array), or of a transparent wrapper of
//! one, is the address of a copy instead ([`Lower::passed_as`]).
//! The convention of 64-bit Windows, which `extern "win64"` names on any
//! x86-64 platform, gives each argument the register of its position and
//! has none for more than eight bytes ([`Lower::by_win64`]).
//! One of at most 16 bytes states its eightbytes' x86-64 psABI classes by
//! rustc's `classify` over the checked layout: struct fields, union
//! members and every enum variant overlay at their offsets, INTEGER
//! dominates SSE, an eightbyte no member reaches is `none`, and a
//! misaligned nonempty member (a packed field) makes the object `memory`.
//! A type C cannot name is rustc's lint, not an error. A signature outside
//! the convention (a vector of another size, a type without a size) is
//! reported where lowering first needs it: at a call or a reification and,
//! for the exported definitions before any body, at the first function
//! body's root ([`Lower::check_exported_c`], as the reference does).
//!
//! Each type is classified once ([`Lower::c_repr`]'s memo, and the
//! nested aggregates' field checks by aggregate): a call site re-reads
//! it, and an aggregate's check is linear in its fields. Only an object
//! of at most 16 bytes walks its leaves, and a zero-sized member none.

use super::aggr::Repr;
use super::func::Frame;
use super::{LResult, Lower, Native};
use crate::bodies::Term as BodyTerm;
use crate::configuration::{Platform, Processor};
use crate::lowered::{Classes, Element, ObjAbi, Operand, Style, Ty};
use crate::names::NONE;
use crate::types::ty::{Conv, TyId, TyKind};

pub const PROFILE_STRUCT: &str = "C aggregate ABI profile requires a repr(C) scalar-field struct";
/// A SIMD vector of another size or alignment at a C boundary.
pub const SIMD_BOUNDARY: &str =
    "C SIMD boundary requires a naturally aligned 128-, 256- or 512-bit vector";

/// A vector that a definition's signature, or a call's, passes in registers
/// that need a target feature.
const NEEDS_AVX: [&str; 2] = [
    "this function definition requires the `avx` target feature, which is not enabled",
    "this function call requires the `avx` target feature, which is not enabled in the caller",
];
const NEEDS_AVX512F: [&str; 2] = [
    "this function definition requires the `avx512f` target feature, which is not enabled",
    "this function call requires the `avx512f` target feature, which is not enabled in the caller",
];
const NEEDS_SIMD128: [&str; 2] = [
    "this function definition requires the `simd128` target feature, which is not enabled",
    "this function call requires the `simd128` target feature, which is not enabled in the caller",
];

/// How the values of a signature cross to the other side.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Abi {
    /// As those of Rust's functions do.
    #[default]
    Rust,
    /// By the platform's C convention.
    C,
    /// By C's on 64-bit Windows.
    Win64,
}

impl Abi {
    /// What functions of convention `conv` use on `platform`.
    pub fn of(conv: Conv, platform: Platform) -> Abi {
        match conv {
            _ if conv.is_rust() => Abi::Rust,
            _ if conv.is_win64(platform) => Abi::Win64,
            _ => Abi::C,
        }
    }

    pub fn is_c(self) -> bool {
        self != Abi::Rust
    }

    /// That of a function with this, `variadic` or not.
    pub fn style(self, variadic: bool) -> Style {
        let win64 = self == Abi::Win64;
        Style { variadic, win64 }
    }
}

/// What a value of one scalar or vector register is, whichever wrappers of
/// Rust's representation are around it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Single {
    Float,
    Vector,
}

/// What an aggregate's members are, for the conventions that ask it.
#[derive(Clone, Copy)]
enum Members {
    Nothing,
    /// So many of one kind.
    Alike(Member, u64),
    Mixed,
}

/// A scalar or vector among an aggregate's members: a float or a vector, or
/// an integer or pointer of so many bytes.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Member {
    Element(Element),
    Integer(u64),
}

impl Members {
    /// These and `next`, which follow them or are `overlaid`.
    fn with(self, next: Members, overlaid: bool) -> Members {
        match (self, next) {
            (all, Members::Nothing) => all,
            (Members::Nothing, next) => next,
            (Members::Alike(element, count), Members::Alike(other, more)) if element == other => {
                let count = match overlaid {
                    true => count.max(more),
                    false => count.saturating_add(more),
                };
                Members::Alike(element, count)
            }
            _ => Members::Mixed,
        }
    }
}

/// A classified boundary type: its representation (an object passed as
/// a scalar has `abi`) and, for a whole object, its classes.
pub(super) type CRepr = Result<(Repr, Classes), &'static str>;

impl Lower<'_> {
    /// How a value of type `t` travels by C's convention, but for what
    /// [`Lower::c_param`] says of a parameter.
    fn c_repr(&mut self, t: TyId) -> CRepr {
        if let Some(&known) = self.c_reprs.get(&t) {
            return known;
        }
        let found = self.classify(t);
        self.c_reprs.insert(t, found);
        found
    }

    /// How a result of type `t` travels by convention `abi`, one of C's.
    pub(super) fn c_result(&mut self, t: TyId, abi: Abi) -> CRepr {
        let found = self.c_repr(t)?;
        Ok(match abi {
            Abi::Win64 => self.by_win64(t, found, true),
            _ => found,
        })
    }

    /// How a parameter of type `t` travels by convention `abi`, one of C's.
    pub(super) fn c_param(&mut self, t: TyId, abi: Abi) -> CRepr {
        let found = self.c_repr(t)?;
        Ok(match abi {
            Abi::Win64 => self.by_win64(t, found, false),
            _ => self.passed_as(t, found),
        })
    }

    /// How the C convention of 64-bit Windows passes a value of type `t`,
    /// or returns it, that System V's passes as `found`, as rustc has it.
    ///
    /// An object of one, two, four or eight bytes is an integer whatever
    /// its members are. Any other is passed by the address of a copy and
    /// returned in memory. Floats and vectors have their registers only by
    /// themselves, and a vector or an `i128` only as a result: a vector
    /// register either way.
    fn by_win64(&self, t: TyId, found: (Repr, Classes), result: bool) -> (Repr, Classes) {
        let object = |size, align, classes| {
            let abi = None;
            (Repr::Obj { size, align, abi }, classes)
        };
        match found.0 {
            Repr::Zero if !result && self.zero_of_c(t) => (Repr::Zero, Classes::INDIRECT),
            Repr::Scalar(Ty::I128)
            | Repr::Obj {
                abi: Some(Ty::I128),
                ..
            } => {
                let vector = Classes::of(&[Classes::SSE, Classes::SSEUP]);
                object(16, 16, if result { vector } else { Classes::INDIRECT })
            }
            Repr::Obj {
                size,
                align,
                abi: None,
            } => match (self.single(t), size) {
                (Some(Single::Vector), _) if result => found,
                (Some(Single::Float), _) => object(size, align, Classes::of(&[Classes::SSE])),
                (None, 1 | 2 | 4 | 8) => object(size, align, Classes::of(&[Classes::INTEGER])),
                _ if result => object(size, align, Classes::MEMORY),
                _ => object(size, align, Classes::INDIRECT),
            },
            _ => found,
        }
    }

    /// Whether zero-sized `t` is C's to pass, which on Windows is by an
    /// address: a `repr(C)` aggregate, a transparent wrapper of one or an
    /// array of them.
    fn zero_of_c(&self, mut t: TyId) -> bool {
        let adts = &self.typed.adts;
        loop {
            if let TyKind::Array {
                elem,
                len_lo,
                len_hi,
            } = self.typed.types.kind(t)
            {
                if (len_lo, len_hi) == (0, 0) {
                    return false;
                }
                t = elem;
                continue;
            }
            let Some(adt) = adts.of_ty(&self.typed.types, t) else {
                return false;
            };
            let a = &adts.adts[adt as usize];
            if a.repr.c || !a.repr.transparent || a.is_enum {
                return a.repr.c;
            }
            let fields = adts.variant_fields(a.first);
            match fields.iter().find(|f| self.zero_of_c(f.ty)) {
                Some(field) => t = field.ty,
                None => return false,
            }
        }
    }

    /// The register that object `t` has where nothing but a value of its
    /// own kind is in one: a float's or a vector's, by itself or as the
    /// only field with a size in a struct whose layout is Rust's.
    fn single(&self, mut t: TyId) -> Option<Single> {
        let adts = &self.typed.adts;
        let size = self.typed.layouts.get(t).size;
        loop {
            match self.native_of(t) {
                Native::Scalar(Ty::F32 | Ty::F64) => return Some(Single::Float),
                Native::Scalar(_) | Native::Zero => return None,
                Native::Other => {}
            }
            let sized = |t: &TyId| self.typed.layouts.get(*t).size != 0;
            let mut fields = match self.typed.types.kind(t) {
                TyKind::Prim(_) if size == 2 => return Some(Single::Float),
                // An `f128` is no vector's kind: it goes through memory.
                TyKind::Prim(_) if size == 16 => return None,
                TyKind::Adt { .. } => {
                    let a = &adts.adts[adts.of_ty(&self.typed.types, t)? as usize];
                    if a.repr.simd {
                        return Some(Single::Vector);
                    }
                    if a.repr.c || a.is_enum || a.is_union && !a.repr.transparent {
                        return None;
                    }
                    let fields = adts.variant_fields(a.first).iter().map(|f| f.ty);
                    fields.filter(sized).collect::<Vec<_>>()
                }
                TyKind::Tuple(_) | TyKind::Closure { .. } => {
                    let parts = self.typed.types.product(t).iter().copied();
                    parts.filter(sized).collect()
                }
                _ => return None,
            };
            t = fields.pop().filter(|_| fields.is_empty())?;
            if self.typed.layouts.get(t).size != size {
                return None;
            }
        }
    }

    /// The boundary of result `t` by convention `abi`, an error at `node`
    /// outside the profile of C's.
    pub(super) fn sig_repr(
        &mut self,
        frame: Frame,
        t: TyId,
        node: u32,
        abi: Abi,
    ) -> LResult<(Repr, Classes)> {
        if abi == Abi::Rust {
            return Ok((self.repr_at(frame, t, node)?, Classes::UNSTATED));
        }
        let found = self
            .c_result(t, abi)
            .map_err(|message| self.error(frame, node, message))?;
        self.c_registers(frame, node, found.1)?;
        Ok(found)
    }

    /// Checks that the function whose body this is has the registers of a
    /// vector of `classes`, which its own signature or that of its call at
    /// `node` passes: without them the vector would travel in others.
    fn c_registers(&self, frame: Frame, node: u32, classes: Classes) -> LResult<()> {
        let (feature, needed) = match classes {
            Classes::SSE256 => ("avx", &NEEDS_AVX),
            Classes::SSE512 => ("avx512f", &NEEDS_AVX512F),
            _ if self.platform.is_wasm() && classes == Classes::shape(Element::V128, 1) => {
                ("simd128", &NEEDS_SIMD128)
            }
            _ => return Ok(()),
        };
        let own = self.b.bodies[self.f.body].source.1 == node;
        if self.enables(feature) || !own && !self.runs(frame) {
            return Ok(());
        }
        Err(self.error(frame, node, needed[usize::from(!own)]))
    }

    /// Whether the block being lowered may run: a branch on a constant goes
    /// one way only (rustc's `mono_reachable`).
    #[cold]
    fn runs(&self, frame: Frame) -> bool {
        let count = self.b.ranges(self.f.body)[3].len();
        let blocks = &self.b.blocks[frame.blocks..frame.blocks + count];
        let mut reached = vec![false; count];
        let mut next = vec![0u32];
        while let Some(block) = next.pop() {
            if block == self.f.block {
                return true;
            }
            if std::mem::replace(&mut reached[block as usize], true) {
                continue;
            }
            match blocks[block as usize].term {
                BodyTerm::Jump(to) | BodyTerm::FalseEdge { real: to, .. } => next.push(to),
                BodyTerm::Branch { cond, then, els } => match self.f.vals[cond as usize] {
                    Some(Operand::Int(0)) => next.push(els),
                    Some(Operand::Int(_)) => next.push(then),
                    _ => next.extend([then, els]),
                },
                // An unwind's blocks call nothing but destructors.
                BodyTerm::Unwind { next: to, .. }
                | BodyTerm::Cleanup { next: to, .. }
                | BodyTerm::Suspend { next: to, .. } => next.push(to),
                _ => {}
            }
        }
        false
    }

    /// [`Lower::sig_repr`] of a parameter, which may be passed by address:
    /// rustc asks for the registers of a vector all the same.
    #[inline]
    pub(super) fn sig_param(
        &mut self,
        frame: Frame,
        t: TyId,
        node: u32,
        abi: Abi,
    ) -> LResult<(Repr, Classes)> {
        let found = self.sig_repr(frame, t, node, abi)?;
        if abi == Abi::Rust {
            return Ok(found);
        }
        self.c_param(t, abi)
            .map_err(|message| self.error(frame, node, message))
    }

    /// How a parameter of type `t` travels whose value travels as `found`:
    /// by the address of a copy when it is a struct that asks for that, or
    /// a transparent wrapper of one.
    pub(super) fn passed_as(&self, mut t: TyId, found: (Repr, Classes)) -> (Repr, Classes) {
        let Repr::Obj { size, align, .. } = found.0 else {
            return found;
        };
        let adts = &self.typed.adts;
        while let Some(adt) = adts.of_ty(&self.typed.types, t) {
            if adts.adts[adt as usize].repr.indirect {
                let abi = None;
                return (Repr::Obj { size, align, abi }, Classes::INDIRECT);
            }
            let Some(field) = self.transparent_field(t) else {
                break;
            };
            t = field;
        }
        found
    }

    /// Checks C signature `sig`'s parameters, then its result.
    pub(super) fn c_signature(&mut self, sig: TyId) -> Result<(), &'static str> {
        let sig = self.typed.settled_signature(sig);
        let TyKind::Function { params, result, .. } = self.typed.types.kind(sig) else {
            return Ok(());
        };
        for &param in self.typed.types.list(params) {
            self.c_repr(param)?;
        }
        self.c_repr(result).map(drop)
    }

    /// A whole object's boundary.
    pub(super) fn obj_abi((repr, classes): (Repr, Classes)) -> Option<ObjAbi> {
        match repr {
            Repr::Obj {
                size,
                align,
                abi: None,
            } if classes != Classes::INDIRECT => Some(ObjAbi {
                size,
                align,
                classes,
            }),
            _ => None,
        }
    }

    /// The exported C definitions' signatures, in definition order,
    /// before any body is lowered: an error is the first function body's.
    pub(super) fn check_exported_c(&mut self, exported: &[u32]) -> LResult<()> {
        for &def in exported {
            let Some(item) = self.typed.def_type(def) else {
                continue;
            };
            let TyKind::FnItem { sig, .. } = self.typed.types.kind(item) else {
                continue;
            };
            let sig = self.typed.settled_signature(sig);
            if !matches!(self.typed.types.kind(sig), TyKind::Function { c_abi, .. } if c_abi.is_c())
            {
                continue;
            }
            if let Err(message) = self.c_signature(sig) {
                return Err(self.first_body_error(message));
            }
        }
        Ok(())
    }

    fn classify(&mut self, t: TyId) -> CRepr {
        let adt = self.typed.adts.of_ty(&self.typed.types, t);
        let Some(repr) = self.plain_repr(t) else {
            return Err(PROFILE_STRUCT);
        };
        match repr {
            // Nothing of a zero-sized value crosses (rustc ignores it on
            // x86-64 SysV; the reference drops `#[repr(C)] struct X;`).
            Repr::Zero | Repr::Scalar(_) | Repr::Obj { abi: Some(_), .. } => {
                Ok((repr, Classes::UNSTATED))
            }
            Repr::Obj {
                size,
                align,
                abi: None,
            } => {
                if let Some(ty) = adt.and_then(|adt| self.c_scalar(t, adt)) {
                    return Ok((
                        Repr::Obj {
                            size,
                            align,
                            abi: Some(ty),
                        },
                        Classes::UNSTATED,
                    ));
                }
                self.c_vectors(t)?;
                match self.platform.processor() {
                    Processor::X86_64 => {}
                    Processor::AArch64 => return Ok((repr, self.c_shape(t, size))),
                    Processor::Wasm32 => return Ok(self.c_unit(t, (size, align))),
                }
                if size > 16 {
                    return Ok((repr, self.c_wide_vector(t, size)));
                }
                let mut eightbytes = [0u8; 2];
                if self.c_class(t, 0, &mut eightbytes).is_err() {
                    return Ok((repr, Classes::MEMORY));
                }
                // An upper half without its vector's first eightbyte is
                // SSE (rustc's post-merger cleanup for two eightbytes).
                if eightbytes[0] != Classes::SSE && eightbytes[1] == Classes::SSEUP {
                    eightbytes[1] = Classes::SSE;
                }
                if eightbytes[0] == Classes::SSEUP {
                    eightbytes[0] = Classes::SSE;
                }
                let used = &eightbytes[..size.div_ceil(8) as usize];
                Ok((repr, Classes::of(used)))
            }
        }
    }

    /// The shape of object `t` of `size` bytes, by which AArch64's
    /// convention tells a homogeneous aggregate of one to four floats or
    /// vectors: those take a vector register each. Any other object is
    /// mixed, whatever its members are.
    fn c_shape(&self, t: TyId, size: u64) -> Classes {
        match self.c_members(t) {
            Members::Alike(Member::Element(element), count @ 1..=4)
                if element.size() * count == size =>
            {
                Classes::shape(element, count as u8)
            }
            _ => Classes::shape(Element::Mixed, 0),
        }
    }

    /// The boundary of object `t` by WebAssembly's convention: the one
    /// scalar that its members are, when that is as large as the object, or
    /// else its address.
    fn c_unit(&self, t: TyId, (size, align): (u64, u32)) -> (Repr, Classes) {
        let scalar = |ty| {
            let abi = Some(ty);
            (Repr::Obj { size, align, abi }, Classes::UNSTATED)
        };
        let whole = |shape| {
            let abi = None;
            (Repr::Obj { size, align, abi }, shape)
        };
        match self.c_members(t) {
            Members::Alike(Member::Integer(bytes), 1) if bytes == size => scalar(match size {
                1 => Ty::U8,
                2 => Ty::U16,
                4 => Ty::U32,
                8 => Ty::I64,
                _ => Ty::I128,
            }),
            Members::Alike(Member::Element(element), 1) if element.size() == size => {
                match element {
                    Element::F32 => scalar(Ty::F32),
                    Element::F64 => scalar(Ty::F64),
                    element => whole(Classes::shape(element, 1)),
                }
            }
            _ => whole(Classes::shape(Element::Mixed, 0)),
        }
    }

    /// What the members of a checked type `t` are, as rustc's
    /// `homogeneous_aggregate` merges them: a union's overlay, a struct's
    /// follow each other, and an enum with a tag is mixed.
    fn c_members(&self, t: TyId) -> Members {
        let layout = *self.typed.layouts.get(t);
        if layout.size == 0 {
            return Members::Nothing;
        }
        let one = |element| Members::Alike(Member::Element(element), 1);
        match self.native_of(t) {
            Native::Scalar(Ty::F32) => return one(Element::F32),
            Native::Scalar(Ty::F64) => return one(Element::F64),
            Native::Scalar(_) => return Members::Alike(Member::Integer(layout.size), 1),
            Native::Zero => return Members::Nothing,
            Native::Other => {}
        }
        let adts = &self.typed.adts;
        match self.typed.types.kind(t) {
            TyKind::Pattern { base, .. } => self.c_members(base),
            TyKind::Prim(_) if layout.size == 16 => one(Element::F128),
            TyKind::Prim(_) if layout.size == 2 => one(Element::F16),
            TyKind::Array {
                elem,
                len_lo,
                len_hi,
            } => match self.c_members(elem) {
                Members::Alike(element, count) => {
                    let len = u64::from(len_lo) | u64::from(len_hi) << 32;
                    Members::Alike(element, count.saturating_mul(len))
                }
                found => found,
            },
            TyKind::Adt { .. } => {
                let Some(adt) = adts.of_ty(&self.typed.types, t) else {
                    return Members::Mixed;
                };
                let a = &adts.adts[adt as usize];
                if a.repr.simd {
                    return match layout.size {
                        16 => one(Element::V128),
                        _ => Members::Mixed,
                    };
                }
                if layout.tag != NONE || a.is_enum && a.count > 1 {
                    // The tag alone, or a value that is one with the tag.
                    let bytes = (layout.tag != NONE).then(|| self.typed.layouts.get(layout.tag));
                    return match bytes.is_some_and(|tag| tag.size == layout.size) {
                        true => Members::Alike(Member::Integer(layout.size), 1),
                        false => Members::Mixed,
                    };
                }
                let fields = (a.first..a.first + a.count).flat_map(|v| adts.variant_fields(v));
                let fields = fields.map(|field| self.c_members(field.ty));
                fields.fold(Members::Nothing, |all, next| all.with(next, a.is_union))
            }
            TyKind::Tuple(_) | TyKind::Closure { .. } => {
                let parts = self.typed.types.product(t).iter();
                parts
                    .map(|&part| self.c_members(part))
                    .fold(Members::Nothing, |all, next| all.with(next, false))
            }
            _ => Members::Mixed,
        }
    }

    /// The scalar a scalar-like aggregate `t` passes: a fieldless
    /// C-represented enum's tag, a transparent wrapper's scalar.
    fn c_scalar(&self, t: TyId, adt: u32) -> Option<Ty> {
        let adts = &self.typed.adts;
        let a = &adts.adts[adt as usize];
        let layout = self.typed.layouts.get(t);
        if a.is_enum {
            let fieldless =
                (a.first..a.first + a.count).all(|v| adts.variants[v as usize].count == 0);
            if !a.repr.c || !fieldless || layout.tag == NONE {
                return None;
            }
            return match self.tag_native(layout) {
                Native::Scalar(ty) => Some(ty),
                _ => None,
            };
        }
        if a.is_union || !a.repr.transparent {
            return None;
        }
        let field = adts
            .variant_fields(a.first)
            .iter()
            .find(|f| self.typed.layouts.get(f.ty).size != 0)?;
        match self.plain_repr(field.ty)? {
            Repr::Scalar(ty) | Repr::Obj { abi: Some(ty), .. } => Some(ty),
            Repr::Obj { abi: None, .. } => {
                self.c_scalar(field.ty, adts.of_ty(&self.typed.types, field.ty)?)
            }
            Repr::Zero => None,
        }
    }

    /// Checks the vectors in the fields of aggregate `adt` (every
    /// variant's), memoized by aggregate.
    fn c_fields(&mut self, adt: u32) -> Result<(), &'static str> {
        if let Some(&known) = self.c_checked.get(&adt) {
            return known;
        }
        let adts = &self.typed.adts;
        let a = &adts.adts[adt as usize];
        let fields: Vec<TyId> = (a.first..a.first + a.count)
            .flat_map(|v| adts.variant_fields(v).iter().map(|f| f.ty))
            .collect();
        let found = fields
            .into_iter()
            .try_for_each(|field| self.c_vectors(field));
        self.c_checked.insert(adt, found);
        found
    }

    /// Checks the SIMD vectors in `t`, at any depth ([`Lower::c_vector`]).
    fn c_vectors(&mut self, mut t: TyId) -> Result<(), &'static str> {
        while let TyKind::Array { elem, .. } = self.typed.types.kind(t) {
            t = elem;
        }
        if self.native_of(t) != Native::Other {
            return Ok(());
        }
        match self.typed.adts.of_ty(&self.typed.types, t) {
            Some(adt) => {
                self.c_vector(t, adt)?;
                self.c_fields(adt)
            }
            None => {
                let parts = self.typed.types.product(t).to_vec();
                parts.into_iter().try_for_each(|part| self.c_vectors(part))
            }
        }
    }

    /// The classes of an object `t` of `size` bytes past 16: one 256- or
    /// 512-bit vector register when its eightbytes classify as a vector's
    /// (SSE, then SSEUP), else unstated (memory), as rustc's
    /// `classify_arg` merges them.
    fn c_wide_vector(&self, t: TyId, size: u64) -> Classes {
        let wide = match size {
            32 => Classes::SSE256,
            64 => Classes::SSE512,
            _ => return Classes::UNSTATED,
        };
        let mut eightbytes = [0u8; 8];
        let n = (size / 8) as usize;
        let vector = self.c_class(t, 0, &mut eightbytes[..n]).is_ok()
            && eightbytes[0] == Classes::SSE
            && eightbytes[1..n].iter().all(|&c| c == Classes::SSEUP);
        if vector { wide } else { Classes::UNSTATED }
    }

    /// Whether aggregate `t` (record `adt`) is a SIMD vector, which
    /// crosses a C boundary only as a naturally aligned 128-, 256- or
    /// 512-bit vector (as the reference checks it at any depth).
    fn c_vector(&self, t: TyId, adt: u32) -> Result<bool, &'static str> {
        if !self.typed.adts.adts[adt as usize].repr.simd {
            return Ok(false);
        }
        let layout = self.typed.layouts.get(t);
        match layout.size {
            16 | 32 | 64 if u64::from(layout.align) == layout.size => Ok(true),
            _ => Err(SIMD_BOUNDARY),
        }
    }

    /// rustc's x86-64 `classify` of a checked type `t` at `offset` in an
    /// object of `eightbytes`: merges its scalars' and SIMD vectors'
    /// classes into them (INTEGER dominates SSE, SSE dominates SSEUP). Struct fields, union members
    /// and every enum variant's fields (after the tag) overlay at their
    /// offsets. A nonempty member at an offset its alignment does not
    /// divide (a packed field) puts the whole object in memory (`Err`).
    fn c_class(&self, t: TyId, offset: u64, eightbytes: &mut [u8]) -> Result<(), ()> {
        let layout = *self.typed.layouts.get(t);
        if layout.size == 0 {
            return Ok(());
        }
        if !offset.is_multiple_of(u64::from(layout.align.max(1))) {
            return Err(());
        }
        let scalar = match self.native_of(t) {
            Native::Scalar(ty) => Some(ty),
            Native::Zero => return Ok(()),
            Native::Other => match self.typed.types.kind(t) {
                TyKind::Pattern { base, .. } => return self.c_class(base, offset, eightbytes),
                TyKind::Prim(_) if layout.size == 2 => Some(Ty::F32),
                TyKind::Prim(_)
                | TyKind::Tuple(_)
                | TyKind::Closure { .. }
                | TyKind::Array { .. }
                | TyKind::Adt { .. } => None,
                // A wide pointer's two words.
                _ => Some(Ty::I64),
            },
        };
        // (An `f128` takes a vector register, an `f16` the low part of one.)
        let vector = match self.typed.types.kind(t) {
            TyKind::Prim(_) => scalar.is_none(),
            _ => (self.typed.adts.of_ty(&self.typed.types, t))
                .is_some_and(|adt| self.typed.adts.adts[adt as usize].repr.simd),
        };
        if scalar.is_some() || vector {
            // rustc's `classify`: a vector's first eightbyte is SSE, the
            // rest its upper half (SSEUP); INTEGER dominates.
            let mut class = match scalar {
                Some(_) if !vector => match scalar {
                    Some(Ty::F32 | Ty::F64) => Classes::SSE,
                    _ => Classes::INTEGER,
                },
                _ => Classes::SSE,
            };
            let end = (offset + layout.size).div_ceil(8);
            for at in offset / 8..end.min(eightbytes.len() as u64) {
                let slot = &mut eightbytes[at as usize];
                *slot = match *slot {
                    0 => class,
                    Classes::INTEGER => Classes::INTEGER,
                    Classes::SSE if class == Classes::SSEUP => Classes::SSE,
                    _ => class,
                };
                if vector && class == Classes::SSE {
                    class = Classes::SSEUP;
                }
            }
            return Ok(());
        }
        let adts = &self.typed.adts;
        match self.typed.types.kind(t) {
            TyKind::Array {
                elem,
                len_lo,
                len_hi,
            } => {
                let size = self.typed.layouts.get(elem).size;
                let len = u64::from(len_lo) | u64::from(len_hi) << 32;
                for at in 0..len {
                    self.c_class(elem, offset + at * size, eightbytes)?;
                }
            }
            TyKind::Adt { .. } => {
                let Some(adt) = adts.of_ty(&self.typed.types, t) else {
                    return Ok(());
                };
                if layout.tag != NONE {
                    self.c_class(
                        layout.tag,
                        offset + u64::from(layout.tag_offset),
                        eightbytes,
                    )?;
                }
                let a = &adts.adts[adt as usize];
                let mut at = 0;
                for variant in a.first..a.first + a.count {
                    for field in adts.variant_fields(variant) {
                        let field_offset = offset + self.typed.layouts.offset(t, at);
                        self.c_class(field.ty, field_offset, eightbytes)?;
                        at += 1;
                    }
                }
            }
            _ => {
                for (at, &part) in (0u32..).zip(self.typed.types.product(t)) {
                    let part_offset = offset + self.typed.layouts.offset(t, at);
                    self.c_class(part, part_offset, eightbytes)?;
                }
            }
        }
        Ok(())
    }
}
