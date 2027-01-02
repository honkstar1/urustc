//! rustc's command line: the options of rustc 1.101's stable channel in
//! getopts' grammar, `@file` arguments expanded first. The names it
//! knows are the census's ([`super::census`]).

use std::ffi::OsString;
use std::path::PathBuf;
use std::sync::Arc;

use super::census::{self, Class};
use super::platform::HOST;
use super::processor;
use super::report::{Format, Rendering};
use urc_frontend_rust::configuration::checkcfg::Expected;
use urc_frontend_rust::configuration::{CfgOption, Platform, parse_any_option};
use urc_frontend_rust::edition::Edition;
use urc_frontend_rust::isa::cpus::Doubt;
use urc_frontend_rust::isa::features::Features;
use urc_frontend_rust::lints::nativelibs::{MODIFIER, Named, Wrong, modify};
pub use urc_frontend_rust::metadata::link::NativeLibrary;
pub use urc_frontend_rust::session::Passed;
use urc_frontend_rust::session::{Collapse, Renames};

/// Why a command line is refused: rustc's exit status 1 and an error
/// without a source position.
pub type Refusal = String;

/// A crate type an output is made for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CrateType {
    Bin,
    /// `lib` and `rlib`.
    Rlib,
    Dylib,
    Cdylib,
    Staticlib,
    ProcMacro,
}

impl CrateType {
    /// The type `name` spells.
    pub fn parse(name: &str) -> Option<CrateType> {
        Some(match name {
            "bin" => CrateType::Bin,
            "lib" | "rlib" => CrateType::Rlib,
            "dylib" => CrateType::Dylib,
            "cdylib" => CrateType::Cdylib,
            "staticlib" => CrateType::Staticlib,
            "proc-macro" => CrateType::ProcMacro,
            _ => return None,
        })
    }

    /// Whether a linker makes it: the others are archives.
    pub fn starts_linker(self) -> bool {
        !matches!(self, CrateType::Rlib | CrateType::Staticlib)
    }

    /// Whether `-C prefer-dynamic` gives it the shared libraries of crates.
    pub fn takes_shared(self) -> bool {
        matches!(self, CrateType::Bin | CrateType::Dylib | CrateType::Cdylib)
    }

    pub fn name(self) -> &'static str {
        match self {
            CrateType::Bin => "bin",
            CrateType::Rlib => "rlib",
            CrateType::Dylib => "dylib",
            CrateType::Cdylib => "cdylib",
            CrateType::Staticlib => "staticlib",
            CrateType::ProcMacro => "proc-macro",
        }
    }
}

/// An output kind, in the order rustc lists a unit's outputs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Emit {
    DepInfo,
    Link,
    /// The lowered program's text (rustc's place for LLVM IR).
    Ir,
    Metadata,
    /// The unit's object, which a link or an archive would take.
    Object,
}

impl Emit {
    pub fn parse(name: &str) -> Option<Emit> {
        Some(match name {
            "dep-info" => Emit::DepInfo,
            "link" => Emit::Link,
            "llvm-ir" => Emit::Ir,
            "metadata" => Emit::Metadata,
            "obj" => Emit::Object,
            _ => return None,
        })
    }

    /// The kind's name in `--emit` and in artifact messages.
    pub fn name(self) -> &'static str {
        match self {
            Emit::DepInfo => "dep-info",
            Emit::Link => "link",
            Emit::Ir => "llvm-ir",
            Emit::Metadata => "metadata",
            Emit::Object => "obj",
        }
    }
}

/// A `--print` kind this compiler answers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Print {
    Cfg,
    CrateName,
    /// The first version of macOS that programs run on.
    DeploymentTarget,
    FileNames,
    HostTuple,
    /// The linker's command line, told as it is started.
    LinkArgs,
    /// What a static library is linked with, told once it is written.
    NativeStaticLibs,
    SplitDebuginfo,
    Sysroot,
    TargetFeatures,
    TargetLibdir,
    TargetList,
}

impl Print {
    fn parse(name: &str) -> Option<Print> {
        Some(match name {
            "cfg" => Print::Cfg,
            "crate-name" => Print::CrateName,
            "deployment-target" => Print::DeploymentTarget,
            "file-names" => Print::FileNames,
            "host-tuple" => Print::HostTuple,
            "link-args" => Print::LinkArgs,
            "native-static-libs" => Print::NativeStaticLibs,
            "split-debuginfo" => Print::SplitDebuginfo,
            "sysroot" => Print::Sysroot,
            "target-features" => Print::TargetFeatures,
            "target-libdir" => Print::TargetLibdir,
            "target-list" => Print::TargetList,
            _ => return None,
        })
    }
}

