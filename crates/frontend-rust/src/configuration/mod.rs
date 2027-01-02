//! Conditional compilation: the configuration of the course target,
//! command-line `--cfg` options, predicate evaluation and the effects of
//! `cfg` and `cfg_attr` attributes.
//!
//! The token trees computes configuration facts. The syntax owner
//! decides which attributes belong to a construct and whether a
//! disabled construct is removed.

pub mod checkcfg;
mod effects;
pub mod knowncfgs;
mod link;
mod predicate;

use std::collections::{HashMap, HashSet};

use crate::attr::{AttrError, AttrErrorKind};
use crate::diagnostics::SourceError;
use crate::isa::features::{Features, Stability, Table};
use crate::lexer::{Lexer, Punct, TokenKind, keyword};
use crate::literal::{self, Literal, LiteralErrorKind};

#[allow(unused_imports)]
pub use effects::{AttrEffect, Configurer, Effect};
#[allow(unused_imports)]
pub use link::{is_link, operands as link_operands};
#[allow(unused_imports)]
pub use predicate::{Captured, Demand, Evaluator, Ext, List, captured_str};

/// The Rust release this compiler stands for.
pub const RELEASE: (u16, u16, u16) = (1, 101, 0);

/// The release `text` names, `1.50` or `1.50.0` (rustc's `parse_version`).
pub fn release(text: &str) -> Option<(u16, u16, u16)> {
    let mut parts = text.splitn(3, '.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    let patch = parts.next().unwrap_or("0").parse().ok()?;
    Some((major, minor, patch))
}

/// Options a crate may only ask for with a feature, or in a macro whose
/// definition allows that feature.
pub struct CfgGate {
    pub feature: &'static str,
    pub options: &'static [&'static str],
    /// What a use without either reports.
    pub message: &'static str,
}

/// The gates, by their bit in [`Config::cfg_features`] (rustc's
/// `GATED_CFGS`).
pub const CFG_GATES: [CfgGate; 15] = [
    CfgGate {
        feature: "cfg_target_has_atomic",
        options: &["target_has_atomic_load_store"],
        message: "cfg(target_has_atomic_load_store) requires cfg_target_has_atomic or its actual macro allowance",
    },
    CfgGate {
        feature: "cfg_target_has_reliable_f16_f128",
        options: &[
            "target_has_reliable_f16",
            "target_has_reliable_f16_math",
            "target_has_reliable_f128",
            "target_has_reliable_f128_math",
        ],
        message: "float reliability cfg requires cfg_target_has_reliable_f16_f128 or its actual macro allowance",
    },
    CfgGate {
        feature: "cfg_target_thread_local",
        options: &["target_thread_local"],
        message: "cfg(target_thread_local) requires cfg_target_thread_local or its actual macro allowance",
    },
    CfgGate {
        feature: "cfg_target_has_threads",
        options: &["target_has_threads"],
        message: "cfg(target_has_threads) requires cfg_target_has_threads or its actual macro allowance",
    },
    CfgGate {
        feature: "cfg_target_has_reliable_f16b",
        options: &["target_has_reliable_f16b"],
        message: "cfg(target_has_reliable_f16b) requires cfg_target_has_reliable_f16b or its actual macro allowance",
    },
    CfgGate {
        feature: "cfg_target_object_format",
        options: &["target_object_format"],
        message: "cfg(target_object_format) requires cfg_target_object_format or its actual macro allowance",
    },
    CfgGate {
        feature: "cfg_overflow_checks",
        options: &["overflow_checks"],
        message: "cfg(overflow_checks) requires cfg_overflow_checks or its actual macro allowance",
    },
    CfgGate {
        feature: "cfg_ub_checks",
        options: &["ub_checks"],
        message: "cfg(ub_checks) requires cfg_ub_checks or its actual macro allowance",
    },
    CfgGate {
        feature: "cfg_contract_checks",
        options: &["contract_checks"],
        message: "cfg(contract_checks) requires cfg_contract_checks or its actual macro allowance",
    },
    CfgGate {
        feature: "cfg_sanitize",
        options: &["sanitize"],
        message: "cfg(sanitize) requires cfg_sanitize or its actual macro allowance",
    },
    CfgGate {
        feature: "cfg_sanitizer_cfi",
        options: &[
            "sanitizer_cfi_generalize_pointers",
            "sanitizer_cfi_normalize_integers",
        ],
        message: "sanitizer CFI cfg requires cfg_sanitizer_cfi or its actual macro allowance",
    },
    CfgGate {
        feature: "cfg_relocation_model",
        options: &["relocation_model"],
        message: "cfg(relocation_model) requires cfg_relocation_model or its actual macro allowance",
    },
    CfgGate {
        feature: "fmt_debug",
        options: &["fmt_debug"],
        message: "cfg(fmt_debug) requires fmt_debug or its actual macro allowance",
    },
    // The operators `target(..)` and `version(..)`, spelled as no option.
    CfgGate {
        feature: "cfg_target_compact",
        options: &["target(..)"],
        message: "cfg(target(..)) requires cfg_target_compact or its actual macro allowance",
    },
    CfgGate {
        feature: "cfg_version",
        options: &["version(..)"],
        message: "cfg(version(..)) requires cfg_version or its actual macro allowance",
    },
];

