//! The host link: the one place of the driver that runs another
//! program, the C compiler as linker or `-C linker`'s. A WebAssembly module
//! needs none ([`super::module`]).

use std::borrow::Cow;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use super::bundle::Packed;
use super::options::{CrateType, NativeLibrary, Options, Print, Strip};
use super::{darwin, imports, platform, queries, windows};
use urc_frontend_rust::configuration::Platform;

/// What is linked besides the options' own libraries and arguments.
pub struct Inputs<'i> {
    pub output: &'i Path,
    /// What is made of them.
    pub kind: CrateType,
    /// The symbols a `cdylib` shared object shows via a version script;
    /// `None` keeps all global symbols (for a program or `dylib`).
    pub exports: Option<&'i [String]>,
    /// The unit's object.
    pub object: &'i [u8],
    /// The metadata of a macro crate or `dylib`, kept in `.urustc`.
    pub interface: Option<&'i [u8]>,
    /// The archives of the crates it needs, dependents first.
    pub archives: &'i [PathBuf],
    /// The statics the crates keep with `#[used]`.
    pub kept: &'i [String],
    /// The native libraries that the crates name, dependents first, but for
    /// those that the archives have in them.
    pub native: &'i [NativeLibrary],
    /// Those of the others that are linked whole.
    pub packed: &'i [Packed],
    /// The folder of the libraries that come with the compiler
    /// ([`super::libraries::Set::provided`]).
    pub provided: &'i Path,
}

impl Inputs<'_> {
    /// Whether the link produces a shared object.
    pub fn shared(&self) -> bool {
        matches!(self.kind, CrateType::Cdylib | CrateType::Dylib)
    }
}

/// Links `inputs` as `options` say. `Err` explains a failure, with what
/// the linker wrote. If it is `traced` and the linker can tell, gives the
/// files that it read, but for the unit's own.
pub fn run(
    options: &Options,
    inputs: &Inputs<'_>,
    traced: bool,
) -> Result<Option<Vec<PathBuf>>, String> {
    if inputs.kind == CrateType::Staticlib {
        return super::staticlib::run(options, inputs).map(Some);
    }
    if links_itself(options.platform) {
        if queries::told(options, Print::LinkArgs).is_some() {
            return Err(
                "`--print link-args` has no answer: urustc links WebAssembly modules itself".into(),
            );
        }
        return super::module::run(options, inputs).map(Some);
    }
    if options.codegen.self_contained == Some(true) {
        return Err(format!(
            "`-C link-self-contained=yes` is not supported for {}",
            options.platform.name()
        ));
    }
    if options.platform.is_macos() {
        darwin::check_oldest(options.platform)?;
    }
    // The linker reads the object, and what a shared object shows, from
    // files in a folder beside the output. GNU ld writes the names of objects
    // to its output, so they are the same at every link.
    let mut folder = inputs.output.as_os_str().to_owned();
    folder.push(format!(".urustc-{}", platform::process()));
    let folder = PathBuf::from(folder);
    let [object, script, interface] =
        ["unit.o", "exports.map", "metadata.o"].map(|name| folder.join(name));
    let write = |path: &Path, bytes: &[u8]| {
        std::fs::write(path, bytes)
            .map_err(|error| format!("cannot write {}: {error}", path.display()))
    };
    std::fs::create_dir_all(&folder)
        .map_err(|error| format!("cannot create {}: {error}", folder.display()))?;
    let linked = write(&object, inputs.object).and_then(|()| {
        for (at, packed) in inputs.packed.iter().enumerate() {
            write(&unpacked(&object, at, packed), &packed.read()?)?;
        }
        let mut args = arguments(options, inputs, &object);
        if let Some(metadata) = inputs.interface {
            let (before, after) = super::object::around(options.platform, metadata, true);
            write(&interface, &[&before, metadata, &after].concat())?;
            args.push(interface.clone().into());
        }
        let macos = options.platform.is_macos();
        if let Some(exports) = shared_exports(options, inputs)? {
            if options.platform.is_windows() {
                let list = folder.join(windows::EXPORTS);
                let text = windows::exported_symbols(&exports, inputs)?;
                write(&list, text.as_bytes())?;
                args.extend(["-Xlinker".into(), list.into()]);
            } else {
                let (option, text) = match macos {
                    true => ("-exported_symbols_list", darwin::exported_symbols(&exports)),
                    false => ("--version-script", version_script(&exports)),
                };
                write(&script, text.as_bytes())?;
                push_linker_pair(&mut args, option, script.as_os_str());
            }
        }
        if imported(inputs) {
            let library =
                super::archive::write(options.platform, &imports::members(inputs.native, 0))?;
            write(&folder.join(windows::IMPORTS), &library)?;
        }
        if traced && macos {
            let list = folder.join("inputs.d");
            push_linker_pair(&mut args, "-dependency_info", list.as_os_str());
            spawn(options, args, &folder)?;
            let text = std::fs::read(&list).unwrap_or_default();
            return Ok(darwin::listed(&text, &folder));
        }
        if traced {
            let list = folder.join("inputs.d");
            let mut asked = args.clone();
            push_linker_pair(&mut asked, "--dependency-file", list.as_os_str());
            match spawn(options, asked, &folder) {
                // An older linker does not have the option.
                Err(said) if said.contains("dependency-file") => {}
                done => {
                    let text = done.map(|()| std::fs::read_to_string(&list).ok())?;
                    return Ok(text.and_then(|text| listed(&text, &folder)));
                }
            }
        }
        spawn(options, args, &folder).map(|()| None)
    });
    let linked = linked.and_then(|read| {
        if options.platform.is_windows() {
            windows::keep_offsets(inputs.output)
                .map_err(|error| format!("cannot repair {}: {error}", inputs.output.display()))?;
        }
        Ok(read)
    });
    if !options.codegen.save_temps {
        // What stays of it does no harm.
        let _ = std::fs::remove_dir_all(&folder);
    }
    linked
}

