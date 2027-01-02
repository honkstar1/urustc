//! The questions a command line asks instead of a build: the version,
//! the usage text and `--print`.

use std::path::Path;

use super::darwin;
use super::options::{Options, Print};
use super::outputs::Outputs;
use super::platform::HOST;
use super::sysroot::Sysroot;
use urc_frontend_rust::configuration::{Config, Platform};
use urc_frontend_rust::lints::targetfeatures::Table;

/// The language version implemented: rustc 1.101.0's own identity, which
/// Cargo and build scripts parse.
const RELEASE: &str = "1.101.0";
const COMMIT: &str = "4fe83d837d4fb63f0c49e9bf5c74ea07cb8ced25";
const DATE: &str = "2026-12-22";

pub const USAGE: &str = "\
Usage: urustc [OPTIONS] INPUT

Compiles the Rust crate rooted at INPUT (`-` for standard input) as
rustc 1.101 does. `@PATH` reads arguments from a file, one per line.

Options:
    -h, --help              Display this message
    -V, --version           Print version information (-vV for all of it)
        --cfg SPEC          Set a configuration option
        --check-cfg SPEC    List expected configuration options
        --crate-name NAME   Name the crate
        --crate-type TYPES  bin, lib, rlib, dylib, cdylib, staticlib or
                            proc-macro
        --edition YEAR      2015, 2018, 2021 or 2024 (rustc's default: 2015)
        --emit KINDS        link, metadata, dep-info, obj or llvm-ir (LowIR
                            text), each with an optional =PATH
        --print KIND[=PATH] cfg, crate-name, deployment-target, file-names,
                            host-tuple, link-args, native-static-libs,
                            split-debuginfo, sysroot, target-features,
                            target-libdir or target-list
    -o FILE, --out-dir DIR  Name the output or its folder
        --extern NAME=PATH  Use a compiled library
    -L [KIND=]PATH          Search a folder for libraries
    -l [KIND=]NAME          Link a native library
        --sysroot PATH      Use another sysroot
        --target TUPLE      A target of --print target-list
        --test              Build a test harness
    -O, -g                  -C opt-level=3, -C debuginfo=2
    -C, --codegen OPT=VALUE Set a code generation option
    -A, -W, -D, -F LINT     Allow, warn, deny or forbid a lint
        --force-warn LINT, --cap-lints LEVEL
        --error-format human|short|json, --json KINDS, --color WHEN,
        --diagnostic-width WIDTH
    -v, --verbose           Use verbose output
";

/// What the compiler is called in debug information. As it steps into a
/// function, GDB takes its first statement from the line table only if the
/// name begins like this (rustc's own does for the same reason).
pub fn producer() -> String {
    let own = env!("CARGO_PKG_VERSION");
    format!("clang (urustc version {own}, rustc version {RELEASE})")
}

pub fn version(verbose: bool) -> String {
    let line = format!("rustc {RELEASE} ({} {DATE})\n", &COMMIT[..9]);
    let host = HOST.name();
    match verbose {
        false => line,
        true => format!(
            "{line}binary: rustc\ncommit-hash: {COMMIT}\ncommit-date: {DATE}\nhost: {host}\nrelease: {RELEASE}\n"
        ),
    }
}

/// What the `--print` kinds that read the crate need: its name and its
/// outputs.
pub type Named<'n> = (&'n str, &'n Outputs<'n>);

/// The answers of every `--print`, in order, each with the file it is for.
pub fn answers<'o>(
    options: &'o Options,
    sysroot: &Sysroot,
    named: Option<Named<'_>>,
    (config, unstable): (&Config, bool),
) -> Vec<(Option<&'o Path>, String)> {
    let mut all = Vec::with_capacity(options.print.len());
    for (print, file) in &options.print {
        let mut out = String::new();
        let mut line = |text: &str| {
            out.push_str(text);
            out.push('\n');
        };
        match print {
            Print::NativeStaticLibs | Print::LinkArgs => continue,
            Print::Cfg => config.list(unstable).iter().for_each(|cfg| line(cfg)),
            Print::DeploymentTarget => line(&darwin::deployment_target(options.platform)),
            Print::HostTuple => line(HOST.name()),
            Print::SplitDebuginfo => ["off", "packed", "unpacked"]
                .into_iter()
                .for_each(&mut line),
            Print::Sysroot => line(&sysroot.path().display().to_string()),
            Print::TargetFeatures => {
                line("Features supported by rustc for this target:");
                let mut features: Vec<&str> = Table::of(options.platform)
                    .supported_names()
                    .chain(std::iter::once("crt-static"))
                    .collect();
                features.sort_unstable();
                features.dedup();
                for name in features {
                    line(&format!("    {name:<31} - Target feature `{name}`."));
                }
            }
            Print::TargetLibdir => line(&sysroot.libraries(options.platform).display().to_string()),
            Print::TargetList => {
                let mut names = Platform::ALL.map(Platform::name);
                names.sort_unstable();
                names.into_iter().for_each(&mut line);
            }
            Print::CrateName => named.iter().for_each(|(name, _)| line(name)),
            Print::FileNames => (named.iter())
                .flat_map(|(_, outputs)| outputs.file_names())
                .for_each(|name| line(&name)),
        }
        all.push((file.as_deref(), out));
    }
    all
}

/// Whether `options` ask for answers instead of a build.
pub fn any(options: &Options) -> bool {
    let mut asked = options.print.iter();
    asked.any(|(print, _)| !matches!(print, Print::NativeStaticLibs | Print::LinkArgs))
}

/// Where to tell what a build finds out for `print`, if that is asked.
pub fn told(options: &Options, print: Print) -> Option<Option<&Path>> {
    let mut asked = options.print.iter();
    let asked = asked.find(|(given, _)| *given == print);
    asked.map(|(_, file)| file.as_deref())
}

/// Whether a `--print` of `options` reads the crate.
pub fn needs_crate(options: &Options) -> bool {
    (options.print.iter()).any(|(print, _)| matches!(print, Print::CrateName | Print::FileNames))
}
