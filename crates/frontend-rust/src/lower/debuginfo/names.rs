//! What places name: files, variables and functions.
//!
//! A function's name is the path that a panic's backtrace prints, in parts:
//! its own name and the spaces around it. A part may be an impl's (`<a::Shape
//! as a::Area>`), whose own `::` separate nothing.

use super::types::{Types, capture_name};
use crate::bodies::AWAITED;
use crate::drops::RecipeKind;
use crate::lower::Lower;
use crate::lower::typename::Closures;
use crate::lowered::places::{Detail, Name, Tables};
use crate::lowered::{SYM_CLOSURE, SYM_DROP, SYM_INST, Sym, is_closure, is_glue, is_instance};
use crate::names::{FxMap, NONE};
use crate::types::ty::TyKind;
use std::collections::BTreeSet;

/// What the command says of the unit to a debugger.
#[derive(Clone, Debug)]
pub struct DebugInfo {
    pub detail: Detail,
    /// Where relative file names start from, and the compiler.
    pub directory: String,
    pub producer: String,
}

impl DebugInfo {
    /// File name `path` from wherever it is read.
    pub fn whole_path(&self, path: &str) -> String {
        match path.starts_with('/') || self.directory.is_empty() {
            true => path.to_owned(),
            false => format!("{}/{path}", self.directory),
        }
    }
}

/// The parts of path `path`, which `::` separate outside of brackets.
pub(super) fn parts(path: &str) -> Vec<&str> {
    let bytes = path.as_bytes();
    let (mut parts, mut from, mut depth, mut at) = (Vec::new(), 0, 0u32, 0);
    while at < bytes.len() {
        match bytes[at] {
            b'<' | b'(' | b'[' | b'{' => depth += 1,
            // (An arrow closes nothing.)
            b'>' if at > 0 && bytes[at - 1] == b'-' => {}
            b'>' | b')' | b']' | b'}' => depth = depth.saturating_sub(1),
            b':' if depth == 0 && bytes.get(at + 1) == Some(&b':') => {
                parts.push(&path[from..at]);
                from = at + 2;
                at += 1;
            }
            _ => {}
        }
        at += 1;
    }
    parts.push(&path[from..]);
    parts
}

/// What a function is in.
enum Within {
    Space(u32),
    /// The type with this record, whose method it is.
    Type(u32),
}

/// The spaces of the unit's functions, each once.
#[derive(Default)]
struct Spaces {
    known: FxMap<(u32, String), u32>,
    list: Vec<(u32, String)>,
}

impl Spaces {
    fn inside(&mut self, parent: u32, name: &str) -> u32 {
        let key = (parent, name.to_owned());
        let next = self.list.len() as u32;
        let id = *self.known.entry(key.clone()).or_insert(next);
        if id == next {
            self.list.push(key);
        }
        id
    }

    /// What is around the function with path `path`, in `parts`. A space with
    /// the path of a type would hide that: what is in a method, such as a
    /// closure, is in the space `<path of the type>`.
    fn of(&mut self, path: &str, parts: &[&str], types: Option<&Types<'_, '_>>) -> Within {
        let (mut space, mut length) = (0, 0);
        for (at, part) in parts.iter().enumerate() {
            length += part.len() + if at == 0 { 0 } else { 2 };
            let around = &path[..length];
            space = match types.and_then(|types| types.declared(around)) {
                Some(of) if at + 1 == parts.len() => return Within::Type(of),
                Some(_) => self.inside(0, &format!("<{around}>")),
                None => self.inside(space, part),
            };
        }
        Within::Space(space)
    }
}

