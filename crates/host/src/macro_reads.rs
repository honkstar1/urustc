//! What a macro reads without telling anyone.
//!
//! Cargo does not know of it, but a macro runs again whenever Cargo runs the
//! compiler. A compilation can be left out only if its macros would find
//! what they found before. So a host defines the C library's functions that
//! reach a file or the environment. The linker prefers them to the
//! library's, for std and for C code alike. Each notes what it is asked for
//! and calls the library's own.
//!
//! What a macro writes does not count. A system call that is not made by one
//! of these functions is not seen.
//!
//! A host may also run macros ahead of their turn, which only works for those
//! that keep to themselves. So before such a macro reaches a file, changes
//! the environment or starts something, its host ends. The macro then runs in
//! its turn.
//!
//! This is for Linux. On another system the macros of a compilation may have
//! read anything.

use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};

use super::wire::{Access, Message, Writer};

/// Whether macros run, for a compilation that asks what they read.
static WATCHES: AtomicBool = AtomicBool::new(false);
/// Whether they run ahead of their turn.
static AHEAD: AtomicBool = AtomicBool::new(false);
/// All that was noted, and what the compilation was not told yet.
static NOTED: Mutex<(BTreeSet<Read>, Vec<Read>)> = Mutex::new((BTreeSet::new(), Vec::new()));

/// How something was read, and its name.
type Read = (Access, String);

pub fn watch(ahead: bool) {
    WATCHES.store(true, Ordering::Relaxed);
    AHEAD.store(ahead, Ordering::Relaxed);
    if !cfg!(target_os = "linux") {
        beyond("runs on a system that does not tell what it reads");
    }
}

/// The message about what was read since the last one.
pub fn message() -> Option<Writer> {
    let reads = std::mem::take(&mut noted().1);
    if reads.is_empty() {
        return None;
    }
    let mut message = Writer::new(Message::Reads);
    message.size(reads.len());
    for (access, name) in &reads {
        message.byte(*access as u8);
        message.text(name);
    }
    Some(message)
}

fn noted() -> std::sync::MutexGuard<'static, (BTreeSet<Read>, Vec<Read>)> {
    NOTED.lock().unwrap_or_else(PoisonError::into_inner)
}

fn note(access: Access, name: &[u8]) {
    if !WATCHES.load(Ordering::Relaxed) {
        return;
    }
    if access != Access::Variable {
        reach();
    }
    let read = match std::str::from_utf8(name) {
        Ok(name) => (access, name.to_owned()),
        Err(_) => (Access::Beyond, "uses a name that is not Unicode".to_owned()),
    };
    let mut noted = noted();
    if !noted.0.contains(&read) {
        noted.0.insert(read.clone());
        noted.1.push(read);
    }
}

/// Ends a host that runs macros ahead of their turn, one of which reaches for
/// something outside. Nothing is written or cleaned up.
fn reach() {
    if AHEAD.load(Ordering::Relaxed) {
        #[cfg(target_os = "linux")]
        library::end();
        #[cfg(not(target_os = "linux"))]
        std::process::abort();
    }
}

fn beyond(what: &str) {
    note(Access::Beyond, what.as_bytes());
}

#[cfg(target_os = "linux")]
mod library {
    use std::ffi::{CStr, OsStr, c_char, c_int, c_long, c_void};
    use std::os::unix::ffi::OsStrExt;
    use std::ptr::null_mut;
    use std::sync::atomic::{AtomicPtr, Ordering};

    use super::{Access, WATCHES, beyond, note, reach};

    /// A text of a caller, which ends in a zero.
    type Text = *const c_char;
    /// What only the C library looks at.
    type Any = *mut c_void;

