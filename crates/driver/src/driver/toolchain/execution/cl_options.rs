//! The `cl` driver mode: clang-cl's command line, translated into the
//! compilations of the GNU-style driver, one for each source.
//!
//! `/Z7` and `/Zi` write the build command as CodeView, but no information
//! about the program: no lines, types or variables.

use super::*;

/// What the command line asks of one precompiled header.
#[derive(Clone, Default, PartialEq, Eq, Debug)]
enum PrecompiledHeader {
    #[default]
    None,
    /// `/Yc`: this compile produces the header's `.pch` file and its object.
    Create { header: Vec<u8>, file: Vec<u8> },
    /// `/Yu` or `-include-pch`: the compile may start from the `.pch` file.
    Use { header: Vec<u8>, file: Vec<u8> },
}

#[derive(Debug)]
struct Compilation {
    /// The arguments of the GNU-style driver.
    arguments: Vec<Vec<u8>>,
    precompiled: PrecompiledHeader,
}

#[derive(Debug)]
struct Plan {
    compilations: Vec<Compilation>,
    warnings: Vec<Vec<u8>>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Language {
    C,
    Cxx,
}

struct Source {
    name: Vec<u8>,
    /// Set by `/Tc` and `/Tp`.
    language: Option<Language>,
}

#[derive(Default)]
struct Request {
    sources: Vec<Source>,
    /// GNU-style options in the command line's order.
    options: Vec<Vec<u8>>,
    /// Arguments of `/clang:`, which follow all other options.
    clang: Vec<Vec<u8>>,
    include_directories: Vec<Vec<u8>>,
    system_directories: Vec<Vec<u8>>,
    forced_includes: Vec<Vec<u8>>,
    resource_directory: Vec<u8>,
    /// `/TC` and `/TP`.
    all_sources: Option<Language>,
    /// `-x`, which prevails over the others.
    language_override: Option<Vec<u8>>,
    standard: Vec<Vec<u8>>,
    object_output: Option<Vec<u8>>,
    optimization: u8,
    size: bool,
    inlining: Option<bool>,
    runtime: &'static [u8],
    debug_runtime: bool,
    no_default_libraries: bool,
    exceptions: bool,
    externc_nounwind: bool,
    rtti_data: bool,
    compile_only: bool,
    syntax_only: bool,
    linker_arguments: bool,
    no_standard_includes: bool,
    create: Option<Vec<u8>>,
    use_header: Option<Vec<u8>>,
    precompiled_file: Option<Vec<u8>>,
    no_precompiled: bool,
    include_pch: Option<Vec<u8>>,
    /// `-fno-validate-pch`: a build system checks the files of the header.
    trusted_pch: bool,
    warnings: Vec<Vec<u8>>,
}

/// Options that are clang-cl's and change nothing in what urc writes.
const IGNORED: &[&[u8]] = &[
    b"nologo",
    b"utf-8",
    b"validate-charset",
    b"validate-charset-",
    b"permissive",
    b"permissive-",
    b"Brepro",
    b"Brepro-",
    b"bigobj",
    b"FC",
    b"FS",
    b"Gd",
    b"GA",
    b"GF",
    b"GF-",
    b"GS",
    b"GS-",
    b"GT",
    b"Gw",
    b"Gw-",
    b"GL",
    b"GL-",
    b"Gm",
    b"Gm-",
    b"Ge",
    b"sdl",
    b"sdl-",
    b"JMC",
    b"JMC-",
    b"Zo",
    b"Zo-",
    b"Zf",
    b"showFilenames",
    b"showFilenames-",
    b"Qpar",
    b"Qpar-",
    b"Wall",
    b"WX",
    b"WX-",
    b"W1",
    b"W2",
    b"W3",
    b"W4",
    b"radobj2",
    b"openmp-",
    b"analyze-",
    b"await:strict",
    b"volatile:iso",
    b"ZI",
    b"Zd",
];

/// Prefixes of families of such options.
const IGNORED_PREFIXES: &[&[u8]] = &[
    b"Zc:",
    b"errorReport:",
    b"diagnostics:",
    b"source-charset:",
    b"execution-charset:",
    b"fp:",
    b"arch:",
    b"favor:",
    b"guard:",
    b"external:W",
    b"external:anglebrackets",
    b"external:env:",
    b"external:templates",
    b"constexpr:",
    b"cgthreads",
    b"RTC",
    b"Qspectre",
    b"Qfast_transcendentals",
    b"QIntel",
    b"Qimprecise_fwaits",
    b"Fd",
    b"Fm",
    b"Fr",
    b"FR",
    b"Fe",
    b"MP",
    b"Zm",
    b"Gs",
    b"vd",
    b"wd",
    b"we",
    b"wo",
    b"w1",
    b"w2",
    b"w3",
    b"w4",
    b"Wv:",
    b"d1",
    b"d2",
];

/// Options of clang-cl that would change the meaning of the program or ask
/// for an output that urc does not write.
const REFUSED: &[&[u8]] = &[
    b"E",
    b"EP",
    b"P",
    b"u",
    b"vmg",
    b"vmb",
    b"vmm",
    b"vms",
    b"vmv",
    b"Gv",
    b"Gh",
    b"GH",
    b"showIncludes",
    b"showIncludes:user",
    b"openmp",
    b"openmp:experimental",
    b"kernel",
    b"volatile:ms",
];
const REFUSED_PREFIXES: &[&[u8]] = &[
    b"clr",
    b"Zp",
    b"FA",
    b"Fa",
    b"Fi",
    b"sourceDependencies:directives",
    b"headerUnit",
    b"interface",
    b"internalPartition",
    b"ifc",
];

/// Options whose value is joined or the next argument, and is not used.
const UNUSED_VALUE: &[&[u8]] = &[
    b"winsysroot",
    b"vctoolsdir",
    b"vctoolsversion",
    b"winsdkdir",
    b"winsdkversion",
];

fn refusal(text: &[u8], arg: &[u8]) -> Failure {
    let mut message = text.to_vec();
    message.extend_from_slice(arg);
    Failure::invocation(&message).unwrap_or_else(Failure::from)
}

impl Request {
    fn gnu(&mut self, option: &[u8]) {
        self.options.push(option.to_vec());
    }

