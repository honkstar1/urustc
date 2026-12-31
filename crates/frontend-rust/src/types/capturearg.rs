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
use crate::syntax::{ItemKind, Kind, ListId, NodeId};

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
    /// What a shared reference passed for parameter `at`, or for the part
    /// `formal` of it, meets: a type with a lifetime of the call's ([`NONE`]),
    /// or one that names its own.
    fn target(&self, cx: &mut super::Typed, formal: TyId, at: usize) -> Option<TyId> {
        if formal == NONE {
            return None;
        }
        match cx.types.kind(formal) {
            TyKind::Reference {
                mutable: false,
                region,
                ..
            } => {
                let outer = |r: Region| r.as_bound().is_none_or(|(depth, _)| depth > 0);
                if region != Region::STATIC && !(self.given && outer(region)) {
                    return Some(NONE);
                }
                if cx.types.has_params(formal) && !self.given || cx.types.binds_within(formal, 1) {
                    return None;
                }
                // (A signature names them one binder in.)
                Some(match self.given {
                    true => cx.types.unshift(formal, 1),
                    false => formal,
                })
            }
            // An earlier argument (the receiver) gave a type parameter its
            // type, whose lifetimes are fresh too unless it is held where
            // only the very type is allowed (`&mut Vec<T>`): rustc
            // generalizes a type that a variable takes by subtyping.
            TyKind::Param { index, .. } if index < 32 && self.expected >> index & 1 != 0 => {
                Some(NONE)
            }
            TyKind::Param { .. } if !self.written && !self.given => (self.types[..at].iter())
                .find_map(|&t| first_use(cx, t, formal, Variance::Co))
                .and_then(|v| (v != Variance::Inv).then_some(NONE)),
            _ => None,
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
            if let Some(&formal) = formals.types.get(first + at) {
                self.meets(value, formal, formals, first + at);
            }
            self.consume(value);
        }
    }

    /// Records the operands that give `value` its value and that parameter
    /// `at` of `formals`, or the part `formal` of it, meets with fresh
    /// lifetimes: an element of a tuple or array expression is coerced to
    /// its own.
    fn meets(&mut self, value: NodeId, formal: TyId, formals: &Formals, at: usize) {
        if let Some(given) = formals.target(&mut self.cx.out, formal, at) {
            return self.meets_given(value, given);
        }
        if formal == NONE {
            return;
        }
        let (ast, types) = (self.ast, &self.cx.out.types);
        let parts: Vec<(&u32, TyId)> = match (ast.node(value).kind, types.kind(formal)) {
            (Kind::Group(inner), _) => return self.meets(inner, formal, formals, at),
            (Kind::Tuple(items), TyKind::Tuple(parts)) => (ast.list(items).iter())
                .zip(types.list(parts).iter().copied())
                .collect(),
            (Kind::Array(items), TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. }) => {
                ast.list(items).iter().map(|item| (item, elem)).collect()
            }
            _ => Vec::new(),
        };
        for (item, part) in parts {
            self.meets(node_id(item), part, formals, at);
        }
    }

    /// Records the operands that give `node` its value where a pending goal
    /// decided the target it is coerced to ([`Fact::FreshTarget`]).
    pub(super) fn meets_decided(&mut self, node: NodeId) {
        let given = (self.facts(node).iter()).find_map(|&(_, f)| match f {
            Fact::FreshTarget(given) => Some(given),
            _ => None,
        });
        if let Some(given) = given {
            self.meets_given(node, given);
        }
    }

    /// Records that `value` is coerced to a type whose lifetimes are fresh.
    fn meets_fresh(&mut self, value: NodeId) {
        self.meets_given(value, NONE);
    }

    /// Records that `value` is coerced to type `given`, or to one whose
    /// lifetimes are fresh ([`NONE`]): so are the operands that give it its
    /// value. One of the same type, lifetimes included, is not reborrowed. An
    /// assumption or a function pointer gives the lifetimes it names (`Q:
    /// P<&'x u8>`), which a parameter `m: &'x u8` has too; an
    /// implementation's own are fresh, and so are those of a type that is
    /// inferred (`let k = m;`) and what a call or literal makes of an expected
    /// type.
    fn meets_given(&mut self, value: NodeId, given: TyId) {
        let ast = self.ast;
        let mut stack = vec![(value, given)];
        while let Some((node, given)) = stack.pop() {
            let types = &self.cx.out.types;
            let of = (given != NONE).then(|| types.kind(given));
            match ast.node(node).kind {
                Kind::Group(inner) | Kind::Label { body: inner, .. } => stack.push((inner, given)),
                Kind::Attributed { .. } => {
                    let configured = &self.cx.k.files[self.file as usize].configured;
                    let owned = crate::names::walk::active(ast, configured, node);
                    let owned = owned.filter(|&owned| owned != node);
                    stack.extend(owned.map(|owned| (owned, given)));
                }
                Kind::Block { flavor, tail, .. } if !flavor.is_coroutine() => {
                    stack.extend(tail.map(|tail| (tail, given)));
                }
                Kind::Expansion { tail, .. } => stack.extend(tail.map(|tail| (tail, given))),
                Kind::If { then, els, .. } => {
                    let branches = [Some(then), els].into_iter().flatten();
                    stack.extend(branches.map(|branch| (branch, given)));
                }
                Kind::Match { arms, .. } => {
                    stack.extend(ast.list(arms).iter().filter_map(|arm| {
                        match ast.node(node_id(arm)).kind {
                            Kind::Arm { body, .. } => Some((body, given)),
                            _ => None,
                        }
                    }));
                }
                Kind::Tuple(items) => {
                    let parts = match of {
                        Some(TyKind::Tuple(parts)) => types.list(parts),
                        _ => &[],
                    };
                    let parts = parts.iter().copied().chain(std::iter::repeat(NONE));
                    stack.extend(ast.list(items).iter().map(node_id).zip(parts));
                }
                Kind::Array(items) => {
                    let part = match of {
                        Some(TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. }) => elem,
                        _ => NONE,
                    };
                    stack.extend(ast.list(items).iter().map(|item| (node_id(item), part)));
                }
                Kind::Struct { path, fields, .. } if !self.writes_arguments(path) => {
                    let configured = &self.cx.k.files[self.file as usize].configured;
                    for (init, value) in crate::names::walk::field_inits(ast, configured, fields) {
                        let formal = self.field_formal(init);
                        if formal != NONE && self.cx.out.types.has_params(formal) {
                            stack.push((value, NONE));
                        }
                    }
                }
                Kind::Call { callee, args } if !self.writes_arguments(callee) => {
                    let formals = self.formals_of(self.ty(callee));
                    let args = ast.list(args).iter().map(node_id);
                    let named = args.zip(self.results(&formals));
                    stack.extend(named.filter_map(|(arg, of)| of.then_some((arg, NONE))));
                }
                _ => {
                    let named = matches!(of, Some(TyKind::Reference { region, .. })
                        if region.as_var().is_none());
                    let open = (self.facts(node).iter()).any(|f| matches!(f.1, Fact::OpenOperand));
                    if !open && !(named && self.ty(node) == given && self.writes_type(node)) {
                        self.fresh.insert(node.index(), ());
                    }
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

    /// Whether the type of place `node` is one that its variable's
    /// declaration writes: a parameter's or that of a `let` with an
    /// annotation. The body of an async function or closure binds the
    /// parameters again, to variables of inferred types. A pattern of an
    /// aggregate writes its fields' lifetimes only where its path does (`let
    /// Self(m) = self;`), but leaves a type argument as it is.
    fn writes_type(&self, node: NodeId) -> bool {
        let Some(root) = self.place_root(node) else {
            return false;
        };
        let k = &self.cx.k;
        let (def, mut scope) = (&k.defs[root as usize], k.defs[root as usize].scope);
        let mut owner = NONE;
        while scope != NONE && owner == NONE {
            let at = &k.scopes[scope as usize];
            (owner, scope) = (at.owner, at.parent);
        }
        if owner == NONE || k.defs[owner as usize].file != self.file || def.file != self.file {
            return false;
        }
        let item = NodeId::from_index(k.defs[owner as usize].node);
        let parents = crate::names::walk::parents(self.ast, item);
        let (mut at, mut annotated) = (def.node, None);
        // The subpattern that records its field.
        let (mut field, mut named) = (at, false);
        while let Some(&parent) = parents.get(&at) {
            let kind = self.ast.node(NodeId::from_index(parent)).kind;
            match kind {
                Kind::Parameter { ty, .. } => annotated = Some(ty.is_some()),
                Kind::Closure { is_async, .. } => return annotated == Some(true) && !is_async,
                // (`self` need not state its type.)
                Kind::Item(id) => {
                    return match self.ast.item(id).kind {
                        ItemKind::Function(sig) => annotated.is_some() && !sig.is_async,
                        _ => false,
                    };
                }
                Kind::Let(id) => return named || self.ast.let_stmt(id).ty.is_some(),
                Kind::LetCondition { .. } | Kind::Arm { .. } | Kind::Block { .. } => return named,
                Kind::Pattern {
                    path: Some(path), ..
                }
                | Kind::StructPattern { path, .. }
                    if !named =>
                {
                    named = self.names_lifetimes(path, parent);
                    let formal = self.field_formal(NodeId::from_index(field));
                    if !named && (formal == NONE || self.cx.out.types.has_regions(formal)) {
                        return false;
                    }
                }
                _ => {}
            }
            if !matches!(kind, Kind::PatternField { .. }) {
                field = parent;
            }
            at = parent;
        }
        false
    }

    /// Whether `path` of pattern `pattern` writes the lifetimes of its
    /// aggregate: `S::<'x>`, or `Self` but for a variant that is called.
    fn names_lifetimes(&self, path: NodeId, pattern: u32) -> bool {
        let text = |node: NodeId| {
            let source = &self.cx.k.files[self.file as usize];
            &source.text[self.ast.node(node).span.range()]
        };
        match self.ast.node(path).kind {
            Kind::Name => text(path) == "Self",
            Kind::Applied { args, .. } => (self.ast.list(args).iter()).any(|arg| {
                let arg = text(node_id(arg));
                arg.starts_with('\'') && arg != "'_"
            }),
            Kind::Path { segments, .. } => {
                let of = self.ast.node(NodeId::from_index(pattern)).kind;
                let record = matches!(of, Kind::StructPattern { .. });
                (self.ast.list(segments).iter()).any(|segment| {
                    let segment = node_id(segment);
                    let own = self.ast.node(segment).kind == Kind::Name;
                    (record || !own) && self.names_lifetimes(segment, pattern)
                })
            }
            _ => false,
        }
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
