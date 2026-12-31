//! Which operands of a closure's calls and struct expressions are
//! reborrowed.
//!
//! rustc's `coerce_borrowed_pointer` reborrows a shared reference coerced
//! to a reference type (`&*x`), unless the two are one type, lifetimes
//! included. A callee's own lifetimes are fresh at each call, and so are a
//! struct expression's: `|| m.store(s)` captures `*s`, which may live as
//! long as `s: &'e str` says, and not `s`. Type checking gives those
//! lifetimes no regions of the call, so an operand's type may equal its
//! parameter's there, and the callee's declaration tells.

use super::Fact;
use super::capture::Walk;
use super::ty::{Region, TyId, TyKind, Types};
use super::variance::Variance;
use crate::names::NONE;
use crate::syntax::{Kind, ListId, NodeId};

/// The declared types of a callee's parameters or a literal's fields.
#[derive(Default)]
pub(super) struct Formals {
    types: Vec<TyId>,
    /// Whether their lifetimes from outside the signature are types' of the
    /// closure's function: a function pointer's (`fn(&'x u8)`).
    given: bool,
    /// Whether the callee's type arguments are written.
    written: bool,
}

impl Formals {
    /// Whether a shared reference passed for parameter `at` meets a type
    /// with a lifetime of the call's.
    fn is_fresh(&self, cx: &super::Typed, at: usize) -> bool {
        let Some(&formal) = self.types.get(at).filter(|&&t| t != NONE) else {
            return false;
        };
        match cx.types.kind(formal) {
            TyKind::Reference {
                mutable: false,
                region,
                ..
            } => {
                region != Region::STATIC
                    && !(self.given && region.as_bound().is_none_or(|(depth, _)| depth > 0))
            }
            // An earlier argument (the receiver) gave a type parameter its
            // type, whose lifetimes are fresh too unless it is held where
            // only the very type is allowed (`&mut Vec<T>`): rustc
            // generalizes a type that a variable takes by subtyping.
            TyKind::Param { .. } if !self.written && !self.given => (self.types[..at].iter())
                .find_map(|&t| first_use(cx, t, formal, Variance::Co))
                .is_some_and(|v| v != Variance::Inv),
            _ => false,
        }
    }
}

/// The variance of the first use of type parameter `param` in `ty`, which
/// is used with variance `outer`.
fn first_use(cx: &super::Typed, ty: TyId, param: TyId, outer: Variance) -> Option<Variance> {
    if ty == param {
        return Some(outer);
    }
    let types: &Types = &cx.types;
    let all = |items: &[TyId], outer: Variance| {
        (items.iter()).find_map(|&t| first_use(cx, t, param, outer))
    };
    match types.kind(ty) {
        TyKind::Reference {
            mutable, referent, ..
        }
        | TyKind::Pointer {
            mutable,
            pointee: referent,
        } => {
            let inner = if mutable { Variance::Inv } else { outer };
            first_use(cx, referent, param, inner)
        }
        TyKind::Slice(elem) | TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } => {
            first_use(cx, elem, param, outer)
        }
        TyKind::Tuple(items) => all(types.list(items), outer),
        TyKind::Adt { def, targs, .. } => {
            let variances = cx.type_variances_of(def);
            let targs = types.list(targs).iter().enumerate();
            targs.into_iter().find_map(|(at, &t)| {
                let own = variances.get(at).copied().unwrap_or(Variance::Inv);
                first_use(cx, t, param, outer.xform(own))
            })
        }
        TyKind::Function { params, result, .. } => {
            all(types.list(params), outer.xform(Variance::Contra))
                .or_else(|| first_use(cx, result, param, outer))
        }
        TyKind::Projection { targs, .. }
        | TyKind::Opaque { targs, .. }
        | TyKind::Dynamic { targs, .. } => all(types.list(targs), Variance::Inv),
        _ => None,
    }
}

impl Walk<'_, '_> {
    /// Consumes operands `values`, the first for parameter `first`.
    pub(super) fn arguments(
        &mut self,
        values: impl IntoIterator<Item = NodeId>,
        formals: &Formals,
        first: usize,
    ) {
        for (at, value) in values.into_iter().enumerate() {
            let fresh = formals.is_fresh(&self.cx.out, first + at);
            self.argument = if fresh { value.index() } else { NONE };
            self.consume(value);
        }
        self.argument = NONE;
    }