    /// The working folder, as a system call names it.
    const HERE: c_int = -100;
    const NO_FOLLOW: c_int = 0x100;
    const WRITE_ONLY: c_int = 1;
    /// To create a file, and to remove what one has.
    const CREATE: c_int = 0o100;
    const TRUNCATE: c_int = 0o1000;
    const ACCESS_MODE: c_int = 3;
    const DIRECTORY: c_int = if cfg!(target_arch = "aarch64") {
        0o40000
    } else {
        0o200000
    };

    pub fn end() -> ! {
        // SAFETY: it has no conditions.
        unsafe { _exit(1) }
    }

    /// Notes the path at `path`, which is relative to the open folder `folder`.
    fn note_path(access: Access, folder: c_int, path: Text) {
        if path.is_null() || !WATCHES.load(Ordering::Relaxed) {
            return;
        }
        // SAFETY: a caller passes the library a text that ends in a zero.
        let path = unsafe { CStr::from_ptr(path) }.to_bytes();
        // An empty path asks about an open file, which is known. The others tell
        // of this process and of devices.
        let own = [&b"/proc/self/"[..], b"/dev/"];
        if path.is_empty() || own.iter().any(|own| path.starts_with(own)) {
            return;
        }
        if folder == HERE || path.starts_with(b"/") {
            return note(access, path);
        }
        match std::fs::read_link(format!("/proc/self/fd/{folder}")) {
            Ok(folder) => {
                let path = folder.join(OsStr::from_bytes(path));
                note(access, path.as_os_str().as_bytes());
            }
            Err(_) => beyond("opens a file in a folder without a name"),
        }
    }

    /// Notes a file that is opened with `flags`.
    fn note_open(folder: c_int, path: Text, flags: c_int) {
        if flags & ACCESS_MODE != WRITE_ONLY {
            let listed = flags & DIRECTORY == DIRECTORY;
            let access = if listed { Access::Folder } else { Access::File };
            note_path(access, folder, path);
        }
        if flags & (ACCESS_MODE | CREATE | TRUNCATE) != 0 {
            reach();
        }
    }

    fn note_entry(folder: c_int, path: Text, flags: c_int) {
        let linked = flags & NO_FOLLOW != 0;
        note_path(
            if linked { Access::Link } else { Access::Entry },
            folder,
            path,
        );
    }

    fn note_variable(name: Text) {
        if !name.is_null() && WATCHES.load(Ordering::Relaxed) {
            // SAFETY: a caller passes the library a text that ends in a zero.
            note(Access::Variable, unsafe { CStr::from_ptr(name) }.to_bytes());
        }
    }

    /// Notes a file that is opened as a stream. The modes `w` and `a` do not
    /// read what it has.
    fn note_stream(path: Text, mode: Text) {
        // SAFETY: a mode has at least one character.
        if unsafe { *mode } as u8 == b'r' {
            note_path(Access::File, HERE, path);
        }
        // SAFETY: as above, and a text ends in a zero.
        if unsafe { CStr::from_ptr(mode) }.to_bytes() != b"r" {
            reach();
        }
    }

    /// Notes a look at a clock that tells the time of day.
    fn note_clock(clock: c_int) {
        if matches!(clock, 0 | 5 | 11) {
            beyond(CLOCK);
        }
    }

    /// Notes a look at all variables: std measures each entry of their list.
    fn note_list(text: Text) {
        if WATCHES.load(Ordering::Relaxed) {
            // SAFETY: the list ends in a null, so it has a first entry.
            let first = unsafe { environ.as_ref() };
            if first.is_some_and(|first| !first.is_null() && *first == text) {
                beyond("reads all variables");
            }
        }
    }

    const CLOCK: &str = "reads the clock";
    const PROGRAM: &str = "starts a program";
    const NETWORK: &str = "uses the network";
    const MOVES: &str = "changes its folder";

    unsafe extern "C" {
        fn _exit(status: c_int) -> !;
        fn dlsym(library: Any, name: Text) -> Any;
        fn syscall(number: c_long, ...) -> c_long;
        static environ: *const Text;
    }