/// `--extern NAME[=PATH]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Extern {
    pub name: String,
    pub path: Option<PathBuf>,
}

/// A folder that `-L` adds to find crates in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CrateFolder {
    pub path: PathBuf,
    /// Whether it may have the crates that the source names, not only those
    /// that they need: `dependency` says it does not.
    pub named: bool,
}

/// What `-C strip` removes at the link.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Strip {
    #[default]
    None,
    Debuginfo,
    Symbols,
}

/// What `-C debuginfo` has a debugger told.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum DebugLevel {
    #[default]
    None,
    /// Where the code is in the source.
    Lines,
    /// That, and the variables with their types.
    Full,
}

/// The `-C` settings with an effect on the unit.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Codegen {
    /// The backend's level: rustc's `s` and `z` are its level 2.
    pub opt_level: u32,
    debug_assertions: Option<bool>,
    overflow_checks: Option<bool>,
    /// `-C panic`: whether a panic aborts.
    pub abort: Option<bool>,
    /// `-C metadata`'s words, which distinguish crates of one name.
    pub metadata: Vec<String>,
    pub extra_filename: String,
    pub strip: Strip,
    pub debug: DebugLevel,
    /// `-C collapse-macro-debuginfo`.
    pub collapse: Collapse,
    pub linker: Option<PathBuf>,
    /// `-C link-arg` and `-C link-args`, in order.
    pub link_args: Vec<String>,
    /// `-C link-self-contained`: whether the link adds the startup code of
    /// the C library.
    pub self_contained: Option<bool>,
    /// `-C prefer-dynamic`.
    pub prefer_dynamic: bool,
    /// `-C incremental`: where units are kept to be used again.
    pub incremental: Option<PathBuf>,
    /// `-C save-temps`: whether the files that a build makes on its way stay.
    pub save_temps: bool,
    /// `-C relocation-model`, checked against the target's once all is read.
    relocation_model: Option<String>,
    /// `-C linker-flavor`, which is checked in the same way.
    linker_flavor: Option<String>,
    /// `-C target-cpu`.
    pub processor: Option<String>,
    /// The words of every `-C target-feature`, in order.
    pub feature_changes: Vec<String>,
}

impl Codegen {
    pub fn debug_assertions(&self) -> bool {
        self.debug_assertions.unwrap_or(self.opt_level == 0)
    }

    pub fn overflow_checks(&self) -> bool {
        self.overflow_checks
            .unwrap_or_else(|| self.debug_assertions())
    }
}

/// A whole command line.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Options {
    pub help: bool,
    pub version: bool,
    pub verbose: bool,
    /// The root's path, `-` for standard input.
    pub input: Option<OsString>,
    pub cfg: Vec<CfgOption>,
    pub crate_name: Option<String>,
    pub crate_types: Vec<CrateType>,
    pub edition: Edition,
    /// The requested outputs with their explicit paths, in
    /// [`Emit`]'s order.
    pub emit: Vec<(Emit, Option<PathBuf>)>,
    /// The answers asked for, each with the file that it goes to instead of
    /// standard output.
    pub print: Vec<(Print, Option<PathBuf>)>,
    pub output: Option<PathBuf>,
    pub out_dir: Option<PathBuf>,
    pub externs: Vec<Extern>,
    /// `-L native=`, `-L all=` and `-L PATH`: where the linker searches.
    pub native_search: Vec<PathBuf>,
    /// `-L framework=`: where it searches for frameworks of macOS.
    pub framework_search: Vec<PathBuf>,
    /// `-L dependency=`, `-L crate=`, `-L all=` and `-L PATH`: where
    /// crates are found.
    pub crate_search: Vec<CrateFolder>,
    pub native: Vec<Passed>,
    pub sysroot: Option<PathBuf>,
    /// `--target`: the host if it is not given.
    pub platform: Platform,
    /// The lint options, in order: a level's name and the lints it lists.
    pub lints: Vec<(&'static str, String)>,
    pub cap_lints: Option<String>,
    /// `--check-cfg`, and what it lets the crate's predicates name.
    pub check_cfg: Vec<String>,
    pub expected: Option<Arc<Expected>>,
    pub test: bool,
    pub codegen: Codegen,
    /// The target features of all the crate's code, as `codegen` asks, and
    /// what is odd about that.
    pub features: Features,
    pub doubts: Vec<Doubt>,
    pub rendering: Rendering,
    /// `--remap-path-prefix` and `--remap-path-scope`.
    pub renames: Renames,
    /// `--urustc-build-sysroot`: prepare the installed libraries.
    pub build_sysroot: bool,
    /// `--urustc-last-library=NAME`: end `--urustc-build-sysroot` with this
    /// one.
    pub last_library: Option<String>,
    /// `--urustc-build-library=SET:NAME`: compile one of them, as
    /// `--urustc-build-sysroot` asks its processes to.
    pub build_library: Option<String>,
}