/// The bits of the gates whose feature `enabled` finds requested.
pub fn cfg_features(enabled: impl Fn(&str) -> bool) -> u16 {
    let gates = CFG_GATES.iter().enumerate();
    gates.fold(0, |bits, (at, gate)| {
        bits | u16::from(enabled(gate.feature)) << at
    })
}

/// The nesting limit of predicates, and separately of `cfg_attr`
/// expansions.
pub const NESTING_LIMIT: u32 = 128;

/// The source role a crate root's `no_core` and `no_std` attributes must
/// match. The reference checks it once the root's attributes are known,
/// before module files load and before resolution.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SourceGate {
    /// No source role, or an ordinary library built for the bootstrap
    /// profile: the crate is not `no_core`.
    #[default]
    Ordinary,
    /// `--source-core`: the crate is `no_core` with its feature.
    Provider,
    /// `--source-client`: the crate is `no_core` with its feature, or
    /// `no_std` over a provider named `core` (`core`), or links the
    /// hosted toolchain's `std`.
    Client { core: bool, std: bool },
}

impl SourceGate {
    /// The contract's first broken rule for a root that is `no_core`,
    /// `no_std` and requests the `no_core` feature.
    pub fn check(self, no_core: bool, no_std: bool, feature: bool) -> Result<(), &'static str> {
        match self {
            SourceGate::Ordinary if no_core => {
                Err("no_core requires explicit source-core configuration")
            }
            SourceGate::Provider if !no_core => Err("source-core provider requires no_core"),
            SourceGate::Provider if !feature => Err("no_core requires its explicit source feature"),
            SourceGate::Client { .. } if no_core && !feature => {
                Err("source client requires no_core and its explicit source feature")
            }
            SourceGate::Client { std: false, .. } if !no_core && !no_std => {
                Err("source client requires no_core with its source feature or no_std over core")
            }
            SourceGate::Client { core: false, .. } if !no_core => {
                Err("no_std source client requires its core provider")
            }
            _ => Ok(()),
        }
    }
}

/// The tools beyond rustc's own that a crate root registers: the
/// attributes `#[TOOL::..]` and the lints `TOOL::..` are theirs, and the
/// compiler passes over them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tools {
    pub attrs: Vec<Box<str>>,
    pub lints: Vec<Box<str>>,
}

impl Tools {
    /// Whether the crate registers `tool` for lints.
    pub fn lints(&self, tool: &str) -> bool {
        self.lints.iter().any(|name| **name == *tool)
    }

    /// Whether the crate registers `tool` for attributes.
    pub fn attrs(&self, tool: &str) -> bool {
        self.attrs.iter().any(|name| **name == *tool)
    }

    /// The tools of a crate root whose attributes `name(..)` list the words
    /// `listed(name)`. Rust 1.101 can register a tool for one of the two.
    pub fn registered<'s>(listed: impl Fn(&str) -> Vec<&'s str>) -> Tools {
        let of = |own: &str| {
            let both = listed("register_tool").into_iter().chain(listed(own));
            // A raw identifier names the tool without its prefix.
            both.map(|name| Box::from(name.strip_prefix("r#").unwrap_or(name)))
                .collect()
        };
        Tools {
            attrs: of("register_attribute_tool"),
            lints: of("register_lint_tool"),
        }
    }
}

