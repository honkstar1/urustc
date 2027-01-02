//! Precompiled headers: the compiler is saved at the end of a header and each
//! unit continues from there with its own names.
//!
//! The prefix is the whole command line of the compile that creates it: its
//! `-include` files and then the header. A saved file is used only if this
//! compile would have read the same prefix; otherwise the header is read as
//! text, so the result does not depend on the file.

use super::*;
use crate::compat::file_input::{FileStamp as Stamp, stat_stamp};
use crate::include_folders::IncludeFolders;
use crate::preprocessor_h::PrefixRecord;
use crate::source_files_h::{FixedState, IncludeSearch, SearchStart};
use std::cell::Cell;
use std::collections::{BTreeMap, HashMap};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::SystemTime;

/// Says that the `cl` driver mode wrote the command line.
pub const CL_UNIT: &[u8] = b"--internal-cl-unit";

/// `-Xclang -fno-validate-pch`: the build system knows that the file fits.
pub const TRUST: &[u8] = b"-fno-validate-pch";

/// Instantiate what the header uses once, when it is saved, and not again in
/// every unit. clang-cl does so unless the second option says otherwise.
pub const INSTANTIATE: &[u8] = b"-fpch-instantiate-templates";
pub const NO_INSTANTIATE: &[u8] = b"-fno-pch-instantiate-templates";

/// What the command line says about precompiled headers.
#[derive(Default)]
pub struct Settings {
    /// `-x c++-header` or `c-header`.
    pub create: bool,
    /// The file of `-include-pch`.
    pub include: ByteString,
    /// The files and the include searches of the prefix are not looked at.
    pub trusted: bool,
    /// The header's templates are instantiated before it is saved.
    pub instantiate: bool,
    /// The unit itself includes the header, by `/FI` or in its source.
    pub cl_unit: bool,
    /// What the creating process compiles after the header: the command line
    /// of the source that `/Yc` names.
    pub rest: Option<Vec<ByteString>>,
    /// The names of `-include`, and their `#include` lines.
    pub forced: Vec<ByteString>,
    pub forced_text: ByteString,
    /// The words that change what a header means.
    pub key: Vec<ByteString>,
    /// When a creating process started, in seconds and nanoseconds since 1970.
    pub started: (i64, i64),
    /// What is compiled after the saved prefix.
    pub unit: OnceLock<Box<Invocation>>,
    /// The saved file is written, so there is nothing else to do.
    pub written: Cell<bool>,
}

/// Whether the option at the start of `word` can change what the prefix
/// means. Warnings do not; inputs, outputs, dependency files and include
/// folders are looked at themselves.
pub fn key_word(word: &[u8]) -> bool {
    word.len() > 1
        && word[0] == b'-'
        && !matches!(
            word,
            b"-o" | b"-c" | b"-x" | b"-include" | b"-include-pch" | b"-fsyntax-only"
        )
        && !matches!(
            word,
            b"-Xclang" | b"-fms-build-info" | b"-gcodeview" | TRUST
        )
        && !matches!(word, INSTANTIATE | NO_INSTANTIATE)
        && !word.starts_with(b"-fms-source-dependencies=")
        && word != b"-w"
        && !word.starts_with(b"-W")
        && !word.starts_with(b"-M")
        && !word.starts_with(b"-I")
        && !word.starts_with(b"-isystem")
        && !word.starts_with(b"-iquote")
}

pub fn include_line(name: &[u8]) -> Result<ByteString, StringError> {
    let mut text = ByteString::concat(b"#include \"", name)?;
    text.append(b"\"\n")?;
    Ok(text)
}

impl Settings {
    /// The parts of creating that need the whole command line.
    pub(super) fn finish_parse(invocation: &mut Invocation) -> Result<(), Failure> {
        if !invocation.pch.create {
            return Ok(());
        }
        if !is_msvc(invocation.target) {
            return Err(Failure::invocation(
                b"precompiled headers need --target=x86_64-pc-windows-msvc",
            )?);
        }
        if invocation.inputs.len() != 1 || invocation.inputs[0].kind != InputKind::Source {
            return Err(Failure::invocation(b"a precompiled header has one input")?);
        }
        if invocation.preprocess_only
            || invocation.syntax_only
            || invocation.emit_lowir
            || invocation.x86_code.assembly_text
            || invocation.whole_source_lto
            || invocation.dependencies.mode == Mode::Only
            || !invocation.pch.include.is_empty()
        {
            return Err(Failure::invocation(
                b"-x c++-header only writes a precompiled header",
            )?);
        }
        invocation.compile_only = true;
        if invocation.output.is_empty() {
            let name = ByteString::concat(invocation.inputs[0].name.as_bytes(), b".pch")?;
            invocation.output = name;
        }
        invocation.pch.started = now();
        Ok(())
    }
}