impl Lower<'_> {
    /// The path of function `sym`, unless the compiler made it for itself.
    fn function_path(&self, closures: &Closures, sym: Sym) -> Option<String> {
        let (k, typed) = (self.k, self.typed);
        let types = &typed.types;
        if is_closure(sym) {
            return Some(closures.closure(k, typed, sym - SYM_CLOSURE, &[]));
        }
        if is_glue(sym) {
            let recipe = self.plan.recipes.list.get((sym - SYM_DROP) as usize)?;
            let ty = closures.item(k, typed, recipe.ty);
            return Some(match recipe.kind {
                RecipeKind::Slice => format!("core::ptr::drop_glue<[{ty}]>"),
                _ => format!("core::ptr::drop_glue<{ty}>"),
            });
        }
        if !is_instance(sym) {
            let declared = (sym as usize) < k.defs.len();
            return declared.then(|| closures.function(k, typed, sym));
        }
        let instance = self.mono.instances.get((sym - SYM_INST) as usize)?;
        if instance.item != NONE {
            return Some(match types.kind(instance.item) {
                TyKind::Closure { id, targs, .. } => {
                    closures.closure(k, typed, id, types.list(targs))
                }
                _ => closures.called(k, typed, instance.item),
            });
        }
        // A destructor: what it destroys is behind its parameter.
        let locals = self.b.bodies.get(instance.body as usize)?.locals;
        let TyKind::Reference { referent, .. } = types.kind(self.b.locals.get(locals as usize)?.ty)
        else {
            return None;
        };
        let ty = closures.item(k, typed, referent);
        Some(format!("<{ty} as core::ops::drop::Drop>::drop"))
    }

    /// How `name` is spelled.
    pub(super) fn variable_name(&self, name: Name) -> String {
        match name {
            Name::Told(template, at) => {
                let names = self.told(template).map(|told| &told.names);
                names.map_or_else(String::new, |names| names[at as usize].1.clone())
            }
            Name::ToldCapture(template, at) => {
                let names = self.told(template).map(|told| &told.captures);
                names.map_or_else(String::new, |names| names[at as usize].0.clone())
            }
            Name::Defined(def) => self.k.name(self.k.defs[def as usize].name).to_owned(),
            Name::Awaited => AWAITED.to_owned(),
            Name::Captured(closure, at) => {
                let rec = &self.typed.closures.recs[closure as usize];
                capture_name(self.k, self.typed, &rec.captures[at as usize])
            }
        }
    }

    /// Settles what the places of the unit's procedures name.
    pub(in crate::lower) fn debug_tables(&mut self, debug: &DebugInfo, main: Option<Sym>) {
        let Some(native) = self.p.native.take() else {
            return;
        };
        let mut tables = Tables {
            directory: debug.directory.clone(),
            producer: debug.producer.clone(),
            main,
            ..Tables::default()
        };
        let mut files = BTreeSet::new();
        let mut spaces = Spaces {
            list: vec![(0, String::new())],
            ..Spaces::default()
        };
        let closures = Closures::new(self.k, self.typed);
        let mut types = (debug.detail > Detail::Lines).then(|| Types::new(self, &closures));
        let mut paths = Vec::new();
        for (index, places) in native.placed() {
            let sym = self.p.functions[index].sym;
            if let Some(path) = self.function_path(&closures, sym) {
                paths.push((sym, path));
            }
            let Some(places) = places else {
                continue;
            };
            files.extend(
                places
                    .list
                    .iter()
                    .map(|place| (place.file.krate, place.file.file)),
            );
            for variable in &places.variables {
                let declared = variable.declared.iter().map(|place| place.file);
                files.extend(declared.map(|file| (file.krate, file.file)));
                let name = variable.name;
                (tables.names.entry(name)).or_insert_with(|| self.variable_name(name));
                if let Some(types) = &mut types {
                    let id = types.of(variable.ty);
                    tables.type_of.insert(variable.ty, id);
                }
            }
        }
        if let Some(types) = &mut types {
            types.settle();
        }
        for (sym, path) in paths {
            let mut parts = parts(&path);
            let name = parts.pop().unwrap_or_default();
            let place = spaces.of(&path, &parts, types.as_ref());
            let (space, method) = match (place, &mut types) {
                (Within::Type(of), Some(types)) => (0, types.method(of, name)),
                (Within::Space(space), _) => (space, 0),
                (Within::Type(_), None) => (0, 0),
            };
            let name = name.to_owned();
            tables.functions.insert(sym, (space, name, method));
        }
        tables.spaces = spaces.list;
        if let Some(types) = types {
            tables.types = types.finish();
        }
        if let Some(expansion) = self.expansion {
            tables.source = expansion.debug_path(0).into_owned();
            for (krate, file) in files {
                let name = match krate {
                    NONE => expansion.debug_path(file).into_owned(),
                    krate => {
                        let files = self.k.imported.artifact(krate).site_files();
                        files
                            .get(file as usize)
                            .map_or_else(String::new, |f| f.to_string())
                    }
                };
                let file = crate::lowered::places::File { krate, file };
                tables.files.insert(file, name);
            }
        }
        self.p.debug = Some(Box::new(tables));
        self.p.native = Some(native);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_path_has_the_parts_outside_of_brackets() {
        let parts = |path| super::parts(path).join("|");
        assert_eq!(parts("a::b::c"), "a|b|c");
        assert_eq!(parts("main"), "main");
        assert_eq!(
            parts("<a::S as b::T<c::U>>::f<d::V>"),
            "<a::S as b::T<c::U>>|f<d::V>"
        );
        assert_eq!(
            parts("a::f<fn(b::T) -> c::U>::{{closure}}"),
            "a|f<fn(b::T) -> c::U>|{{closure}}"
        );
        assert_eq!(
            parts("a::<impl b::T for [c::U; 2]>::g"),
            "a|<impl b::T for [c::U; 2]>|g"
        );
    }
}
