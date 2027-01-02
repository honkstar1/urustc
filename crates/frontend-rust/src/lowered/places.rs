//! Where the unit's code and variables are in its source, for a debugger.
//!
//! Lowering notes with each procedure it makes which node each run of
//! instructions is for and where its variables are ([`Places`]). What they
//! name is settled once all procedures are made ([`Tables`]): the files, the
//! types of the variables, the names of the functions. Nothing of it exists
//! unless the command asks for it, and no instruction depends on it but the
//! ones that keep the address of a variable ([`Detail::Everything`]).

use super::Sym;
use crate::names::FxMap;
use crate::types::ty::TyId;
pub use urc_lowir::lowir_debug_info_h::{DebugEncoding, DebugKind};

/// How much a debugger is told.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Detail {
    /// The functions and their lines.
    Lines,
    /// The variables that have a place of their own too.
    Variables,
    /// Every variable: one that is passed by its address, or made in its
    /// caller's object, has that address in a slot.
    Everything,
}

/// A source file: one of the unit's by its number there, or with a crate of
/// the graph one of that crate's.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct File {
    pub krate: u32,
    pub file: u32,
}

/// A line and column of a file, both from one, in scope `scope` of a
/// procedure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place {
    pub file: File,
    pub line: u32,
    pub column: u32,
    pub scope: u32,
}

/// What a variable is called.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Name {
    /// As the definition says.
    Defined(u32),
    /// As the future that an `.await` polls is ([`crate::bodies::AWAITED`]).
    Awaited,
    /// As what closure or async body `.0` captures `.1`-th.
    Captured(u32, u32),
    /// As the crate of imported file `.0` says: its `.1`-th named local, or
    /// capture ([`crate::bodies::Told`]).
    Told(u32, u32),
    ToldCapture(u32, u32),
}

/// A variable of a procedure and where it is (`DebugLocal` in `urc-lowir`).
#[derive(Clone, Copy, Debug)]
pub struct Variable {
    pub slot: u32,
    pub path: u32,
    pub offset: u32,
    pub ty: TyId,
    /// What it is called, in [`Tables::names`].
    pub name: Name,
    pub declared: Option<Place>,
    pub scope: u32,
    /// Its place among the parameters, from one, or zero.
    pub parameter: u32,
}

/// What is known of one procedure.
#[derive(Debug, Default)]
pub struct Places {
    /// Where the procedure is declared, and after that where code is.
    pub list: Vec<Place>,
    /// The place of the instructions from a number on.
    pub runs: Vec<(u32, u32)>,
    /// The place of each block's terminator.
    pub ends: Vec<u32>,
    /// Each scope's parent. The first is the procedure's own.
    pub scopes: Vec<u32>,
    pub variables: Vec<Variable>,
}

/// The places noted for a program.
#[derive(Debug)]
pub struct Log {
    pub detail: Detail,
    /// Those of the procedures whose bodies are not finished yet, by their
    /// numbers.
    pub made: Vec<(u32, Box<Places>)>,
}

impl Log {
    pub fn new(detail: Detail) -> Log {
        Log {
            detail,
            made: Vec::new(),
        }
    }
}

/// A type, or a part of one (`DebugType` in `urc-lowir`).
#[derive(Clone, Debug)]
pub struct Record {
    pub kind: DebugKind,
    pub encoding: DebugEncoding,
    pub flags: u32,
    pub name: Box<str>,
    pub parent: u32,
    pub of: u32,
    pub bytes: u64,
    pub offset: u64,
    pub count: u64,
    pub constant: u64,
}

impl Record {
    pub fn new(kind: DebugKind, name: impl Into<Box<str>>) -> Record {
        Record {
            kind,
            encoding: DebugEncoding::None,
            flags: 0,
            name: name.into(),
            parent: 0,
            of: 0,
            bytes: 0,
            offset: 0,
            count: 0,
            constant: 0,
        }
    }
}

/// What the places of the unit's procedures name.
#[derive(Debug, Default)]
pub struct Tables {
    /// The unit's main source file, the directory that file names start
    /// from and the compiler.
    pub source: String,
    pub directory: String,
    pub producer: String,
    pub files: FxMap<File, String>,
    pub names: FxMap<Name, String>,
    /// The types, the first of which is none, and the number of each.
    pub types: Vec<Record>,
    pub type_of: FxMap<TyId, u32>,
    /// The paths that functions are in: each with the number of the one that
    /// it is in, and its own name. The first is none.
    pub spaces: Vec<(u32, String)>,
    /// The entry's `main`, if the program has one.
    pub main: Option<Sym>,
    /// The functions' spaces, names and, of methods, records among the types.
    pub functions: FxMap<Sym, (u32, String, u32)>,
}
