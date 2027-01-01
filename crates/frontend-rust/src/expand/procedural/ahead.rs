//! Derives that run ahead of their turn.
//!
//! The entries of a macro crate run in its host one after another, in the
//! order of expansion. Its statics persist, so an entry may find what an
//! earlier one has left there. In a crate with a thousand derives that is a
//! long wait, and nearly all derives leave nothing. So once a crate's host
//! has run, other hosts of it run the derives that wait, each on a thread.
//!
//! What one makes waits in [`Runtime::made`] for the derive's turn, and only
//! then gets its expansion's number. It counts if each entry that ran ahead
//! found what it would find in its turn, which is the case if
//!
//! - the first host has the same in its statics before and after all the
//!   entries that run in turn meanwhile, and
//! - each other host has the same in its own before and after each entry
//!   ([`super::host::MacroHost::left`]), and has neither printed nor ended
//!   because an entry was about to reach a file or anything else outside.
//!
//! Otherwise all that the crate's entries made ahead is forgotten, and the
//! crate goes on in turn.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};

use std::time::Duration;

use super::host::{MacroHost, Outcome};
use super::interface::EntryKind;
use super::server::{
    CALL, CALL_SITE, Callbacks, DEF_SITE, MIXED_SITE, Made, OPAQUE, Runtime, SpanRec, UNNUMBERED,
};
use super::tokens::{self, TT};
use super::wire::{Message, Writer, handles_within};
use crate::attr::AttrKind;
use crate::edition::Edition;
use crate::expand::attrs::AttrWork;
use crate::expand::derive::unwrapped_entry;
use crate::expand::{MacroKind, Session, State, Work};
use crate::lexer::Span;
use crate::names::{Crate, FxMap};
use crate::syntax::{ItemKind, Kind};
use urc_common::compat::threads::crew;
/// A host starts and runs its first derive twice, which has to pay: so many
/// derives a host runs at least.
const SHARE: usize = 8;
/// The most hosts of a crate that run at the same time.
const MOST_HOSTS: usize = 16;
/// So many items are looked at for each derive that runs in turn.
const LOOKS: usize = 32;

/// A derive: the file and the node of its item, where its list names the
/// macro, and the macro.
pub(super) type Key = (u32, u32, u32, u32);

/// A derive to run.
#[derive(Clone)]
struct Job {
    key: Key,
    request: Writer,
    spans: Vec<SpanRec>,
    captures: Vec<(u32, u32, bool)>,
}

/// What became of an entry that ran ahead.
enum Fate {
    Made(Made),
    /// It has to run in its turn, and has left nothing.
    Again,
    /// It may have left something.
    Leaves,
}