/// A set of configuration options: bare flags and key/value pairs. A key
/// can have several values, and a key/value does not set the bare flag.
#[derive(Clone, Debug, Default)]
pub struct Config {
    flags: HashSet<Box<str>>,
    values: HashMap<Box<str>, HashSet<Box<str>>>,
    /// Whether demanded gated options need their feature or a macro
    /// allowance ([`CFG_GATES`]).
    pub gate_cfgs: bool,
    /// The gates whose feature the crate root enables, by bit.
    pub cfg_features: u16,
    /// The tools that the crate root registers.
    pub tools: Tools,
    /// The expanded crate is only listed (`--emit-expanded-crate`): its
    /// type and const parameters are numbered where they are declared,
    /// not after the items.
    pub lists_definitions: bool,
    /// `--cap-lints=allow`: expansion's lints (deprecated macros) are
    /// allowed.
    pub cap_lints: bool,
    /// Skip capturing doc-comment attributes (`///`, `//!`, `/**`, `/*!`)
    /// into the AST attribute forest when neither AST dumps, `missing_docs`
    /// lints, nor procedural macros can observe them.
    pub skip_docs: bool,
    /// A `#![no_core]` crate: no builtin macro prelude, so neither the
    /// builtin bang macros nor the prelude attribute macros resolve
    /// without a declaration.
    pub no_prelude: bool,
    /// The crate is a `--source-core` provider: only it may bind
    /// builtin macros ([`crate::expand::declared`]).
    pub source_core: bool,
    /// The source role the crate root's `no_core` and `no_std` must
    /// match.
    pub source_gate: SourceGate,
    /// The crate's `--edition`.
    pub edition: crate::edition::Edition,
    /// `--panic=unwind` (macro hosts): `cfg(panic = "unwind")`.
    pub unwind: bool,
    /// Integer arithmetic wraps where nothing says otherwise
    /// (`-C overflow-checks=off`).
    pub wrapping: bool,
    /// The session's procedural-macro options.
    pub procedural: Option<std::sync::Arc<crate::expand::procedural::Options>>,
    /// The unit a rustc command line compiles.
    pub session: Option<std::sync::Arc<crate::session::Session>>,
    pub platform: Platform,
    /// The target features that all code of the crate can use.
    pub features: Features,
    /// Whether predicates can name those that aren't stable.
    unstable_features: bool,
}

impl Config {
    /// This configuration with `custom` as its only options beyond the
    /// target's (a whole-graph guest's own `--source-guest-cfg`).
    pub fn with_options(&self, custom: &[CfgOption]) -> Config {
        let mut course = Config::of(self.platform, custom);
        course.set_features(self.features, self.unstable_features, custom);
        if self.unwind {
            course.set_unwind(custom);
        }
        Config {
            flags: course.flags,
            values: course.values,
            ..self.clone()
        }
    }

    /// Selects the unwinding panic strategy: `cfg(panic = "unwind")`, beside
    /// what the options `custom` say of it.
    pub fn set_unwind(&mut self, custom: &[CfgOption]) {
        self.unwind = true;
        let panic = self.values.entry("panic".into()).or_default();
        panic.clear();
        panic.insert("unwind".into());
        panic.extend(stated(custom, "panic"));
    }

    /// Gives the crate's code the target features `set`, which `cfg` tells
    /// it about, the ones that aren't stable only if `unstable`, beside what
    /// the options `custom` say of them.
    pub fn set_features(&mut self, set: Features, unstable: bool, custom: &[CfgOption]) {
        (self.features, self.unstable_features) = (set, unstable);
        let table = Table::of(self.platform);
        let told = self.values.entry("target_feature".into()).or_default();
        told.retain(|name| &**name == STATIC_C);
        let shown = |&at: &usize| unstable || table.stability(at) == Stability::Stable;
        let shown = set.places().filter(shown);
        told.extend(shown.map(|at| Box::from(table.name(at))));
        told.extend(stated(custom, "target_feature"));
    }

    /// Says whether programs have the C library in them.
    pub fn set_static_c(&mut self, has: bool) {
        let told = self.values.entry("target_feature".into()).or_default();
        match has {
            true => told.insert(STATIC_C.into()),
            false => told.remove(STATIC_C),
        };
    }

    /// Marks a procedural-macro crate: `cfg(proc_macro)`, as rustc sets
    /// for the `proc-macro` crate type.
    pub fn set_proc_macro(&mut self) {
        self.insert_flag("proc_macro");
    }

    pub fn course(custom: &[CfgOption]) -> Config {
        Config::of(Platform::default(), custom)
    }

    /// The configuration of `platform` with the options `custom`.
    pub fn of(platform: Platform, custom: &[CfgOption]) -> Config {
        let mut config = Config {
            platform,
            ..Config::default()
        };
        platform.target().configure(&mut config);
        config.set_features(Table::of(platform).usual(), false, &[]);
        config.insert_value("panic", "abort");
        for option in custom {
            match &option.value {
                None => config.insert_flag(&option.name),
                Some(value) => config.insert_value(&option.name, value),
            }
        }
        config
    }

    fn insert_flag(&mut self, name: &str) {
        self.flags.insert(name.into());
    }

    fn insert_value(&mut self, name: &str, value: &str) {
        self.values
            .entry(name.into())
            .or_default()
            .insert(value.into());
    }

    /// The options that hold, sorted as rustc's `--print cfg` lists them.
    /// The options only a feature lets a crate name (rustc's
    /// `GATED_CFGS`) are listed when `gated`.
    pub fn list(&self, gated: bool) -> Vec<String> {
        let listed = |name: &str| gated || !is_gated(name);
        let mut out: Vec<String> = Vec::new();
        for name in &self.flags {
            let name: &str = name;
            // The bare atomic flag has a gate its values do not.
            if listed(name) && (gated || name != "target_has_atomic") {
                out.push(name.to_owned());
            }
        }
        for (name, values) in &self.values {
            let name: &str = name;
            if listed(name) {
                for value in values {
                    out.push(format!("{name}=\"{value}\""));
                }
            }
        }
        out.sort_unstable();
        out
    }

