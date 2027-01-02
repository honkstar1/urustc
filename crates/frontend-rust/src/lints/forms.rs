//! The arguments of the builtin attributes, for a rustc command line, where
//! nothing else reads them: rustc refuses a form that an attribute does not
//! take, even one that would have no effect. The attributes that change the
//! compiled code check their own arguments ([`super::attrs`]).

use super::targets::{CRATE, On, Reader, of};
use super::{Element, LResult, Lint, elements};
use crate::attr::{AttrInput, AttrItem};
use crate::lexer::{Punct, TokenKind};
use crate::tree::{Delim, Forest, NodeKind, ident_name};

const IDLE: &str = "unused attribute";
const MACRO_EXPORT: &str =
    "valid forms for the attribute are `#[macro_export]` and `#[macro_export(local_inner_macros)]`";
const IGNORE: &str = "valid forms for the attribute are `#[ignore]` and `#[ignore = \"reason\"]`";
const LINK: &str = "valid forms for the attribute are `#[link(name = \"..\")]` with `kind`, `wasm_import_module` and `import_name_type`";
const CRATE_TYPES: [&str; 8] = [
    "bin",
    "lib",
    "dylib",
    "staticlib",
    "cdylib",
    "rlib",
    "proc-macro",
    "sdylib",
];
/// Those of `#[sanitize(..)]` that are on or off.
const SANITIZERS: [&str; 11] = [
    "address",
    "kernel_address",
    "cfi",
    "kcfi",
    "memory",
    "memtag",
    "safestack",
    "shadow_call_stack",
    "thread",
    "hwaddress",
    "kernel_hwaddress",
];

/// What follows an attribute's name.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Arguments {
    /// Nothing may.
    Never,
    /// What [`Reader::arguments`] reads.
    Here,
    /// What another check reads.
    Elsewhere,
}

/// What a second attribute of the same name on a node is.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Second {
    Unused,
    Refused,
    /// Another check's to say, or one more.
    Elsewhere,
}

/// The rule of builtin attribute `name`, for those that this module reads.
fn rule(name: &str) -> Option<(Arguments, Second)> {
    use Arguments::{Elsewhere, Here, Never};
    Some(match name {
        "cold"
        | "track_caller"
        | "no_mangle"
        | "no_std"
        | "no_main"
        | "no_builtins"
        | "automatically_derived"
        | "no_implicit_prelude"
        | "non_exhaustive" => (Never, Second::Unused),
        "fundamental" | "marker" | "may_dangle" => (Never, Second::Refused),
        "global_allocator" => (Never, Second::Elsewhere),
        "recursion_limit" | "type_length_limit" | "windows_subsystem" | "macro_use"
        | "macro_export" => (Here, Second::Unused),
        "linkage" | "link_ordinal" | "coverage" | "sanitize" | "collapse_debuginfo" => {
            (Here, Second::Refused)
        }
        "crate_type"
        | "feature"
        | "debugger_visualizer"
        | "link"
        | "register_tool"
        | "register_attribute_tool"
        | "register_lint_tool" => (Here, Second::Elsewhere),
        "ignore" => (Here, Second::Unused),
        "link_name" | "link_section" | "path" | "used" => (Elsewhere, Second::Unused),
        _ => return None,
    })
}

/// Whether the attribute named at node `at` of a capture that ends at
/// `after` is one that [`Reader::formed`] has to read.
pub(super) fn suspects(forest: &Forest, name: &str, at: u32, after: u32) -> bool {
    let word = at + 1 >= after;
    if super::unsafecode::unsafe_attribute(name).is_some() {
        return true;
    }
    match (rule(name), name) {
        (Some((Arguments::Here, _)), "macro_use" | "macro_export" | "ignore") => !word,
        (Some((Arguments::Here, _)), "link") => !word && forest.node(at + 1).is_punct(Punct::Eq),
        (Some((Arguments::Here, _)), _) => true,
        (Some((Arguments::Never, _)), _) => !word,
        _ => false,
    }
}

