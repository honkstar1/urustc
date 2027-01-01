//! The link for macOS: what `cc`, which starts Apple's linker or LLVM's
//! `ld64.lld`, is given there. [`super::link`] writes the files that these
//! arguments name and starts it.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use super::link::{self, Inputs, push_linker_pair};
use super::macho;
use super::options::{NativeLibrary, Options, Strip};
use super::report;
use urc_frontend_rust::configuration::Platform;

/// The variable that names the first version of macOS a program is for.
const OLDEST: &str = "MACOSX_DEPLOYMENT_TARGET";

/// The deployment targets of Apple's other systems, which `cc` would link
/// for, and what makes the objects' dates in an output the same each time.
pub const REMOVED: [&str; 3] = [
    "IPHONEOS_DEPLOYMENT_TARGET",
    "TVOS_DEPLOYMENT_TARGET",
    "XROS_DEPLOYMENT_TARGET",
];
pub const DATES: (&str, &str) = ("ZERO_AR_DATE", "1");

/// The variables that decide more of a link than its arguments do.
pub const VARIABLES: [&str; 4] = [OLDEST, "SDKROOT", "DEVELOPER_DIR", DATES.0];

type Version = (u32, u32, u32);

/// The first version of macOS that a program for `platform` runs on: as
/// asked, but not before the platform's own.
fn oldest(platform: Platform) -> Version {
    let (major, minor) = macho::oldest(platform);
    let own = (u32::from(major), u32::from(minor), 0);
    let asked = std::env::var(OLDEST).ok();
    asked.as_deref().and_then(version).unwrap_or(own).max(own)
}

/// Refuses a version that is none, and warns of one that is too old.
pub fn check_oldest(platform: Platform) -> Result<(), String> {
    let Some(asked) = std::env::var_os(OLDEST) else {
        return Ok(());
    };
    let Some(version) = asked.to_str().and_then(version) else {
        return Err(format!(
            "failed to parse deployment target specified in {OLDEST}: `{}`",
            asked.display()
        ));
    };
    let (major, minor) = macho::oldest(platform);
    if version < (major.into(), minor.into(), 0) {
        report::warn(&format!(
            "deployment target in {OLDEST} was set to {}, but the minimum supported by `rustc` is {major}.{minor}",
            short(version)
        ));
    }
    Ok(())
}

fn short((major, minor, patch): Version) -> String {
    match patch {
        0 => format!("{major}.{minor}"),
        _ => format!("{major}.{minor}.{patch}"),
    }
}

/// `--print deployment-target`.
pub fn deployment_target(platform: Platform) -> String {
    format!("{OLDEST}={}", short(oldest(platform)))
}

/// The version `text` states: one to three numbers.
fn version(text: &str) -> Option<Version> {
    let mut numbers = text.split('.').map(|number| number.parse().ok());
    let major = numbers.next()??;
    let [minor, patch] = [(); 2].map(|()| numbers.next().unwrap_or(Some(0)));
    numbers.next().is_none().then_some((major, minor?, patch?))
}

/// The linker's arguments for `inputs`, whose object is in the file `object`.
/// The linker looks for a symbol in all archives, whatever their order is.
pub fn arguments(options: &Options, inputs: &Inputs<'_>, object: &Path) -> Vec<OsString> {
    let (major, minor, patch) = oldest(options.platform);
    let mut args: Vec<OsString> = vec![
        "-arch".into(),
        macho::architecture(options.platform).into(),
        format!("-mmacosx-version-min={major}.{minor}.{patch}").into(),
        // The crates name the libraries of the system that they need.
        "-nodefaultlibs".into(),
    ];
    if inputs.shared() {
        args.push("-dynamiclib".into());
    }
    args.push(object.into());
    args.extend(inputs.archives.iter().map(|path| path.clone().into()));
    for (at, packed) in inputs.packed.iter().enumerate() {
        let library = link::unpacked(object, at, packed);
        push_linker_pair(&mut args, "-force_load", library.as_os_str());
    }
    args.push("-o".into());
    args.push(inputs.output.into());
    args.push("-Wl,-dead_strip".into());
    let kept = inputs.kept.iter();
    args.extend(kept.map(|name| {
        let sym = name
            .strip_prefix('\x01')
            .map_or_else(|| format!("_{name}"), str::to_owned);
        format!("-Wl,-u,{sym}").into()
    }));
    match options.codegen.strip {
        Strip::None => {}
        Strip::Debuginfo => args.push("-Wl,-S".into()),
        Strip::Symbols => args.push("-Wl,-S,-x".into()),
    }
    for (flag, folders) in [
        ("-L", &options.native_search),
        ("-F", &options.framework_search),
    ] {
        for folder in folders {
            let mut arg = OsString::from(flag);
            arg.push(folder);
            args.push(arg);
        }
    }
    for library in inputs.native {
        native(&mut args, library, |library| {
            link::find((options, inputs.provided), library).ok()
        });
    }
    args.extend(options.codegen.link_args.iter().map(Into::into));
    args
}