fn now() -> (i64, i64) {
    since_1970(SystemTime::now())
}

fn since_1970(time: SystemTime) -> (i64, i64) {
    let since = time.duration_since(SystemTime::UNIX_EPOCH);
    since.map_or((0, 0), |d| {
        (d.as_secs() as i64, i64::from(d.subsec_nanos()))
    })
}

/// The file at `path` as the manifest knows it.
fn stamp(path: &ByteString) -> Option<Stamp> {
    stat_stamp(path_prefix(path))
}

/// The files of a folder by name, in lower case; `None` if it has no listing.
type Listing = Option<HashMap<String, Stamp, FixedState>>;

/// Files as their folders list them. One listing takes about as long as
/// looking at one file, and a prefix has thousands of files.
#[derive(Default)]
struct Listed(HashMap<PathBuf, Listing, FixedState>);

impl Listed {
    /// Whether the file at `path` is as `saved` says. A listing can be behind
    /// the file, so only the file itself can say that it changed.
    fn agrees(&mut self, path: &ByteString, saved: Option<Stamp>) -> bool {
        self.find(path).is_some_and(|found| found == saved) || stamp(path) == saved
    }

    /// Whether there is a file at `path`.
    fn holds(&mut self, path: &ByteString) -> bool {
        self.find(path).unwrap_or_else(|| stamp(path)).is_some()
    }

    /// What the listing says, if it can tell.
    fn find(&mut self, path: &ByteString) -> Option<Option<Stamp>> {
        if !cfg!(windows) {
            return None;
        }
        let path = Path::new(std::str::from_utf8(path.as_bytes()).ok()?);
        let name = path.file_name()?.to_str()?.to_ascii_lowercase();
        let folder = path.parent()?;
        if !self.0.contains_key(folder) {
            self.0.insert(folder.to_owned(), listing(folder));
        }
        let files = self.0.get(folder)?.as_ref()?;
        // A short name, or one that is not listed as it is opened.
        files.get(&name).map(|found| Some(*found))
    }
}

fn listing(folder: &Path) -> Listing {
    let here = Path::new(".");
    let folder = if folder.as_os_str().is_empty() {
        here
    } else {
        folder
    };
    let mut files = HashMap::default();
    for entry in std::fs::read_dir(folder).ok()? {
        let entry = entry.ok()?;
        let data = entry.metadata().ok()?;
        if let Ok(name) = entry.file_name().into_string()
            && data.is_file()
        {
            let written = since_1970(data.modified().ok()?);
            let size = data.len() as i64;
            files.insert(name.to_ascii_lowercase(), Stamp { size, written });
        }
    }
    Some(files)
}

/// What a saved file says about itself.
#[derive(Default, PartialEq, Debug)]
struct Info {
    key: Vec<Vec<u8>>,
    directory: Vec<u8>,
    language: u64,
    header: Vec<u8>,
    forced: Vec<Vec<u8>>,
    /// The search folders, where angle names start and system folders start.
    folders: Vec<Vec<u8>>,
    angle: u64,
    system: u64,
    searches: Vec<IncludeSearch>,
    files: Vec<(Vec<u8>, Option<Stamp>)>,
}

struct Writer(Vec<u8>);

impl Writer {
    fn number(&mut self, value: u64) {
        self.0.extend_from_slice(&value.to_le_bytes());
    }
    fn bytes(&mut self, value: &[u8]) {
        self.number(value.len() as u64);
        self.0.extend_from_slice(value);
    }
    fn list(&mut self, values: &[Vec<u8>]) {
        self.number(values.len() as u64);
        for value in values {
            self.bytes(value);
        }
    }
}

struct Reader<'a>(&'a [u8]);