/// What an option's argument is.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Arity {
    Flag,
    /// An argument, at most one per command line.
    Single,
    /// An argument, any number of times.
    Many,
}

use Arity::{Flag, Many, Single};

/// The long options and their arity.
const LONG: &[(&str, Arity)] = &[
    ("allow", Many),
    ("cap-lints", Single),
    ("cfg", Many),
    ("check-cfg", Many),
    ("codegen", Many),
    ("color", Single),
    ("crate-name", Single),
    ("crate-type", Many),
    ("deny", Many),
    ("diagnostic-width", Single),
    ("edition", Single),
    ("emit", Many),
    ("error-format", Single),
    ("explain", Single),
    ("extern", Many),
    ("forbid", Many),
    ("force-warn", Many),
    ("help", Flag),
    ("json", Many),
    ("out-dir", Single),
    ("print", Many),
    ("remap-path-prefix", Many),
    ("remap-path-scope", Single),
    ("urustc-build-library", Single),
    ("urustc-build-sysroot", Flag),
    ("urustc-last-library", Single),
    ("sysroot", Single),
    ("target", Single),
    ("test", Flag),
    ("verbose", Flag),
    ("version", Flag),
    ("warn", Many),
];

/// The short options, each with the long name it stands for or, without
/// one, its own letter.
const SHORT: &[(char, &str, Arity)] = &[
    ('A', "allow", Many),
    ('C', "codegen", Many),
    ('D', "deny", Many),
    ('F', "forbid", Many),
    ('L', "L", Many),
    ('O', "O", Flag),
    ('V', "version", Flag),
    ('W', "warn", Many),
    ('Z', "Z", Many),
    ('g', "g", Flag),
    ('h', "help", Flag),
    ('l', "l", Many),
    ('o', "o", Single),
    ('v', "verbose", Flag),
];

/// Expands `@PATH` arguments: one argument per line, not expanded again.
pub fn expand(args: &[OsString]) -> Result<Vec<OsString>, Refusal> {
    let mut out = Vec::with_capacity(args.len());
    for arg in args {
        let Some(path) = arg.to_str().and_then(|arg| arg.strip_prefix('@')) else {
            out.push(arg.clone());
            continue;
        };
        let failed = |why: &str| format!("failed to load argument file: {why}");
        let text = std::fs::read(path)
            .map_err(|error| failed(&format!("IO error: {path}: {error}")))
            .and_then(|bytes| {
                String::from_utf8(bytes).map_err(|_| failed(&format!("UTF-8 error in {path}")))
            })?;
        out.extend(text.lines().map(OsString::from));
    }
    Ok(out)
}

/// The rendering a command line asks for, before anything else of it is
/// checked: errors of the command line are written in it too.
pub fn rendering(args: &[OsString]) -> Rendering {
    let mut rendering = Rendering::default();
    let mut args = args.iter().filter_map(|arg| arg.to_str()).peekable();
    while let Some(arg) = args.next() {
        let value = match arg.strip_prefix("--error-format") {
            Some("") => args.peek().copied(),
            Some(rest) => rest.strip_prefix('='),
            None => None,
        };
        if let Some(format) = value.and_then(Format::parse) {
            rendering.format = format;
        }
    }
    rendering
}

impl Options {
    /// Whether a program has the C library in it: where that is the only
    /// way, or as asked.
    pub fn static_c(&self) -> bool {
        let asked = |word: &String| word == "+crt-static";
        match self.platform {
            Platform::Wasm32Wasi => true,
            // There is none.
            Platform::Wasm32Unknown => false,
            // The system's libraries are shared alone.
            platform if platform.is_macos() || platform.is_windows() => false,
            _ => self.codegen.feature_changes.iter().any(asked),
        }
    }

    /// Whether a panic aborts the program: as asked, and by default where it
    /// cannot unwind.
    pub fn aborts(&self) -> bool {
        (self.codegen.abort).unwrap_or(!self.platform.unwinds())
    }
}