/// The files of a linker's dependency file outside of `own`: one on each line
/// that starts with a space. LLVM's linker escapes names as make reads them,
/// GNU ld does not. A name that is no file makes the whole list useless.
fn listed(text: &str, own: &Path) -> Option<Vec<PathBuf>> {
    let names = text.lines().filter_map(|line| line.strip_prefix(' '));
    let names = names.map(|name| name.trim_start().trim_end_matches(" \\"));
    let mut files = Vec::new();
    for name in names.filter(|name| !name.is_empty()) {
        let plain = (name.replace("\\ ", " ").replace("\\#", "#")).replace("$$", "$");
        let found = [name, &plain].into_iter().map(PathBuf::from);
        let path = found.into_iter().find(|path| path.is_file())?;
        if !path.starts_with(own) && !files.contains(&path) {
            files.push(path);
        }
    }
    Some(files)
}

/// Whether the compiler links for `platform` without a program.
pub fn links_itself(platform: Platform) -> bool {
    platform == Platform::Wasm32Wasi
}

/// Whether a library that the crates name is one for Windows that no file
/// describes ([`imports`]).
fn imported(inputs: &Inputs<'_>) -> bool {
    inputs.native.iter().any(|library| library.is_raw)
}

/// The program that links: the C compiler that knows the platform's linker
/// and its libraries, or `-C linker`'s.
fn linker(options: &Options) -> &Path {
    let own = match options.platform.is_windows() {
        true => windows::LINKER,
        false => "cc",
    };
    options.codegen.linker.as_deref().unwrap_or(Path::new(own))
}