impl Reader<'_> {
    fn number(&mut self) -> Option<u64> {
        let (word, rest) = self.0.split_first_chunk()?;
        self.0 = rest;
        Some(u64::from_le_bytes(*word))
    }
    fn bytes(&mut self) -> Option<Vec<u8>> {
        let len = usize::try_from(self.number()?).ok()?;
        let (value, rest) = self.0.split_at_checked(len)?;
        self.0 = rest;
        Some(value.to_vec())
    }
    /// A count of things that take at least 8 bytes each.
    fn count(&mut self) -> Option<usize> {
        let count = usize::try_from(self.number()?).ok()?;
        (count <= self.0.len() / 8).then_some(count)
    }
    fn list(&mut self) -> Option<Vec<Vec<u8>>> {
        (0..self.count()?).map(|_| self.bytes()).collect()
    }
}

impl Info {
    fn encode(&self) -> Vec<u8> {
        let mut out = Writer(Vec::new());
        out.list(&self.key);
        out.bytes(&self.directory);
        out.number(self.language);
        out.bytes(&self.header);
        out.list(&self.forced);
        out.list(&self.folders);
        out.number(self.angle);
        out.number(self.system);
        out.number(self.searches.len() as u64);
        for (name, start, found) in &self.searches {
            out.bytes(name);
            out.number(match start {
                SearchStart::Quoted => 0,
                SearchStart::Angled => 1,
                SearchStart::After(folder) => 2 + u64::from(*folder),
            });
            out.number(found.map_or(0, |folder| 1 + u64::from(folder)));
        }
        out.number(self.files.len() as u64);
        for (path, stamp) in &self.files {
            out.bytes(path);
            out.number(u64::from(stamp.is_some()));
            if let Some(s) = stamp {
                for word in [s.size, s.written.0, s.written.1] {
                    out.number(word as u64);
                }
            }
        }
        out.0
    }

    fn decode(bytes: &[u8]) -> Option<Self> {
        let mut from = Reader(bytes);
        let mut info = Info {
            key: from.list()?,
            directory: from.bytes()?,
            language: from.number()?,
            header: from.bytes()?,
            forced: from.list()?,
            folders: from.list()?,
            angle: from.number()?,
            system: from.number()?,
            ..Info::default()
        };
        for _ in 0..from.count()? {
            let name = from.bytes()?;
            let start = match from.number()? {
                0 => SearchStart::Quoted,
                1 => SearchStart::Angled,
                folder => SearchStart::After(u32::try_from(folder - 2).ok()?),
            };
            let found = match from.number()? {
                0 => None,
                folder => Some(u32::try_from(folder - 1).ok()?),
            };
            info.searches.push((name, start, found));
        }
        for _ in 0..from.count()? {
            let path = from.bytes()?;
            let stamp = if from.number()? == 0 {
                None
            } else {
                Some(Stamp {
                    size: from.number()? as i64,
                    written: (from.number()? as i64, from.number()? as i64),
                })
            };
            info.files.push((path, stamp));
        }
        from.0.is_empty().then_some(info)
    }
}

fn copies(strings: &[ByteString]) -> Vec<Vec<u8>> {
    strings.iter().map(|s| s.as_bytes().to_vec()).collect()
}

fn directory() -> Vec<u8> {
    std::env::current_dir()
        .map(|d| d.into_os_string().into_encoded_bytes())
        .unwrap_or_default()
}

/// The words of `key` with its `-D` and `-U` at the end, sorted by the macro's
/// name: only the last one of a name counts, and the order of names does not.
fn ordered_macros(key: Vec<Vec<u8>>) -> Vec<Vec<u8>> {
    let mut macros = BTreeMap::new();
    let mut rest = Vec::new();
    let mut words = key.into_iter();
    while let Some(word) = words.next() {
        if !word.starts_with(b"-D") && !word.starts_with(b"-U") {
            rest.push(word);
            continue;
        }
        let text = if word.len() > 2 {
            word[2..].to_vec()
        } else {
            words.next().unwrap_or_default()
        };
        let name = text.split(|&c| c == b'=').next().unwrap_or_default();
        macros.insert(name.to_vec(), [&word[..2], &text].concat());
    }
    rest.extend(macros.into_values());
    rest
}

