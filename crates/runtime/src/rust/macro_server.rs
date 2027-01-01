//! The server half of the `proc_macro` bridge.
//!
//! A macro crate becomes a host by linking this crate, which serves its
//! entries to the compilations that start it. The streams a macro works on
//! live here. Only what a compilation alone knows (its spans, lexer and
//! printer) crosses the connection, as the module `wire` describes. The
//! module `reads` notes what macros read. The driver appends both to this
//! file.

#![feature(
    proc_macro_internals,
    proc_macro_diagnostic,
    panic_can_unwind,
    thread_local
)]
#![allow(internal_features, dead_code)]

extern crate proc_macro;

use std::collections::HashMap;
use std::io::{self, BufReader, Read, Seek, SeekFrom, Write};
use std::ops::{Bound, Range};
use std::panic;
use std::process::ExitCode;
use std::rc::Rc;
use std::sync::{Mutex, PoisonError};

use proc_macro::bridge::client::Client;
use proc_macro::bridge::server::{SAME_THREAD, Server};
use proc_macro::bridge::{self, DelimSpan, Diagnostic, ExpnGlobals, TokenTree};
use proc_macro::{Delimiter, Level};

use connection::Stream;
use wire::{LitKind, Message, Question, Reader, Remark, Spaced, Tree, Writer, marks};

#[cfg(unix)]
mod connection {
    pub use std::os::unix::net::UnixStream as Stream;

    /// Connects to the compilation, whose socket is the file `place`.
    pub fn open(place: std::ffi::OsString) -> std::io::Result<Stream> {
        Stream::connect(place)
    }
}

/// Windows' sockets with file names are not everywhere.
#[cfg(windows)]
mod connection {
    use std::io::{Error, ErrorKind, Write};
    pub use std::net::TcpStream as Stream;

    /// Connects to the compilation, whose `place` is an address of this
    /// computer and, as any process may connect to that, a word that only
    /// the one it started knows.
    pub fn open(place: std::ffi::OsString) -> std::io::Result<Stream> {
        let (address, word) = (place.to_str())
            .and_then(|place| place.split_once('/'))
            .ok_or(Error::from(ErrorKind::InvalidInput))?;
        let mut stream = Stream::connect(address)?;
        stream.set_nodelay(true)?;
        stream.write_all(word.as_bytes())?;
        Ok(stream)
    }
}

/// The connection's writing end. A panic hook reports on it from any thread.
static OUTPUT: Mutex<Option<Stream>> = Mutex::new(None);

/// Whether a panic ends the process.
const ABORTS: bool = cfg!(panic = "abort");

/// Serves the macros in `entries` to the compilation that the first argument
/// says how to reach. It hears what they read if one more is `reads`, and they
/// run ahead of their turn if one is `ahead`.
/// `identity` is that of the build, which the compilation compares with the
/// interface it read.
pub fn serve(entries: &[Client], identity: &str) -> ExitCode {
    let Some(place) = std::env::args_os().nth(1) else {
        eprintln!("a procedural macro host is started by the compiler");
        return ExitCode::FAILURE;
    };
    let served = connection::open(place).and_then(|connection| {
        *output() = Some(connection.try_clone()?);
        panic::set_hook(hook());
        let mut hello = Writer::new(Message::Hello);
        hello.word(wire::VERSION);
        hello.text(identity);
        send(hello)?;
        let wants = |what: &str| std::env::args_os().skip(2).any(|wanted| wanted == what);
        if wants("reads") || wants("ahead") {
            reads::watch(wants("ahead"));
        }
        requests(entries, &mut BufReader::new(connection))
    });
    match served {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => lost(error),
    }
}

/// One of the statics that each thread has. The compilation knows how far the
/// others are from it.
#[thread_local]
static MARK: u8 = 0;

/// The start and the end of some of this program's statics in memory.
type Ranges = Vec<(u64, u64)>;