/// Whether node `owner` has two attributes named `name`, where that matters.
pub(super) fn repeats<'s>(name: &str, mut others: impl Iterator<Item = &'s str>) -> bool {
    matches!(rule(name), Some((_, Second::Unused | Second::Refused)))
        && others.any(|other| other == name)
}

impl<'a> Reader<'_, 'a> {
    /// Checks the form of attribute `item`, a builtin one named `name` at
    /// `at`, and that it is the first of its name.
    pub(super) fn formed(&mut self, at: u32, name: &'a str, item: &AttrItem) -> LResult<()> {
        let Some((arguments, second)) = rule(name) else {
            return Ok(());
        };
        match arguments {
            Arguments::Never if !matches!(item.input, AttrInput::Word) => {
                return self.malformed(at, name);
            }
            Arguments::Here => self.arguments(at, name, item)?,
            _ => {}
        }
        match name {
            "macro_use" => return self.macro_uses(at, item),
            "used" => return self.used(at, item),
            _ if self.seen.contains(&name) => {}
            _ => {
                self.seen.push(name);
                return Ok(());
            }
        }
        match second {
            Second::Unused => self.lint(Lint::UnusedAttributes, at, IDLE),
            Second::Refused => return self.error(at, format!("multiple `{name}` attributes")),
            Second::Elsewhere => {}
        }
        Ok(())
    }

    /// A word `macro_use` takes every macro, and lists of names one after
    /// the other theirs.
    fn macro_uses(&mut self, at: u32, item: &AttrItem) -> LResult<()> {
        let word = matches!(item.input, AttrInput::Word);
        if self.seen.contains(&"macro_use") {
            self.lint(Lint::UnusedAttributes, at, IDLE);
        } else if word {
            self.seen.push("macro_use");
            for at in std::mem::take(&mut self.lists) {
                self.lint(Lint::UnusedAttributes, at, IDLE);
            }
        } else {
            self.lists.push(at);
        }
        Ok(())
    }

    /// The compiler and the linker can both be told to keep a static, and
    /// the linker is without an argument.
    fn used(&mut self, at: u32, item: &AttrItem) -> LResult<()> {
        let kind = match item.input {
            AttrInput::Word => "used",
            AttrInput::Group(group) => match self.words("used", group)?[..] {
                [("compiler", _)] => "used(compiler)",
                _ => "used(linker)",
            },
            AttrInput::Value { .. } => return Ok(()),
        };
        let mut before = self.seen.iter();
        if before.any(|&seen| {
            seen == kind || kind != "used(compiler)" && matches!(seen, "used" | "used(linker)")
        }) {
            self.lint(Lint::UnusedAttributes, at, IDLE);
        } else {
            self.seen.push(kind);
        }
        Ok(())
    }

    fn malformed<T>(&self, at: u32, name: &str) -> LResult<T> {
        self.error(at, format!("malformed `{name}` attribute input"))
    }

    fn arguments(&mut self, at: u32, name: &'a str, item: &AttrItem) -> LResult<()> {
        let forest = self.ast.attr_forest();
        let text = match item.input {
            AttrInput::Value { first, after } => {
                let value = self.string(first, after);
                value.map(|value| (value, forest.node(first).span.lo))
            }
            _ => None,
        };
        let list = match item.input {
            AttrInput::Group(group) if forest.node(group).group() == Some(Delim::Paren) => {
                Some(group)
            }
            _ => None,
        };
        match (name, text, list) {
            ("crate_type", Some((kind, at)), _) => {
                // (rustc takes any that a macro spells.)
                let written = matches!(item.input,
                    AttrInput::Value { first, after } if first + 1 == after);
                if written && self.is(CRATE) && !CRATE_TYPES.contains(&kind.as_str()) {
                    self.lint(Lint::UnknownCrateTypes, at, "invalid `crate_type` value");
                }
            }
            ("recursion_limit" | "type_length_limit", Some((limit, at)), _) => {
                if limit.parse::<usize>().is_err() {
                    return self.error(at, "`limit` must be a non-negative integer");
                }
            }
            ("windows_subsystem", Some((kind, _)), _)
                if matches!(kind.as_str(), "windows" | "console") => {}
            ("linkage", Some((kind, _)), _)
                if matches!(
                    kind.as_str(),
                    "available_externally"
                        | "extern_weak"
                        | "linkonce"
                        | "linkonce_odr"
                        | "weak"
                        | "weak_odr"
                ) => {}
            ("feature", _, Some(group)) => self.features(at, group)?,
            (
                "register_tool" | "register_attribute_tool" | "register_lint_tool",
                _,
                Some(group),
            ) => self.tools(at, name, group)?,
            ("coverage", _, Some(group)) => match self.words(name, group)?[..] {
                [("on" | "off", _)] => {}
                _ => return self.malformed(at, name),
            },
            ("collapse_debuginfo", _, Some(group)) => match self.words(name, group)?[..] {
                [("yes" | "no" | "external", _)] => {}
                _ => return self.malformed(at, name),
            },
            ("link_ordinal", _, Some(_)) => {
                if let Err(message) = super::nativelibs::ordinal_form(forest, self.src, item.input)
                {
                    self.error(at, message)?;
                }
            }
            ("debugger_visualizer", _, Some(group)) => match self.named(name, group)?[..] {
                [("natvis_file" | "gdb_script_file", _)] => {}
                _ => return self.malformed(at, name),
            },
            ("sanitize", _, Some(group)) => {
                for (sanitizer, setting) in self.named(name, group)? {
                    let known = match sanitizer {
                        "realtime" => {
                            matches!(setting.as_str(), "nonblocking" | "blocking" | "caller")
                        }
                        _ => SANITIZERS.contains(&sanitizer) && matches!(&*setting, "on" | "off"),
                    };
                    if !known {
                        return self.malformed(at, name);
                    }
                    if self.is(of(&[On::Static]))
                        && !matches!(sanitizer, "address" | "kernel_address")
                    {
                        let message =
                            format!("`#[sanitize({sanitizer} = ..)]` is not for a static");
                        return self.error(at, message);
                    }
                }
            }
            ("macro_use", _, Some(group)) => {
                if self.words(name, group)?.is_empty() {
                    self.lint(Lint::UnusedAttributes, at, IDLE);
                }
                if self.is(of(&[On::Mod])) {
                    return self.error(at, "arguments to `macro_use` are not allowed here");
                }
            }
            ("macro_export", _, Some(group)) => {
                // (Only a list of words is read as far as that.)
                let one = match elements(forest, group).count() {
                    1 => self.words(name, group).ok(),
                    _ => None,
                };
                if !matches!(one.as_deref(), Some([("local_inner_macros", _)])) {
                    self.meta(name, group)?;
                    self.lint(Lint::InvalidMacroExportArguments, at, MACRO_EXPORT);
                }
            }
            ("ignore", None, _) if !matches!(item.input, AttrInput::Word) => {
                self.lint(Lint::IllFormedAttributeInput, at, IGNORE);
            }
            ("link", Some((library, _)), _) if library == "dl" => {
                self.lint(Lint::IllFormedAttributeInput, at, LINK);
            }
            // (Any other form is the native libraries' to refuse.)
            ("link" | "ignore", ..) => {}
            ("macro_use" | "macro_export", ..) if matches!(item.input, AttrInput::Word) => {}
            _ => return self.malformed(at, name),
        }
        Ok(())
    }

    /// The features that the crate asks for: each once.
    fn features(&mut self, at: u32, group: u32) -> LResult<()> {
        let words = self.words("feature", group)?;
        if words.is_empty() {
            self.lint(Lint::UnusedAttributes, at, IDLE);
        }
        for (word, at) in words {
            match self.features.contains(&word) {
                true => {
                    let message = format!("the feature `{word}` has already been enabled");
                    self.lint(Lint::DuplicateFeatures, at, message);
                }
                false => self.features.push(word),
            }
        }
        Ok(())
    }

    /// The tools that attribute `name` registers for attributes, for lints
    /// or for both: each once.
    fn tools(&mut self, at: u32, name: &'a str, group: u32) -> LResult<()> {
        let words = self.words(name, group)?;
        if words.is_empty() {
            self.lint(Lint::UnusedAttributes, at, IDLE);
        }
        let kinds: &[bool] = match name {
            "register_attribute_tool" => &[false],
            "register_lint_tool" => &[true],
            _ => &[false, true],
        };
        for (word, at) in words {
            if word == "rustc" {
                return self.error(at, "tool `rustc` is reserved and cannot be registered");
            }
            let mut again = false;
            for &lints in kinds {
                again |= self.tools.contains(&(lints, word));
                self.tools.push((lints, word));
            }
            if again {
                let message = format!("duplicate tool `{word}` registered");
                self.lint(Lint::DuplicateTools, at, message);
            }
        }
        Ok(())
    }

    /// The elements of list `group` of attribute `name`, which must be
    /// words, each with its place.
    fn words(&self, name: &str, group: u32) -> LResult<Vec<(&'a str, u32)>> {
        let (forest, src) = (self.ast.attr_forest(), self.src);
        elements(forest, group)
            .map(|element| {
                let word = forest.node(element.start.min(element.end));
                match ident_name(src, word) {
                    Some((name, _)) if element.start + 1 == element.end => Ok((name, word.span.lo)),
                    _ => self.malformed(forest.node(group).span.lo, name),
                }
            })
            .collect()
    }

    /// The elements of list `group` of attribute `name`, which must be
    /// `word = "string"`.
    fn named(&self, name: &str, group: u32) -> LResult<Vec<(&'a str, String)>> {
        let forest = self.ast.attr_forest();
        elements(forest, group)
            .map(|Element { start, end, .. }| {
                let value = (start + 2 < end && forest.node(start + 1).is_punct(Punct::Eq))
                    .then(|| self.string(start + 2, end));
                match (ident_name(self.src, forest.node(start)), value.flatten()) {
                    (Some((word, _)), Some(value)) => Ok((word, value)),
                    _ => self.malformed(forest.node(group).span.lo, name),
                }
            })
            .collect()
    }

    /// Checks that list `group` of attribute `name` has paths, literals and
    /// such lists.
    fn meta(&self, name: &str, group: u32) -> LResult<()> {
        let forest = self.ast.attr_forest();
        match is_meta_list(forest, self.src, group) {
            true => Ok(()),
            false => self.malformed(forest.node(group).span.lo, name),
        }
    }
}