    fn pair(&mut self, option: &[u8], value: &[u8]) {
        self.gnu(option);
        self.gnu(value);
    }

    fn read(&mut self, args: &[&[u8]]) -> Result<(), Failure> {
        let mut rest = args.iter().copied();
        while let Some(arg) = rest.next() {
            if arg.len() > 1
                && matches!(arg[0], b'-' | b'/')
                && (self.cl_option(arg, &mut rest)? || self.gnu_option(arg, &mut rest)?)
            {
                continue;
            }
            // clang-cl takes an unknown `/name` for a file.
            self.sources.push(Source {
                name: arg.to_vec(),
                language: None,
            });
        }
        Ok(())
    }

    /// An option that may start with `/` or `-`.
    fn cl_option<'a>(
        &mut self,
        arg: &'a [u8],
        rest: &mut impl Iterator<Item = &'a [u8]>,
    ) -> Result<bool, Failure> {
        let name = &arg[1..];
        if IGNORED.contains(&name) || self.simple(name) {
            return Ok(true);
        }
        if REFUSED.contains(&name) {
            return Err(refusal(b"unsupported option in the cl driver mode: ", arg));
        }
        // `/arch:` says which registers return wide vectors.
        if let Some(arch) = name.strip_prefix(b"arch:") {
            if arch.starts_with(b"AVX512") || arch.starts_with(b"AVX10") {
                self.gnu(b"-mavx512f");
            } else if arch == b"AVX2" {
                self.gnu(b"-mavx2");
            } else if arch == b"AVX" {
                self.gnu(b"-mavx");
            }
            return Ok(true);
        }
        // Longer names come before the names that they start with.
        if let Some(language) = name.strip_prefix(b"std:") {
            self.standard.push(language.to_vec());
        } else if name.starts_with(b"imsvc") {
            let directory = joined_or_next(arg, 6, rest)?;
            self.system_directories.push(directory.to_vec());
        } else if name.starts_with(b"external:I") {
            let directory = joined_or_next(arg, 11, rest)?;
            self.system_directories.push(directory.to_vec());
        } else if name.starts_with(b"I") {
            let directory = joined_or_next(arg, 2, rest)?;
            self.include_directories.push(directory.to_vec());
        } else if name.starts_with(b"D") {
            let mut define = joined_or_next(arg, 2, rest)?.to_vec();
            // cl also takes `#` for the `=` of a definition.
            if let Some(at) = define.iter().position(|&c| c == b'#' || c == b'=') {
                define[at] = b'=';
            }
            self.pair(b"-D", &define);
        } else if name.starts_with(b"U") {
            let macro_name = joined_or_next(arg, 2, rest)?;
            self.pair(b"-U", macro_name);
        } else if name.starts_with(b"FI") {
            let file = joined_or_next(arg, 3, rest)?;
            self.forced_includes.push(file.to_vec());
        } else if name.starts_with(b"Fo") {
            let file = joined_or_next(arg, 3, rest)?;
            self.object_output = Some(file.strip_prefix(b":").unwrap_or(file).to_vec());
        } else if let Some(file) = name.strip_prefix(b"Fp") {
            self.precompiled_file = Some(file.strip_prefix(b":").unwrap_or(file).to_vec());
        } else if let Some(header) = name.strip_prefix(b"Yc") {
            self.create = Some(header.to_vec());
        } else if let Some(header) = name.strip_prefix(b"Yu") {
            self.use_header = Some(header.to_vec());
        } else if name.starts_with(b"Tc") || name.starts_with(b"Tp") {
            let language = if name[1] == b'c' {
                Language::C
            } else {
                Language::Cxx
            };
            let file = joined_or_next(arg, 3, rest)?;
            self.sources.push(Source {
                name: file.to_vec(),
                language: Some(language),
            });
        } else if let Some(letters) = name.strip_prefix(b"O") {
            return Ok(self.optimize(letters));
        } else if let Some(letters) = name.strip_prefix(b"EH") {
            return Ok(self.exception_handling(letters));
        } else if name.starts_with(b"sourceDependencies") && !name.contains(&b':') {
            let file = joined_or_next(arg, 19, rest)?;
            self.gnu(&[b"-fms-source-dependencies=", file].concat());
        } else if REFUSED_PREFIXES.iter().any(|p| name.starts_with(p)) {
            return Err(refusal(b"unsupported option in the cl driver mode: ", arg));
        } else if let Some(option) = UNUSED_VALUE.iter().find(|p| name.starts_with(p)) {
            joined_or_next(arg, option.len() + 1, rest)?;
        } else {
            return Ok(IGNORED_PREFIXES.iter().any(|p| name.starts_with(p)));
        }
        Ok(true)
    }