/// The programs that a link starts, as far as they are known: `cc` or
/// `-C linker`'s, and the linkers that it finds.
pub fn programs(options: &Options) -> Vec<PathBuf> {
    if links_itself(options.platform) {
        return Vec::new();
    }
    const LINKERS: [&str; 6] = ["ld", "ld.bfd", "ld.gold", "ld.lld", "ld.mold", "mold"];
    let own = linker(options);
    let folders = std::env::var_os("PATH").unwrap_or_default();
    let find = |name: &Path| {
        let mut file = name.as_os_str().to_owned();
        if !(file.as_encoded_bytes()).ends_with(std::env::consts::EXE_SUFFIX.as_bytes()) {
            file.push(std::env::consts::EXE_SUFFIX);
        }
        // A name with a folder is not searched for.
        let mut found = std::env::split_paths(&folders).map(|folder| folder.join(&file));
        found.find(|path| path.is_file())
    };
    let names = LINKERS.iter().map(Path::new);
    std::iter::once(own).chain(names).filter_map(find).collect()
}

/// The symbol list a shared object's version script exports, or `None` for
/// an executable.
fn shared_exports<'a>(
    options: &Options,
    inputs: &'a Inputs<'a>,
) -> Result<Option<Cow<'a, [String]>>, String> {
    if inputs.exports.is_some() {
        return exports(options, inputs).map(Some);
    }
    if !inputs.shared() {
        return Ok(None);
    }
    if options.platform.is_macos() || options.platform.is_windows() {
        let owned = super::object::shown(inputs.object).into_iter();
        let owned = owned.filter_map(|name| String::from_utf8(name).ok());
        return Ok(Some(Cow::Owned(owned.collect())));
    }
    // A Rust `dylib` exports every global symbol its own object defines while
    // keeping statically linked `rlib` dependencies local so their non-PIC
    // internal relocations link cleanly.
    let owned: Vec<String> = super::object::definitions(inputs.object)
        .into_iter()
        .filter_map(|name| std::str::from_utf8(name).ok().map(str::to_owned))
        .collect();
    Ok(Some(Cow::Owned(owned)))
}

/// The symbols that a `cdylib` shows: the crate's, and those of the static
/// libraries that say so (`+export-symbols`), as the linker knows them.
pub fn exports<'a>(options: &Options, inputs: &'a Inputs<'a>) -> Result<Cow<'a, [String]>, String> {
    let own = inputs.exports.unwrap_or_default();
    let mut all = match options.platform.is_macos() {
        true => own
            .iter()
            .map(|name| {
                name.strip_prefix('\x01')
                    .map_or_else(|| format!("_{name}"), str::to_owned)
            })
            .collect(),
        false => Cow::Borrowed(own),
    };
    for library in inputs
        .native
        .iter()
        .filter(|library| library.export_symbols)
    {
        let path = find((options, inputs.provided), library)?;
        let explained = |why: String| {
            let name = &library.name;
            format!("failed to process C static library `{name}`: {why}")
        };
        let bytes = std::fs::read(&path).map_err(|error| explained(error.to_string()))?;
        for (_, member) in super::archive::members(&bytes).map_err(explained)? {
            let names = match links_itself(options.platform) {
                true => urc_codegen_wasm::command::definitions(member).map_err(explained)?,
                false => super::object::shown(member),
            };
            let names = names
                .into_iter()
                .filter_map(|name| String::from_utf8(name).ok());
            all.to_mut().extend(names);
        }
    }
    Ok(all)
}

/// The name of the static `library`'s file.
pub fn file_name(library: &NativeLibrary) -> String {
    match library.verbatim {
        true => library.name.clone(),
        false => format!("lib{}.a", library.name),
    }
}

/// Where the static `library` can be, in order: the folders that `-L` names,
/// and the libraries that come with the compiler, which are `provided`.
pub fn places<'a>(
    (options, provided): (&'a Options, &'a Path),
    library: &NativeLibrary,
) -> impl Iterator<Item = PathBuf> + use<'a> {
    let name = file_name(library);
    let folders = options.native_search.iter().map(PathBuf::as_path);
    folders
        .chain([provided])
        .map(move |folder| folder.join(&name))
}

/// The file of the static `library`: the first of its [`places`] with one.
pub fn find(at: (&Options, &Path), library: &NativeLibrary) -> Result<PathBuf, String> {
    let mut paths = places(at, library);
    paths.find(|path| path.is_file()).ok_or_else(|| {
        format!(
            "could not find native static library `{}`, perhaps an -L flag is missing?",
            library.name
        )
    })
}

