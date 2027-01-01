//! A macro crate's host process. It connects to the place the compilation
//! names, greets it and runs one entry per request, asking back for what
//! needs the compilation's sources, lexer, printer or spans.
//! Its standard output goes to the compilation's standard error, so that
//! it never mixes with a view. A host that runs entries ahead of their turn
//! prints into a file, and ends before an entry reaches anything else.

use std::fs::File;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use urc_frontend_rust::expand::procedural::host::{Failure, MacroHost, Outcome, Server};
use urc_frontend_rust::expand::procedural::wire::{
    Access, Message, Question, Reader, Remark, VERSION, Writer,
};

use super::statics;
use connection::{Listener, Stream};

/// Takes what macros read without telling, each once.
pub type Reads = Arc<dyn Fn(Access, String) + Send + Sync>;

/// What a macro crate's hosts are started with.
struct Origin {
    executable: PathBuf,
    identity: String,
    reads: Option<Reads>,
    /// Where its macros can leave something, if that is all they can change.
    statics: OnceLock<Option<statics::Statics>>,
}

/// One running host.
struct Host {
    child: Child,
    connection: Stream,
    origin: Arc<Origin>,
    /// What one that runs entries ahead of their turn has printed.
    printed: Option<File>,
}

/// A Unix-domain socket in a private folder.
#[cfg(unix)]
mod connection {
    use std::ffi::OsString;
    use std::io;
    use std::os::unix::net::UnixListener;
    pub use std::os::unix::net::UnixStream as Stream;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU32, Ordering};

    static SOCKETS: AtomicU32 = AtomicU32::new(0);

    /// A socket's name has 104 bytes on macOS and 108 on Linux, with the zero
    /// at its end. What follows the folder for temporary files needs up to 40.
    const LONGEST_BASE: usize = 60;

    /// Where the private folders go: in `folder`, unless its name is too long.
    fn base_for(folder: PathBuf) -> PathBuf {
        match folder.as_os_str().len() > LONGEST_BASE {
            true => PathBuf::from("/tmp"),
            false => folder,
        }
    }

    /// Waits for one host. Its folder goes with it.
    pub struct Listener {
        socket: UnixListener,
        folder: Folder,
    }

    struct Folder(PathBuf);

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    impl Folder {
        fn new() -> io::Result<Folder> {
            Folder::in_base(base_for(std::env::temp_dir()))
        }

        fn in_base(base: PathBuf) -> io::Result<Folder> {
            loop {
                let n = SOCKETS.fetch_add(1, Ordering::Relaxed);
                let folder = base.join(format!("urustc-host-{}-{n}", std::process::id()));
                match std::fs::create_dir(&folder) {
                    Ok(()) => return Ok(Folder(folder)),
                    Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                    Err(error) => return Err(error),
                }
            }
        }
    }

    impl Listener {
        pub fn new() -> io::Result<Listener> {
            let folder = Folder::new()?;
            let socket = UnixListener::bind(folder.0.join("socket"))?;
            socket.set_nonblocking(true)?;
            Ok(Listener { socket, folder })
        }

        /// What tells the host where to connect.
        pub fn place(&self) -> OsString {
            self.folder.0.join("socket").into()
        }

        /// A file for what the host prints.
        pub fn paper(&self) -> io::Result<std::fs::File> {
            std::fs::File::create_new(self.folder.0.join("printed"))
        }

        /// The host's connection, or that it is not there yet.
        pub fn accept(&self) -> io::Result<Stream> {
            let (connection, _) = self.socket.accept()?;
            connection.set_nonblocking(false)?;
            Ok(connection)
        }
    }

    #[cfg(test)]
    pub fn pair() -> io::Result<(Stream, Stream)> {
        Stream::pair()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        /// Build systems can put temporary files far below the root.
        #[test]
        fn a_long_folder_for_temporary_files_gives_a_short_socket_name() {
            let long = std::env::temp_dir().join("sandbox/".repeat(12));
            for base in [
                long,
                PathBuf::from(format!("/{}", "a".repeat(LONGEST_BASE - 1))),
            ] {
                let longest = "/urustc-host-4294967295-4294967295/socket".len();
                assert!(base_for(base).as_os_str().len() + longest < 104);
            }
            let short = PathBuf::from("/var/folders/ab/cdefghijklmnopqrstuvwxyz0123456789/T");
            assert_eq!(base_for(short.clone()), short);
        }
    }
}