/// The command line's part of what a saved file must agree on.
fn settings_of(invocation: &Invocation) -> Info {
    let language = invocation
        .source_preprocessor(&invocation.inputs[0])
        .language;
    Info {
        key: ordered_macros(copies(&invocation.pch.key)),
        directory: directory(),
        language: u64::from(language == SourceLanguage::Cxx),
        ..Info::default()
    }
}

fn joined(folder: &[u8], name: &[u8]) -> Result<ByteString, StringError> {
    let mut path = ByteString::from_bytes(folder)?;
    if !folder.is_empty() && !folder.ends_with(b"/") {
        path.append(b"/")?;
    }
    path.append(name)?;
    Ok(path)
}

/// The first of `folders`, from the one at `from`, that has a file `name`.
fn holder(
    listings: &IncludeFolders,
    files: &mut Listed,
    folders: &[ByteString],
    name: &[u8],
    mut from: usize,
) -> Result<Option<usize>, StringError> {
    let wanted = ByteString::from_bytes(name)?;
    while let Some(at) = listings.next_holder(folders, &wanted, from) {
        let path = joined(folders[at].as_bytes(), name)?;
        if listings.may_hold(&path) && files.holds(&path) {
            return Ok(Some(at));
        }
        from = at + 1;
    }
    Ok(None)
}

/// What the saved file of `record` says about itself, or why it must not be
/// saved.
fn describe(invocation: &Invocation, record: &PrefixRecord) -> Result<Info, Failure> {
    let lookups = &record.lookups;
    if lookups.embeds {
        return Err(Failure::invocation(
            b"a precompiled header cannot use #embed or __has_embed",
        )?);
    }
    let mut info = settings_of(invocation);
    info.header = invocation.inputs[0].name.as_bytes().to_vec();
    info.forced = copies(&invocation.pch.forced);
    info.folders = copies(&record.folders);
    info.angle = record.angle as u64;
    info.system = record.system as u64;
    info.searches = lookups.searches.iter().cloned().collect();
    info.searches.sort_unstable();
    for (path, present) in &lookups.paths {
        let now = stamp(path);
        let changed =
            now.is_some() != *present || now.is_some_and(|s| s.written >= invocation.pch.started);
        if changed {
            let text =
                ByteString::concat(b"not saved: a file changed meanwhile: ", path.as_bytes())?;
            return Err(Failure::invocation(text.as_bytes())?);
        }
        info.files.push((path.as_bytes().to_vec(), now));
    }
    Ok(info)
}

/// The three parts of a search list: for quoted names only, for all names, and
/// the system folders.
fn parts(angle: usize, system: usize, len: usize) -> [Range<usize>; 3] {
    [0..angle, angle..system, system..len]
}

/// The saved folder with the index `at` in the list `using`: the same name in
/// the same part, and the same one of it if the part repeats it.
fn place(
    saved: &Info,
    at: usize,
    using: &[ByteString],
    (angle, system): (usize, usize),
) -> Option<usize> {
    let folder = saved.folders.get(at)?;
    let old = parts(
        saved.angle as usize,
        saved.system as usize,
        saved.folders.len(),
    );
    let new = parts(angle, system, using.len());
    let (old, new) = old
        .into_iter()
        .zip(new)
        .find(|(old, _)| old.contains(&at))?;
    let earlier = saved
        .folders
        .get(old.start..at)?
        .iter()
        .filter(|f| *f == folder)
        .count();
    new.filter(|&i| using[i].as_bytes() == folder.as_slice())
        .nth(earlier)
}

fn shown(text: &[u8]) -> String {
    String::from_utf8_lossy(text).into_owned()
}

/// Why the file that says `saved` cannot serve this command line, as far as
/// that shows without looking at other files.
fn other_settings(saved: &Info, current: &Info) -> Option<String> {
    if saved.key != current.key {
        let differs = |a: &Info, b: &Info| a.key.iter().find(|w| !b.key.contains(w)).cloned();
        let option = differs(saved, current).or_else(|| differs(current, saved));
        return Some(match option {
            Some(option) => format!("the options differ in {}", shown(&option)),
            None => "the options differ in their order".into(),
        });
    }
    (saved.directory != current.directory || saved.language != current.language)
        .then(|| "the working folder or language differs".into())
}