    /// The definition of `name` after the program's: the C library's own, which
    /// `known` keeps.
    fn library(known: &AtomicPtr<c_void>, name: &CStr) -> Any {
        const NEXT: Any = -1isize as Any;
        let mut found = known.load(Ordering::Relaxed);
        if found.is_null() {
            // SAFETY: the name ends in a zero.
            found = unsafe { dlsym(NEXT, name.as_ptr()) };
            if found.is_null() {
                eprintln!("the C library has no {name:?}");
                std::process::abort();
            }
            known.store(found, Ordering::Relaxed);
        }
        found
    }

    /// Defines functions of the C library. Each makes a note of its arguments
    /// and calls the library's.
    macro_rules! watched {
    ($($name:ident($($argument:ident: $type:ty),*) $(-> $result:ty)?, $note:expr;)+) => {
        $(#[unsafe(no_mangle)]
        unsafe extern "C" fn $name($($argument: $type),*) $(-> $result)? {
            static KNOWN: AtomicPtr<c_void> = AtomicPtr::new(null_mut());
            $note;
            let name = CStr::from_bytes_with_nul(concat!(stringify!($name), "\0").as_bytes());
            let own = library(&KNOWN, name.unwrap_or_default());
            // SAFETY: the library's function has this type, and these are the
            // arguments of the caller.
            unsafe {
                std::mem::transmute::<Any, unsafe extern "C" fn($($type),*) $(-> $result)?>(own)(
                    $($argument),*
                )
            }
        })+
    };
}

    watched! {
        getenv(name: Text) -> Any, note_variable(name);
        secure_getenv(name: Text) -> Any, note_variable(name);
        strlen(text: Text) -> usize, note_list(text);
        open(path: Text, flags: c_int, mode: c_int) -> c_int, note_open(HERE, path, flags);
        open64(path: Text, flags: c_int, mode: c_int) -> c_int, note_open(HERE, path, flags);
        openat(folder: c_int, path: Text, flags: c_int, mode: c_int) -> c_int,
            note_open(folder, path, flags);
        openat64(folder: c_int, path: Text, flags: c_int, mode: c_int) -> c_int,
            note_open(folder, path, flags);
        fopen(path: Text, mode: Text) -> Any, note_stream(path, mode);
        fopen64(path: Text, mode: Text) -> Any, note_stream(path, mode);
        opendir(path: Text) -> Any, note_path(Access::Folder, HERE, path);
        statx(folder: c_int, path: Text, flags: c_int, mask: c_int, about: Any) -> c_int,
            note_entry(folder, path, flags);
        access(path: Text, mode: c_int) -> c_int, note_entry(HERE, path, 0);
        faccessat(folder: c_int, path: Text, mode: c_int, flags: c_int) -> c_int,
            note_entry(folder, path, 0);
        readlink(path: Text, target: Any, length: usize) -> isize, note_entry(HERE, path, NO_FOLLOW);
        readlinkat(folder: c_int, path: Text, target: Any, length: usize) -> isize,
            note_entry(folder, path, NO_FOLLOW);
        realpath(path: Text, place: Any) -> Any, note_path(Access::Place, HERE, path);

        clock_gettime(clock: c_int, time: Any) -> c_int, note_clock(clock);
        gettimeofday(time: Any, zone: Any) -> c_int, beyond(CLOCK);
        time(place: Any) -> c_long, beyond(CLOCK);
        fork() -> c_int, beyond(PROGRAM);
        posix_spawn(
            id: Any, path: Text, actions: Any, about: Any, arguments: Any, variables: Any
        ) -> c_int, beyond(PROGRAM);
        posix_spawnp(
            id: Any, file: Text, actions: Any, about: Any, arguments: Any, variables: Any
        ) -> c_int, beyond(PROGRAM);
        system(command: Text) -> c_int, beyond(PROGRAM);
        popen(command: Text, mode: Text) -> Any, beyond(PROGRAM);
        socket(family: c_int, kind: c_int, protocol: c_int) -> c_int, beyond(NETWORK);
        getaddrinfo(host: Text, service: Text, hints: Any, found: Any) -> c_int, beyond(NETWORK);
        chdir(path: Text) -> c_int, beyond(MOVES);
        fchdir(folder: c_int) -> c_int, beyond(MOVES);
        dlopen(path: Text, flags: c_int) -> Any, beyond("loads a library");

        setenv(name: Text, value: Text, replaces: c_int) -> c_int, reach();
        unsetenv(name: Text) -> c_int, reach();
        putenv(variable: Text) -> c_int, reach();
        clearenv() -> c_int, reach();
        pthread_create(thread: Any, about: Any, start: Any, argument: Any) -> c_int, reach();
        mkdir(path: Text, mode: u32) -> c_int, reach();
        mkdtemp(path: Text) -> Any, reach();
        mkstemp(path: Text) -> c_int, reach();
        mkstemp64(path: Text) -> c_int, reach();
        truncate(path: Text, size: c_long) -> c_int, reach();
        truncate64(path: Text, size: c_long) -> c_int, reach();
        mkdirat(folder: c_int, path: Text, mode: u32) -> c_int, reach();
        creat(path: Text, mode: u32) -> c_int, reach();
        creat64(path: Text, mode: u32) -> c_int, reach();
        rmdir(path: Text) -> c_int, reach();
        unlink(path: Text) -> c_int, reach();
        unlinkat(folder: c_int, path: Text, flags: c_int) -> c_int, reach();
        remove(path: Text) -> c_int, reach();
        rename(path: Text, to: Text) -> c_int, reach();
        renameat(folder: c_int, path: Text, into: c_int, to: Text) -> c_int, reach();
        renameat2(folder: c_int, path: Text, into: c_int, to: Text, flags: u32) -> c_int, reach();
        link(path: Text, to: Text) -> c_int, reach();
        linkat(folder: c_int, path: Text, into: c_int, to: Text, flags: c_int) -> c_int, reach();
        symlink(path: Text, to: Text) -> c_int, reach();
        symlinkat(path: Text, into: c_int, to: Text) -> c_int, reach();
        chmod(path: Text, mode: u32) -> c_int, reach();
    }

