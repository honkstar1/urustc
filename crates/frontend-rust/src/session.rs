//! What a rustc command line asks of the checker for the unit it compiles,
//! beyond the crate's configuration.

use std::borrow::Cow;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use crate::lints::commandline::CommandLine;
use crate::lints::nativelibs::Named;

/// `--remap-path-prefix`: what files are called where the compiler names
/// them. It opens and searches for them by their own paths.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Renames {
    /// Each folder or file and what it is called, in order. The last one
    /// that fits counts.
    pub prefixes: Vec<(PathBuf, PathBuf)>,
    /// Whether they apply to what the crate's code can see (`file!()` and the
    /// locations of calls), and to messages.
    pub code: bool,
    pub messages: bool,
    /// Whether a debugger is told them.
    pub debug: bool,
}

impl Default for Renames {
    fn default() -> Renames {
        Renames {
            prefixes: Vec::new(),
            code: true,
            messages: true,
            debug: true,
        }
    }
}

impl Renames {
    /// What the file at `path` is called.
    pub fn name<'p>(&self, path: &'p str) -> Cow<'p, str> {
        for (from, to) in self.prefixes.iter().rev() {
            if path.is_empty() {
                break;
            }
            if let Ok(rest) = Path::new(path).strip_prefix(from) {
                let name = match rest.as_os_str().is_empty() {
                    true => to.clone(),
                    false => to.join(rest),
                };
                return Cow::Owned(name.to_string_lossy().into_owned());
            }
        }
        Cow::Borrowed(path)
    }

    /// Its name to a debugger.
    pub fn in_debug<'p>(&self, path: &'p str) -> Cow<'p, str> {
        match self.debug {
            true => self.name(path),
            false => Cow::Borrowed(path),
        }
    }

    /// Its name in the crate's code.
    pub fn in_code<'p>(&self, path: &'p str) -> Cow<'p, str> {
        match self.code {
            true => self.name(path),
            false => Cow::Borrowed(path),
        }
    }
}

/// What a program starts in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Entrance {
    /// Its `main`.
    #[default]
    Main,
    /// `--test`: the harness of its tests.
    Tests,
    /// The host of a macro crate's procedural macros, which its
    /// dependents start.
    Macros,
}

/// A native library that `-l` names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Passed {
    pub named: Named,
    /// Whether its kind is given.
    pub has_kind: bool,
    /// The name that it gives a library of the crate's `#[link]`.
    pub renamed: Option<String>,
}

/// Whether a debugger shows a macro's code at the call of the macro, and not
/// where the macro has it: `-C collapse-macro-debuginfo`, and
/// `#[collapse_debuginfo]` on the macro.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Collapse {
    No,
    Yes,
    /// If the macro is another crate's.
    #[default]
    External,
}

impl Collapse {
    pub fn of(word: &str) -> Option<Collapse> {
        match word {
            "no" => Some(Collapse::No),
            "yes" => Some(Collapse::Yes),
            "external" => Some(Collapse::External),
            _ => None,
        }
    }

    /// What this option says of a macro of the crate with attribute `own`.
    pub fn includes(self, own: Option<Collapse>) -> bool {
        match self {
            Collapse::No => false,
            Collapse::Yes => true,
            Collapse::External => own == Some(Collapse::Yes),
        }
    }
}

#[derive(Debug, Default)]
pub struct Session {
    /// The unit's crate in the checker's graph
    /// ([`crate::names::Crate::crate_of_file`]). The command line's lints
    /// and its test harness are that crate's alone.
    pub krate: u32,
    pub lints: CommandLine,
    pub entrance: Entrance,
    /// What a host greets its dependents by: a macro crate's identity.
    pub identity: String,
    /// Whether the crate has an entry.
    pub program: bool,
    /// `-l`'s libraries, which the crate's metadata states with its own.
    pub libraries: Vec<Passed>,
    /// The names of `--extern NAME=PATH`, and whether the client asks which
    /// of them the source does not use instead of being warned of each.
    pub externs: Vec<String>,
    pub tells_externs: bool,
    /// Whether the crate is one of the installed libraries, which are
    /// compiled once, for clients of every optimization level.
    pub installed: bool,
    pub renames: Renames,
    pub collapse: Collapse,
    /// The crates that an `extern crate` names and the graph does not have,
    /// if there is a place to look for them. The crate is then expanded again
    /// with what is found.
    pub lacking: Option<Mutex<Vec<String>>>,
}

impl Session {
    /// Asks for crate `name`.
    pub fn lack(&self, name: &str) {
        if let Some(Ok(mut names)) = self.lacking.as_ref().map(Mutex::lock)
            && !names.iter().any(|known| known == name)
        {
            names.push(name.to_owned());
        }
    }

    /// The crates asked for.
    pub fn lacks(&self) -> Vec<String> {
        let names = self.lacking.as_ref().and_then(|names| names.lock().ok());
        names.map_or_else(Vec::new, |names| names.clone())
    }

    /// The function the program starts in.
    pub fn entry(&self) -> &'static str {
        match self.entrance {
            Entrance::Main => "main",
            Entrance::Tests | Entrance::Macros => crate::expand::harness::ENTRY,
        }
    }
}
