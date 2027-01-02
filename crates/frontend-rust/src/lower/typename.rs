//! The `type_name` intrinsic: a concrete type's name as a static string,
//! as rustc's `type_name` printer spells it. Primitives print by name;
//! references, pointers, slices, arrays, tuples, function pointers and
//! trait objects by their syntax; a type with an identity (a nominal
//! type, a function item, a closure) by its definition's path and
//! arguments ([`Names::path`]). Lifetimes are omitted but where an
//! argument list or a quantified reference has one, which prints `'_`
//! (`fn(&'_ u8)` for `fn(&u8)`, whose binder says where its lifetimes are).
//! A debugger's names ([`Names::closures`]) have no lifetimes, every argument
//! and the numbers of closures instead, as rustc's `compute_debuginfo_type_name`.
//! `type_id` is a type's identity hash ([`crate::types::typeid`]).

use super::func::Frame;
use super::{LResult, Lower};
use crate::lowered::Operand;
use crate::metadata::marks::Within;
use crate::metadata::{DeclKind, ROOT};
use crate::names::{Crate, DefKind, FxMap, NONE, PRIMITIVES, ScopeKind};
use crate::types::generated::Generated;
use crate::types::ty::{Binders, Conv, Link, NEVER, Places, Step, TyId, TyKind, USIZE};
use crate::types::{Typed, closure};
use std::rc::Rc;

mod values;

/// The printer of one name.
struct Names<'a> {
    k: &'a Crate,
    typed: &'a Typed,
    out: String,
    /// Whether paths leave out the crate's own name, as a diagnostic's do.
    brief: bool,
    /// The function pointers and objects around the type at hand that bind
    /// lifetimes in it: where, and the type's own node of those places.
    /// Erasure leaves only this of the lifetimes.
    bound: Vec<(Rc<Places<u32>>, u32)>,
    /// For a debugger's names, what closures are called.
    closures: Option<&'a Closures>,
}

/// What a debugger calls each closure and async body, which have no names: the
/// one that it is in, or [`NONE`], and its own name's parts around `_env`.
pub struct Closures(Vec<(u32, &'static str, u32)>);

impl Closures {
    pub fn new(k: &Crate, typed: &Typed) -> Closures {
        let recs = &typed.closures.recs;
        let holders = closure::holders(k, typed);
        let mut counts: FxMap<(u32, u32), u32> = FxMap::default();
        let mut names: Vec<_> = (recs.iter().zip(&typed.types.closures))
            .map(|(rec, shape)| {
                let what = match shape.generated {
                    Some(Generated::Async) if rec.of_fn => "async_fn",
                    Some(Generated::Async) if shape.is_call_future() => "async_closure",
                    Some(Generated::Async) => "async_block",
                    Some(Generated::Gen) => "gen_block",
                    Some(Generated::Coroutine { .. }) => "coroutine",
                    None => "closure",
                };
                (NONE, what, rec.index)
            })
            .collect();
        for id in closure::in_source_order(k, typed) {
            let (rec, shape) = (&recs[id as usize], &typed.types.closures[id as usize]);
            let holder = holders[id as usize];
            let name = &mut names[id as usize];
            name.0 = holder;
            // (Both futures of an async closure are its first.)
            name.2 = 0;
            if !shape.is_call_future() {
                let next = counts.entry((rec.def, holder)).or_default();
                name.2 = *next;
                *next += 1;
            }
        }
        Closures(names)
    }
}

/// What a scope's definitions are declared in.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Place {
    Module(u32),
    /// A place in another crate.
    Imported(u32, Within),
    /// A function's body (its blocks are no definitions), so many
    /// closures deep.
    Function(u32, u32),
    /// An enum, its variants'.
    Type(u32),
    /// The trait or impl of this scope, its members'.
    Members(u32),
}

/// Where the step `step` from node `at` of `places` ends.
fn link(places: &Places<u32>, at: u32, step: Step<u32>) -> Option<Link> {
    let node = &places.nodes[at as usize];
    node.iter()
        .find(|&&(s, _)| s == step)
        .map(|&(_, link)| link)
}

/// Where `def`, an own definition, is written, an impl's member with its
/// impl; `None` for a trait's or an enum's, whose paths begin with it.
pub fn place(k: &Crate, typed: &Typed, def: u32) -> Option<Place> {
    let names = Names::of(k, typed);
    match names.parent(k.defs[def as usize].scope) {
        Place::Type(_) => None,
        Place::Members(_) if typed.traits.trait_of_member(def).is_some() => None,
        Place::Members(scope) => Some(names.parent(k.scopes[scope as usize].parent)),
        place => Some(place),
    }
}

/// The path of what is declared in `place` up to its own name.
pub fn place_name(k: &Crate, typed: &Typed, place: Place) -> String {
    Names::of(k, typed).rendered(|names| names.place(place))
}

impl Closures {
    fn names<'a>(&'a self, k: &'a Crate, typed: &'a Typed) -> Names<'a> {
        Names {
            closures: Some(self),
            ..Names::of(k, typed)
        }
    }

    /// The path of function `def`, without arguments.
    pub fn function(&self, k: &Crate, typed: &Typed, def: u32) -> String {
        (self.names(k, typed)).rendered(|names| names.path(def, 0, &[], &[]))
    }

    /// The path of closure `id`'s function with the arguments `targs`.
    pub fn closure(&self, k: &Crate, typed: &Typed, id: u32, targs: &[TyId]) -> String {
        (self.names(k, typed)).rendered(|names| names.numbered(id, targs, &[], ""))
    }

    /// The path of function item `t`.
    pub fn called(&self, k: &Crate, typed: &Typed, t: TyId) -> String {
        match typed.types.kind(t) {
            TyKind::FnItem { def, targs, .. } if def != NONE => (self.names(k, typed))
                .rendered(|names| names.function_item(def, typed.types.list(targs), &[])),
            _ => self.item(k, typed, t),
        }
    }

    /// The name of concrete type `t`. A function's own type is called what
    /// a pointer to it would be.
    pub fn item(&self, k: &Crate, typed: &Typed, t: TyId) -> String {
        (self.names(k, typed)).rendered(|names| names.ty(t, &[]))
    }
}