    /// An option that is its whole name.
    fn simple(&mut self, name: &[u8]) -> bool {
        match name {
            b"c" => self.compile_only = true,
            b"Zs" => self.syntax_only = true,
            b"TC" => self.all_sources = Some(Language::C),
            b"TP" => self.all_sources = Some(Language::Cxx),
            b"MD" | b"MDd" => {
                self.runtime = b"dll";
                self.debug_runtime = name == b"MDd";
            }
            b"MT" | b"MTd" => {
                self.runtime = b"static";
                self.debug_runtime = name == b"MTd";
            }
            b"LD" | b"LDd" => self.debug_runtime = name == b"LDd",
            b"Zl" => self.no_default_libraries = true,
            b"GR" | b"GR-" => self.rtti_data = name == b"GR",
            b"GX" | b"GX-" => {
                self.exceptions = name == b"GX";
                self.externc_nounwind = self.exceptions;
            }
            b"X" => self.no_standard_includes = true,
            b"J" => self.gnu(b"-funsigned-char"),
            b"hotpatch" => self.gnu(b"-fms-hotpatch"),
            b"Z7" | b"Zi" => self.gnu(b"-fms-build-info"),
            b"Gy" => self.gnu(b"-ffunction-sections"),
            b"Gy-" => self.gnu(b"-fno-function-sections"),
            b"w" | b"W0" => self.gnu(b"-w"),
            b"Y-" => self.no_precompiled = true,
            // `/Zp` alone is the strictest limit.
            b"Zp" => self.gnu(b"-fpack-struct=1"),
            b"Zp1" | b"Zp2" | b"Zp4" | b"Zp8" | b"Zp16" => {
                self.gnu(&[b"-fpack-struct=", &name[2..]].concat());
            }
            _ => return false,
        }
        true
    }

    /// `/O`: a run of letters, as `/O2` or `/Oxb2`.
    fn optimize(&mut self, letters: &[u8]) -> bool {
        if letters.is_empty() || !letters.iter().all(|c| b"0123bdgistxy-".contains(c)) {
            return false;
        }
        let mut letters = letters.iter();
        while let Some(&letter) = letters.next() {
            match letter {
                b'd' => (self.optimization, self.size) = (0, false),
                b'1' => (self.optimization, self.size) = (2, true),
                b'2' | b'x' => (self.optimization, self.size) = (2, false),
                b's' => self.size = true,
                b't' => self.size = false,
                b'g' => self.optimization = 2,
                b'b' => self.inlining = Some(letters.next() != Some(&b'0')),
                _ => {}
            }
        }
        true
    }

    /// `/EH`: the letters s, c, a and r, each turned off by a following `-`.
    fn exception_handling(&mut self, letters: &[u8]) -> bool {
        let (mut synchronous, mut asynchronous) = (self.exceptions, false);
        let mut i = 0;
        while i < letters.len() {
            let on = letters.get(i + 1) != Some(&b'-');
            match letters[i] {
                b's' => synchronous = on,
                b'a' => asynchronous = on,
                b'c' => self.externc_nounwind = on,
                b'r' => {}
                _ => return false,
            }
            i += if on { 1 } else { 2 };
        }
        self.exceptions = synchronous || asynchronous;
        true
    }