/// Passes a linker flag and its unmodified OS argument without comma-splitting
/// `-Wl,`, preserving commas in file names and parent directories.
pub fn push_linker_pair(args: &mut Vec<OsString>, option: &str, value: &std::ffi::OsStr) {
    args.push("-Xlinker".into());
    args.push(option.into());
    args.push("-Xlinker".into());
    args.push(value.to_os_string());
}

/// Whether the host has LLVM's linker, which `cc` is then asked to use.
fn has_lld() -> bool {
    if cfg!(target_os = "wasi") {
        return false;
    }
    let folders = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&folders).any(|folder| folder.join("ld.lld").is_file())
}

/// A version script that shows `exports` alone.
fn version_script(exports: &[String]) -> String {
    let mut out = String::from("{\n");
    if !exports.is_empty() {
        out.push_str("  global:\n");
    }
    for name in exports {
        out.push_str(&format!("    \"{name}\";\n"));
    }
    out.push_str("  local:\n    *;\n};\n");
    out
}

/// The text of a file that a linker reads for `@FILE`: an argument on each
/// line, with a backslash before what would end or change it.
fn response(args: &[OsString]) -> Vec<u8> {
    let mut text = Vec::new();
    for arg in args {
        for &byte in arg.as_encoded_bytes() {
            if byte.is_ascii_whitespace() || matches!(byte, b'\\' | b'"' | b'\'') {
                text.push(b'\\');
            }
            text.push(byte);
        }
        text.push(b'\n');
    }
    text
}

/// Starts the linker with `args`, and waits for it. It has the files in
/// `folder`.
fn spawn(options: &Options, args: Vec<OsString>, folder: &Path) -> Result<(), String> {
    let linker = linker(options);
    let shown = linker.display();
    let start = |args: &[OsString]| {
        let mut command = Command::new(linker);
        command.args(args).stdin(Stdio::null());
        if options.platform.is_macos() {
            command.env(darwin::DATES.0, darwin::DATES.1);
            for name in darwin::REMOVED {
                command.env_remove(name);
            }
        }
        command
    };
    let mut command = start(&args);
    if let Some(file) = queries::told(options, Print::LinkArgs) {
        super::tell(&[(file, format!("{command:?}\n"))])?;
    }
    let output = match command.output() {
        Ok(output) => Ok(output),
        // Windows has room for 32767 characters, and calls more a bad name.
        Err(error)
            if matches!(
                error.kind(),
                std::io::ErrorKind::ArgumentListTooLong | std::io::ErrorKind::InvalidFilename
            ) =>
        {
            let file = folder.join("arguments");
            std::fs::write(&file, response(&args))
                .map_err(|error| format!("cannot write {}: {error}", file.display()))?;
            let mut named = OsString::from("@");
            named.push(file);
            start(&[named]).output()
        }
        Err(error) => Err(error),
    };
    let output = match output {
        Ok(output) => output,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Err(format!("linker `{shown}` not found: {error}"));
        }
        Err(error) => return Err(format!("could not exec the linker `{shown}`: {error}")),
    };
    if output.status.success() {
        return Ok(());
    }
    let mut said = String::from_utf8_lossy(&output.stderr).into_owned();
    said.push_str(&String::from_utf8_lossy(&output.stdout));
    Err(format!(
        "linking with `{shown}` failed: {}\n{}",
        output.status,
        said.trim_end()
    ))
}

/// Where the library `packed` is during a link, the one `at` this place:
/// beside the unit's `object`.
pub fn unpacked(object: &Path, at: usize, packed: &Packed) -> PathBuf {
    object.with_file_name(format!("{at}-{}", packed.member))
}