    pub fn has_flag(&self, name: &str) -> bool {
        self.flags.contains(name)
    }

    pub fn has_value(&self, name: &str, value: &str) -> bool {
        self.values
            .get(name)
            .is_some_and(|values| values.contains(value))
    }
}

/// The facts of a compilation target that its configuration is computed
/// from.
struct Target {
    arch: &'static str,
    os: &'static str,
    env: &'static str,
    abi: &'static str,
    vendor: &'static str,
    endian: &'static str,
    families: &'static [&'static str],
    pointer_width: u32,
    min_atomic_width: u32,
    max_atomic_width: u32,
    /// Whether atomic compare-and-swap is available.
    atomic_cas: bool,
    /// Whether `#[thread_local]` statics are native storage.
    thread_local: bool,
    /// Whether programs can have threads.
    threads: bool,
    /// Whether programs have the C library in them.
    static_library: bool,
    /// Which operations of the 16- and 128-bit floats work everywhere on
    /// the target: core formats and parses an `f16` only where its own do.
    reliable_floats: &'static [&'static str],
    object_format: &'static str,
    /// ABI alignment in bits of the 8-, 16-, 32-, 64- and 128-bit integers.
    integer_align: [u32; 5],
    pointer_align: u32,
}

/// What a crate is compiled for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Platform {
    #[default]
    X86_64Linux,
    AArch64Linux,
    Wasm32Wasi,
    X86_64MacOS,
    AArch64MacOS,
    X86_64Windows,
    /// A WebAssembly module of which nothing is known but that a host loads
    /// it.
    Wasm32Unknown,
}

/// The processor family of a [`Platform`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Processor {
    X86_64,
    AArch64,
    Wasm32,
}

impl Platform {
    pub const ALL: [Platform; 7] = [
        Platform::X86_64Linux,
        Platform::AArch64Linux,
        Platform::Wasm32Wasi,
        Platform::X86_64MacOS,
        Platform::AArch64MacOS,
        Platform::X86_64Windows,
        Platform::Wasm32Unknown,
    ];

    /// rustc's name of the target.
    pub fn name(self) -> &'static str {
        match self {
            Platform::X86_64Linux => "x86_64-unknown-linux-gnu",
            Platform::AArch64Linux => "aarch64-unknown-linux-gnu",
            Platform::Wasm32Wasi => "wasm32-wasip1",
            Platform::X86_64MacOS => "x86_64-apple-darwin",
            Platform::AArch64MacOS => "aarch64-apple-darwin",
            Platform::X86_64Windows => "x86_64-pc-windows-gnu",
            Platform::Wasm32Unknown => "wasm32-unknown-unknown",
        }
    }

    pub fn parse(name: &str) -> Option<Platform> {
        Platform::ALL.into_iter().find(|known| known.name() == name)
    }

    /// Its number in a crate's metadata.
    pub fn code(self) -> u32 {
        match self {
            Platform::X86_64Linux => 1,
            Platform::AArch64Linux => 2,
            Platform::Wasm32Wasi => 3,
            Platform::X86_64MacOS => 4,
            Platform::AArch64MacOS => 5,
            Platform::X86_64Windows => 6,
            Platform::Wasm32Unknown => 7,
        }
    }

    pub fn processor(self) -> Processor {
        match self {
            Platform::X86_64Linux | Platform::X86_64MacOS | Platform::X86_64Windows => {
                Processor::X86_64
            }
            Platform::AArch64Linux | Platform::AArch64MacOS => Processor::AArch64,
            Platform::Wasm32Wasi | Platform::Wasm32Unknown => Processor::Wasm32,
        }
    }

    pub fn is_x86(self) -> bool {
        self.processor() == Processor::X86_64
    }

    pub fn is_arm(self) -> bool {
        self.processor() == Processor::AArch64
    }

    /// Whether programs are WebAssembly modules, for WASI or another host.
    pub fn is_wasm(self) -> bool {
        self.processor() == Processor::Wasm32
    }

    pub fn is_wasi(self) -> bool {
        self == Platform::Wasm32Wasi
    }

    pub fn is_macos(self) -> bool {
        matches!(self, Platform::X86_64MacOS | Platform::AArch64MacOS)
    }

    pub fn is_windows(self) -> bool {
        self == Platform::X86_64Windows
    }

    pub fn is_linux(self) -> bool {
        matches!(self, Platform::X86_64Linux | Platform::AArch64Linux)
    }

    /// The extension of the files of shared libraries.
    pub fn library_extension(self) -> &'static str {
        match self {
            Platform::X86_64Linux | Platform::AArch64Linux => "so",
            Platform::X86_64MacOS | Platform::AArch64MacOS => "dylib",
            Platform::Wasm32Wasi | Platform::Wasm32Unknown => "wasm",
            Platform::X86_64Windows => "dll",
        }
    }

    /// `cfg(target_arch)`.
    pub fn arch(self) -> &'static str {
        self.target().arch
    }

    fn target(self) -> &'static Target {
        match self {
            Platform::X86_64Linux => &X86_64_LINUX,
            Platform::AArch64Linux => &AARCH64_LINUX,
            Platform::Wasm32Wasi => &WASM32_WASI,
            Platform::X86_64MacOS => &X86_64_MACOS,
            Platform::AArch64MacOS => &AARCH64_MACOS,
            Platform::X86_64Windows => &X86_64_WINDOWS,
            Platform::Wasm32Unknown => &WASM32_UNKNOWN,
        }
    }

    /// Whether a panic can unwind the stack, as it does unless told to abort.
    pub fn unwinds(self) -> bool {
        !self.is_wasm()
    }

    /// Whether every processor has instructions that give a float's integral
    /// value. x86-64's `roundsd` came with SSE4.1.
    pub fn rounds(self) -> bool {
        !self.is_x86()
    }

    /// The function that the C startup code calls as a program's `main`.
    /// WASI's has no parameters: a program asks for its arguments. Without
    /// startup code the host calls `main` itself.
    pub fn entry(self) -> &'static str {
        match self {
            Platform::Wasm32Wasi => "__main_void",
            _ => "main",
        }
    }

    /// The bytes of a pointer and of a `usize`.
    pub fn word(self) -> u64 {
        u64::from(self.target().pointer_width / 8)
    }
}