    /// An option of the clang driver, which starts with `-`.
    fn gnu_option<'a>(
        &mut self,
        arg: &'a [u8],
        rest: &mut impl Iterator<Item = &'a [u8]>,
    ) -> Result<bool, Failure> {
        if let Some(option) = arg
            .strip_prefix(b"/clang:")
            .or_else(|| arg.strip_prefix(b"-clang:"))
        {
            self.clang.push(option.to_vec());
            return Ok(true);
        }
        if matches!(arg, b"/Xclang" | b"-Xclang") {
            self.frontend_option(arg, rest)?;
        } else if matches!(arg, b"/link" | b"-link") {
            self.linker_arguments = true;
            rest.for_each(drop);
        } else if matches!(arg, b"/o" | b"-o") {
            let file = rest
                .next()
                .ok_or_else(|| refusal(b"missing argument after ", arg))?;
            self.object_output = Some(file.to_vec());
        } else if arg[0] != b'-' {
            return Ok(false);
        } else if let Some(directory) = arg.strip_prefix(b"-resource-dir=") {
            self.resource_directory = directory.to_vec();
        } else if matches!(arg, b"-resource-dir" | b"-isystem" | b"-include" | b"-x") {
            let value = rest
                .next()
                .ok_or_else(|| refusal(b"missing argument after ", arg))?;
            match arg {
                b"-resource-dir" => self.resource_directory = value.to_vec(),
                b"-isystem" => self.system_directories.push(value.to_vec()),
                b"-include" => self.forced_includes.push(value.to_vec()),
                _ => self.language_override = Some(value.to_vec()),
            }
        } else if let Some(version) = arg.strip_prefix(b"-fms-compatibility-version=") {
            self.compatibility_version(version, arg)?;
        } else if let Some(standard) = arg.strip_prefix(b"-std=") {
            self.standard.push(standard.to_vec());
        } else if arg.starts_with(b"--driver-mode=")
            || arg.starts_with(b"-g")
            || matches!(arg, b"-v" | b"-Werror")
        {
        } else if arg.starts_with(b"--target=")
            || arg.starts_with(b"--stats")
            || matches!(arg[1], b'W' | b'f' | b'm')
        {
            self.gnu(arg);
        } else {
            let mut warning = b"unknown argument ignored in clang-cl: '".to_vec();
            warning.extend_from_slice(arg);
            warning.push(b'\'');
            self.warnings.push(warning);
        }
        Ok(true)
    }

    /// `-Xclang`: the frontend options that builds pass.
    fn frontend_option<'a>(
        &mut self,
        arg: &[u8],
        rest: &mut impl Iterator<Item = &'a [u8]>,
    ) -> Result<(), Failure> {
        let missing = || refusal(b"missing argument after ", arg);
        let option = match rest.next() {
            Some(option) => option,
            None => return Err(missing()),
        };
        // The value of a frontend option follows its own `-Xclang`.
        let mut value = || match (rest.next(), rest.next()) {
            (Some(b"-Xclang"), Some(value)) => Some(value),
            _ => None,
        };
        match option {
            b"-x" => match value() {
                Some(language) => self.language_override = Some(language.to_vec()),
                None => return Err(missing()),
            },
            b"-include-pch" => match value() {
                Some(file) => self.include_pch = Some(file.to_vec()),
                None => return Err(missing()),
            },
            super::pch::TRUST => self.trusted_pch = true,
            super::pch::INSTANTIATE | super::pch::NO_INSTANTIATE => {
                self.options.push(option.to_vec());
            }
            b"-Os" | b"-Oz" => (self.optimization, self.size) = (2, true),
            b"-fno-pch-timestamp"
            | b"-fvalidate-ast-input-files-content"
            | b"-mno-constructor-aliases" => {}
            // No debug information is written, so its form does not matter.
            _ if option.starts_with(b"-g") => {}
            _ => return Err(refusal(b"unsupported -Xclang option: ", option)),
        }
        Ok(())
    }

    /// `_MSC_VER` for a version other than the target's own.
    fn compatibility_version(&mut self, version: &[u8], arg: &[u8]) -> Result<(), Failure> {
        let mut parts = [0u64; 3];
        for (i, part) in version.split(|&c| c == b'.').take(3).enumerate() {
            let number = std::str::from_utf8(part).ok().and_then(|p| p.parse().ok());
            parts[i] = match number {
                Some(number) if number < 1_000_000 => number,
                _ => return Err(refusal(b"invalid version in ", arg)),
            };
        }
        let [major, minor, build] = parts;
        let short = major * 100 + minor;
        let full = short * 100_000 + build;
        if (short, full) != (1950, 195_000_000) {
            for (name, number) in [("_MSC_VER", short), ("_MSC_FULL_VER", full)] {
                self.pair(b"-U", name.as_bytes());
                self.pair(b"-D", format!("{name}={number}").as_bytes());
            }
        }
        Ok(())
    }

    /// The arguments of `/clang:`, which are the GNU-style driver's.
    fn clang_arguments(&mut self) -> Result<Dependencies, Failure> {
        let mut dependencies = Dependencies::default();
        let mut rest = std::mem::take(&mut self.clang).into_iter();
        while let Some(arg) = rest.next() {
            let option = arg.get(..3);
            if matches!(arg.as_slice(), b"-MD" | b"-MMD" | b"-MP") {
                dependencies.requested |= arg != b"-MP";
                self.gnu(&arg);
            } else if matches!(option, Some(b"-MF" | b"-MT" | b"-MQ")) {
                let value = if arg.len() > 3 {
                    arg[3..].to_vec()
                } else {
                    rest.next()
                        .ok_or_else(|| refusal(b"missing argument after ", &arg))?
                };
                match option {
                    Some(b"-MF") => dependencies.file = Some(value),
                    _ => {
                        dependencies.named_target = true;
                        self.pair(&arg[..3], &value);
                    }
                }
            } else {
                self.gnu(&arg);
            }
        }
        Ok(dependencies)
    }
}