/// Parses `args`, `@file` arguments already expanded.
pub fn parse(args: &[OsString]) -> Result<Options, Refusal> {
    let mut parser = Parser {
        // rustc's default edition, not the course modes'.
        options: Options {
            platform: HOST,
            edition: Edition::E2015,
            ..Options::default()
        },
        seen: Vec::new(),
        free: Vec::new(),
        json: Vec::new(),
        format_given: false,
        named_frameworks: false,
    };
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let Some(text) = arg.to_str() else {
            parser.free.push(arg.clone());
            continue;
        };
        let mut value = |name: &str| -> Result<String, Refusal> {
            let missing = || format!("Argument to option '{name}' missing");
            let value = args.next().ok_or_else(missing)?;
            (value.to_str().map(str::to_owned))
                .ok_or_else(|| format!("argument to option '{name}' is not valid Unicode"))
        };
        if text == "--" {
            parser.free.extend(args.by_ref().cloned());
        } else if let Some(long) = text.strip_prefix("--") {
            let (name, given) = match long.split_once('=') {
                Some((name, given)) => (name, Some(given.to_owned())),
                None => (long, None),
            };
            let known = LONG.iter().find(|(known, _)| *known == name);
            let &(name, arity) = known.ok_or_else(|| unrecognized(name))?;
            match (arity, given) {
                (Flag, None) => parser.option(name, arity, String::new())?,
                (Flag, Some(_)) => {
                    return Err(format!("Option '{name}' does not take an argument"));
                }
                (_, Some(given)) => parser.option(name, arity, given)?,
                (_, None) => {
                    let given = value(name)?;
                    parser.option(name, arity, given)?;
                }
            }
        } else if text.len() > 1 && text.starts_with('-') {
            // A cluster: flags, then at most one option with an argument,
            // which is the rest of the word or the next one.
            for (at, letter) in text.char_indices().skip(1) {
                let known = SHORT.iter().find(|(known, _, _)| *known == letter);
                let &(_, name, arity) =
                    known.ok_or_else(|| unrecognized(letter.encode_utf8(&mut [0; 4])))?;
                if arity == Flag {
                    parser.option(name, arity, String::new())?;
                    continue;
                }
                let rest = &text[at + letter.len_utf8()..];
                let given = match rest.is_empty() {
                    true => value(letter.encode_utf8(&mut [0; 4]))?,
                    false => rest.to_owned(),
                };
                parser.option(name, arity, given)?;
                break;
            }
        } else {
            parser.free.push(arg.clone());
        }
    }
    parser.finish()
}

fn unrecognized(name: &str) -> Refusal {
    format!("Unrecognized option: '{name}'")
}

/// The relocation models that rustc knows.
const RELOCATION_MODELS: &[&str] = &[
    "static",
    "pic",
    "pie",
    "dynamic-no-pic",
    "ropi",
    "rwpi",
    "ropi-rwpi",
    "default",
];

/// What rustc knows by way of linkers on its stable channel.
const LINKER_FLAVORS: &[&str] = &[
    "em", "gcc", "ld", "ld.lld", "ld64.lld", "lld-link", "msvc", "wasm-ld",
];

/// The one relocation model that code for `platform` has, rustc's default.
pub fn relocation_model(platform: Platform) -> &'static str {
    match platform {
        platform if platform.is_wasm() => "static",
        _ => "pic",
    }
}

/// The rejection of a census entry this compiler does not support.
fn unsupported(what: &str) -> Refusal {
    format!("`{what}` is not supported by urustc")
}

struct Parser {
    options: Options,
    /// The [`Single`] options given.
    seen: Vec<&'static str>,
    free: Vec<OsString>,
    json: Vec<String>,
    format_given: bool,
    /// Whether a folder is for frameworks alone.
    named_frameworks: bool,
}