/// Windows' sockets with file names are not everywhere, and `std` has none.
/// Any process may connect to an address of this computer, so the host says
/// a word that only the compilation has told it.
#[cfg(windows)]
mod connection {
    use std::ffi::OsString;
    use std::hash::{BuildHasher, RandomState};
    use std::io::{self, Read};
    pub use std::net::TcpStream as Stream;
    use std::net::{Ipv4Addr, TcpListener};
    use std::time::Duration;

    pub struct Listener {
        socket: TcpListener,
        word: String,
    }

    impl Listener {
        pub fn new() -> io::Result<Listener> {
            let socket = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
            socket.set_nonblocking(true)?;
            // The keys of a hash are the system's random numbers.
            let keys = RandomState::new();
            let word = format!("{:016x}{:016x}", keys.hash_one(0), keys.hash_one(1));
            Ok(Listener { socket, word })
        }

        /// What tells the host where to connect, and how to be let in.
        pub fn place(&self) -> OsString {
            let address = self.socket.local_addr().map(|address| address.to_string());
            format!("{}/{}", address.unwrap_or_default(), self.word).into()
        }

        /// Entries do not run ahead of their turn here.
        pub fn paper(&self) -> io::Result<std::fs::File> {
            Err(io::ErrorKind::Unsupported.into())
        }

        /// The host's connection, or that it is not there yet.
        pub fn accept(&self) -> io::Result<Stream> {
            let (mut connection, _) = self.socket.accept()?;
            connection.set_nonblocking(false)?;
            connection.set_nodelay(true)?;
            // The host writes it at once. Another process is not waited for.
            connection.set_read_timeout(Some(Duration::from_secs(1)))?;
            let mut word = vec![0; self.word.len()];
            match connection.read_exact(&mut word) {
                Ok(()) if word == self.word.as_bytes() => Ok(connection),
                _ => Err(io::ErrorKind::WouldBlock.into()),
            }
        }
    }

    #[cfg(test)]
    pub fn pair() -> io::Result<(Stream, Stream)> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
        let one = Stream::connect(listener.local_addr()?)?;
        Ok((one, listener.accept()?.0))
    }
}

fn start_error(error: io::Error) -> Failure {
    Failure::Start(error.to_string())
}

/// Starts `executable` and checks its greeting against `identity`. It says
/// what its macros read if there are `reads` to take it.
pub fn start(
    executable: &Path,
    identity: &str,
    timeout: Duration,
    reads: Option<Reads>,
) -> Result<Box<dyn MacroHost>, Failure> {
    let origin = Origin {
        executable: executable.to_owned(),
        identity: identity.to_owned(),
        reads,
        statics: OnceLock::new(),
    };
    Ok(Box::new(Host::start(Arc::new(origin), false, timeout)?))
}