    /// Defines the functions that ask for a `stat`. Before glibc 2.33 no shared
    /// library has them, so they make the system call.
    macro_rules! entries {
    ($($name:ident $flags:expr;)+) => {
        $(#[unsafe(no_mangle)]
        unsafe extern "C" fn $name(path: Text, about: Any) -> c_int {
            // SAFETY: these are the arguments of the caller.
            unsafe { fstatat(HERE, path, about, $flags) }
        })+
    };
}

    entries! {
        stat 0;
        stat64 0;
        lstat NO_FOLLOW;
        lstat64 NO_FOLLOW;
    }

    #[unsafe(no_mangle)]
    unsafe extern "C" fn fstatat(folder: c_int, path: Text, about: Any, flags: c_int) -> c_int {
        const NEWFSTATAT: c_long = if cfg!(target_arch = "aarch64") {
            79
        } else {
            262
        };
        note_entry(folder, path, flags);
        // SAFETY: these are the arguments of the caller.
        unsafe { syscall(NEWFSTATAT, folder, path, about, flags) as c_int }
    }

    #[unsafe(no_mangle)]
    unsafe extern "C" fn fstatat64(folder: c_int, path: Text, about: Any, flags: c_int) -> c_int {
        // SAFETY: these are the arguments of the caller.
        unsafe { fstatat(folder, path, about, flags) }
    }

    /// A child that shares this process's memory would return through a frame
    /// that is gone, so it gets its own.
    #[unsafe(no_mangle)]
    unsafe extern "C" fn vfork() -> c_int {
        // SAFETY: it has no arguments.
        unsafe { fork() }
    }
}