/// The bytes at `shared`, which counts from where this program begins, and at
/// `local`. The compilation compares them with those of another host, so an
/// address in the program counts from there as well. The address of other
/// memory leads to what is not compared, so there is no answer then, nor on a
/// system that does not show a program its memory.
fn statics(shared: Ranges, local: Ranges) -> Option<Vec<u8>> {
    // What is not written yet would be lost with a host that only ran ahead.
    io::stdout().flush().ok()?;
    let own = std::fs::read_link("/proc/self/exe").ok()?;
    let maps = std::fs::read_to_string("/proc/self/maps").ok()?;
    let mut mapped = Vec::new();
    let (mut start, mut end) = (u64::MAX, 0);
    for line in maps.lines() {
        let (from, rest) = line.split_once('-')?;
        let from = u64::from_str_radix(from, 16).ok()?;
        let to = u64::from_str_radix(rest.split_once(' ')?.0, 16).ok()?;
        if line.ends_with(own.to_str()?) {
            (start, end) = (start.min(from), end.max(to));
        }
        mapped.push(from..to);
    }
    let mut memory = std::fs::File::open("/proc/self/mem").ok()?;
    let mut all = Vec::new();
    let shared = shared
        .into_iter()
        .map(|(from, to)| (start + from, start + to));
    for (from, to) in shared.chain(local) {
        let at = all.len();
        all.resize(at + to.checked_sub(from)? as usize, 0);
        memory.seek(SeekFrom::Start(from)).ok()?;
        memory.read_exact(&mut all[at..]).ok()?;
        // An address is at a multiple of its size.
        let first = at + (from.next_multiple_of(8) - from) as usize;
        for word in all
            .get_mut(first..)
            .into_iter()
            .flat_map(|bytes| bytes.chunks_exact_mut(8))
        {
            let value = u64::from_le_bytes(word.try_into().ok()?);
            if (start..end).contains(&value) {
                word.copy_from_slice(&(value - start).to_le_bytes());
            } else if mapped.iter().any(|known| known.contains(&value)) {
                return None;
            }
        }
    }
    Some(all)
}

/// Answers a compilation that asks for the statics at the ranges in `request`.
fn state(mut request: Reader) -> io::Result<()> {
    let first = (&raw const MARK as u64).wrapping_sub(request.size()? as u64);
    let mut ranges = [Vec::new(), Vec::new()];
    for (ranges, first) in ranges.iter_mut().zip([0, first]) {
        for _ in 0..request.size()? {
            let (from, to) = (request.size()? as u64, request.size()? as u64);
            ranges.push((first.wrapping_add(from), first.wrapping_add(to)));
        }
    }
    request.end()?;
    let [shared, local] = ranges;
    let bytes = statics(shared, local);
    let mut reply = Writer::new(Message::State);
    reply.flag(bytes.is_some());
    reply.bytes(&bytes.unwrap_or_default());
    send(reply)
}

/// Runs one entry after another until there are no more to run.
fn requests(entries: &[Client], input: &mut BufReader<Stream>) -> io::Result<()> {
    loop {
        let (message, mut request) = Reader::receive(input)?;
        match message {
            Message::Quit => return Ok(()),
            Message::State => {
                state(request)?;
                continue;
            }
            Message::Run => {}
            _ => return Err(wire::invalid("a compilation can only run an entry")),
        }
        let entry = entries.get(request.word()? as usize);
        let entry = entry.ok_or_else(|| wire::invalid("unknown entry"))?;
        // The byte of an attribute, the one kind of two inputs.
        let attribute = request.byte()? == 1;
        let server = Compilation {
            sites: ExpnGlobals {
                def_site: request.word()?,
                call_site: request.word()?,
                mixed_site: request.word()?,
            },
            input,
            resolved_at: HashMap::new(),
            joined: HashMap::new(),
            starts: HashMap::new(),
            ends: HashMap::new(),
            sources: HashMap::new(),
            parents: HashMap::new(),
        };
        let item = Tokens(request.stream()?);
        // The client's own hook hides a panic it can catch. The one that
        // ends the process has to reach the hook of this file.
        let output = if attribute {
            let arguments = Tokens(request.stream()?);
            request.end()?;
            entry.run2(&SAME_THREAD, server, arguments, item, ABORTS)
        } else {
            request.end()?;
            entry.run1(&SAME_THREAD, server, item, ABORTS)
        };
        if let Some(message) = reads::message() {
            send(message)?;
        }
        send(match output {
            Ok(tokens) => {
                let mut reply = Writer::new(Message::Output);
                reply.stream(&tokens.0);
                reply
            }
            Err(panic) => panicked(panic.as_str(), true),
        })?;
    }
}

fn panicked(message: Option<&str>, goes_on: bool) -> Writer {
    let mut report = Writer::new(Message::Panicked);
    report.optional_text(message);
    report.flag(goes_on);
    report
}