impl Host {
    fn start(origin: Arc<Origin>, ahead: bool, timeout: Duration) -> Result<Host, Failure> {
        let listener = Listener::new().map_err(start_error)?;
        let mut command = Command::new(&origin.executable);
        command
            .arg(listener.place())
            .args(origin.reads.is_some().then_some("reads"))
            .args(ahead.then_some("ahead"))
            .stdin(Stdio::null())
            .stdout(Stdio::from(io::stderr()));
        let printed = match ahead {
            true => {
                let paper = listener.paper().map_err(start_error)?;
                let end = || paper.try_clone().map(Stdio::from).map_err(start_error);
                command.stdout(end()?).stderr(end()?);
                Some(paper)
            }
            false => None,
        };
        let spawned = command.spawn();
        let mut child = spawned.map_err(start_error)?;
        let deadline = Instant::now() + timeout;
        let accepted = loop {
            match listener.accept() {
                Ok(connection) => break Ok(connection),
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {}
                Err(error) => break Err(start_error(error)),
            }
            match child.try_wait() {
                Ok(Some(status)) => {
                    break Err(Failure::Start(format!(
                        "it exited ({status}) before greeting"
                    )));
                }
                Ok(None) if Instant::now() >= deadline => break Err(Failure::TimedOut),
                Ok(None) => std::thread::sleep(Duration::from_millis(1)),
                Err(error) => break Err(start_error(error)),
            }
        };
        let connection = match accepted {
            Ok(connection) => connection,
            Err(failure) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(failure);
            }
        };
        let mut host = Host {
            child,
            connection,
            origin,
            printed,
        };
        let (frame, mut hello) = host.receive(deadline)?;
        if frame != Message::Hello {
            return Err(Failure::Protocol("the host did not greet".into()));
        }
        let greeting = (|| -> io::Result<(u32, String)> {
            let version = hello.word()?;
            let key = hello.text()?;
            hello.end()?;
            Ok((version, key))
        })();
        match greeting {
            Ok((version, _)) if version != VERSION => Err(Failure::Protocol(format!(
                "protocol version {version}, expected {VERSION}"
            ))),
            Ok((_, key)) if key != host.origin.identity => Err(Failure::Identity),
            Ok(_) => Ok(host),
            Err(error) => Err(Failure::Protocol(error.to_string())),
        }
    }

    /// Reads one frame before `deadline`.
    fn receive(&mut self, deadline: Instant) -> Result<(Message, Reader), Failure> {
        let mut timed = Timed {
            connection: &self.connection,
            deadline,
        };
        match Reader::receive(&mut timed) {
            Ok(frame) => Ok(frame),
            Err(error) => Err(self.read_failure(error)),
        }
    }

    fn read_failure(&mut self, error: io::Error) -> Failure {
        match error.kind() {
            io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut => Failure::TimedOut,
            io::ErrorKind::UnexpectedEof
            | io::ErrorKind::ConnectionReset
            | io::ErrorKind::ConnectionAborted
            | io::ErrorKind::BrokenPipe => self.exited(),
            _ => Failure::Protocol(error.to_string()),
        }
    }

    fn exited(&mut self) -> Failure {
        match self.child.wait() {
            Ok(status) => Failure::Exited(status.to_string()),
            Err(error) => Failure::Exited(error.to_string()),
        }
    }

    /// Writes one frame before `deadline`.
    fn send(&mut self, frame: Writer, deadline: Instant) -> Result<(), Failure> {
        let mut timed = Timed {
            connection: &self.connection,
            deadline,
        };
        match frame.send(&mut timed) {
            Ok(()) => Ok(()),
            Err(error) => Err(self.read_failure(error)),
        }
    }
}

impl MacroHost for Host {
    fn run(
        &mut self,
        request: Writer,
        timeout: Duration,
        server: &mut dyn Server,
    ) -> Result<Outcome, Failure> {
        let deadline = Instant::now() + timeout;
        self.send(request, deadline)?;
        let protocol = |error: io::Error| Failure::Protocol(error.to_string());
        let mut panicked = None;
        loop {
            let (message, mut fields) = match self.receive(deadline) {
                Ok(frame) => frame,
                // An aborting host says it panicked before it exits.
                Err(Failure::Exited(status)) => {
                    return panicked.map_or(Err(Failure::Exited(status)), |message| {
                        Ok(Outcome::Panic(message))
                    });
                }
                Err(failure) => return Err(failure),
            };
            match message {
                Message::Ask => {
                    let mut reply = Writer::new(Message::Answer);
                    (fields.byte())
                        .and_then(Question::from_byte)
                        .and_then(|question| server.answer(question, &mut fields, &mut reply))
                        .and_then(|()| fields.end())
                        .map_err(protocol)?;
                    self.send(reply, deadline)?;
                }
                Message::Remark => {
                    (fields.byte())
                        .and_then(Remark::from_byte)
                        .and_then(|remark| server.remark(remark, &mut fields))
                        .and_then(|()| fields.end())
                        .map_err(protocol)?;
                }
                Message::Reads => {
                    for _ in 0..fields.size().map_err(protocol)? {
                        let access = fields.byte().and_then(Access::from_byte);
                        let access = access.map_err(protocol)?;
                        let name = fields.text().map_err(protocol)?;
                        if let Some(reads) = &self.origin.reads {
                            reads(access, name);
                        }
                    }
                    fields.end().map_err(protocol)?;
                }
                Message::Panicked => {
                    let message = fields.optional_text().map_err(protocol)?;
                    let message = message.or(panicked.flatten());
                    // A host that unwinds is ready for the next entry.
                    if fields.flag().map_err(protocol)? {
                        return Ok(Outcome::Panic(message));
                    }
                    panicked = Some(message);
                }
                Message::Output => {
                    let output = fields.stream().map_err(protocol)?;
                    fields.end().map_err(protocol)?;
                    return Ok(Outcome::Output(output));
                }
                _ => return Err(Failure::Protocol("an unexpected message".into())),
            }
        }
    }