fn lock<T>(shared: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Runtime {
    /// Whether entries of `krate` may run ahead: one has run in turn, none
    /// was seen to leave anything, and no output of another waits.
    fn runs_ahead(&self, krate: u32) -> bool {
        let krate = &self.crates[krate as usize];
        krate.host.is_some() && !krate.in_turn && krate.waiting.is_none()
    }

    /// Forgets what entries of `krate` made ahead. All others run in turn.
    pub(super) fn give_up(&mut self, krate: u32) {
        let proc_crate = &mut self.crates[krate as usize];
        proc_crate.in_turn = true;
        proc_crate.waiting = None;
        self.made.retain(|_, made| made.krate != krate);
    }

    /// The output of derive `key` if it was made ahead of its turn, which has
    /// come: the expansion is number `id`.
    pub(super) fn take_made(&mut self, key: Key, id: u32) -> Option<Vec<TT>> {
        let mut made = self.made.remove(&key)?;
        let waiting = &mut self.crates[made.krate as usize].waiting;
        if let Some((_, count)) = waiting {
            *count -= 1;
            if *count == 0 {
                *waiting = None;
            }
        }
        for span in &mut made.spans {
            if span.context & !OPAQUE == UNNUMBERED {
                span.context = (span.context & OPAQUE) | (id + 1);
            }
        }
        self.spans = made.spans;
        self.captures = made.captures;
        Some(made.output)
    }
}

impl Session<'_> {
    /// Runs the derives that wait, among them the `entries` of derive
    /// attribute `current`, whose turn it is, as far as they may run ahead
    /// and are enough. Nothing of the crate changes, not even the numbers of
    /// its names.
    pub(in crate::expand) fn run_derives_ahead(
        &mut self,
        current: &AttrWork,
        entries: &[(u32, Span)],
    ) {
        if self.threads.most() == 1 {
            return;
        }
        let mut due = false;
        for &(mac, _) in entries {
            if let Some((krate, _)) = self.derive_ahead(mac) {
                let pause = &mut self.procedural.crates[krate as usize].pause;
                due |= *pause == 0;
                *pause = pause.saturating_sub(1);
            }
        }
        if !due {
            return;
        }
        let waiting = self.waiting_derives(current, entries);
        for krate in &mut self.procedural.crates {
            krate.pause = self.queue.len() / LOOKS;
        }
        let mut jobs: Vec<Vec<Job>> = Vec::new();
        jobs.resize_with(self.procedural.crates.len(), Vec::new);
        let spans = std::mem::take(&mut self.procedural.spans);
        let captures = std::mem::take(&mut self.procedural.captures);
        let mut counts = vec![0; jobs.len()];
        for (krate, ..) in waiting.iter().flat_map(|(_, entries)| entries) {
            counts[*krate as usize] += 1;
        }
        for (w, entries) in waiting {
            self.derive_jobs(&w, &entries, &counts, &mut jobs);
        }
        self.procedural.spans = spans;
        self.procedural.captures = captures;
        for (krate, jobs) in jobs.into_iter().enumerate() {
            if !jobs.is_empty() {
                self.run_jobs(krate as u32, jobs);
            }
        }
    }

    /// The crate and the number of the entry of derive macro `mac`, if it may
    /// run ahead.
    fn derive_ahead(&mut self, mac: u32) -> Option<(u32, u32)> {
        let MacroKind::Procedural { krate, entry, kind } = self.state().macros[mac as usize].kind
        else {
            return None;
        };
        (kind == EntryKind::Derive && self.procedural.runs_ahead(krate)).then_some((krate, entry))
    }

    /// The derive attributes that wait and, first, `current`, with the crate,
    /// the entry, the macro and the path of each derive that may run ahead.
    /// A name that is not known yet is left for its turn.
    #[allow(clippy::type_complexity)]
    fn waiting_derives(
        &mut self,
        current: &AttrWork,
        entries: &[(u32, Span)],
    ) -> Vec<(AttrWork, Vec<(u32, u32, u32, Span)>)> {
        let (disputed, want) = (self.disputed, self.want);
        let queued = self.queue.iter().filter_map(|work| match *work {
            Work::Attr(w) => Some(w),
            _ => None,
        });
        let queued: Vec<AttrWork> = queued.collect();
        let mut waiting = vec![(*current, entries.to_vec())];
        for w in queued {
            if !self.is_item_derive(&w) {
                continue;
            }
            let (file, mut found) = (w.ctx.file as usize, Vec::new());
            for (absolute, segments) in self.derive_paths(&w).unwrap_or_default() {
                let k = &self.c.krate;
                let known = |s: &Span| k.names.find(&k.files[file].text[s.range()]).is_some();
                if !segments.iter().all(known) {
                    continue;
                }
                if let Some((mac, access)) = self.derive_macro(&w, absolute, &segments)
                    && self.c.krate.accessible(access, w.ctx.module)
                {
                    let (lo, hi) = (segments[0].lo, segments[segments.len() - 1].hi);
                    found.push((mac, Span { lo, hi }));
                }
            }
            waiting.push((w, found));
        }
        (self.disputed, self.want) = (disputed, want);
        let ahead = waiting.into_iter().map(|(w, entries)| {
            let entries = entries.into_iter().filter_map(|(mac, path)| {
                let (krate, entry) = self.derive_ahead(mac)?;
                Some((krate, entry, mac, path))
            });
            (w, entries.collect::<Vec<_>>())
        });
        ahead.filter(|(_, entries)| !entries.is_empty()).collect()
    }

    /// Whether `w` is a `derive` attribute of a type.
    fn is_item_derive(&self, w: &AttrWork) -> bool {
        let AttrKind::Normal(item) = w.attr.kind else {
            return false;
        };
        let source = &self.c.krate.files[w.ctx.file as usize];
        let target = unwrapped_entry(&source.ast, w.outer);
        let Kind::Item(target) = source.ast.node(target).kind else {
            return false;
        };
        (item.path).is_word(source.ast.attr_forest(), &source.text, "derive")
            && matches!(
                source.ast.item(target).kind,
                ItemKind::Struct { .. } | ItemKind::Enum { .. } | ItemKind::Union { .. }
            )
    }

    /// Adds the jobs of derive attribute `w` to those of each crate, unless
    /// the crate has too few by `counts`. Their spans are those of
    /// [`Session::begin_expansion`] but for the expansion's number.
    fn derive_jobs(
        &mut self,
        w: &AttrWork,
        entries: &[(u32, u32, u32, Span)],
        counts: &[usize],
        jobs: &mut [Vec<Job>],
    ) {
        let enough = |krate: u32| counts[krate as usize] >= 2 * SHARE;
        if !entries.iter().any(|&(krate, ..)| enough(krate)) {
            return;
        }
        let file = w.ctx.file;
        let site = |path: Span, context| SpanRec {
            file,
            lo: path.lo,
            hi: path.hi,
            context,
            written: None,
        };
        let sites = |path: Span| {
            let mut sites = [site(path, CALL); 3];
            sites[MIXED_SITE as usize].context = UNNUMBERED;
            sites[DEF_SITE as usize].context = UNNUMBERED | OPAQUE;
            sites
        };
        self.procedural.spans.clear();
        self.procedural.captures.clear();
        self.procedural.spans.extend(sites(entries[0].3));
        // Its turn says what is wrong with the item.
        let Ok(item) = self.item_input(w, true) else {
            return;
        };
        let item = self.wire(&item);
        for &(krate, entry, mac, path) in entries {
            if !enough(krate) {
                continue;
            }
            let mut spans = self.procedural.spans.clone();
            spans[..3].copy_from_slice(&sites(path));
            let mut request = Writer::new(Message::Run);
            request.word(entry);
            request.byte(EntryKind::Derive as u8);
            request.word(DEF_SITE);
            request.word(CALL_SITE);
            request.word(MIXED_SITE);
            request.stream(&item);
            jobs[krate as usize].push(Job {
                key: (file, w.outer.index(), path.lo, mac),
                request,
                spans,
                captures: self.procedural.captures.clone(),
            });
        }
    }

    /// Runs `jobs` of `krate` on hosts of their own.
    fn run_jobs(&mut self, krate: u32, jobs: Vec<Job>) {
        let (timeout, threads) = (self.procedural.timeout, self.threads);
        let hosts = threads.most().min(jobs.len() / SHARE).min(MOST_HOSTS);
        let first = self.procedural.crates[krate as usize].host.as_mut();
        let first = first.expect("an entry has run");
        let Some(left) = first.left(timeout) else {
            return self.procedural.give_up(krate);
        };
        let leaves = AtomicBool::new(false);
        let next = AtomicUsize::new(0);
        let made = Mutex::new(Vec::with_capacity(jobs.len()));
        let proc_crate = &self.procedural.crates[krate as usize];
        let first = proc_crate.host.as_ref();
        let runner = Runner {
            k: &self.c.krate,
            state: self.c.pa8.as_deref().expect("expansion state"),
            metavar_spans: &self.metavar_spans,
            krate,
            edition: proc_crate.interface.edition,
            timeout,
        };
        let work = || {
            let mut own: Option<Box<dyn MacroHost>> = None;
            while !leaves.load(Ordering::Relaxed)
                && let Some(job) = jobs.get(next.fetch_add(1, Ordering::Relaxed))
            {
                if own.is_none() {
                    // Without another host the derives run in turn.
                    let Some(Ok(mut host)) = first.map(|first| first.another(timeout)) else {
                        return;
                    };
                    // The first entry of a process may prepare something for
                    // all others, as the crate's first has done in turn.
                    let fate = runner.run(&mut *host, job.clone(), None);
                    if matches!(fate, Fate::Leaves) {
                        return leaves.store(true, Ordering::Relaxed);
                    }
                    own = Some(host);
                }
                let host = own.as_mut().expect("a host");
                match runner.run(&mut **host, job.clone(), Some(&left)) {
                    Fate::Made(output) => lock(&made).push((job.key, output)),
                    Fate::Again => {}
                    Fate::Leaves => leaves.store(true, Ordering::Relaxed),
                }
            }
        };
        crew(threads, hosts - 1, &work, |crew| {
            crew.grow();
            work();
        });
        if leaves.into_inner() {
            return self.procedural.give_up(krate);
        }
        let made = made.into_inner().unwrap_or_else(PoisonError::into_inner);
        if !made.is_empty() {
            self.procedural.crates[krate as usize].waiting = Some((left, made.len()));
            self.procedural.made.extend(made);
        }
    }
}