impl Parser {
    fn option(&mut self, name: &'static str, arity: Arity, value: String) -> Result<(), Refusal> {
        if arity == Single {
            if self.seen.contains(&name) {
                return Err(format!("Option '{name}' given more than once"));
            }
            self.seen.push(name);
        }
        let options = &mut self.options;
        match name {
            "help" => options.help = true,
            "version" => options.version = true,
            "verbose" => options.verbose = true,
            "test" => options.test = true,
            "urustc-build-library" => options.build_library = Some(value),
            "urustc-build-sysroot" => options.build_sysroot = true,
            "urustc-last-library" => options.last_library = Some(value),
            "O" => options.codegen.opt_level = 3,
            "g" => options.codegen.debug = DebugLevel::Full,
            "cfg" => options.cfg.push(parse_any_option(&value)?),
            "check-cfg" => options.check_cfg.push(value),
            "crate-name" => options.crate_name = Some(value),
            "crate-type" => self.crate_types(&value)?,
            "edition" => options.edition = edition(&value)?,
            "emit" => self.emit(&value)?,
            "print" => {
                let (print, file) = print(&value)?;
                if let Some(path) = &file
                    && options.print.iter().any(|(_, other)| *other == file)
                {
                    return Err(format!(
                        "cannot print multiple outputs to the same path: {}",
                        path.display()
                    ));
                }
                options.print.push((print, file));
            }
            "o" => options.output = Some(PathBuf::from(value)),
            "out-dir" => options.out_dir = Some(PathBuf::from(value)),
            "extern" => options.externs.push(external(&value)?),
            "L" => self.search(&value)?,
            "l" => options.native.push(native(&value)?),
            "target" => {
                options.platform = Platform::parse(&value)
                    .ok_or_else(|| unsupported(&format!("--target {value}")))?;
            }
            "sysroot" => options.sysroot = Some(PathBuf::from(value)),
            "allow" | "warn" | "force-warn" | "deny" | "forbid" => {
                options.lints.push((name, value));
            }
            "cap-lints" => {
                if !["allow", "warn", "deny", "forbid", "force-warn", "expect"]
                    .contains(&value.as_str())
                {
                    return Err(format!("unknown lint level: `{value}`"));
                }
                options.cap_lints = Some(value);
            }
            "error-format" => {
                self.format_given = true;
                options.rendering.format = Format::parse(&value).ok_or_else(|| {
                    format!(
                        "argument for `--error-format` must be `human`, `json` or `short` (instead was `{value}`)"
                    )
                })?;
            }
            "json" => self.json.extend(value.split(',').map(str::to_owned)),
            "color" => {
                options.rendering.color = match value.as_str() {
                    "always" => Some(true),
                    "never" => Some(false),
                    "auto" => None,
                    _ => {
                        return Err(format!(
                            "argument for `--color` must be `auto`, `always` or `never` (instead was `{value}`)"
                        ));
                    }
                };
            }
            "diagnostic-width" => {
                let width = value.parse().map_err(|_| {
                    String::from("`--diagnostic-width` must be an positive integer")
                })?;
                options.rendering.width = Some(width);
            }
            "codegen" => self.codegen(&value)?,
            "explain" => return Err(unsupported("--explain")),
            "remap-path-prefix" => {
                let (from, to) = value.rsplit_once('=').ok_or_else(|| {
                    String::from("--remap-path-prefix must contain '=' between FROM and TO")
                })?;
                options.renames.prefixes.push((from.into(), to.into()));
            }
            "remap-path-scope" => self.renamed(&value)?,
            _ => return Err("the option `Z` is only accepted on the nightly compiler".into()),
        }
        Ok(())
    }

    /// Reads where files are called what `--remap-path-prefix` says. There
    /// is no coverage map to name one.
    fn renamed(&mut self, scopes: &str) -> Result<(), Refusal> {
        let renames = &mut self.options.renames;
        (renames.code, renames.messages, renames.debug) = (false, false, false);
        for scope in scopes.split(',') {
            match scope {
                "macro" => renames.code = true,
                "object" => (renames.code, renames.debug) = (true, true),
                "diagnostics" => renames.messages = true,
                "debuginfo" => renames.debug = true,
                "coverage" => {}
                "all" => (renames.code, renames.messages, renames.debug) = (true, true, true),
                "documentation" => {
                    return Err("remapping `documentation` path scope requested but `-Zunstable-options` not specified".into());
                }
                _ => {
                    return Err("argument for `--remap-path-scope` must be a comma separated list of scopes: `macro`, `diagnostics`, `documentation`, `debuginfo`, `coverage`, `object`, `all`".into());
                }
            }
        }
        Ok(())
    }

    fn crate_types(&mut self, value: &str) -> Result<(), Refusal> {
        for name in value.split(',') {
            let known = CrateType::parse(name).ok_or_else(|| {
                format!(
                    "unknown crate type: `{name}`, expected one of: `lib`, `rlib`, `staticlib`, `dylib`, `cdylib`, `bin`, `proc-macro`"
                )
            })?;
            if !self.options.crate_types.contains(&known) {
                self.options.crate_types.push(known);
            }
        }
        Ok(())
    }

    fn emit(&mut self, value: &str) -> Result<(), Refusal> {
        for word in value.split(',') {
            let (name, path) = match word.split_once('=') {
                Some((name, path)) => (name, Some(PathBuf::from(path))),
                None => (word, None),
            };
            let Some(emit) = Emit::parse(name) else {
                return Err(match census::class(census::EMIT, name) {
                    Some(_) => unsupported(&format!("--emit={name}")),
                    None => format!(
                        "unknown emission type: `{name}` - expected one of: {}",
                        census::known(census::EMIT)
                    ),
                });
            };
            let emits = &mut self.options.emit;
            match emits.iter_mut().find(|(known, _)| *known == emit) {
                Some(known) => known.1 = path,
                None => emits.push((emit, path)),
            }
        }
        Ok(())
    }