/// `aarch64-unknown-linux-gnu`.
const AARCH64_LINUX: Target = Target {
    arch: "aarch64",
    max_atomic_width: 128,
    reliable_floats: &[
        "target_has_reliable_f16",
        "target_has_reliable_f16_math",
        "target_has_reliable_f16b",
        "target_has_reliable_f128",
        "target_has_reliable_f128_math",
    ],
    ..X86_64_LINUX
};

/// `x86_64-unknown-linux-gnu`.
const X86_64_LINUX: Target = Target {
    arch: "x86_64",
    os: "linux",
    env: "gnu",
    abi: "",
    vendor: "unknown",
    endian: "little",
    families: &["unix"],
    pointer_width: 64,
    min_atomic_width: 8,
    max_atomic_width: 64,
    atomic_cas: true,
    thread_local: true,
    threads: true,
    static_library: false,
    reliable_floats: &[
        "target_has_reliable_f16",
        "target_has_reliable_f16_math",
        "target_has_reliable_f128",
        "target_has_reliable_f128_math",
    ],
    object_format: "elf",
    integer_align: [8, 16, 32, 64, 128],
    pointer_align: 64,
};

/// `x86_64-apple-darwin`. Every Mac has `cmpxchg16b`.
const X86_64_MACOS: Target = Target {
    os: "macos",
    env: "",
    vendor: "apple",
    max_atomic_width: 128,
    reliable_floats: &[
        "target_has_reliable_f16",
        "target_has_reliable_f16_math",
        "target_has_reliable_f128",
    ],
    object_format: "mach-o",
    ..X86_64_LINUX
};

/// `aarch64-apple-darwin`. The C library has no functions of 128-bit floats.
const AARCH64_MACOS: Target = Target {
    arch: "aarch64",
    reliable_floats: &[
        "target_has_reliable_f16",
        "target_has_reliable_f16_math",
        "target_has_reliable_f16b",
        "target_has_reliable_f128",
    ],
    ..X86_64_MACOS
};

/// `x86_64-pc-windows-gnu`. Windows needs a processor with `cmpxchg16b`.
const X86_64_WINDOWS: Target = Target {
    os: "windows",
    vendor: "pc",
    families: &["windows"],
    max_atomic_width: 128,
    reliable_floats: &["target_has_reliable_f128"],
    object_format: "coff",
    ..X86_64_LINUX
};

/// `wasm32-wasip1`. It has no threads, so every access is atomic.
const WASM32_WASI: Target = Target {
    arch: "wasm32",
    os: "wasi",
    env: "p1",
    families: &["wasm"],
    pointer_width: 32,
    pointer_align: 32,
    threads: false,
    static_library: true,
    reliable_floats: &[
        "target_has_reliable_f16",
        "target_has_reliable_f16_math",
        "target_has_reliable_f128",
    ],
    object_format: "wasm",
    ..X86_64_LINUX
};

/// `wasm32-unknown-unknown`. There is no C library.
const WASM32_UNKNOWN: Target = Target {
    os: "unknown",
    env: "",
    static_library: false,
    ..WASM32_WASI
};