    fn another(&self, timeout: Duration) -> Result<Box<dyn MacroHost>, Failure> {
        let host = Host::start(Arc::clone(&self.origin), true, timeout)?;
        Ok(Box::new(host))
    }

    fn left(&mut self, timeout: Duration) -> Option<Vec<u8>> {
        let statics = &self.origin.statics;
        let statics = statics.get_or_init(|| statics::of(&self.origin.executable));
        let statics = statics.as_ref()?;
        let mut question = Writer::new(Message::State);
        question.size(statics.mark as usize);
        for ranges in [&statics.shared, &statics.local] {
            question.size(ranges.len());
            for range in ranges {
                question.size(range.start as usize);
                question.size(range.end as usize);
            }
        }
        let deadline = Instant::now() + timeout;
        self.send(question, deadline).ok()?;
        let (message, mut state) = self.receive(deadline).ok()?;
        let told = message == Message::State && state.flag().ok()?;
        let bytes = state.bytes().ok()?;
        state.end().ok()?;
        // The host has written what it had to print before it answered.
        let silent = match &self.printed {
            Some(paper) => paper.metadata().ok()?.len() == 0,
            None => true,
        };
        (told && silent).then_some(bytes)
    }

    fn quit(mut self: Box<Self>) {
        let deadline = Instant::now() + Duration::from_secs(2);
        let _ = self.send(Writer::new(Message::Quit), deadline);
        while Instant::now() < deadline {
            match self.child.try_wait() {
                Ok(None) => std::thread::sleep(Duration::from_millis(1)),
                _ => break,
            }
        }
    }
}

/// The connection, read and written before a deadline: each call waits
/// only for the time left, so a host that trickles bytes or stops reading
/// still times out.
struct Timed<'a> {
    connection: &'a Stream,
    deadline: Instant,
}

impl Timed<'_> {
    fn left(&self) -> io::Result<Duration> {
        let left = self.deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(io::ErrorKind::TimedOut.into());
        }
        Ok(left)
    }

    /// macOS refuses a time limit once the other end is gone. What that end
    /// has sent is still there to read, and nothing waits any more.
    fn limited(set: io::Result<()>) -> io::Result<()> {
        match set {
            Err(error)
                if cfg!(target_os = "macos") && error.kind() == io::ErrorKind::InvalidInput =>
            {
                Ok(())
            }
            set => set,
        }
    }
}

impl Read for Timed<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        Self::limited(self.connection.set_read_timeout(Some(self.left()?)))?;
        (&mut &*self.connection).read(buf)
    }
}