#[derive(Default)]
struct Dependencies {
    requested: bool,
    file: Option<Vec<u8>>,
    named_target: bool,
}

/// The value of an option whose first `length` bytes are its name.
fn joined_or_next<'a>(
    arg: &'a [u8],
    length: usize,
    rest: &mut impl Iterator<Item = &'a [u8]>,
) -> Result<&'a [u8], Failure> {
    let joined = &arg[length..];
    if !joined.is_empty() {
        return Ok(joined);
    }
    match rest.next() {
        Some(value) => Ok(value),
        None => Err(refusal(b"missing argument after ", arg)),
    }
}

fn file_name(path: &[u8]) -> &[u8] {
    let start = path
        .iter()
        .rposition(|&c| c == b'/' || c == b'\\')
        .map_or(0, |i| i + 1);
    &path[start..]
}

/// `name` with its extension replaced.
fn with_extension(name: &[u8], extension: &[u8]) -> Vec<u8> {
    let start = name.len() - file_name(name).len();
    let stem = name[start..]
        .iter()
        .rposition(|&c| c == b'.')
        .filter(|&dot| dot != 0)
        .map_or(name.len(), |dot| start + dot);
    [&name[..stem], extension].concat()
}

fn has_extension(name: &[u8]) -> bool {
    file_name(name).iter().skip(1).any(|&c| c == b'.')
}

fn language_of(name: &[u8]) -> Option<Language> {
    let extension = file_name(name).rsplit(|&c| c == b'.').next()?;
    match extension.to_ascii_lowercase().as_slice() {
        b"c" => Some(Language::C),
        b"cpp" | b"cc" | b"cxx" | b"c++" | b"cppm" | b"ixx" => Some(Language::Cxx),
        _ => None,
    }
}

/// The GNU spelling of the last `/std:` that applies to `language`.
fn standard(request: &Request, language: Language) -> Result<&'static [u8], Failure> {
    let mut chosen: &[u8] = match language {
        Language::C => b"gnu17",
        Language::Cxx => b"gnu++17",
    };
    for spelling in &request.standard {
        let found: (Language, &'static [u8]) = match spelling.as_slice() {
            b"c11" => (Language::C, b"gnu11"),
            b"c17" => (Language::C, b"gnu17"),
            b"clatest" => (Language::C, b"gnu23"),
            b"c++14" => (Language::Cxx, b"gnu++14"),
            b"c++17" => (Language::Cxx, b"gnu++17"),
            b"c++20" => (Language::Cxx, b"gnu++20"),
            b"c++23" | b"c++23preview" | b"c++latest" => (Language::Cxx, b"gnu++23"),
            _ => return Err(refusal(b"unsupported language standard: ", spelling)),
        };
        if found.0 == language {
            chosen = found.1;
        }
    }
    Ok(chosen)
}

/// `/Yc`, `/Yu` and `/Fp` of one source, with the `.pch` file's name.
fn precompiled(request: &Request, source: &[u8]) -> PrecompiledHeader {
    let file = |header: &[u8]| match &request.precompiled_file {
        Some(file) if has_extension(file) => file.clone(),
        Some(file) => [file, &b".pch"[..]].concat(),
        None if header.is_empty() => with_extension(file_name(source), b".pch"),
        None => with_extension(header, b".pch"),
    };
    if let Some(file) = &request.include_pch {
        return PrecompiledHeader::Use {
            header: Vec::new(),
            file: file.clone(),
        };
    }
    if request.no_precompiled {
        PrecompiledHeader::None
    } else if let Some(header) = &request.create {
        PrecompiledHeader::Create {
            header: header.clone(),
            file: file(header),
        }
    } else if let Some(header) = &request.use_header {
        PrecompiledHeader::Use {
            header: header.clone(),
            file: file(header),
        }
    } else if let Some((header, file)) = beside_forced_include(request) {
        PrecompiledHeader::Use { header, file }
    } else {
        PrecompiledHeader::None
    }
}

/// clang uses `X.h.pch` for a first `/FI X.h` where that file exists.
fn beside_forced_include(request: &Request) -> Option<(Vec<u8>, Vec<u8>)> {
    let header = request.forced_includes.first()?;
    let file = [header, &b".pch"[..]].concat();
    regular_file(&ByteString::from_bytes(&file).ok()?).then(|| (header.clone(), file))
}