impl Target {
    fn configure(&self, config: &mut Config) {
        config.insert_value("target_arch", self.arch);
        config.insert_value("target_os", self.os);
        config.insert_value("target_env", self.env);
        config.insert_value("target_abi", self.abi);
        config.insert_value("target_vendor", self.vendor);
        config.insert_value("target_endian", self.endian);
        config.insert_value("target_pointer_width", &self.pointer_width.to_string());
        for &family in self.families {
            config.insert_value("target_family", family);
            match family {
                "unix" => config.insert_flag("unix"),
                "windows" => config.insert_flag("windows"),
                _ => {}
            }
        }
        if self.static_library {
            config.insert_value("target_feature", STATIC_C);
        }
        if self.thread_local {
            config.insert_flag("target_thread_local");
        }
        if self.threads {
            config.insert_flag("target_has_threads");
        }
        for name in self.reliable_floats {
            config.insert_flag(name);
        }
        config.insert_value("target_object_format", self.object_format);
        // Atomic widths, as rustc derives them: the bare flags once any
        // width is atomic, then each width (and `ptr` at the pointer
        // width) whose integer alignment equals its size.
        let mut any_atomic = false;
        for (index, width) in [8, 16, 32, 64, 128].into_iter().enumerate() {
            if !(self.min_atomic_width..=self.max_atomic_width).contains(&width) {
                continue;
            }
            if !any_atomic {
                any_atomic = true;
                if self.atomic_cas {
                    config.insert_flag("target_has_atomic");
                }
                config.insert_flag("target_has_atomic_load_store");
            }
            let width_name = width.to_string();
            let mut atomic = |name: &str, align: u32| {
                if self.atomic_cas {
                    config.insert_value("target_has_atomic", name);
                }
                if align == width {
                    config.insert_value("target_has_atomic_primitive_alignment", name);
                }
                config.insert_value("target_has_atomic_load_store", name);
            };
            atomic(&width_name, self.integer_align[index]);
            if self.pointer_width == width {
                atomic("ptr", self.pointer_align);
            }
        }
    }
}

/// Whether a crate may name option `name` only with a feature.
fn is_gated(name: &str) -> bool {
    CFG_GATES.iter().any(|gate| gate.options.contains(&name))
}

/// What `cfg(target_feature)` has for programs with the C library in them: no
/// feature of a processor.
const STATIC_C: &str = "crt-static";

/// Options the compiler controls, and the option of rustc that decides
/// each: `--cfg` cannot set them, nor any `target_*` key.
const CONTROLLED: &[(&str, &str)] = &[
    ("contract_checks", "-Z contract-checks"),
    ("debug_assertions", "-C debug-assertions"),
    ("fmt_debug", "-Z fmt-debug"),
    ("overflow_checks", "-C overflow-checks"),
    ("panic", "-C panic"),
    ("proc_macro", "--crate-type proc-macro"),
    ("relocation_model", "--target"),
    ("sanitize", "-Z sanitizer"),
    ("sanitizer_cfi_generalize_pointers", "-Z sanitizer=cfi"),
    ("sanitizer_cfi_normalize_integers", "-Z sanitizer=cfi"),
    ("ub_checks", "-Z ub-checks"),
    ("unix", "--target"),
    ("windows", "--target"),
];

/// The `target_*` options, with whether each has a value, a value or none
/// (`None`) or none.
const TARGET: &[(&str, Option<bool>)] = &[
    ("target_abi", None),
    ("target_arch", Some(true)),
    ("target_endian", Some(true)),
    ("target_env", None),
    ("target_family", Some(true)),
    ("target_has_atomic", Some(true)),
    ("target_has_atomic_load_store", Some(true)),
    ("target_has_atomic_primitive_alignment", Some(true)),
    ("target_has_reliable_f128", None),
    ("target_has_reliable_f128_math", None),
    ("target_has_reliable_f16", None),
    ("target_has_reliable_f16_math", None),
    ("target_has_reliable_f16b", None),
    ("target_has_threads", None),
    ("target_object_format", Some(true)),
    ("target_os", Some(true)),
    ("target_pointer_width", Some(true)),
    ("target_thread_local", Some(false)),
    ("target_vendor", None),
];

/// A command-line configuration option: `NAME` or `NAME="VALUE"`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CfgOption {
    pub name: String,
    pub value: Option<String>,
}