/// The linker's arguments for `inputs`, whose object is in the file `object`.
pub fn arguments(options: &Options, inputs: &Inputs<'_>, object: &Path) -> Vec<OsString> {
    if options.platform.is_macos() {
        return darwin::arguments(options, inputs, object);
    }
    let codegen = &options.codegen;
    let is_windows = options.platform.is_windows();
    let mut args: Vec<OsString> = Vec::new();
    if is_windows {
        args.extend(windows::before());
    }
    if inputs.shared() {
        args.push("-shared".into());
        if inputs.exports.is_none()
            && !is_windows
            && let Some(name) = inputs.output.file_name()
        {
            push_linker_pair(&mut args, "-soname", name);
        }
    }
    if options.static_c() {
        args.push("-static-pie".into());
    }
    if codegen.linker.is_none() && !is_windows && has_lld() {
        args.push("-fuse-ld=lld".into());
    }
    args.push(object.into());
    // The libraries call one another both ways: `core` panics in `std`.
    args.push("-Wl,--start-group".into());
    args.extend(inputs.archives.iter().map(|path| path.clone().into()));
    for (at, packed) in inputs.packed.iter().enumerate() {
        args.push("-Wl,--whole-archive".into());
        args.push(unpacked(object, at, packed).into());
        args.push("-Wl,--no-whole-archive".into());
    }
    if imported(inputs) {
        args.push(object.with_file_name(windows::IMPORTS).into());
    }
    args.push("-Wl,--end-group".into());
    args.push("-o".into());
    args.push(inputs.output.into());
    // An archive member can hold a function with a reference nothing
    // reachable needs. (No mark in an object for Windows would keep the
    // metadata.)
    if !is_windows || inputs.interface.is_none() {
        args.push("-Wl,--gc-sections".into());
    }
    // A kept static takes its object from its archive and stays.
    args.extend(
        inputs
            .kept
            .iter()
            .map(|name| format!("-Wl,-u,{name}").into()),
    );
    match codegen.strip {
        Strip::None => {}
        Strip::Debuginfo => args.push("-Wl,--strip-debug".into()),
        Strip::Symbols => args.push("-Wl,--strip-all".into()),
    }
    for folder in &options.native_search {
        let mut arg = OsString::from("-L");
        arg.push(folder);
        args.push(arg);
    }
    for library in inputs.native.iter().filter(|library| !library.is_raw) {
        args.extend(
            native(library, options.static_c())
                .into_iter()
                .map(Into::into),
        );
    }
    if is_windows {
        args.extend(windows::after(inputs));
    }
    args.extend(codegen.link_args.iter().map(Into::into));
    args
}

/// The linker's arguments for one native library. A program with the C
/// library in it, `static_c`, has static ones alone.
fn native(library: &NativeLibrary, static_c: bool) -> Vec<String> {
    if library.is_argument {
        return vec![match library.verbatim {
            true => library.name.clone(),
            false => format!("-Wl,{}", library.name),
        }];
    }
    let name = match library.verbatim {
        true => format!("-l:{}", library.name),
        false => format!("-l{}", library.name),
    };
    let (before, after) = match (library.is_static, library.whole_archive) {
        (true, true) if static_c => ("-Wl,--whole-archive", "-Wl,--no-whole-archive"),
        _ if static_c => return vec![name],
        (true, true) => (
            "-Wl,-Bstatic,--whole-archive",
            "-Wl,--no-whole-archive,-Bdynamic",
        ),
        (true, false) => ("-Wl,-Bstatic", "-Wl,-Bdynamic"),
        (false, _) if library.as_needed => ("-Wl,--push-state,--as-needed", "-Wl,--pop-state"),
        (false, _) => return vec![name],
    };
    vec![before.into(), name, after.into()]
}

#[cfg(test)]
mod tests {
    use super::{Inputs, arguments, native};
    use crate::rust::options::{CrateType, NativeLibrary, parse};

