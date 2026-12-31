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
use crate::names::{FxMap, NONE};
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
    /// The type parameters that an expected type gave theirs, with fresh
    /// lifetimes ([`Fact::FreshOperands`]).
    expected: u32,
    /// The callee's declared result.
    result: Option<TyId>,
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
            TyKind::Param { index, .. } if index < 32 && self.expected >> index & 1 != 0 => true,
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
            if formals.is_fresh(&self.cx.out, first + at) {
                self.meets_fresh(value);
            }
            self.consume(value);
        }
    }

    /// Records that `value` is coerced to a type whose lifetimes are fresh:
    /// so are the operands that give it its value.
    fn meets_fresh(&mut self, value: NodeId) {
        let ast = self.ast;
        let mut stack = vec![value];
        while let Some(node) = stack.pop() {
            match ast.node(node).kind {
                Kind::Group(inner) | Kind::Label { body: inner, .. } => stack.push(inner),
                Kind::Attributed { .. } => {
                    let configured = &self.cx.k.files[self.file as usize].configured;
                    let owned = crate::names::walk::active(ast, configured, node);
                    stack.extend(owned.filter(|&owned| owned != node));
                }
                Kind::Block { flavor, tail, .. } if !flavor.is_coroutine() => stack.extend(tail),
                Kind::Expansion { tail, .. } => stack.extend(tail),
                Kind::If { then, els, .. } => stack.extend([Some(then), els].into_iter().flatten()),
                Kind::Match { arms, .. } => {
                    stack.extend(ast.list(arms).iter().filter_map(|arm| {
                        match ast.node(node_id(arm)).kind {
                            Kind::Arm { body, .. } => Some(body),
                            _ => None,
                        }
                    }));
                }
                Kind::Tuple(items) | Kind::Array(items) => {
                    stack.extend(ast.list(items).iter().map(node_id));
                }
                Kind::Struct { path, fields, .. } if !self.writes_arguments(path) => {
                    let configured = &self.cx.k.files[self.file as usize].configured;
                    for (init, value) in crate::names::walk::field_inits(ast, configured, fields) {
                        let formal = self.field_formal(init);
                        if formal != NONE && self.cx.out.types.has_params(formal) {
                            stack.push(value);
                        }
                    }
                }
                Kind::Call { callee, args } if !self.writes_arguments(callee) => {
                    let formals = self.formals_of(self.ty(callee));
                    let args = ast.list(args).iter().map(node_id);
                    stack.extend(
                        args.zip(self.results(&formals))
                            .filter_map(|(arg, of)| of.then_some(arg)),
                    );
                }
                _ => {
                    self.fresh.insert(node.index(), ());
                }
            }
        }
    }

    /// Whether each parameter of `formals` has the type parameters that the
    /// result names, which an expected type gives first (rustc's
    /// `expected_inputs_for_expected_output`).
    fn results(&self, formals: &Formals) -> Vec<bool> {
        let cx = &self.cx.out;
        let named = |t: TyId| {
            let mut params = FxMap::default();
            self.cx.params_in(t, &mut params);
            params
        };
        let Some(result) = formals.result.map(named) else {
            return Vec::new();
        };
        (formals.types.iter())
            .map(|&t| cx.types.has_params(t) && named(t).keys().any(|at| result.contains_key(at)))
            .collect()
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

    /// The type parameters whose operands type checking gave fresh lifetimes
    /// at `node`.
    fn fresh_operands(&self, node: NodeId) -> u32 {
        let fresh = |&(_, f): &(u64, Fact)| match f {
            Fact::FreshOperands(given) => Some(given),
            _ => None,
        };
        self.facts(node).iter().find_map(fresh).unwrap_or(0)
    }

    /// Consumes the elements `items` of array expression `node`. The first
    /// gives the element type its own, with fresh lifetimes, which the
    /// others are coerced to.
    pub(super) fn elements(&mut self, node: NodeId, items: ListId) {
        let fresh = self.fresh_operands(node) != 0;
        let mut given = false;
        for value in self.ast.list(items).iter().map(node_id) {
            if fresh && given {
                self.meets_fresh(value);
            }
            given |= self.ty(value) != super::ty::NEVER;
            self.consume(value);
        }
    }

    /// The declared type of the field that `init` initializes, or [`NONE`].
    fn field_formal(&self, init: NodeId) -> TyId {
        let at = self.facts(init).iter().find_map(|&(_, f)| match f {
            Fact::Field(at) => Some(at),
            _ => None,
        });
        let field = at.and_then(|at| self.cx.out.records.fields.get(at as usize));
        field.map_or(NONE, |f| f.ty)
    }

    /// Consumes the values `inits` of struct expression `node` of `path`.
    pub(super) fn field_values(&mut self, node: NodeId, path: NodeId, inits: &[(NodeId, NodeId)]) {
        let formals = Formals {
            types: inits
                .iter()
                .map(|&(init, _)| self.field_formal(init))
                .collect(),
            written: self.writes_arguments(path),
            expected: self.fresh_operands(node),
            ..Formals::default()
        };
        self.arguments(inits.iter().map(|init| init.1), &formals, 0);
    }

    /// Whether `path` writes type arguments other than `_`, or may.
    fn writes_arguments(&self, path: NodeId) -> bool {
        let inferred = |arg: &u32| self.ast.node(node_id(arg)).kind == Kind::InferType;
        match self.ast.node(path).kind {
            Kind::Name => false,
            Kind::Path { segments, .. } => (self.ast.list(segments).iter())
                .any(|segment| self.writes_arguments(node_id(segment))),
            Kind::Applied { args, output, .. } => {
                output.is_some() || !self.ast.list(args).iter().all(inferred)
            }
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
            Some(TyKind::Function { params, result, .. }) => Formals {
                types: types.list(params).to_vec(),
                given: true,
                result: Some(result),
                ..Formals::default()
            },
            _ => Formals::default(),
        }
    }

    /// Whether operand `node` of place type `ty` is a shared reference that
    /// its call or literal reborrows ([`Walk::arguments`]).
    pub(super) fn reborrowed_argument(&self, node: NodeId, ty: TyId) -> bool {
        self.fresh.contains_key(&node.index())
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