/// The object file of `source` under `/Fo`, which names a file or, ending in
/// a separator, a folder.
fn object_name(request: &Request, source: &[u8]) -> Vec<u8> {
    let name = with_extension(file_name(source), b".obj");
    match &request.object_output {
        None => name,
        Some(folder) if matches!(folder.last(), Some(b'/' | b'\\')) => {
            [folder.as_slice(), &name].concat()
        }
        Some(file) if !has_extension(file) => [file, &b".obj"[..]].concat(),
        Some(file) => file.clone(),
    }
}

/// `include` holds the folders of the `INCLUDE` environment variable.
fn plan(args: &[&[u8]], include: &[Vec<u8>]) -> Result<Plan, Failure> {
    let mut request = Request {
        runtime: b"static",
        rtti_data: true,
        ..Request::default()
    };
    request.read(args)?;
    let dependencies = request.clang_arguments()?;
    if request.sources.is_empty() {
        return Err(Failure::invocation(b"no input files")?);
    }
    if !request.compile_only && !request.syntax_only {
        return Err(Failure::invocation(
            b"the cl driver mode does not link: pass /c and use lld-link",
        )?);
    }
    let one_file = request
        .object_output
        .as_ref()
        .is_some_and(|file| !matches!(file.last(), Some(b'/' | b'\\')));
    if one_file && request.sources.len() > 1 {
        let mut names = Vec::new();
        for source in &request.sources {
            names.push(source.name.as_slice());
        }
        return Err(refusal(
            b"/Fo names one file, but there are several sources: ",
            &names.join(&b' '),
        ));
    }
    let mut compilations = Vec::new();
    for source in &request.sources {
        compilations.push(compilation(&request, &dependencies, source, include)?);
    }
    Ok(Plan {
        compilations,
        warnings: request.warnings,
    })
}

fn compilation(
    request: &Request,
    dependencies: &Dependencies,
    source: &Source,
    include: &[Vec<u8>],
) -> Result<Compilation, Failure> {
    let precompiled = precompiled(request, &source.name);
    let mut language = source
        .language
        .or(request.all_sources)
        .or_else(|| language_of(&source.name));
    if let Some(name) = &request.language_override {
        language = match name.as_slice() {
            b"c" => Some(Language::C),
            b"c++" => Some(Language::Cxx),
            // `/Yc` already says that the compile writes a `.pch` file.
            b"c++-header" if request.create.is_some() => Some(Language::Cxx),
            b"c-header" if request.create.is_some() => Some(Language::C),
            _ => return Err(refusal(b"unsupported language: ", name)),
        };
    }
    let Some(language) = language else {
        return Err(refusal(
            b"unsupported input in the cl driver mode: ",
            &source.name,
        ));
    };
    let mut out: Vec<Vec<u8>> = Vec::new();
    let mut add = |items: &[&[u8]]| out.extend(items.iter().map(|item| item.to_vec()));
    let c = language == Language::C;
    add(&[pch::CL_UNIT, b"--target=x86_64-pc-windows-msvc", b"-x"]);
    add(&[if c { b"c" } else { b"c++" }]);
    add(&[&[b"-std=", standard(request, language)?].concat()]);
    add(&[b"-fms-extensions", b"-fms-compatibility"]);
    add(&[b"-fno-strict-aliasing", b"-nostdinc"]);
    if !request.no_default_libraries {
        let debug: &[u8] = if request.debug_runtime { b"_dbg" } else { b"" };
        add(&[&[b"-fms-runtime-lib=", request.runtime, debug].concat()]);
    } else {
        add(&[b"-D", b"_MT=1", b"-D", b"_VC_NODEFAULTLIB=1"]);
        if request.runtime == b"dll" {
            add(&[b"-D", b"_DLL=1"]);
        }
        if request.debug_runtime {
            add(&[b"-D", b"_DEBUG=1"]);
        }
    }
    if !c {
        if !request.rtti_data {
            add(&[b"-fno-rtti-data"]);
        }
        add(&[match (request.exceptions, request.externc_nounwind) {
            (false, _) => b"-fno-exceptions",
            (true, true) => b"-fexternc-nounwind",
            (true, false) => b"-fexceptions",
        }]);
    }
    if request.optimization > 0 {
        add(&[if request.size { b"-Os" } else { b"-O2" }]);
        if request.inlining == Some(false) {
            add(&[b"-fno-inline"]);
        }
    }
    for directory in &request.include_directories {
        add(&[b"-I", directory]);
    }
    if !request.resource_directory.is_empty() {
        add(&[
            b"-isystem",
            &[request.resource_directory.as_slice(), b"/include"].concat(),
        ]);
    }
    for directory in &request.system_directories {
        add(&[b"-isystem", directory]);
    }
    if !request.no_standard_includes {
        for directory in include {
            add(&[b"-isystem", directory]);
        }
    }
    if let PrecompiledHeader::Use { file, .. } = &precompiled {
        add(&[b"-include-pch", file]);
        if request.trusted_pch {
            add(&[super::pch::TRUST]);
        }
    }
    for file in &request.forced_includes {
        add(&[b"-include", file]);
    }
    if matches!(precompiled, PrecompiledHeader::Create { .. }) {
        add(&[super::pch::INSTANTIATE]);
    }
    out.extend(request.options.iter().cloned());
    let mut add = |items: &[&[u8]]| out.extend(items.iter().map(|item| item.to_vec()));
    if request.syntax_only {
        add(&[b"-fsyntax-only"]);
    } else {
        add(&[b"-c", b"-o", &object_name(request, &source.name)]);
    }
    if dependencies.requested {
        // clang-cl names the rule after `/Fo` as written, and else after the
        // source with `.o`. Without `-MF` the file is named after the source.
        let stem = file_name(&source.name);
        if !dependencies.named_target {
            let target = match &request.object_output {
                Some(output) => output.clone(),
                None => with_extension(stem, b".o"),
            };
            add(&[b"-MQ", &target]);
        }
        match &dependencies.file {
            Some(file) => add(&[b"-MF", file]),
            None => add(&[b"-MF", &with_extension(stem, b".d")]),
        }
    }
    add(&[&source.name]);
    Ok(Compilation {
        arguments: out,
        precompiled,
    })
}