    #[cfg(unix)]
    #[test]
    fn a_long_command_line_goes_into_a_file() {
        use super::spawn;
        let options = parse(&["-Clinker=true".into()]).expect("a valid command line");
        let folder = std::env::temp_dir().join(format!("urustc-long-{}", std::process::id()));
        std::fs::create_dir_all(&folder).expect("a folder");
        let file = folder.join("arguments");
        spawn(&options, vec!["short".into()], &folder).expect("a link");
        assert!(!file.exists());
        // Linux has room for 128 KiB in one argument, macOS for 1 MiB in all.
        let long = "x".repeat(2 << 20);
        let args = ["a b", r"C:\d", "'e\""].map(Into::into);
        let args = args.into_iter().chain([long.clone().into()]).collect();
        spawn(&options, args, &folder).expect("a link");
        let text = std::fs::read_to_string(&file).expect("the file");
        assert_eq!(text, format!("a\\ b\nC:\\\\d\n\\'e\\\"\n{long}\n"));
        std::fs::remove_dir_all(folder).expect("the folder");
    }

    #[test]
    fn arguments_keep_their_order() {
        let args = [
            "--target=x86_64-unknown-linux-gnu",
            "-Lnative=n",
            "-Clink-arg=a",
            "-Clink-args=b c",
            "-Cstrip=symbols",
        ];
        let args: Vec<_> = args.iter().map(std::ffi::OsString::from).collect();
        let options = parse(&args).expect("a valid command line");
        let whole = NativeLibrary {
            name: "z".into(),
            is_static: true,
            whole_archive: true,
            ..NativeLibrary::default()
        };
        let shared = NativeLibrary {
            name: "m".into(),
            ..NativeLibrary::default()
        };
        let option = |verbatim| NativeLibrary {
            name: "--no-gc-sections".into(),
            is_argument: true,
            verbatim,
            ..NativeLibrary::default()
        };
        assert_eq!(native(&option(false), false), ["-Wl,--no-gc-sections"]);
        assert_eq!(native(&option(true), false), ["--no-gc-sections"]);
        let inputs = Inputs {
            output: "p".as_ref(),
            kind: CrateType::Bin,
            exports: None,
            object: &[],
            interface: None,
            archives: &["l.rlib".into()],
            kept: &["k".into()],
            native: &[whole.clone(), shared.clone()],
            packed: &[],
            provided: "".as_ref(),
        };
        let shown: Vec<_> = (arguments(&options, &inputs, "p.o".as_ref()).iter())
            .map(|arg| arg.to_str().expect("text").to_owned())
            .filter(|arg| arg != "-fuse-ld=lld")
            .collect();
        assert_eq!(
            shown.join(" "),
            "p.o -Wl,--start-group l.rlib -Wl,--end-group -o p -Wl,--gc-sections -Wl,-u,k -Wl,--strip-all -Ln -Wl,-Bstatic,--whole-archive -lz -Wl,--no-whole-archive,-Bdynamic -lm a b c"
        );
        assert_eq!(native(&shared, false), ["-lm"]);
        let all = ["-Wl,--whole-archive", "-lz", "-Wl,--no-whole-archive"];
        assert_eq!(native(&whole, true), all);
    }

    #[test]
    fn shared_output_with_commas_avoids_wl_splitting() {
        let args = ["--target=x86_64-unknown-linux-gnu".into()];
        let options = parse(&args).expect("a valid command line");
        let inputs = Inputs {
            output: "dir,a/libdep,1.so".as_ref(),
            kind: CrateType::Dylib,
            exports: None,
            object: &[],
            interface: None,
            archives: &[],
            kept: &[],
            native: &[],
            packed: &[],
            provided: "".as_ref(),
        };
        let shown: Vec<_> = (arguments(&options, &inputs, "dir,a/unit.o".as_ref()).iter())
            .map(|arg| arg.to_str().expect("text").to_owned())
            .filter(|arg| arg != "-fuse-ld=lld")
            .collect();
        assert_eq!(
            shown,
            [
                "-shared",
                "-Xlinker",
                "-soname",
                "-Xlinker",
                "libdep,1.so",
                "dir,a/unit.o",
                "-Wl,--start-group",
                "-Wl,--end-group",
                "-o",
                "dir,a/libdep,1.so",
                "-Wl,--gc-sections",
            ]
        );
    }
}