impl Write for Timed<'_> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        Self::limited(self.connection.set_write_timeout(Some(self.left()?)))?;
        (&mut &*self.connection).write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Drop for Host {
    fn drop(&mut self) {
        if let Ok(None) = self.child.try_wait() {
            let _ = self.child.kill();
        }
        let _ = self.child.wait();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn origin(executable: &Path) -> Arc<Origin> {
        Arc::new(Origin {
            executable: executable.to_owned(),
            identity: String::from("identity"),
            reads: None,
            statics: OnceLock::new(),
        })
    }

    /// A process that ends at once.
    fn ended() -> Child {
        let mut command = Command::new(if cfg!(windows) { "cmd" } else { "true" });
        command.args(["/c", "exit"].iter().filter(|_| cfg!(windows)));
        command.spawn().expect("a process")
    }

    /// Runs one entry of a host that `answer` plays: what the compilation
    /// makes of it.
    fn run(answer: impl FnOnce(Stream) + Send + 'static) -> Result<Outcome, Failure> {
        struct NoAnswers;
        impl Server for NoAnswers {
            fn answer(&mut self, _: Question, _: &mut Reader, _: &mut Writer) -> io::Result<()> {
                Ok(())
            }
            fn remark(&mut self, _: Remark, _: &mut Reader) -> io::Result<()> {
                Ok(())
            }
        }
        let (connection, other) = connection::pair().expect("a connection");
        let playing = std::thread::spawn(move || {
            let mut input = other.try_clone().expect("the connection");
            let (message, _) = Reader::receive(&mut input).expect("a request");
            assert_eq!(message, Message::Run);
            answer(other);
        });
        let mut host = Host {
            child: ended(),
            connection,
            origin: origin(Path::new("host")),
            printed: None,
        };
        let time = Duration::from_millis(500);
        let outcome = host.run(Writer::new(Message::Run), time, &mut NoAnswers);
        drop(host);
        playing.join().expect("the host");
        outcome
    }

    fn panicked(message: Option<&str>, goes_on: bool) -> Writer {
        let mut report = Writer::new(Message::Panicked);
        report.optional_text(message);
        report.flag(goes_on);
        report
    }

    #[test]
    fn a_panic_is_told_from_an_abort() {
        let one = |report: Writer| {
            run(move |mut connection| report.send(&mut connection).expect("a report"))
        };
        for goes_on in [true, false] {
            let outcome = one(panicked(Some("why"), goes_on));
            assert!(matches!(outcome, Ok(Outcome::Panic(Some(why))) if why == "why"));
            assert!(matches!(
                one(panicked(None, goes_on)),
                Ok(Outcome::Panic(None))
            ));
        }
        assert!(matches!(run(drop), Err(Failure::Exited(_))));
    }

    #[test]
    fn a_host_has_to_keep_the_protocol_and_the_time() {
        let stray = run(|mut connection| {
            let hello = Writer::new(Message::Hello);
            hello.send(&mut connection).expect("a message");
        });
        assert!(matches!(stray, Err(Failure::Protocol(_))));
        let garbage = run(|mut connection| {
            connection.write_all(&[1, 0, 0, 0, 99]).expect("bytes");
        });
        assert!(matches!(garbage, Err(Failure::Protocol(_))));
        // It answers until the compilation gives up.
        let slow = run(|mut connection| while connection.read(&mut [0]).is_ok_and(|n| n > 0) {});
        assert!(matches!(slow, Err(Failure::TimedOut)));
    }

    #[test]
    fn a_program_that_is_missing_did_not_start() {
        let place = std::env::temp_dir().join("urustc-no-such-host");
        let missing = Host::start(origin(&place), false, Duration::from_secs(1));
        assert!(matches!(missing.err(), Some(Failure::Start(_))));
    }

    #[cfg(windows)]
    #[test]
    fn a_stranger_is_not_the_host() {
        let listener = Listener::new().expect("an address");
        let place = listener.place().into_string().expect("a text");
        let (address, word) = place.split_once('/').expect("a word");
        assert_eq!(word.len(), 32);
        let waits = |listener: &Listener| {
            let refused = |error: io::Error| error.kind() == io::ErrorKind::WouldBlock;
            listener.accept().is_err_and(refused)
        };
        assert!(waits(&listener));
        let mut stranger = Stream::connect(address).expect("a connection");
        stranger.write_all(&[b'0'; 32]).expect("bytes");
        assert!(waits(&listener));
        let mut host = Stream::connect(address).expect("a connection");
        host.write_all(word.as_bytes()).expect("bytes");
        let found = std::iter::repeat_with(|| listener.accept()).take(100);
        let mut found = found.inspect(|_| std::thread::sleep(Duration::from_millis(1)));
        assert!(found.any(|accepted| accepted.is_ok()));
    }

    #[cfg(unix)]
    #[test]
    fn a_host_that_does_not_greet_did_not_start() {
        let dir = std::env::temp_dir().join(format!("urustc-hosts-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a folder");
        let start = |script: &str, limit| {
            let path = dir.join("host");
            // Another process writes it: were it open here, a program that
            // another test starts now could hold it open too, and Linux
            // does not run a file that is open for writing.
            let written = Command::new("/bin/sh")
                .args([
                    "-c",
                    "printf %s \"$1\" > \"$2\" && chmod 700 \"$2\"",
                    "sh",
                    script,
                ])
                .arg(&path)
                .status();
            assert!(written.expect("a shell").success());
            Host::start(origin(&path), false, limit).err()
        };
        assert!(matches!(
            start("#!/bin/sh\nexit 3\n", Duration::from_secs(60)),
            Some(Failure::Start(why)) if why.contains("before greeting")
        ));
        assert!(matches!(
            start("#!/bin/sh\nexec sleep 5\n", Duration::from_millis(200)),
            Some(Failure::TimedOut)
        ));
        std::fs::remove_dir_all(dir).expect("the folder");
    }
}