    fn search(&mut self, value: &str) -> Result<(), Refusal> {
        let (kind, path) = match value.split_once('=') {
            Some((kind @ ("native" | "crate" | "dependency" | "framework" | "all"), path)) => {
                (kind, path)
            }
            _ => ("all", value),
        };
        if path.is_empty() {
            return Err("empty search path given via `-L`".into());
        }
        if matches!(kind, "native" | "all") {
            self.options.native_search.push(PathBuf::from(path));
        }
        if kind == "framework" {
            self.named_frameworks = true;
            self.options.framework_search.push(PathBuf::from(path));
        }
        if !matches!(kind, "native" | "framework") {
            self.options.crate_search.push(CrateFolder {
                path: PathBuf::from(path),
                named: kind != "dependency",
            });
        }
        Ok(())
    }

    fn codegen(&mut self, value: &str) -> Result<(), Refusal> {
        let (key, given) = match value.split_once('=') {
            Some((key, given)) => (key, Some(given)),
            None => (value, None),
        };
        // rustc spells a setting with either separator.
        let name = key.replace('_', "-");
        match census::class(census::CODEGEN, &name) {
            Some(Class::Accepted) => {}
            Some(Class::Removed) => {
                return Err(format!("`-C {name}`: this option has been removed"));
            }
            Some(_) => return Err(unsupported(&format!("-C {name}"))),
            None => return Err(format!("unknown codegen option: `{key}`")),
        }
        let codegen = &mut self.options.codegen;
        let wrong = |expected: &str| match given {
            Some(given) => {
                format!(
                    "incorrect value `{given}` for codegen option `{name}` - {expected} was expected"
                )
            }
            None => format!("codegen option `{name}` requires {expected} (`-C {name}=<value>`)"),
        };
        let boolean = || match given {
            None | Some("y" | "yes" | "on" | "true") => Ok(true),
            Some("n" | "no" | "off" | "false") => Ok(false),
            Some(_) => Err(wrong(
                "one of: `y`, `yes`, `on`, `true`, `n`, `no`, `off` or `false`",
            )),
        };
        let one_of = |values: &[&str], expected: &str| match given {
            Some(given) if values.contains(&given) => Ok(()),
            _ => Err(wrong(expected)),
        };
        let string = || given.ok_or_else(|| wrong("a string"));
        match name.as_str() {
            "opt-level" => {
                codegen.opt_level = match string()? {
                    level @ ("0" | "1" | "2" | "3") => u32::from(level.as_bytes()[0] - b'0'),
                    "s" | "z" => 2,
                    level => {
                        return Err(format!(
                            "optimization level needs to be between 0-3, s or z (instead was `{level}`)"
                        ));
                    }
                };
            }
            "debug-assertions" => codegen.debug_assertions = Some(boolean()?),
            "overflow-checks" => codegen.overflow_checks = Some(boolean()?),
            "panic" => {
                one_of(&["abort", "unwind"], "either `unwind` or `abort`")?;
                codegen.abort = Some(given == Some("abort"));
            }
            "metadata" => {
                let words = string()?.split_whitespace();
                codegen.metadata.extend(words.map(str::to_owned));
            }
            "extra-filename" => codegen.extra_filename = string()?.to_owned(),
            "strip" => {
                codegen.strip = match string()? {
                    "none" => Strip::None,
                    "debuginfo" => Strip::Debuginfo,
                    "symbols" => Strip::Symbols,
                    _ => return Err(wrong("either `none`, `debuginfo`, or `symbols`")),
                };
            }
            "link-self-contained" => codegen.self_contained = Some(boolean()?),
            "linker" => codegen.linker = Some(PathBuf::from(string()?)),
            "link-arg" => codegen.link_args.push(string()?.to_owned()),
            "link-args" => {
                let words = string()?.split_whitespace();
                codegen.link_args.extend(words.map(str::to_owned));
            }
            // Accepted without an observable effect: their values are
            // still checked.
            "codegen-units" => {
                let units = string()?.parse::<u32>().ok().filter(|&units| units > 0);
                units.ok_or_else(|| wrong("a number"))?;
            }
            "incremental" => codegen.incremental = Some(PathBuf::from(string()?)),
            "prefer-dynamic" => codegen.prefer_dynamic = boolean()?,
            "target-cpu" => codegen.processor = Some(string()?.to_owned()),
            "target-feature" => {
                let words = string()?.split(',');
                codegen.feature_changes.extend(words.map(str::to_owned));
            }
            "save-temps" => codegen.save_temps = boolean()?,
            // A library file always has its whole metadata.
            "rpath" | "embed-bitcode" | "embed-metadata" => drop(boolean()?),
            "debuginfo" => {
                one_of(
                    &[
                        "0",
                        "1",
                        "2",
                        "none",
                        "line-directives-only",
                        "line-tables-only",
                        "limited",
                        "full",
                    ],
                    "either an integer (0, 1, 2), `none`, `line-directives-only`, `line-tables-only`, `limited`, or `full`",
                )?;
                codegen.debug = match given {
                    Some("0" | "none") | None => DebugLevel::None,
                    Some("2" | "full") => DebugLevel::Full,
                    Some(_) => DebugLevel::Lines,
                };
            }
            "collapse-macro-debuginfo" => {
                let named = given.and_then(Collapse::of);
                let choice = boolean().ok().filter(|_| given.is_some());
                let choice = choice.map(|yes| if yes { Collapse::Yes } else { Collapse::No });
                let expected = "one of `no`, `external`, or `yes`";
                codegen.collapse = named.or(choice).ok_or_else(|| wrong(expected))?;
            }
            "split-debuginfo" => one_of(
                &["off", "packed", "unpacked"],
                "one of supported split-debuginfo modes (`off`, `packed`, or `unpacked`)",
            )?,
            "relocation-model" => {
                one_of(
                    RELOCATION_MODELS,
                    "one of supported relocation models (`rustc --print relocation-models`)",
                )?;
                codegen.relocation_model = given.map(str::to_owned);
            }
            "linker-flavor" => {
                one_of(LINKER_FLAVORS, "one of supported linker flavors")?;
                codegen.linker_flavor = given.map(str::to_owned);
            }
            "lto" if !matches!(given, Some("thin" | "fat")) => drop(boolean()?),
            // `lto=thin|fat`, and `linker-plugin-lto`'s switch or path.
            _ => {}
        }
        Ok(())
    }