/// What the threads that run a crate's derives share.
struct Runner<'a> {
    k: &'a Crate,
    state: &'a State,
    metavar_spans: &'a FxMap<[u32; 4], [u32; 4]>,
    krate: u32,
    edition: Edition,
    timeout: Duration,
}

impl Runner<'_> {
    /// Runs `job` on `host`, which then has to have `left` in its statics if
    /// that is known.
    fn run(&self, host: &mut dyn MacroHost, mut job: Job, left: Option<&Vec<u8>>) -> Fate {
        let mut errors = Vec::new();
        let mut server = Callbacks {
            k: self.k,
            state: self.state,
            macro_edition: self.edition,
            spans: &mut job.spans,
            metavar_spans: self.metavar_spans,
            errors: &mut errors,
            ahead: Some(false),
        };
        let Ok(outcome) = host.run(job.request, self.timeout, &mut server) else {
            return Fate::Leaves;
        };
        let again = server.ahead == Some(true) || !errors.is_empty();
        let now = host.left(self.timeout);
        if now.is_none() || left.is_some_and(|left| now.as_ref() != Some(left)) {
            return Fate::Leaves;
        }
        match outcome {
            Outcome::Output(stream)
                if !again && handles_within(&stream, job.spans.len(), job.captures.len()) =>
            {
                Fate::Made(Made {
                    krate: self.krate,
                    output: tokens::from_wire(&stream),
                    spans: job.spans,
                    captures: job.captures,
                })
            }
            _ => Fate::Again,
        }
    }
}