    /// Consumes the arguments `args` of a call `node` of `callee`.
    pub(super) fn call_arguments(&mut self, node: NodeId, callee: NodeId, args: ListId) {
        let bound = (self.facts(node).iter()).any(|(_, f)| matches!(f, Fact::Callable { .. }));
        let formals = match bound {
            // The signature a callable bound or object gives.
            true => self.signature_formals(self.called_signature(node)),
            false => Formals {
                written: self.writes_arguments(callee),
                ..self.formals_of(self.ty(callee))
            },
        };
        self.arguments(self.ast.list(args).iter().map(node_id), &formals, 0);
    }

    /// Consumes the arguments `args` of method call `node`, which writes
    /// type arguments if `written`.
    pub(super) fn method_arguments(&mut self, node: NodeId, args: ListId, written: bool) {
        let callee = (self.facts(node).iter()).find_map(|&(_, f)| match f {
            Fact::Method { callee, .. } => Some(callee),
            _ => None,
        });
        let formals = Formals {
            written,
            ..self.formals_of(callee.unwrap_or(NONE))
        };
        self.arguments(self.ast.list(args).iter().map(node_id), &formals, 1);
    }

    /// Consumes the values `inits` of a struct expression of `path`.
    pub(super) fn field_values(&mut self, path: NodeId, inits: &[(NodeId, NodeId)]) {
        let field = |init: NodeId| {
            let at = self.facts(init).iter().find_map(|&(_, f)| match f {
                Fact::Field(at) => Some(at),
                _ => None,
            });
            Some(self.cx.out.records.fields.get(at? as usize)?.ty)
        };
        let formals = Formals {
            types: (inits.iter())
                .map(|&(init, _)| field(init).unwrap_or(NONE))
                .collect(),
            given: false,
            written: self.writes_arguments(path),
        };
        self.arguments(inits.iter().map(|init| init.1), &formals, 0);
    }

    /// Whether `path` writes type arguments, or may.
    fn writes_arguments(&self, path: NodeId) -> bool {
        match self.ast.node(path).kind {
            Kind::Name => false,
            Kind::Path { segments, .. } => self.ast.list(segments).iter().any(|segment| {
                let segment = self.ast.node(node_id(segment)).kind;
                !matches!(segment, Kind::Name)
            }),
            _ => true,
        }
    }

    /// The signature of call `node`.
    fn called_signature(&self, node: NodeId) -> TyId {
        let facts = self.facts(node).iter();
        let signature = |&(_, f): &(u64, Fact)| match f {
            Fact::Call { signature } => Some(signature),
            _ => None,
        };
        facts.into_iter().find_map(signature).unwrap_or(NONE)
    }

    /// The declared parameters of callee type `ty`: a function item's own
    /// (its definition's, before its arguments) or a pointer's (none for
    /// any other callee).
    fn formals_of(&self, ty: TyId) -> Formals {
        let types = &self.cx.out.types;
        if ty == NONE {
            return Formals::default();
        }
        let TyKind::FnItem { def, .. } = types.kind(ty) else {
            return self.signature_formals(ty);
        };
        let own = self.cx.out.def_ty.get(def as usize).copied();
        match own.filter(|&t| t != NONE).map(|t| types.kind(t)) {
            Some(TyKind::FnItem { sig, .. }) => Formals {
                given: false,
                ..self.signature_formals(sig)
            },
            _ => Formals::default(),
        }
    }

    /// The parameters of signature `sig`.
    fn signature_formals(&self, sig: TyId) -> Formals {
        let types = &self.cx.out.types;
        match (sig != NONE).then(|| types.kind(sig)) {
            Some(TyKind::Function { params, .. }) => Formals {
                types: types.list(params).to_vec(),
                given: true,
                written: false,
            },
            _ => Formals::default(),
        }
    }

    /// Whether operand `node` of place type `ty` is a shared reference that
    /// its call or literal reborrows ([`Walk::arguments`]).
    pub(super) fn reborrowed_argument(&self, node: NodeId, ty: TyId) -> bool {
        self.argument == node.index()
            && ty != NONE
            && matches!(
                self.cx.out.types.kind(ty),
                TyKind::Reference { mutable: false, .. }
            )
    }
}

fn node_id(raw: &u32) -> NodeId {
    NodeId::from_index(*raw)
}