/// The command line that writes the `.pch` file of `/Yc` from the prefix of
/// `compilation`, and the one for the source after it.
fn creation(compilation: &Compilation, header: &[u8], file: &[u8]) -> [Vec<Vec<u8>>; 2] {
    let (source, options) = compilation.arguments.split_last().expect("a source");
    // The source includes the header, which is usually beside it.
    let folder = source.len() - file_name(source).len();
    let beside = [&source[..folder], header].concat();
    let header = match ByteString::from_bytes(&beside) {
        Ok(path) if regular_file(&path) => beside,
        _ => header.to_vec(),
    };
    let (mut first, mut rest) = (Vec::new(), Vec::new());
    let mut words = options.iter();
    while let Some(word) = words.next() {
        match word.as_slice() {
            b"-x" => {
                let language = words.next().expect("a language");
                first.extend([word.clone(), [language, &b"-header"[..]].concat()]);
                rest.extend([word.clone(), language.clone()]);
            }
            b"-include" => first.extend([word.clone(), words.next().expect("a file").clone()]),
            b"-o" | b"-MF" | b"-MQ" | b"-MT" => {
                rest.extend([word.clone(), words.next().expect("a name").clone()]);
            }
            b"-c" | b"-fsyntax-only" => rest.push(word.clone()),
            _ if word.starts_with(b"-M") => rest.push(word.clone()),
            _ => {
                first.push(word.clone());
                rest.push(word.clone());
            }
        }
    }
    first.extend([b"-o".to_vec(), file.to_vec(), header]);
    rest.push(source.clone());
    [first, rest]
}

fn strings(words: &[Vec<u8>]) -> Result<Vec<ByteString>, Failure> {
    let mut out = Vec::new();
    for word in words {
        vector::push(&mut out, ByteString::from_bytes(word)?)?;
    }
    Ok(out)
}

fn include_environment() -> Vec<Vec<u8>> {
    let Some(value) = std::env::var_os("INCLUDE") else {
        return Vec::new();
    };
    value
        .to_string_lossy()
        .split(';')
        .filter(|folder| !folder.is_empty())
        .map(|folder| folder.as_bytes().to_vec())
        .collect()
}

