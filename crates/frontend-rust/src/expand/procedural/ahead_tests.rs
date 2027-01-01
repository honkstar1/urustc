use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use super::host::{Failure, MacroHost, Outcome, Server};
use super::interface::{Entry, EntryKind, Interface};
use super::wire::{Delimiter, Message, Question, Reader, Spaced, Tree, Writer};
use super::{Options, Selected};
use crate::configuration::Config;
use crate::expand::tests::Memory;
use crate::expand::{ExpandProvider, expand_crate_with_threads, text};
use crate::names::{Provided, RootSource, SourceProvider};

use urc_common::compat::threads::Threads;

/// A host without a process. Its entries make `impl NAME { fn MADE() }`.
struct Host {
    started: Arc<AtomicUsize>,
    /// How often its entry `Counts` ran: the one thing it remembers.
    count: u32,
}

const ENTRIES: [&str; 3] = ["Plain", "Describes", "Counts"];

fn host(started: &Arc<AtomicUsize>) -> Box<dyn MacroHost> {
    started.fetch_add(1, Ordering::Relaxed);
    Box::new(Host {
        started: Arc::clone(started),
        count: 0,
    })
}

fn spaced(tree: Tree) -> Spaced {
    Spaced {
        tree,
        marks: 0,
        capture: None,
    }
}

fn ident(name: &str, span: u32) -> Spaced {
    spaced(Tree::Ident {
        sym: name.into(),
        raw: false,
        span,
    })
}

fn group(delimiter: Delimiter, span: u32, stream: Vec<Spaced>) -> Spaced {
    spaced(Tree::Group {
        delimiter,
        open: span,
        close: span,
        entire: span,
        stream: Rc::new(stream),
    })
}

/// The frame as its receiver has it.
fn sent(frame: Writer) -> Reader {
    let mut bytes = Vec::new();
    frame.send(&mut bytes).expect("a frame");
    Reader::receive(&mut &*bytes).expect("a frame").1
}

impl MacroHost for Host {
    fn run(
        &mut self,
        request: Writer,
        _: Duration,
        server: &mut dyn Server,
    ) -> Result<Outcome, Failure> {
        let mut request = sent(request);
        let entry = request.word().expect("an entry");
        request.byte().expect("its kind");
        let [definition, call, mixed] = [(); 3].map(|()| request.word().expect("a span"));
        let item = request.stream().expect("an item");
        let names = item.iter().filter_map(|spaced| match &spaced.tree {
            Tree::Ident { sym, .. } => Some(sym.clone()),
            _ => None,
        });
        let name = names.skip_while(|name| &**name != "struct").nth(1);
        let mut made = String::from(["plain", "describes", "counts"][entry as usize]);
        if entry == 1 {
            let mut question = Writer::new(Message::Ask);
            question.word(definition);
            let mut answer = Writer::new(Message::Answer);
            (server.answer(Question::Describe, &mut sent(question), &mut answer)).expect("it");
            // Only the expansion's number is in the name.
            let text = sent(answer).text().expect("a text");
            made += text
                .split(' ')
                .next()
                .and_then(|n| n.strip_prefix('#'))
                .expect("it");
        }
        if entry == 2 {
            made += &self.count.to_string();
            self.count += 1;
        }
        let punct = |ch, span| {
            spaced(Tree::Punct {
                ch,
                joint: false,
                span,
            })
        };
        let body = vec![
            ident("let", mixed),
            ident("own", definition),
            punct(b'=', call),
            group(Delimiter::Parenthesis, mixed, Vec::new()),
            punct(b';', definition),
            ident("own", definition),
        ];
        let inner = vec![
            ident("fn", call),
            ident(&made, call),
            group(Delimiter::Parenthesis, mixed, Vec::new()),
            group(Delimiter::Brace, definition, body),
        ];
        Ok(Outcome::Output(Rc::new(vec![
            ident("impl", call),
            ident(&name.expect("a name"), call),
            group(Delimiter::Brace, mixed, inner),
        ])))
    }

    fn another(&self, _: Duration) -> Result<Box<dyn MacroHost>, Failure> {
        Ok(host(&self.started))
    }

    fn left(&mut self, _: Duration) -> Option<Vec<u8>> {
        Some(self.count.to_le_bytes().to_vec())
    }

    fn quit(self: Box<Self>) {}
}