    fn finish(mut self) -> Result<Options, Refusal> {
        let options = &mut self.options;
        for name in &self.json {
            match census::class(census::JSON, name) {
                Some(Class::Accepted) => {}
                Some(_) => return Err(unsupported(&format!("--json={name}"))),
                None => return Err(format!("unknown `--json` option `{name}`")),
            }
            let rendering = &mut options.rendering;
            match name.as_str() {
                "artifacts" => rendering.artifacts = true,
                "diagnostic-short" => rendering.json_short = true,
                "diagnostic-rendered-ansi" => rendering.json_color = true,
                "unused-externs" => rendering.unused_externs = Some(true),
                "unused-externs-silent" => rendering.unused_externs = Some(false),
                // No lint of this compiler is a future incompatibility
                // report.
                _ => {}
            }
        }
        if !self.json.is_empty() && !(self.format_given && options.rendering.format == Format::Json)
        {
            return Err("using `--json` requires also using `--error-format=json`".into());
        }
        if options.rendering.json_short && options.rendering.json_color {
            return Err(
                "`--json=diagnostic-short` and `--json=diagnostic-rendered-ansi` conflict".into(),
            );
        }
        if let [first, second, ..] = self.free.as_slice() {
            return Err(format!(
                "multiple input filenames provided (first two filenames are `{}` and `{}`)",
                first.display(),
                second.display()
            ));
        }
        if !options.platform.is_macos() {
            if (options.print.iter()).any(|(print, _)| *print == Print::DeploymentTarget) {
                return Err("only Apple targets currently support deployment version info".into());
            }
            if self.named_frameworks {
                return Err(
                    "search path kind `framework` is only supported on Apple targets".into(),
                );
            }
            if (options.native.iter()).any(|passed| passed.named.library.is_framework) {
                return Err("library kind `framework` is only supported on Apple targets".into());
            }
        }
        if !options.check_cfg.is_empty() {
            options.expected = Some(Arc::new(Expected::new(&options.check_cfg)?));
        }
        options.emit.sort();
        options.input = self.free.pop();
        let codegen = &options.codegen;
        let own = ["default", relocation_model(options.platform)];
        let mut model = codegen.relocation_model.iter();
        if let Some(model) = model.find(|model| !own.contains(&model.as_str())) {
            return Err(unsupported(&format!("-C relocation-model={model}")));
        }
        let own = match options.platform.is_wasm() {
            true => "wasm-ld",
            false => "gcc",
        };
        let mut flavor = codegen.linker_flavor.iter();
        if let Some(flavor) = flavor.find(|flavor| *flavor != own) {
            return Err(unsupported(&format!("-C linker-flavor={flavor}")));
        }
        let processor = codegen.processor.as_deref();
        (options.features, options.doubts) =
            processor::features(options.platform, processor, &codegen.feature_changes)?;
        Ok(self.options)
    }
}