/// Why the file that says `saved` cannot serve a compile that searches
/// `folders`: it would read another prefix.
fn stale(
    saved: &Info,
    folders: &[ByteString],
    parts: (usize, usize),
) -> Result<Option<String>, StringError> {
    let listings = IncludeFolders::default();
    let mut files = Listed::default();
    for (path, was) in &saved.files {
        let name = ByteString::from_bytes(path)?;
        let same = match was {
            None => !listings.may_hold(&name) || stamp(&name).is_none(),
            Some(_) => files.agrees(&name, *was),
        };
        if !same {
            return Ok(Some(match was {
                Some(_) => format!("{} changed", shown(path)),
                None => format!("{} appeared", shown(path)),
            }));
        }
    }
    for (name, start, found) in &saved.searches {
        let from = match start {
            SearchStart::Quoted => Some(0),
            SearchStart::Angled => Some(parts.0),
            SearchStart::After(folder) => {
                place(saved, *folder as usize, folders, parts).map(|at| at + 1)
            }
        };
        let was = found.map(|folder| place(saved, folder as usize, folders, parts));
        // A folder that is not searched now had the file, or the file that
        // asks for the next one.
        let same = match (from, was) {
            (None, _) | (_, Some(None)) => false,
            (Some(from), was) => {
                holder(&listings, &mut files, folders, name, from)? == was.flatten()
            }
        };
        if !same {
            let name = shown(name);
            return Ok(Some(format!("{name} is found in another include folder")));
        }
    }
    Ok(None)
}

/// The command line's include folders as the preprocessor searches them.
fn search_folders(
    options: &PreprocessorOptions,
) -> Result<(Vec<ByteString>, (usize, usize)), StringError> {
    let mut folders = vector::copy_strings(&options.quote_include_paths)?;
    let angle = folders.len();
    vector::insert_strings(&mut folders, &options.include_paths)?;
    let system = folders.len();
    vector::insert_strings(&mut folders, &options.system_include_paths)?;
    Ok((folders, (angle, system)))
}

/// Serves `-include-pch`: continues the saved compiler and returns its result,
/// or changes `invocation` to read the header as text.
pub(super) fn use_file(
    invocation: &mut Invocation,
    args: &[ByteString],
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) -> Result<Option<i32>, Failure> {
    let file = String::from_utf8_lossy(invocation.pch.include.as_bytes()).into_owned();
    let mut saved = None;
    let reason = match resume(invocation, args, &mut saved) {
        Ok(status) => return Ok(Some(status)),
        Err(reason) => reason,
    };
    if invocation.pch.cl_unit {
        let note = format!("urc: note: precompiled header {file} not used: {reason}");
        cerr.insert_bytes(cout, note.as_bytes());
        cerr.endl(cout);
        return Ok(None);
    }
    let (header, forced) = match saved {
        Some(info) => (info.header, info.forced),
        None => {
            let name = invocation.pch.include.as_bytes();
            let header = name
                .strip_suffix(b".pch")
                .or_else(|| name.strip_suffix(b".gch"));
            let Some(header) = header else {
                let text = format!("cannot use precompiled header {file}: {reason}");
                return Err(Failure::invocation(text.as_bytes())?);
            };
            (header.to_vec(), Vec::new())
        }
    };
    let mut lines = ByteString::new();
    for name in forced.iter().chain([&header]) {
        lines.append(include_line(name)?.as_bytes())?;
    }
    let header = String::from_utf8_lossy(&header);
    let note = format!(
        "urc: note: precompiled header {file} not used: {reason}; reading {header} as text"
    );
    cerr.insert_bytes(cout, note.as_bytes());
    cerr.endl(cout);
    // The prefix comes before the unit's own forced includes, which end the
    // command line.
    let unit = &invocation.pch.forced_text;
    let add = |options: &mut PreprocessorOptions| -> Result<(), StringError> {
        let end = options.command_line.len() - unit.len();
        options.command_line.erase_suffix(end);
        options.command_line.append(lines.as_bytes())?;
        options.command_line.append(unit.as_bytes())
    };
    add(&mut invocation.preprocessor)?;
    if let Some(options) = &mut invocation.c_preprocessor {
        add(options.get_mut())?;
    }
    Ok(None)
}