/// The hook of the host. A panic that ends the process never returns to
/// [`requests`], so it is reported before the process aborts.
fn hook() -> Box<dyn Fn(&panic::PanicHookInfo<'_>) + Send + Sync> {
    let print = panic::take_hook();
    Box::new(move |info| {
        if ABORTS || !info.can_unwind() {
            // The compilation sees the exit if this does not reach it.
            _ = send(panicked(info.payload_as_str(), false));
        } else {
            print(info);
        }
    })
}

fn output() -> std::sync::MutexGuard<'static, Option<Stream>> {
    OUTPUT.lock().unwrap_or_else(PoisonError::into_inner)
}

fn send(message: Writer) -> io::Result<()> {
    match &mut *output() {
        Some(connection) => message.send(connection),
        None => Err(io::ErrorKind::NotConnected.into()),
    }
}

/// Ends the host. Nothing is left to serve without the compilation.
fn lost(error: io::Error) -> ! {
    if error.kind() != io::ErrorKind::UnexpectedEof {
        eprintln!("the procedural macro host lost its compilation: {error}");
    }
    std::process::exit(1)
}

/// A macro's stream: its clones and the groups taken out of it share their
/// trees until one of them changes.
#[derive(Clone, Default)]
struct Tokens(wire::Stream);

impl Tokens {
    /// Appends `tree` as a macro states it. It has none of the marks that a
    /// tree of the compilation has.
    fn push(&mut self, tree: TokenTree<Tokens, u32, Rc<str>>) {
        let trees = Rc::make_mut(&mut self.0);
        let mut push = |tree, marks| {
            trees.push(Spaced {
                tree,
                marks,
                capture: None,
            });
        };
        let tree = match tree {
            TokenTree::Group(group) => Tree::Group {
                delimiter: match group.delimiter {
                    Delimiter::Parenthesis => wire::Delimiter::Parenthesis,
                    Delimiter::Brace => wire::Delimiter::Brace,
                    Delimiter::Bracket => wire::Delimiter::Bracket,
                    Delimiter::None => wire::Delimiter::None,
                },
                open: group.span.open,
                close: group.span.close,
                entire: group.span.entire,
                stream: group.stream.unwrap_or_default().0,
            },
            TokenTree::Punct(punct) => Tree::Punct {
                ch: punct.ch,
                joint: punct.joint,
                span: punct.span,
            },
            TokenTree::Ident(ident) => Tree::Ident {
                sym: ident.sym,
                raw: matches!(ident.kind, bridge::IdentKind::Raw),
                span: ident.span,
            },
            TokenTree::Literal(literal) => {
                let mut literal = to_wire(literal);
                // A negative number is two tokens.
                let number = matches!(literal.kind, LitKind::Integer | LitKind::Float);
                let digits = literal.symbol.strip_prefix('-').filter(|_| number);
                if let Some(digits) = digits.map(Rc::from) {
                    let minus = Tree::Punct {
                        ch: b'-',
                        joint: false,
                        span: literal.span,
                    };
                    push(minus, marks::JOINT);
                    literal.symbol = digits;
                }
                Tree::Literal(literal)
            }
        };
        push(tree, 0);
    }
}

/// The tree a macro sees.
fn from_wire(tree: Tree) -> TokenTree<Tokens, u32, Rc<str>> {
    match tree {
        Tree::Group {
            delimiter,
            open,
            close,
            entire,
            stream,
        } => TokenTree::Group(bridge::Group {
            delimiter: match delimiter {
                wire::Delimiter::Parenthesis => Delimiter::Parenthesis,
                wire::Delimiter::Brace => Delimiter::Brace,
                wire::Delimiter::Bracket => Delimiter::Bracket,
                wire::Delimiter::None => Delimiter::None,
            },
            stream: Some(Tokens(stream)),
            span: DelimSpan {
                open,
                close,
                entire,
            },
        }),
        Tree::Punct { ch, joint, span } => TokenTree::Punct(bridge::Punct { ch, joint, span }),
        Tree::Ident { sym, raw, span } => TokenTree::Ident(bridge::Ident {
            sym,
            kind: match raw {
                true => bridge::IdentKind::Raw,
                false => bridge::IdentKind::Normal,
            },
            span,
        }),
        Tree::Literal(literal) => TokenTree::Literal(literal_from_wire(literal)),
    }
}