/// Runs a command line of the `cl` driver mode.
pub fn run_cl(
    args: &[ByteString],
    base: &PreprocessorOptions,
    parse_unit: ParseUnit,
    cin: &mut StandardInput,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) -> Result<i32, Failure> {
    let args: Vec<&[u8]> = args.iter().map(ByteString::as_bytes).collect();
    let plan = plan(&args, &include_environment())?;
    for warning in &plan.warnings {
        cerr.insert_bytes(cout, b"urc: warning: ");
        cerr.insert_bytes(cout, warning);
        cerr.endl(cout);
    }
    let mut status = 0;
    for compilation in &plan.compilations {
        let mut rest = None;
        let arguments = match &compilation.precompiled {
            PrecompiledHeader::Create { header, file } => {
                let [first, source] = creation(compilation, header, file);
                rest = Some(strings(&source)?);
                strings(&first)?
            }
            _ => strings(&compilation.arguments)?,
        };
        let mut invocation = parse(&arguments, base)?;
        invocation.pch.rest = rest;
        let result = run_invocation(invocation, &arguments, parse_unit, cin, cout, cerr)?;
        if result != 0 {
            status = result;
        }
    }
    Ok(status)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn planned(line: &str) -> Plan {
        let args: Vec<&[u8]> = line.split(' ').map(str::as_bytes).collect();
        plan(&args, &[]).unwrap_or_else(|e| panic!("{line}: {:?}", e.what()))
    }

    fn refused(line: &str) -> bool {
        let args: Vec<&[u8]> = line.split(' ').map(str::as_bytes).collect();
        plan(&args, &[]).is_err()
    }

    fn arguments(line: &str) -> String {
        let plan = planned(line);
        let words: Vec<_> = plan.compilations[0]
            .arguments
            .iter()
            .map(|a| String::from_utf8_lossy(a))
            .collect();
        words.join(" ")
    }

    #[test]
    fn options_map_to_the_gnu_driver() {
        assert_eq!(
            arguments(
                "/c /I inc /imsvc sys /DA#1 -D B /FIf.h /MD /EHsc /GR- /std:c++20 \
                 -resource-dir=res /Foout/ /Od /Ob0 a.cpp"
            ),
            "--internal-cl-unit --target=x86_64-pc-windows-msvc -x c++ -std=gnu++20 -fms-extensions \
             -fms-compatibility -fno-strict-aliasing -nostdinc -fms-runtime-lib=dll \
             -fno-rtti-data -fexternc-nounwind -I inc -isystem res/include -isystem sys \
             -include f.h -D A=1 -D B -c -o out/a.obj a.cpp"
        );
        assert_eq!(
            arguments("-c /O2 /MTd /w b.c"),
            "--internal-cl-unit --target=x86_64-pc-windows-msvc -x c -std=gnu17 -fms-extensions \
             -fms-compatibility -fno-strict-aliasing -nostdinc \
             -fms-runtime-lib=static_dbg -O2 -w -c -o b.obj b.c"
        );
    }

    #[test]
    fn outputs_and_dependencies_are_named_as_clang_cl_names_them() {
        assert!(
            arguments("/c /clang:-MD /Fox/y.obj a.cpp")
                .ends_with("-MD -c -o x/y.obj -MQ x/y.obj -MF a.d a.cpp")
        );
        assert!(
            arguments("/c /clang:-MD /clang:-MFz.d s/a.cpp")
                .ends_with("-c -o a.obj -MQ a.o -MF z.d s/a.cpp")
        );
        assert!(arguments("/c /Fox /Tp a.h").ends_with("-o x.obj a.h"));
    }

    #[test]
    fn precompiled_header_options_are_kept() {
        let created = planned("/c /Yca/P.h /Fpout/P.h.pch -Xclang -x -Xclang c++-header p.cpp");
        assert_eq!(
            created.compilations[0].precompiled,
            PrecompiledHeader::Create {
                header: b"a/P.h".to_vec(),
                file: b"out/P.h.pch".to_vec()
            }
        );
        assert_eq!(
            planned("/c /YuP.h a.cpp").compilations[0].precompiled,
            PrecompiledHeader::Use {
                header: b"P.h".to_vec(),
                file: b"P.pch".to_vec()
            }
        );
    }

    #[test]
    fn a_created_header_has_its_templates_instantiated_unless_told_not_to() {
        use super::super::pch::{INSTANTIATE, NO_INSTANTIATE};
        for (option, last) in [
            ("/nologo", INSTANTIATE),
            ("/clang:-fpch-instantiate-templates", INSTANTIATE),
            ("/clang:-fno-pch-instantiate-templates", NO_INSTANTIATE),
            ("-Xclang -fno-pch-instantiate-templates", NO_INSTANTIATE),
        ] {
            let plan = planned(&format!("/c /YcP.h {option} p.cpp"));
            let arguments = &plan.compilations[0].arguments;
            let chosen = arguments
                .iter()
                .rfind(|a| [INSTANTIATE, NO_INSTANTIATE].contains(&&a[..]));
            assert_eq!(chosen.map(|a| &a[..]), Some(last), "{option}");
        }
    }

    #[test]
    fn the_file_beside_a_first_forced_include_is_used() {
        let folder = std::env::temp_dir().join(format!("urc-forced-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("P.h.pch"), "saved").unwrap();
        let header = folder.join("P.h").to_string_lossy().replace('\\', "/");
        let used = |line: String| planned(&line).compilations[0].precompiled.clone();
        assert_eq!(
            used(format!("/c /FI{header} /FIq.h a.cpp")),
            PrecompiledHeader::Use {
                header: header.clone().into_bytes(),
                file: format!("{header}.pch").into_bytes(),
            }
        );
        let none = PrecompiledHeader::None;
        assert_eq!(used(format!("/c /FIq.h /FI{header} a.cpp")), none);
        assert_eq!(used(format!("/c /Y- /FI{header} a.cpp")), none);
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn unknown_options_have_clang_cls_outcome() {
        let plan = planned("/c -bogus /bogus.cpp a.cpp");
        assert_eq!(plan.warnings.len(), 1);
        assert_eq!(plan.compilations.len(), 2);
        assert!(refused("/c /bogus a.cpp"));
        assert!(refused("/E a.cpp"));
        assert!(refused("/c /Zp3 a.cpp"));
        assert!(arguments("/c /Zp8 a.cpp").contains(" -fpack-struct=8 "));
        assert!(
            arguments("/c -Xclang -Oz -Xclang -gno-codeview-command-line a.cpp").contains(" -Os ")
        );
        assert!(refused("a.cpp"));
        assert!(refused("/c -Xclang -ast-dump a.cpp"));
    }
}