/// Continues the file of `-include-pch` if it fits, leaving what it says in
/// `found`; else why not.
#[cfg(all(windows, target_arch = "x86_64"))]
fn resume(
    invocation: &Invocation,
    args: &[ByteString],
    found: &mut Option<Info>,
) -> Result<i32, String> {
    use urc_common::snapshot::Snapshot;
    let path = std::str::from_utf8(invocation.pch.include.as_bytes())
        .map_err(|_| "its name is not UTF-8")?;
    let snapshot = Snapshot::open(std::path::Path::new(path)).map_err(|e| e.to_string())?;
    let info = Info::decode(snapshot.info()).ok_or("the file is damaged")?;
    let info = found.insert(info);
    if !is_msvc(invocation.target)
        || invocation.inputs.len() != 1
        || invocation.inputs[0].kind != InputKind::Source
        || !(invocation.compile_only || invocation.syntax_only)
        || invocation.preprocess_only
        || invocation.whole_source_lto
        || invocation.dependencies.mode == Mode::Only
    {
        return Err("it serves only the compile of one source file".into());
    }
    let memory = |_| "out of memory".to_owned();
    if let Some(reason) = other_settings(info, &settings_of(invocation)) {
        return Err(reason);
    }
    if !invocation.pch.trusted {
        let options = invocation.source_preprocessor(&invocation.inputs[0]);
        let (folders, parts) = search_folders(options).map_err(memory)?;
        if let Some(reason) = stale(info, &folders, parts).map_err(memory)? {
            return Err(reason);
        }
    }
    let mut input = Vec::new();
    for argument in args {
        input.extend_from_slice(argument.as_bytes());
        input.push(0);
    }
    snapshot.resume(&input).map_err(|e| e.to_string())
}

#[cfg(not(all(windows, target_arch = "x86_64")))]
fn resume(_: &Invocation, _: &[ByteString], _: &mut Option<Info>) -> Result<i32, String> {
    Err("this build of urc cannot resume one".into())
}

/// Saves the compiler, which has analyzed the prefix that `record` describes.
/// Returns in the creating process with the file written, and again in each
/// process that resumes it, with that process's command line in
/// `invocation.pch.unit`.
#[cfg(all(windows, target_arch = "x86_64"))]
pub(super) fn checkpoint(
    invocation: &Invocation,
    record: Option<PrefixRecord>,
) -> Result<(), Failure> {
    use urc_common::snapshot::{Resume, checkpoint};
    let Some(record) = record else {
        return Err(Failure::invocation(b"the prefix was not recorded")?);
    };
    let info = describe(invocation, &record)?.encode();
    drop(record);
    let Ok(file) = std::str::from_utf8(invocation.output.as_bytes()) else {
        return Err(Failure::invocation(b"the output name is not UTF-8")?);
    };
    check_output(invocation, &invocation.output)?;
    match checkpoint(std::path::Path::new(file), &info) {
        Resume::Saved(Ok(_)) => match &invocation.pch.rest {
            Some(words) => go_on_with(invocation, words)?,
            None => invocation.pch.written.set(true),
        },
        Resume::Saved(Err(reason)) => {
            let text = format!("cannot write the precompiled header: {reason}");
            return Err(Failure::invocation(text.as_bytes())?);
        }
        Resume::Restored(args) => {
            let mut words = Vec::new();
            for word in args.split(|&b| b == 0) {
                words.push(ByteString::from_bytes(word)?);
            }
            words.pop();
            go_on_with(invocation, &words)?;
        }
    }
    Ok(())
}

#[cfg(all(windows, target_arch = "x86_64"))]
fn go_on_with(invocation: &Invocation, words: &[ByteString]) -> Result<(), Failure> {
    let base = crate::cpp::cppgm_cpp::source_preprocessor_options()?;
    let unit = super::options::parse(words, &base)?;
    // Set once: a process saves or resumes one file.
    let _ = invocation.pch.unit.set(Box::new(unit));
    Ok(())
}

#[cfg(not(all(windows, target_arch = "x86_64")))]
pub(super) fn checkpoint(_: &Invocation, _: Option<PrefixRecord>) -> Result<(), Failure> {
    Err(Failure::invocation(
        b"this build of urc cannot write precompiled headers",
    )?)
}

#[cfg(test)]
#[path = "pch/tests.rs"]
mod tests;