fn literal_from_wire(literal: wire::Literal) -> bridge::Literal<u32, Rc<str>> {
    bridge::Literal {
        kind: match literal.kind {
            LitKind::Byte => bridge::LitKind::Byte,
            LitKind::Char => bridge::LitKind::Char,
            LitKind::Integer => bridge::LitKind::Integer,
            LitKind::Float => bridge::LitKind::Float,
            LitKind::Str => bridge::LitKind::Str,
            LitKind::ByteStr => bridge::LitKind::ByteStr,
            LitKind::CStr => bridge::LitKind::CStr,
            LitKind::StrRaw(hashes) => bridge::LitKind::StrRaw(hashes),
            LitKind::ByteStrRaw(hashes) => bridge::LitKind::ByteStrRaw(hashes),
            LitKind::CStrRaw(hashes) => bridge::LitKind::CStrRaw(hashes),
            LitKind::Err => bridge::LitKind::ErrWithGuar,
        },
        symbol: literal.symbol,
        suffix: literal.suffix,
        span: literal.span,
    }
}

fn to_wire(literal: bridge::Literal<u32, Rc<str>>) -> wire::Literal {
    wire::Literal {
        kind: match literal.kind {
            bridge::LitKind::Byte => LitKind::Byte,
            bridge::LitKind::Char => LitKind::Char,
            bridge::LitKind::Integer => LitKind::Integer,
            bridge::LitKind::Float => LitKind::Float,
            bridge::LitKind::Str => LitKind::Str,
            bridge::LitKind::ByteStr => LitKind::ByteStr,
            bridge::LitKind::CStr => LitKind::CStr,
            bridge::LitKind::StrRaw(hashes) => LitKind::StrRaw(hashes),
            bridge::LitKind::ByteStrRaw(hashes) => LitKind::ByteStrRaw(hashes),
            bridge::LitKind::CStrRaw(hashes) => LitKind::CStrRaw(hashes),
            bridge::LitKind::ErrWithGuar => LitKind::Err,
        },
        symbol: literal.symbol,
        suffix: literal.suffix,
        span: literal.span,
    }
}

/// The compilation as one run of an entry sees it.
struct Compilation<'a> {
    input: &'a mut BufReader<Stream>,
    sites: ExpnGlobals<u32>,
    resolved_at: HashMap<(u32, u32), u32>,
    joined: HashMap<(u32, u32), Option<u32>>,
    starts: HashMap<u32, u32>,
    ends: HashMap<u32, u32>,
    sources: HashMap<u32, u32>,
    parents: HashMap<u32, Option<u32>>,
}

impl Compilation<'_> {
    /// Asks `question`: `state` writes its operands and `read` takes the
    /// answer.
    fn ask<T>(
        &mut self,
        question: Question,
        state: impl FnOnce(&mut Writer),
        read: impl FnOnce(&mut Reader) -> io::Result<T>,
    ) -> T {
        let mut request = Writer::new(Message::Ask);
        request.byte(question as u8);
        state(&mut request);
        let answer = send(request).and_then(|()| {
            let (message, mut answer) = Reader::receive(self.input)?;
            if !matches!(message, Message::Answer) {
                return Err(wire::invalid("a question has another answer"));
            }
            let value = read(&mut answer)?;
            answer.end()?;
            Ok(value)
        });
        answer.unwrap_or_else(|error| lost(error))
    }

    /// Asks `question` about one span.
    fn of<T>(
        &mut self,
        question: Question,
        span: u32,
        read: impl FnOnce(&mut Reader) -> io::Result<T>,
    ) -> T {
        self.ask(question, |request| request.word(span), read)
    }

    fn remark(&mut self, remark: Remark, state: impl FnOnce(&mut Writer)) {
        let mut message = Writer::new(Message::Remark);
        message.byte(remark as u8);
        state(&mut message);
        send(message).unwrap_or_else(|error| lost(error));
    }
}

fn diagnostic(message: &mut Writer, diagnostic: &Diagnostic<u32>) {
    message.byte(match diagnostic.level {
        Level::Error => 0,
        Level::Warning => 1,
        Level::Note => 2,
        _ => 3,
    });
    message.text(&diagnostic.message);
    message.size(diagnostic.spans.len());
    for &span in &diagnostic.spans {
        message.word(span);
    }
    message.size(diagnostic.children.len());
    for child in &diagnostic.children {
        self::diagnostic(message, child);
    }
}