impl CfgOption {
    /// The option of rustc that decides this one, which a rustc command
    /// line's `--cfg` should not (`explicit_builtin_cfgs_in_flags`).
    pub fn controlled_by(&self) -> Option<&'static str> {
        let value = self.value.as_deref();
        match (self.name.as_str(), value) {
            ("panic", Some("abort" | "unwind" | "immediate-abort")) => Some("-C panic"),
            ("panic", _) => None,
            ("target_feature", _) => value.map(|_| "-C target-feature"),
            ("fmt_debug" | "sanitize", _) => controller(&self.name),
            (name, _) if name.starts_with("sanitizer_cfi") => controller(name),
            ("relocation_model", _) => controller(&self.name).filter(|_| value.is_some()),
            (name, _) if name.starts_with("target_") => (TARGET.iter())
                .any(|&(known, valued)| {
                    known == name && valued.is_none_or(|valued| valued == value.is_some())
                })
                .then_some("--target"),
            (name, None) => controller(name),
            _ => None,
        }
    }
}

/// The values that the options `custom` give `name`.
fn stated<'c>(custom: &'c [CfgOption], name: &'c str) -> impl Iterator<Item = Box<str>> + 'c {
    let of_name = custom.iter().filter(move |option| option.name == name);
    of_name.filter_map(|option| option.value.as_deref().map(Box::from))
}

/// The option that decides `name`, if it is one of [`CONTROLLED`].
fn controller(name: &str) -> Option<&'static str> {
    let named = CONTROLLED.iter().find(|&&(known, _)| known == name);
    named.map(|&(_, option)| option)
}

impl std::fmt::Display for CfgOption {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.value {
            Some(value) => write!(f, "{}=\"{value}\"", self.name),
            None => f.write_str(&self.name),
        }
    }
}

/// Parses a `--cfg` operand. The name is an identifier (raw identifiers
/// allow keyword names) and the value an ordinary or raw string literal
/// without a suffix. Whitespace may separate the tokens. It cannot be an
/// option that the compiler controls.
pub fn parse_option(text: &str) -> Result<CfgOption, String> {
    let option = parse_any_option(text)?;
    let name = &option.name;
    if name.starts_with("target_") || controller(name).is_some() {
        return Err(format!(
            "--cfg cannot set the compiler-controlled option {name}"
        ));
    }
    Ok(option)
}