struct Provider(Memory, Arc<AtomicUsize>);

impl SourceProvider for Provider {
    fn exists(&mut self, requested: &Path) -> bool {
        self.0.exists(requested)
    }
    fn load(&mut self, requested: &Path) -> Result<Provided, String> {
        self.0.load(requested)
    }
}

impl ExpandProvider for Provider {
    fn env(&mut self, name: &str) -> Option<Result<String, ()>> {
        self.0.env(name)
    }
    fn read_raw(&mut self, path: &Path) -> Result<Vec<u8>, String> {
        self.0.read_raw(path)
    }
    fn start(&mut self, _: &Path, _: &str, _: Duration) -> Result<Box<dyn MacroHost>, Failure> {
        Ok(host(&self.1))
    }
}

/// The view and the text of a crate whose types have the lists of `derives`
/// in turn, and how many hosts ran for it.
fn expanded(derives: &[&str], types: usize, threads: Threads) -> (String, String, usize) {
    let entry = |name: &str| Entry {
        kind: EntryKind::Derive,
        name: name.into(),
        function: name.to_lowercase(),
        helpers: Vec::new(),
        location: "macros.rs:1:1".into(),
        deprecated: None,
    };
    let interface = Interface {
        crate_name: "macros".into(),
        edition: crate::edition::Edition::E2021,
        identity: "macros-1".into(),
        entries: ENTRIES.map(entry).into(),
    };
    let name = format!("urustc-ahead-{}-{}", std::process::id(), derives.join("-"));
    let place = std::env::temp_dir().join(format!("{name}-{}", threads.most()));
    std::fs::write(&place, interface.text()).expect("an interface");
    let mut source = String::from("use macros::*;\n");
    for (i, derive) in derives.iter().cycle().take(types).enumerate() {
        source += &format!("#[derive({derive})] struct S{i};\n");
    }
    let started = Arc::new(AtomicUsize::new(0));
    let mut provider = Provider(Memory::new(&[("lib.rs", &source)]), Arc::clone(&started));
    let selected = Selected {
        guest: None,
        name: "macros".into(),
    };
    let mut config = Config::course(&[]);
    config.lists_definitions = true;
    config.procedural = Some(Arc::new(Options {
        externs: vec![(selected.clone(), place.clone())],
        hosts: vec![(selected, PathBuf::from("host"))],
        ..Options::default()
    }));
    let root = RootSource {
        text: source,
        path: "lib.rs".into(),
        identity: Some("lib.rs".into()),
    };
    let made = expand_crate_with_threads(
        root,
        "lib.rs".into(),
        &mut provider,
        &config,
        None,
        Default::default(),
        &[],
        threads,
    );
    std::fs::remove_file(&place).expect("the interface");
    let made = made.expect("an expansion");
    let mut view = Vec::new();
    text::write_view(&made, &mut view).expect("a view");
    let view = String::from_utf8(view).expect("a text");
    let text = made.krate.files[0].text.to_string();
    (view, text, started.load(Ordering::Relaxed))
}

#[test]
fn derives_make_ahead_of_their_turn_what_they_make_in_it() {
    for derives in [
        &["Plain"][..],
        &["Describes"],
        &["Plain", "Describes, Plain"],
    ] {
        let (view, text, hosts) = expanded(derives, 100, Threads::ONE);
        assert_eq!(hosts, 1);
        let (ahead_view, ahead_text, hosts) = expanded(derives, 100, Threads::exactly(4));
        // The threads take the derives as they come, so one may run them all.
        assert!(hosts > 1, "one host for {derives:?}");
        assert!(view == ahead_view && text == ahead_text, "{derives:?}");
    }
}

#[test]
fn a_crate_that_counts_its_derives_runs_them_in_turn() {
    for derives in [&["Counts"][..], &["Plain", "Plain", "Plain, Counts"]] {
        let (view, text, _) = expanded(derives, 100, Threads::ONE);
        let last = 100 / derives.len() - 1;
        assert!(view.contains(&format!("counts{last}")), "{view}");
        let (ahead_view, ahead_text, _) = expanded(derives, 100, Threads::exactly(4));
        assert!(view == ahead_view && text == ahead_text, "{derives:?}");
    }
}

#[test]
fn a_few_derives_are_not_worth_another_host() {
    assert_eq!(expanded(&["Plain"], 16, Threads::exactly(4)).2, 1);
}