/// Appends the arguments for one native library. The linker takes a shared
/// library before a static one of its name, so a static one is named by its
/// file, which `find` gives.
fn native(
    args: &mut Vec<OsString>,
    library: &NativeLibrary,
    find: impl Fn(&NativeLibrary) -> Option<PathBuf>,
) {
    let name = &library.name;
    if library.is_argument {
        args.push(match library.verbatim {
            true => name.into(),
            false => format!("-Wl,{name}").into(),
        });
    } else if library.is_framework {
        args.extend(["-framework".into(), name.into()]);
    } else if let Some(file) = Some(library)
        .filter(|library| library.is_static || library.verbatim)
        .and_then(find)
    {
        match library.whole_archive {
            true => push_linker_pair(args, "-force_load", file.as_os_str()),
            false => args.push(file.into()),
        }
    } else {
        args.push(format!("-l{name}").into());
    }
}

/// The list of `symbols` that a shared library shows alone.
pub fn exported_symbols(symbols: &[String]) -> String {
    symbols.iter().map(|name| format!("{name}\n")).collect()
}

/// The files that the linker says it read, in the form of its option
/// `-dependency_info`: after a byte with what it tells, each has its path,
/// which ends with a zero.
pub fn listed(text: &[u8], own: &Path) -> Option<Vec<PathBuf>> {
    const INPUT: u8 = 0x10;
    let mut files = Vec::new();
    for entry in text
        .split(|&byte| byte == 0)
        .filter(|part| !part.is_empty())
    {
        // The version of the linker, a file read, one looked for in vain, or
        // the output.
        if entry[0] != INPUT {
            continue;
        }
        let path = PathBuf::from(std::str::from_utf8(&entry[1..]).ok()?);
        if !path.starts_with(own) && !files.contains(&path) {
            files.push(path);
        }
    }
    (!files.is_empty()).then_some(files)
}

#[cfg(test)]
mod tests {
    use super::{NativeLibrary, OsString, PathBuf, listed, native, version};

    fn arguments(library: NativeLibrary) -> Vec<OsString> {
        let mut args = Vec::new();
        native(&mut args, &library, |library| {
            Some(PathBuf::from(format!("a,b/lib{}.a", library.name)))
        });
        args
    }

    #[test]
    fn libraries_of_each_kind() {
        let library = |change: fn(&mut NativeLibrary)| {
            let mut library = NativeLibrary {
                name: "z".into(),
                ..NativeLibrary::default()
            };
            change(&mut library);
            library
        };
        assert_eq!(arguments(library(|_| {})), ["-lz"]);
        let framework = library(|library| library.is_framework = true);
        assert_eq!(arguments(framework), ["-framework", "z"]);
        let own = library(|library| library.is_static = true);
        assert_eq!(arguments(own), ["a,b/libz.a"]);
        let whole = library(|library| {
            library.is_static = true;
            library.whole_archive = true;
        });
        let expected = ["-Xlinker", "-force_load", "-Xlinker", "a,b/libz.a"];
        assert_eq!(arguments(whole), expected);
        let argument = library(|library| library.is_argument = true);
        assert_eq!(arguments(argument), ["-Wl,z"]);
    }

    #[test]
    fn versions_have_up_to_three_numbers() {
        assert_eq!(version("11"), Some((11, 0, 0)));
        assert_eq!(version("10.15.7"), Some((10, 15, 7)));
        for wrong in ["", "a", "1.", "1.2.3.4"] {
            assert_eq!(version(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn the_linker_tells_its_inputs() {
        let text = b"\0ld64\0\x10/a/libz.a\0\x11/b/libz.a\0\x10/own/unit.o\0\x40/out\0";
        let files = listed(text, "/own".as_ref());
        assert_eq!(files, Some(vec!["/a/libz.a".into()]));
        assert_eq!(listed(b"", "/own".as_ref()), None);
    }

    #[test]
    fn kept_symbol_prefixes_unless_verbatim() {
        use super::{Inputs, arguments};
        use crate::rust::options::{CrateType, parse};
        let args = ["--target=aarch64-apple-darwin".into()];
        let options = parse(&args).expect("a valid command line");
        let kept = ["normal".to_owned(), "\x01verbatim".to_owned()];
        let inputs = Inputs {
            output: "p".as_ref(),
            kind: CrateType::Bin,
            exports: None,
            object: &[],
            interface: None,
            archives: &[],
            kept: &kept,
            native: &[],
            packed: &[],
            provided: "".as_ref(),
        };
        let shown: Vec<_> = arguments(&options, &inputs, "p.o".as_ref())
            .into_iter()
            .filter_map(|arg| arg.into_string().ok())
            .filter(|arg| arg.starts_with("-Wl,-u,"))
            .collect();
        assert_eq!(shown, ["-Wl,-u,_normal", "-Wl,-u,verbatim"]);
    }
}