fn edition(value: &str) -> Result<Edition, Refusal> {
    match Edition::parse(value) {
        Some(edition) => Ok(edition),
        None if value == "future" => Err(
            "the crate requires edition future, but the latest edition supported by this Rust version is 2024".into(),
        ),
        None => Err(format!(
            "argument for `--edition` must be one of: 2015|2018|2021|2024|future. (instead was `{value}`)"
        )),
    }
}

/// `--print KIND[=FILE]`.
fn print(value: &str) -> Result<(Print, Option<PathBuf>), Refusal> {
    let (name, file) = match value.split_once('=') {
        Some((name, file)) => (name, Some(file)),
        None => (value, None),
    };
    if let Some(print) = Print::parse(name) {
        return Ok((print, file.filter(|&file| file != "-").map(PathBuf::from)));
    }
    Err(match census::class(census::PRINT, name) {
        Some(Class::Unstable) => format!(
            "the `-Z unstable-options` flag must also be passed to enable the `{name}` print option"
        ),
        Some(_) => unsupported(&format!("--print {name}")),
        None => format!(
            "unknown print request: `{name}`; valid print requests are: {}",
            census::known(census::PRINT)
        ),
    })
}

fn external(value: &str) -> Result<Extern, Refusal> {
    let (name, path) = match value.split_once('=') {
        Some((name, path)) => (name, Some(PathBuf::from(path))),
        None => (value, None),
    };
    if name.contains(':') {
        return Err(
            "the `-Z unstable-options` flag must also be passed to enable `--extern` options"
                .into(),
        );
    }
    if !urc_frontend_rust::metadata::profiles::is_crate_name(name) {
        return Err(format!(
            "crate name `{name}` passed to `--extern` is not a valid ASCII identifier"
        ));
    }
    Ok(Extern {
        name: name.to_owned(),
        path,
    })
}

/// What is wrong with `-l`'s modifier `as-needed`, on a dynamic library and on
/// another.
const AS_NEEDED: [&str; 2] = [
    "linking modifier `as-needed` is unstable and only accepted on the nightly compiler",
    "linking modifier `as-needed` is only compatible with `dylib` and `framework` linking kinds",
];

/// `-l [KIND[:MODIFIERS]=]NAME[:RENAME]`.
fn native(value: &str) -> Result<Passed, Refusal> {
    let (kind, name) = match value.split_once('=') {
        Some((kind, name)) => (Some(kind), name),
        None => (None, value),
    };
    let (kind, modifiers) = match kind.and_then(|kind| kind.split_once(':')) {
        Some((kind, modifiers)) => (Some(kind), Some(modifiers)),
        None => (kind, None),
    };
    let (name, renamed) = match name.split_once(':') {
        Some((name, renamed)) => (name, Some(renamed.to_owned())),
        None => (name, None),
    };
    let mut library = NativeLibrary {
        name: name.to_owned(),
        is_static: kind == Some("static"),
        is_framework: kind == Some("framework"),
        ..NativeLibrary::default()
    };
    match kind {
        None | Some("static" | "dylib" | "framework") => {}
        Some("link-arg") => {
            return Err(
                "library kind `link-arg` is unstable and only accepted on the nightly compiler"
                    .into(),
            );
        }
        Some(kind) => {
            return Err(format!(
                "unknown library kind `{kind}`, expected one of: static, dylib, framework, link-arg"
            ));
        }
    }
    let mut seen = Vec::new();
    for modifier in modifiers.iter().flat_map(|modifiers| modifiers.split(',')) {
        let word = modifier.strip_prefix(['+', '-']).ok_or(MODIFIER)?;
        if word == "as-needed" {
            return Err(
                AS_NEEDED[usize::from(!matches!(kind, Some("dylib" | "framework")))].into(),
            );
        }
        modify(&mut library, false, word, modifier.starts_with('+')).map_err(
            |wrong| match wrong {
                Wrong::Unknown => format!(
                    "unknown linking modifier `{word}`, expected one of: bundle, verbatim, whole-archive, as-needed, export-symbols"
                ),
                Wrong::Kind(message) => message,
            },
        )?;
        if seen.contains(&word) {
            return Err(format!(
                "multiple `{word}` modifiers in a single `-l` option"
            ));
        }
        seen.push(word);
    }
    if name.is_empty() {
        return Err("library name must not be empty".into());
    }
    Ok(Passed {
        named: Named {
            library,
            modified: modifiers.is_some(),
        },
        has_kind: kind.is_some(),
        renamed,
    })
}