/// Whether list `group` has the form that rustc reads an attribute's
/// arguments by: paths, alone or with a literal or a list, and literals.
pub(super) fn is_meta_list(forest: &Forest, src: &str, group: u32) -> bool {
    let is_word = |at: u32| {
        matches!(
            forest.node(at).kind,
            NodeKind::Token(TokenKind::Ident | TokenKind::RawIdent | TokenKind::Opaque)
        )
    };
    let is_literal = |at: u32| {
        let node = forest.node(at);
        node.group().is_none()
            && !is_punct(node.kind)
            && (!is_word(at) || matches!(&src[node.span.range()], "true" | "false"))
    };
    forest.node(group).group() == Some(Delim::Paren)
        && elements(forest, group).all(|element| {
            let (mut at, end) = (element.start, element.end);
            if at >= end {
                return false;
            }
            if !is_word(at) {
                return at + 1 == end && is_literal(at);
            }
            while at + 2 < end && forest.node(at + 1).is_punct(Punct::PathSep) && is_word(at + 2) {
                at += 2;
            }
            at + 1 == end
                || at + 3 == end && forest.node(at + 1).is_punct(Punct::Eq) && is_literal(at + 2)
                || forest.node(at + 1).after == end && is_meta_list(forest, src, at + 1)
        })
}

fn is_punct(kind: NodeKind) -> bool {
    matches!(kind, NodeKind::Token(TokenKind::Punct(_)))
}