fn bound(request: &mut Writer, bound: Bound<usize>) {
    match bound {
        Bound::Included(at) => {
            request.byte(0);
            request.size(at);
        }
        Bound::Excluded(at) => {
            request.byte(1);
            request.size(at);
        }
        Bound::Unbounded => request.byte(2),
    }
}

impl Server for Compilation<'_> {
    type TokenStream = Tokens;
    type Span = u32;
    type Symbol = Rc<str>;

    fn globals(&mut self) -> ExpnGlobals<u32> {
        self.sites.clone()
    }

    fn intern_symbol(text: &str) -> Rc<str> {
        text.into()
    }

    fn with_symbol_string(symbol: &Rc<str>, f: impl FnOnce(&str)) {
        f(symbol);
    }

    fn track_env_var(&mut self, var: &str, value: Option<&str>) {
        self.remark(Remark::Variable, |message| {
            message.text(var);
            message.optional_text(value);
        });
    }

    fn track_path(&mut self, path: &str) {
        self.remark(Remark::File, |message| message.text(path));
    }

    fn literal_from_str(&mut self, text: &str) -> Result<bridge::Literal<u32, Rc<str>>, String> {
        self.ask(
            Question::LexLiteral,
            |request| request.text(text),
            |answer| {
                if answer.flag()? {
                    return answer.text().map(Err);
                }
                match Rc::unwrap_or_clone(answer.stream()?).pop() {
                    Some(Spaced {
                        tree: Tree::Literal(literal),
                        ..
                    }) => Ok(Ok(literal_from_wire(literal))),
                    _ => Err(wire::invalid("the answer is not a literal")),
                }
            },
        )
    }

    fn emit_diagnostic(&mut self, diagnostic: Diagnostic<u32>) {
        self.remark(Remark::Diagnostic, |message| {
            self::diagnostic(message, &diagnostic);
        });
    }

    fn ts_drop(&mut self, stream: Tokens) {
        drop(stream);
    }

    fn ts_clone(&mut self, stream: &Tokens) -> Tokens {
        stream.clone()
    }

    fn ts_is_empty(&mut self, stream: &Tokens) -> bool {
        stream.0.is_empty()
    }

    /// Nothing is expanded before the macro returns.
    fn ts_expand_expr(&mut self, _: &Tokens) -> Result<Tokens, ()> {
        Err(())
    }

    fn ts_from_str(&mut self, text: &str) -> Result<Tokens, String> {
        self.ask(
            Question::Lex,
            |request| request.text(text),
            |answer| {
                Ok(match answer.flag()? {
                    true => Err(answer.text()?),
                    false => Ok(Tokens(answer.stream()?)),
                })
            },
        )
    }

    fn ts_to_string(&mut self, stream: &Tokens) -> String {
        self.ask(
            Question::Print,
            |request| request.stream(&stream.0),
            |answer| answer.text(),
        )
    }

    fn ts_from_token_tree(&mut self, tree: TokenTree<Tokens, u32, Rc<str>>) -> Tokens {
        let mut stream = Tokens::default();
        stream.push(tree);
        stream
    }

    fn ts_concat_trees(
        &mut self,
        base: Option<Tokens>,
        trees: Vec<TokenTree<Tokens, u32, Rc<str>>>,
    ) -> Tokens {
        let mut stream = base.unwrap_or_default();
        for tree in trees {
            stream.push(tree);
        }
        stream
    }

    fn ts_concat_streams(&mut self, base: Option<Tokens>, streams: Vec<Tokens>) -> Tokens {
        let mut parts = base.into_iter().chain(streams);
        // The first stream with a tree is extended where it is.
        let first = parts.find(|stream| !stream.0.is_empty());
        let mut stream = first.unwrap_or_default();
        for part in parts.filter(|part| !part.0.is_empty()) {
            let trees = Rc::make_mut(&mut stream.0);
            match Rc::try_unwrap(part.0) {
                Ok(mut own) => trees.append(&mut own),
                Err(shared) => trees.extend_from_slice(&shared),
            }
        }
        stream
    }

    fn ts_into_trees(&mut self, stream: Tokens) -> Vec<TokenTree<Tokens, u32, Rc<str>>> {
        let trees = Rc::unwrap_or_clone(stream.0);
        trees
            .into_iter()
            .map(|spaced| from_wire(spaced.tree))
            .collect()
    }

    fn span_debug(&mut self, span: u32) -> String {
        self.of(Question::Describe, span, |answer| answer.text())
    }

    fn span_parent(&mut self, span: u32) -> Option<u32> {
        if let Some(&cached) = self.parents.get(&span) {
            return cached;
        }
        let parent = self.of(Question::Parent, span, |answer| answer.optional_word());
        self.parents.insert(span, parent);
        parent
    }

    fn span_source(&mut self, span: u32) -> u32 {
        if let Some(&cached) = self.sources.get(&span) {
            return cached;
        }
        let source = self.of(Question::Origin, span, |answer| answer.word());
        self.sources.insert(span, source);
        source
    }

    fn span_byte_range(&mut self, span: u32) -> Range<usize> {
        self.of(Question::Bytes, span, |answer| {
            Ok(answer.size()?..answer.size()?)
        })
    }

    fn span_start(&mut self, span: u32) -> u32 {
        if let Some(&cached) = self.starts.get(&span) {
            return cached;
        }
        let start = self.of(Question::Before, span, |answer| answer.word());
        self.starts.insert(span, start);
        start
    }

    fn span_end(&mut self, span: u32) -> u32 {
        if let Some(&cached) = self.ends.get(&span) {
            return cached;
        }
        let end = self.of(Question::After, span, |answer| answer.word());
        self.ends.insert(span, end);
        end
    }

    fn span_line(&mut self, span: u32) -> usize {
        self.of(Question::Line, span, |answer| answer.size())
    }

    fn span_column(&mut self, span: u32) -> usize {
        self.of(Question::Column, span, |answer| answer.size())
    }

    fn span_file(&mut self, span: u32) -> String {
        self.of(Question::File, span, |answer| answer.text())
    }

    fn span_local_file(&mut self, span: u32) -> Option<String> {
        self.of(Question::LocalFile, span, |answer| answer.optional_text())
    }

    fn span_join(&mut self, span: u32, other: u32) -> Option<u32> {
        if let Some(&cached) = self.joined.get(&(span, other)) {
            return cached;
        }
        let joined = self.ask(
            Question::Join,
            |request| {
                request.word(span);
                request.word(other);
            },
            |answer| answer.optional_word(),
        );
        self.joined.insert((span, other), joined);
        joined
    }

    fn span_subspan(&mut self, span: u32, start: Bound<usize>, end: Bound<usize>) -> Option<u32> {
        self.ask(
            Question::Part,
            |request| {
                request.word(span);
                bound(request, start);
                bound(request, end);
            },
            |answer| answer.optional_word(),
        )
    }

    fn span_resolved_at(&mut self, span: u32, at: u32) -> u32 {
        if let Some(&cached) = self.resolved_at.get(&(span, at)) {
            return cached;
        }
        let resolved = self.ask(
            Question::Resolve,
            |request| {
                request.word(span);
                request.word(at);
            },
            |answer| answer.word(),
        );
        self.resolved_at.insert((span, at), resolved);
        resolved
    }

    fn span_source_text(&mut self, span: u32) -> Option<String> {
        self.of(Question::Text, span, |answer| answer.optional_text())
    }

    /// `quote!` keeps the spans of its tokens with the macro crate's
    /// metadata, which has no place for them.
    fn span_save_span(&mut self, _: u32) -> usize {
        panic!("a macro cannot save a span for `proc_macro::quote!`")
    }

    fn span_recover_proc_macro_span(&mut self, _: usize) -> u32 {
        panic!("`proc_macro::quote!` saved no span")
    }

    fn symbol_normalize_and_validate_ident(&mut self, text: &str) -> Result<Rc<str>, ()> {
        if text.is_ascii() {
            let mut bytes = text.bytes();
            let valid = bytes
                .next()
                .is_some_and(|b| b.is_ascii_alphabetic() || b == b'_')
                && bytes.all(|b| b.is_ascii_alphanumeric() || b == b'_');
            return if valid { Ok(Rc::from(text)) } else { Err(()) };
        }
        self.ask(
            Question::Identifier,
            |request| request.text(text),
            |answer| {
                Ok(match answer.flag()? {
                    true => Err(()),
                    false => Ok(answer.text()?.into()),
                })
            },
        )
    }
}