/// [`parse_option`] for a rustc command line, which may set any option.
pub fn parse_any_option(text: &str) -> Result<CfgOption, String> {
    let invalid = || format!("invalid --cfg option {text:?}; expected NAME or NAME=\"VALUE\"");
    let mut tokens = Lexer::at(text, 0).filter(|token| {
        !matches!(
            token,
            Ok(token) if matches!(
                token.kind,
                TokenKind::Whitespace | TokenKind::LineComment | TokenKind::BlockComment
            )
        )
    });
    let mut next = || tokens.next().transpose().map_err(|_| invalid());
    let name = match next()? {
        Some(token) if token.kind == TokenKind::Ident => {
            let name = &text[token.span.range()];
            if keyword(name.as_bytes()).is_some() {
                return Err(invalid());
            }
            name
        }
        Some(token) if token.kind == TokenKind::RawIdent => {
            let name = &text[token.span.range()][2..];
            if keyword(name.as_bytes()).is_some_and(|kw| !kw.can_be_raw()) {
                return Err(invalid());
            }
            name
        }
        _ => return Err(invalid()),
    };
    let value = match next()? {
        None => None,
        Some(token) if token.kind == TokenKind::Punct(Punct::Eq) => {
            let token = next()?.ok_or_else(invalid)?;
            let mut scratch = Vec::new();
            let value = match token.kind {
                TokenKind::Str | TokenKind::RawStr => {
                    match literal::decode(text, token, &mut scratch) {
                        Ok(Some(Literal::Str(value))) => value.to_owned(),
                        _ => return Err(invalid()),
                    }
                }
                _ => return Err(invalid()),
            };
            if next()?.is_some() {
                return Err(invalid());
            }
            Some(value)
        }
        Some(_) => return Err(invalid()),
    };
    Ok(CfgOption {
        name: name.to_owned(),
        value,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CfgError {
    pub offset: u32,
    pub kind: CfgErrorKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CfgErrorKind {
    /// A missing predicate.
    ExpectedPredicate,
    /// A token that cannot start a predicate: a literal, group or
    /// punctuation.
    ExpectedPredicateName,
    /// A keyword, or `_`, in predicate position.
    ExpectedOptionIdentifier,
    /// A predicate name followed by something other than `(...)`,
    /// `= "value"`, a comma or the end; reported at the predicate.
    ExpectedArguments,
    /// `name(...)` other than `all`, `any`, `not`, `target` or `version`.
    UnknownOperator,
    /// A non-raw `true` or `false` followed by anything but a comma or
    /// the end; reported at the predicate.
    BoolArguments,
    /// `not` with zero or several operands; reported at `not`.
    NotArity,
    /// `cfg` with several predicates; reported at the attribute.
    CfgArity,
    /// An operand of `target(..)` that is no name/value predicate;
    /// reported at the operand.
    ExpectedTargetValue,
    /// `version(..)` without exactly one string literal; reported at
    /// `version`.
    ExpectedVersion,
    /// A name/value predicate whose value is not a string literal.
    ExpectedString,
    /// A name/value predicate whose value is not one token (none, several
    /// or a group); reported at the predicate.
    ExpectedOneString,
    /// A name/value predicate whose value is an opaque fragment other than
    /// a string literal root.
    ExpectedCapturedString,
    /// A documentation predicate's value fragment that is not a string
    /// literal without a suffix.
    MissingCapturedString,
    /// A demanded option of this gate ([`CFG_GATES`]) without authority.
    Gated(u8),
    /// A string value that is not a valid literal decoding literal (an
    /// escape error or a suffix).
    Literal(LiteralErrorKind),
    /// Invalid syntax of an attribute listed in a `cfg_attr`.
    Attr(AttrErrorKind),
    /// `cfg` or `cfg_attr` without a parenthesized input; reported at the
    /// attribute.
    RequiresParens,
    /// `cfg` or `cfg_attr` in an `unsafe(...)` wrapper; reported at the
    /// attribute.
    UnsafeCfg,
    /// `cfg_attr(predicate)`; reported at the attribute.
    CfgAttrComma,
    /// A selected `cfg_attr` producing `crate_name` or `crate_type`;
    /// reported at the attribute.
    CrateAttribute,
    /// A predicate nested more than [`NESTING_LIMIT`] levels deep.
    PredicateNesting,
    /// A `cfg_attr` expanded from more than [`NESTING_LIMIT`] - 1 nested
    /// `cfg_attr`s; reported at the attribute.
    CfgAttrNesting,
    /// A second `cfg` argument of `#[link(..)]`; reported at the
    /// attribute.
    LinkCfgDuplicate,
    /// A `#[link(..)]` `cfg` argument without one parenthesized predicate
    /// list; reported at `cfg`.
    LinkCfgList,
    /// A malformed `#[link(..)]` argument: a `cfg` followed by a
    /// bracketed or braced group, a bare token, or `=` without a value.
    LinkArguments,
}

impl CfgErrorKind {
    pub fn message(self) -> &'static str {
        match self {
            CfgErrorKind::ExpectedPredicate => "expected cfg predicate",
            CfgErrorKind::ExpectedPredicateName => "expected cfg predicate name",
            CfgErrorKind::ExpectedOptionIdentifier => "expected cfg option identifier",
            CfgErrorKind::ExpectedArguments => "expected cfg predicate arguments",
            CfgErrorKind::UnknownOperator => "unknown cfg predicate operator",
            CfgErrorKind::BoolArguments => "boolean cfg predicate takes no arguments",
            CfgErrorKind::NotArity => "not requires exactly one cfg predicate",
            CfgErrorKind::CfgArity => "cfg requires exactly one predicate",
            CfgErrorKind::ExpectedTargetValue => {
                "cfg(target(..)) requires options with string values"
            }
            CfgErrorKind::ExpectedVersion => "cfg(version(..)) requires one string literal",
            CfgErrorKind::ExpectedString => "expected cfg string",
            CfgErrorKind::ExpectedOneString => "expected one cfg string value",
            CfgErrorKind::ExpectedCapturedString => "expected captured string literal",
            CfgErrorKind::MissingCapturedString => "missing captured cfg string",
            CfgErrorKind::Gated(gate) => CFG_GATES[gate as usize].message,
            CfgErrorKind::Literal(kind) => kind.message(),
            CfgErrorKind::Attr(kind) => kind.message(),
            CfgErrorKind::RequiresParens => "cfg and cfg_attr require parentheses",
            CfgErrorKind::UnsafeCfg => "cfg and cfg_attr are not unsafe attributes",
            CfgErrorKind::CfgAttrComma => "cfg_attr requires a comma after its predicate",
            CfgErrorKind::CrateAttribute => "crate_name and crate_type are forbidden in cfg_attr",
            CfgErrorKind::PredicateNesting => "cfg predicate nesting exceeds 128 levels",
            CfgErrorKind::CfgAttrNesting => "cfg_attr nesting exceeds 128 levels",
            CfgErrorKind::LinkCfgDuplicate => "duplicate link cfg predicate",
            CfgErrorKind::LinkCfgList => "link cfg requires one predicate list",
            CfgErrorKind::LinkArguments => "expected parenthesized link arguments",
        }
    }
}

impl From<CfgError> for SourceError {
    fn from(error: CfgError) -> SourceError {
        SourceError::new(error.offset, error.kind.message())
    }
}

fn error(offset: u32, kind: CfgErrorKind) -> CfgError {
    CfgError { offset, kind }
}

impl From<AttrError> for CfgError {
    fn from(error: AttrError) -> CfgError {
        CfgError {
            offset: error.offset,
            kind: CfgErrorKind::Attr(error.kind),
        }
    }
}

#[cfg(test)]
mod tests;