/// Concrete type `t`'s name.
pub fn type_name(k: &Crate, typed: &Typed, t: TyId) -> String {
    Names::of(k, typed).rendered(|names| names.ty(t, &[]))
}

/// Concrete type `t`'s name in a message, where the crate's own types have
/// no crate name.
pub fn message_type_name(k: &Crate, typed: &Typed, t: TyId) -> String {
    let mut names = Names::of(k, typed);
    names.brief = true;
    names.rendered(|names| names.ty(t, &[]))
}

impl Names<'_> {
    /// Appends `t`'s name, its parameters given by `env`; one that is
    /// not prints `_`.
    fn ty(&mut self, t: TyId, env: &[TyId]) {
        let typed = self.typed;
        let types = &typed.types;
        match types.kind(t) {
            TyKind::Prim(p) => self.out.push_str(PRIMITIVES[p as usize]),
            TyKind::Never => self.out.push('!'),
            TyKind::Reference {
                mutable,
                referent,
                region,
            } => {
                self.out.push('&');
                let bound = region.as_bound().is_some() || self.binds(Step::Part(0));
                if bound && self.closures.is_none() {
                    self.out.push_str("'_ ");
                }
                self.out.push_str(if mutable { "mut " } else { "" });
                self.part_ty(Step::Part(1), referent, env);
            }
            TyKind::Pointer { mutable, pointee } => {
                (self.out).push_str(if mutable { "*mut " } else { "*const " });
                self.part_ty(Step::Part(0), pointee, env);
            }
            TyKind::Slice(elem) => {
                self.out.push('[');
                self.part_ty(Step::Part(0), elem, env);
                self.out.push(']');
            }
            TyKind::Array {
                elem,
                len_lo,
                len_hi,
            } => {
                self.out.push('[');
                self.part_ty(Step::Part(0), elem, env);
                self.out.push_str("; ");
                let len = u64::from(len_hi) << 32 | u64::from(len_lo);
                self.constant(USIZE, u128::from(len));
                self.out.push(']');
            }
            TyKind::ArrayN { elem, len } => {
                self.out.push('[');
                self.part_ty(Step::Part(0), elem, env);
                self.out.push_str("; ");
                self.ty(len, env);
                self.out.push(']');
            }
            TyKind::Tuple(items) => {
                let items = types.list(items);
                self.out.push('(');
                self.list(0, items, env);
                let comma = items.len() == 1 && self.closures.is_none();
                self.out.push_str(if comma { ",)" } else { ")" });
            }
            TyKind::Function {
                binders,
                is_unsafe,
                c_abi,
                params,
                result,
            } => {
                (self.out).push_str(if is_unsafe { "unsafe " } else { "" });
                (self.out).push_str(match c_abi {
                    Conv::Rust => "",
                    Conv::C | Conv::CVariadic => "extern \"C\" ",
                    Conv::CUnwind | Conv::CUnwindVariadic => "extern \"C-unwind\" ",
                    Conv::Sysv64 | Conv::Sysv64Variadic => "extern \"sysv64\" ",
                    Conv::Sysv64Unwind | Conv::Sysv64UnwindVariadic => "extern \"sysv64-unwind\" ",
                    Conv::RustCall => "extern \"rust-call\" ",
                    Conv::System | Conv::SystemVariadic => "extern \"system\" ",
                    Conv::SystemUnwind | Conv::SystemUnwindVariadic => "extern \"system-unwind\" ",
                    Conv::Cdecl | Conv::CdeclVariadic => "extern \"cdecl\" ",
                    Conv::CdeclUnwind | Conv::CdeclUnwindVariadic => "extern \"cdecl-unwind\" ",
                    Conv::Win64 | Conv::Win64Variadic => "extern \"win64\" ",
                    Conv::Win64Unwind | Conv::Win64UnwindVariadic => "extern \"win64-unwind\" ",
                    Conv::Efiapi | Conv::EfiapiVariadic => "extern \"efiapi\" ",
                    Conv::Custom => "extern \"custom\" ",
                });
                self.out.push_str("fn(");
                let outer = self.enter(binders);
                let params = types.list(params);
                self.list(0, params, env);
                (self.out).push_str(if c_abi.is_variadic() { ", ...)" } else { ")" });
                self.result(Step::Part(params.len() as u32), result, env);
                self.bound = outer;
            }
            TyKind::Dynamic {
                shape,
                args,
                targs,
                region,
            } => {
                let shape = types.dyn_shape(shape);
                let regions = types.list(args).len();
                let own = regions + types.list(targs).len() - shape.assoc.len();
                let bounded = region.as_bound().is_some() || self.binds(Step::Part(own as u32));
                let many = usize::from(shape.principal != NONE) + shape.autos.len() > 1;
                let (within, bound) = match self.closures {
                    Some(_) => (many, ")"),
                    None => (bounded, " + '_)"),
                };
                self.out.push_str(if within { "(dyn " } else { "dyn " });
                let (principal, targs) = (shape.principal, types.list(targs));
                let outer = self.enter(shape.word);
                self.object(principal, shape.assoc, (regions, targs), env);
                self.bound = outer;
                let mut autos: Vec<String> = (shape.autos.iter())
                    .map(|&def| self.part().rendered(|n| n.path(def, 0, &[], env)))
                    .collect();
                autos.sort_unstable();
                for (at, name) in autos.iter().enumerate() {
                    if at > 0 || shape.principal != NONE {
                        self.out.push_str(" + ");
                    }
                    self.out.push_str(name);
                }
                self.out.push_str(if within { bound } else { "" });
            }
            TyKind::Adt { def, targs, .. } => {
                let regions = typed.generics_of(def).0.len();
                self.path(def, regions, types.list(targs), env);
            }
            TyKind::Foreign { def } => self.path(def, 0, &[], env),
            TyKind::FnItem { sig, .. } if sig != NONE && self.closures.is_some() => {
                self.ty(sig, env);
            }
            TyKind::FnItem { def, targs, .. } if def != NONE => {
                self.function_item(def, types.list(targs), env);
            }
            TyKind::Closure { id, targs, .. } => self.closure(id, types.list(targs), env),
            TyKind::Param { index, .. } | TyKind::ConstParam { index, .. } => {
                match env.get(index as usize) {
                    Some(&t) => self.ty(t, &[]),
                    None => self.out.push('_'),
                }
            }
            TyKind::ConstValue { ty, value } => self.constant(ty, types.value(value)),
            TyKind::Pattern { base, .. } => self.part_ty(Step::Part(0), base, env),
            _ => self.out.push('_'),
        }
    }

    fn of<'a>(k: &'a Crate, typed: &'a Typed) -> Names<'a> {
        Names {
            k,
            typed,
            out: String::new(),
            brief: false,
            bound: Vec::new(),
            closures: None,
        }
    }

    /// A printer of a part of this one's name.
    fn part(&self) -> Self {
        Names {
            out: String::new(),
            bound: self.bound.clone(),
            ..*self
        }
    }

    fn rendered(mut self, print: impl FnOnce(&mut Self)) -> String {
        print(&mut self);
        self.out
    }

    /// The path of function `def` with the arguments `targs`.
    fn function_item(&mut self, def: u32, targs: &[TyId], env: &[TyId]) {
        self.path(def, 0, targs, env);
        let kind = self.k.defs[def as usize].kind;
        if matches!(
            kind,
            DefKind::Constructor | DefKind::Variant | DefKind::Struct
        ) {
            self.out.push_str("::{{constructor}}");
        }
    }

    /// Goes into the binder with word `word`: what [`Self::bound`] was.
    fn enter(&mut self, word: Binders) -> Vec<(Rc<Places<u32>>, u32)> {
        let outer = self.bound.clone();
        if let Some(places) = self.typed.types.binder_places(word)
            && let Some(own) = places.nodes.len().checked_sub(1)
        {
            self.bound.push((Rc::new(places), own as u32));
        }
        outer
    }

    /// Whether a binder around the type at hand has the lifetime at `step`.
    fn binds(&self, step: Step<u32>) -> bool {
        let lifetime = |(places, at): &(Rc<Places<u32>>, u32)| {
            matches!(link(places, *at, step), Some(Link::Lifetime(_)))
        };
        self.bound.iter().any(lifetime)
    }

    /// Appends the name of `t`, the part at `step` of the type at hand.
    fn part_ty(&mut self, step: Step<u32>, t: TyId, env: &[TyId]) {
        if self.bound.is_empty() {
            return self.ty(t, env);
        }
        let outer = self.bound.clone();
        self.bound
            .retain_mut(|(places, at)| match link(places, *at, step) {
                Some(Link::Node(to)) => {
                    *at = to;
                    true
                }
                _ => false,
            });
        self.ty(t, env);
        self.bound = outer;
    }

    /// The parts `items` of the type at hand, the first of which is number
    /// `from`.
    fn list(&mut self, from: u32, items: &[TyId], env: &[TyId]) {
        for (at, &item) in (from..).zip(items) {
            if at > from {
                self.out.push_str(", ");
            }
            self.part_ty(Step::Part(at), item, env);
        }
    }

    /// ` -> T` for the part `T` at `step`, unless `T` is `()`.
    fn result(&mut self, step: Step<u32>, result: TyId, env: &[TyId]) {
        let types = &self.typed.types;
        if !matches!(types.kind(result), TyKind::Tuple(items) if types.list(items).is_empty()) {
            self.out.push_str(" -> ");
            self.part_ty(step, result, env);
        }
    }

    /// A trait object's principal trait with its arguments, then the
    /// equated values `targs` ends with; a callable trait's in its
    /// parenthesized form.
    fn object(
        &mut self,
        principal: u32,
        assoc: &[u32],
        (regions, targs): (usize, &[TyId]),
        env: &[TyId],
    ) {
        if principal == NONE {
            return;
        }
        let types = &self.typed.types;
        let (targs, values) = targs.split_at(targs.len() - assoc.len().min(targs.len()));
        let lang = self.typed.traits.lang_of(principal);
        if self.closures.is_none()
            && lang.is_some_and(|l| l.callable_kind().is_some())
            && let (&[inputs], &[output]) = (targs, values)
            && let TyKind::Tuple(_) = types.kind(inputs)
        {
            self.path(principal, 0, &[], env);
            self.part_ty(Step::Part(regions as u32), inputs, env);
            // (One input's tuple ends in a comma, a call's list does not.)
            if self.out.ends_with(",)") {
                self.out.truncate(self.out.len() - 2);
                self.out.push(')');
            }
            return self.result(Step::Value(assoc[0]), output, env);
        }
        let constraints: Vec<(u32, TyId)> = (assoc.iter().copied())
            .zip(values.iter().copied())
            .collect();
        self.path(principal, 0, &[], env);
        // (An object's `Self` is no argument's default.)
        let args: Vec<TyId> = std::iter::once(NEVER)
            .chain(targs.iter().copied())
            .collect();
        self.arguments(principal, regions, (&args, 1), &constraints, env);
    }

    /// `<..>` of the lifetime count `regions` of `def`, its arguments
    /// `args` after the first `skip` (its parent's, a trait's `Self`)
    /// without the trailing ones equal to their defaults, and the
    /// equated associated types `assoc`; nothing for none.
    fn arguments(
        &mut self,
        def: u32,
        regions: usize,
        (args, skip): (&[TyId], usize),
        assoc: &[(u32, TyId)],
        env: &[TyId],
    ) {
        let args: Vec<TyId> = args.iter().map(|&t| self.given(t, env)).collect();
        let name = |step, t: TyId| self.part().rendered(|n| n.part_ty(step, t, env));
        let debug = self.closures.is_some();
        let mut items = vec!["'_".to_owned(); if debug { 0 } else { regions }];
        // (An object's parts have no `Self`.)
        let own = usize::from(self.k.defs[def as usize].kind == DefKind::Trait);
        let step = |at: usize| Step::Part((regions + at - own) as u32);
        items.extend((skip..args.len()).map(|at| name(step(at), args[at])));
        let params = self.typed.generics.get(&def).map_or((0, 0), |g| g.params);
        // (The ones that no environment gives say nothing to a debugger.)
        if debug && items.iter().all(|item| item == "_") {
            items.clear();
        }
        for at in (skip..args.len()).rev().take_while(|_| !debug) {
            let at = params.0 as usize + at;
            let default = match self.typed.param_defaults.get(at) {
                Some(&t) if at < params.1 as usize && t < NONE - 1 => t,
                _ => break,
            };
            // (A default may name the parameters before it.)
            let given = self.part().rendered(|n| n.ty(default, &args));
            if self.typed.params[at].default == NONE || items.last() != Some(&given) {
                break;
            }
            items.pop();
        }
        for &(def, value) in assoc {
            let of = self.k.name(self.k.defs[def as usize].name);
            let equals = if debug { "=" } else { " = " };
            items.push(format!("{of}{equals}{}", name(Step::Value(def), value)));
        }
        if !items.is_empty() {
            self.out.push('<');
            self.out.push_str(&items.join(", "));
            self.out.push('>');
        }
    }

    /// Closure `id`'s path: its body's owner's with the arguments
    /// `targs` it captures, and a `{{closure}}` per closure down to it.
    fn closure(&mut self, id: u32, targs: &[TyId], env: &[TyId]) {
        if self.closures.is_some() {
            return self.numbered(id, targs, env, "_env");
        }
        let recs = &self.typed.closures.recs;
        let Some(rec) = recs.get(id as usize) else {
            return self.out.push('_');
        };
        let depth = match rec.is_imported() {
            true => rec.depth,
            false => crate::types::closure::nesting(self.k, self.typed)[id as usize],
        };
        let env: Vec<TyId> = targs.to_vec().iter().map(|&t| self.given(t, env)).collect();
        self.path(rec.def, 0, &env, &[]);
        self.out
            .push_str(&"::{{closure}}".repeat(depth as usize + 1));
    }

    /// Closure `id`'s path for a debugger, with the arguments `targs` last and
    /// `part` in its own name.
    fn numbered(&mut self, id: u32, targs: &[TyId], env: &[TyId], part: &str) {
        let recs = &self.typed.closures.recs;
        let (Some(Closures(names)), Some(rec)) = (self.closures, recs.get(id as usize)) else {
            return self.out.push('_');
        };
        self.path(rec.def, 0, &[], &[]);
        let mut way = vec![id];
        while let Some(&last) = way.last()
            && names[last as usize].0 != NONE
        {
            way.push(names[last as usize].0);
        }
        for (left, &at) in way.iter().enumerate().rev() {
            let (_, what, number) = names[at as usize];
            let part = if left == 0 { part } else { "" };
            (self.out).push_str(&format!("::{{{what}{part}#{number}}}"));
        }
        if !targs.is_empty() {
            self.out.push('<');
            self.list(0, targs, env);
            self.out.push('>');
        }
    }

    /// `t`, or the argument `env` gives it when it is a parameter.
    fn given(&self, t: TyId, env: &[TyId]) -> TyId {
        match self.typed.types.kind(t) {
            TyKind::Param { index, .. } | TyKind::ConstParam { index, .. } => {
                env.get(index as usize).copied().unwrap_or(t)
            }
            _ => t,
        }
    }

    /// The path of `def` with the arguments `args` (its parents' first, a
    /// trait's `Self`), over `env`, and so many lifetime ones: rustc's
    /// `print_def_path`.
    fn path(&mut self, def: u32, regions: usize, args: &[TyId], env: &[TyId]) {
        let d = &self.k.defs[def as usize];
        let start = self.out.len();
        let mut inherited = 0;
        match self.container(def) {
            Place::Type(owner) => {
                inherited = args.len();
                self.path(owner, 0, args, env);
            }
            Place::Members(scope) => {
                let around = self.parent(self.k.scopes[scope as usize].parent);
                inherited = self.holder(def, around, args, env);
            }
            place @ Place::Imported(..) if self.is_member(def) => {
                inherited = self.holder(def, place, args, env);
            }
            place => self.place(place),
        }
        if self.out.len() > start {
            self.out.push_str("::");
        }
        self.out.push_str(self.k.name(d.name));
        if d.kind == DefKind::Trait {
            inherited = args.len().min(1);
        }
        self.arguments(def, regions, (args, inherited), &[], env);
    }

    /// The path of what is declared in `place`, no trait's or impl's
    /// member, up to its own name.
    fn place(&mut self, place: Place) {
        match place {
            Place::Module(module) => self.module(module),
            Place::Function(owner, closures) => {
                self.path(owner, 0, &[], &[]);
                self.out
                    .push_str(&"::{{closure}}".repeat(closures as usize));
            }
            Place::Imported(c, within) => {
                let artifact = self.k.imported.artifact(c);
                match within {
                    Within::Named(path) => self.out.push_str(artifact.place(path)),
                    Within::Module(ROOT) => self.out.push_str(&artifact.name),
                    Within::Module(module) => {
                        self.place(Place::Imported(c, artifact.within(module)));
                        self.out.push_str("::");
                        (self.out).push_str(artifact.name(artifact.head(module).name));
                    }
                }
            }
            Place::Type(_) | Place::Members(_) => self.out.push('_'),
        }
    }

    /// Whether imported `def` is a member of a trait or an impl.
    fn is_member(&self, def: u32) -> bool {
        let typed = self.typed;
        typed.traits.trait_of_member(def).is_some()
            || typed.traits.impl_member.contains_key(&def)
            || typed.inherent_headers.contains_key(&def)
    }

    /// What `def` is declared in.
    fn container(&self, def: u32) -> Place {
        let imported = &self.k.imported;
        match imported.origin(def) {
            None => self.parent(self.k.defs[def as usize].scope),
            Some((c, ROOT)) => Place::Imported(c, Within::Module(ROOT)),
            Some((c, ordinal)) => match imported.artifact(c).head(ordinal) {
                head if head.kind == DeclKind::Variant => {
                    Place::Type(imported.def_of(c, head.link))
                }
                _ => Place::Imported(c, imported.artifact(c).within(ordinal)),
            },
        }
    }

    /// What the definitions of own scope `scope` are declared in.
    fn parent(&self, mut scope: u32) -> Place {
        let mut closures = 0;
        loop {
            let s = &self.k.scopes[scope as usize];
            match s.kind {
                ScopeKind::Trait | ScopeKind::Impl => return Place::Members(scope),
                ScopeKind::Adt if s.owner != NONE => return Place::Type(s.owner),
                ScopeKind::Item | ScopeKind::AssocItem if s.owner != NONE => {
                    return Place::Function(s.owner, closures);
                }
                ScopeKind::Closure | ScopeKind::Async => closures += 1,
                _ => {}
            }
            if s.kind == ScopeKind::Module || s.parent == NONE {
                return Place::Module(s.module);
            }
            scope = s.parent;
        }
    }

    /// The module's path from its crate's name, through the function whose
    /// block declares it or one around it.
    fn module(&mut self, module: u32) {
        let k = self.k;
        let m = &k.modules[module as usize];
        if m.parent == NONE {
            self.out.push_str(match m.krate {
                0 if self.brief => "",
                0 => &k.root_name,
                _ => k.name(m.name),
            });
            return;
        }
        let from = self.out.len();
        self.place(self.parent(k.defs[m.def as usize].scope));
        if self.out.len() > from {
            self.out.push_str("::");
        }
        self.out.push_str(k.name(m.name));
    }

    /// The trait or impl (written in `around`) member `def`'s path begins with,
    /// and how many of its arguments `args` are that holder's: `<T as
    /// Trait>`, an inherent impl's type alone, or a path of the impl
    /// itself (`m::<impl Trait for T>`) where neither the type nor the
    /// trait is declared beside it.
    fn holder(&mut self, def: u32, around: Place, args: &[TyId], env: &[TyId]) -> usize {
        let typed = self.typed;
        let traits = &typed.traits;
        if let Some(decl) = traits.trait_of_member(def) {
            let Some(&subject) = args.first() else {
                self.path(decl.def, 0, &[], &[]);
                return 0;
            };
            let own = typed.params_of(decl.def).len().min(args.len());
            self.out.push('<');
            self.ty(subject, env);
            self.out.push_str(" as ");
            let regions = typed.generics_of(decl.def).0.len();
            self.path(decl.def, regions, &args[..own], env);
            self.out.push('>');
            return own;
        }
        let (subject, tref, owner) = match traits.impl_member.get(&def) {
            Some(&imp) => {
                let imp = &traits.impls[imp as usize];
                let targs = typed.types.list(imp.tref.targs);
                let tref = Some((imp.tref.def, targs));
                (targs.first().copied(), tref, imp.self_def)
            }
            None => (
                typed.inherent_headers.get(&def).copied(),
                None,
                typed.inherent_impls.get(&def).copied().unwrap_or(NONE),
            ),
        };
        let own = typed.params_of(owner).len().min(args.len());
        let given: Vec<TyId> = args[..own].iter().map(|&t| self.given(t, env)).collect();
        let Some(subject) = subject else {
            self.out.push('_');
            return own;
        };
        let trait_path = |this: &mut Self| {
            if let Some((def, targs)) = tref {
                this.path(def, typed.generics_of(def).0.len(), targs, &given);
            }
        };
        let beside = |def: u32| self.container(def) == around;
        if self.characteristic(subject).is_none_or(|d| !beside(d))
            && tref.is_none_or(|(def, _)| !beside(def))
        {
            match around {
                Place::Function(owner, _) => self.path(owner, 0, &[], &[]),
                place => self.place(place),
            }
            self.out.push_str("::<impl ");
            if tref.is_some() {
                trait_path(self);
                self.out.push_str(" for ");
            }
            self.ty(subject, &given);
            self.out.push('>');
            return own;
        }
        let named = matches!(
            typed.types.kind(subject),
            TyKind::Adt { .. } | TyKind::Foreign { .. } | TyKind::Prim(_)
        );
        if tref.is_none() && named {
            self.ty(subject, &given);
            return own;
        }
        self.out.push('<');
        self.ty(subject, &given);
        if tref.is_some() {
            self.out.push_str(" as ");
            trait_path(self);
        }
        self.out.push('>');
        own
    }

    /// The definition that characterizes `t` (rustc's
    /// `characteristic_def_id_of_type`).
    fn characteristic(&self, t: TyId) -> Option<u32> {
        let types = &self.typed.types;
        match types.kind(t) {
            TyKind::Adt { def, .. } | TyKind::Foreign { def } => Some(def),
            TyKind::FnItem { def, .. } => (def != NONE).then_some(def),
            TyKind::Dynamic { shape, .. } => {
                Some(types.dyn_shape(shape).principal).filter(|&d| d != NONE)
            }
            TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } | TyKind::Slice(elem) => {
                self.characteristic(elem)
            }
            TyKind::Pointer { pointee, .. } => self.characteristic(pointee),
            TyKind::Reference { referent, .. } => self.characteristic(referent),
            TyKind::Tuple(items) => {
                (types.list(items).iter()).find_map(|&t| self.characteristic(t))
            }
            _ => None,
        }
    }
}

impl Lower<'_> {
    /// `type_name::<t>()` as a `result` value.
    pub(super) fn type_name_value(
        &mut self,
        frame: Frame,
        t: TyId,
        result: TyId,
    ) -> LResult<(Option<Operand>, u32)> {
        let name = self.type_name(t);
        self.text_value(frame, result, name.as_bytes())
    }

    /// Concrete type `t`'s name.
    pub(super) fn type_name(&self, t: TyId) -> String {
        type_name(self.k, self.typed, t)
    }

    /// `type_id::<t>()`'s bits for callee value `callee` (by value
    /// index): its identity's hash, which [`crate::monomorphization`] records under
    /// an instance's identity arguments, else `t`'s
    /// ([`crate::types::typeid`]).
    pub(super) fn type_id_bits(&self, callee: u32, t: TyId) -> u128 {
        match self.mono.type_ids.get(&callee) {
            Some(&hash) => hash,
            None => {
                let scope = crate::types::typeid::Scope::new(self.k, self.typed);
                crate::types::typeid::identity_hash(&self.typed.types, t, scope)
            }
        }
    }
}
