//! What an edit of a library changes in its metadata.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use super::{Generator, Host, Object, Request, Source, Until, View, Wants, compile};
use crate::diagnostics::{self, Place, Sink};
use crate::expand::ExpandProvider;
use crate::expand::procedural::host::{Failure, MacroHost};
use crate::metadata::Graph;
use crate::metadata::profiles::{HOSTED_CORE_PROFILE, SourceRole};
use crate::names::{Provided, RootSource, SourceProvider};

/// A library of one file, and its metadata.
#[derive(Default)]
struct Library(Vec<u8>);

impl SourceProvider for Library {
    fn exists(&mut self, _: &Path) -> bool {
        false
    }

    fn load(&mut self, _: &Path) -> Result<Provided, String> {
        Err("missing".into())
    }
}

impl ExpandProvider for Library {
    fn env(&mut self, _: &str) -> Option<Result<String, ()>> {
        None
    }

    fn read_raw(&mut self, _: &Path) -> Result<Vec<u8>, String> {
        Err("missing".into())
    }

    fn start(&mut self, _: &Path, _: &str, _: Duration) -> Result<Box<dyn MacroHost>, Failure> {
        Err(Failure::Identity)
    }
}

impl Host for Library {
    fn write(&mut self, _: &Path, _: &[u8]) -> Result<(), String> {
        Ok(())
    }

    fn publish(&mut self, metadata: Vec<u8>) -> Result<(), String> {
        self.0 = metadata;
        Ok(())
    }

    fn generator(&self) -> Generator {
        Box::new(|_| Ok(Object::default()))
    }
}

/// The errors of a compilation.
struct Errors(Rc<RefCell<String>>);

impl Sink for Errors {
    fn error(&mut self, _: Option<Place>, message: &str) {
        self.0.borrow_mut().push_str(message);
    }

    fn warning(&mut self, _: &'static str, _: Option<Place>, _: &str) {}

    fn note(&mut self, _: &str) {}

    fn learn(&mut self, _: &mut dyn ExactSizeIterator<Item = &str>) {}

    fn locate(&mut self, _: Place, _: Option<Place>) {}

    fn close(&mut self) -> u8 {
        diagnostics::EXIT_ERROR
    }
}

/// The start of a core.
const CORE: &str = r#"#![feature(no_core, lang_items, auto_traits, unboxed_closures)]
#![no_core]
#[lang = "pointee_sized"] pub trait PointeeSized {}
#[lang = "meta_sized"] pub trait MetaSized: PointeeSized {}
#[lang = "sized"] pub trait Sized: MetaSized {}
#[lang = "legacy_receiver"] pub trait LegacyReceiver: PointeeSized {}
impl<T: PointeeSized> LegacyReceiver for &T {}
impl<T: PointeeSized> LegacyReceiver for &mut T {}
#[lang = "sync"] pub unsafe auto trait Sync {}
#[lang = "clone"] pub trait Clone: Sized { #[lang = "clone_fn"] fn clone(&self) -> Self; }
#[lang = "copy"] pub trait Copy: Clone {}
impl Clone for u32 { fn clone(&self) -> u32 { *self } }
impl Copy for u32 {}
#[lang = "tuple_trait"] pub trait Tuple {}
#[lang = "fn_once"] pub trait FnOnce<A: Tuple> {
    #[lang = "fn_once_output"] type Output;
    extern "rust-call" fn call_once(self, args: A) -> Self::Output;
}
#[lang = "fn_mut"] pub trait FnMut<A: Tuple>: FnOnce<A> {
    extern "rust-call" fn call_mut(&mut self, args: A) -> Self::Output;
}
#[lang = "fn"] pub trait Fn<A: Tuple>: FnMut<A> {
    extern "rust-call" fn call(&self, args: A) -> Self::Output;
}
"#;

/// The metadata of library `name` of source `text`, and its program's text.
fn library(
    source: (&str, String),
    role: SourceRole,
    graph: Graph,
    level: u32,
) -> (Vec<u8>, String) {
    try_library(source, role, graph, level).expect("a library")
}

/// [`library`], or what is wrong with it.
fn try_library(
    source: (&str, String),
    role: SourceRole,
    graph: Graph,
    level: u32,
) -> Result<(Vec<u8>, String), String> {
    mapped_library(source, role, graph, level).map(|(metadata, text, _)| (metadata, text))
}

/// [`try_library`] and the map of its symbols.
fn mapped_library(
    (name, text): (&str, String),
    source: SourceRole,
    graph: Graph,
    level: u32,
) -> Result<(Vec<u8>, String, String), String> {
    mapped_library_with((name, text), source, graph, level, None)
}

fn mapped_library_with(
    (name, text): (&str, String),
    source: SourceRole,
    graph: Graph,
    level: u32,
    features: Option<crate::isa::features::Features>,
) -> Result<(Vec<u8>, String, String), String> {
    // (A core is an installed library.)
    let client = matches!(source, SourceRole::Client { .. });
    let path = PathBuf::from("lib.rs");
    let root = Source {
        root: RootSource {
            text,
            identity: Some(path.clone()),
            path,
        },
        file_name: "lib.rs".into(),
        graph,
    };
    let request = Request {
        debug: None,
        view: View::LowIr,
        platform: Default::default(),
        features: features.map(|f| (f, false)),
        cfg: Vec::new(),
        edition: crate::edition::Edition::E2024,
        crate_name: Some(name.into()),
        library: Some("1".into()),
        object: None,
        source,
        guests: Vec::new(),
        procedural: Default::default(),
        cap_lints: true,
        unwind: false,
        wrapping: true,
        level,
        until: Until::Lowered,
        wants: Wants {
            metadata: true,
            text: true,
            symbols: true,
            ..Wants::default()
        },
        threads: Default::default(),
        session: client.then(Default::default),
    };
    let (mut library, mut text) = (Library::default(), Vec::new());
    let errors = Rc::<RefCell<String>>::default();
    let before = diagnostics::install(Some(Box::new(Errors(errors.clone()))));
    let compiled = compile(root, &request, &mut library, &mut text);
    diagnostics::install(before);
    let compiled = compiled.map_err(|_| errors.take())?;
    assert!(!library.0.is_empty());
    let map = compiled.symbols.expect("a map");
    Ok((library.0, String::from_utf8(text).expect("text"), map))
}

/// The metadata of the toolchain's core whose source goes on as `rest`.
fn hosted(rest: &str, level: u32) -> Vec<u8> {
    let role = SourceRole::Core {
        profile: Some(HOSTED_CORE_PROFILE.into()),
    };
    library(
        ("core", format!("{CORE}{rest}")),
        role,
        Graph::default(),
        level,
    )
    .0
}

/// The metadata of library `top` of source `text`, a client of the core of
/// metadata `core`, and its program's text.
fn client(text: &str, core: &[u8], level: u32) -> (Vec<u8>, String) {
    library(
        ("top", text.into()),
        of_core(),
        Graph::of(&[("core", core)]),
        level,
    )
}

fn of_core() -> SourceRole {
    SourceRole::Client {
        name: "core".into(),
        disambiguator: "1".into(),
        library: true,
    }
}

/// The metadata of a library that has functions with the bodies `private`,
/// which no client sees, and `published`, which each may expand.
fn metadata(private: &str, published: &str, level: u32) -> Vec<u8> {
    let rest = format!(
        "pub trait Named {{ fn number(&self) -> u32; }}\n\
         #[inline(never)] pub fn run<F: FnOnce(u32) -> u32>(f: F) -> u32 {{ f(1) }}\n\
         #[inline(never)] pub fn opaque(n: u32) -> u32 {{ {private} }}\n\
         #[inline] pub fn of(a: impl Named, b: impl Named) -> u32 {{ a.number(); b.number() }}\n\
         #[inline] pub fn held(n: u32) -> u32 {{ run(|m| {{ opaque(m); n }}) }}\n\
         #[inline] pub fn generic<T: Copy + Named>(v: T, n: u32) -> u32 {{ let w = v; {published} }}\n"
    );
    hosted(&rest, level)
}

/// An edit of a body that is not published leaves the metadata alone,
/// although it renumbers every syntax node, local and closure after it.
#[test]
fn metadata_does_not_change_with_a_body_that_no_client_sees() {
    let long = "let mut a = n; ".to_owned() + &"a = opaque(a); ".repeat(40);
    for level in [0, 3] {
        let before = metadata(&format!("{long} a"), "n", level);
        for edited in [
            format!("let c = opaque(n); let d = opaque(c); {long} opaque(d)"),
            format!("let c = run(|m| opaque(m)); {long} run(|m| {{ opaque(c); m }})"),
        ] {
            assert!(before == metadata(&edited, "n", level), "-O{level}");
        }
        assert!(
            before != metadata(&format!("{long} a"), "7", level),
            "-O{level}"
        );
    }
}

/// The sections of a library's interface in which `a` and `b` differ.
fn changed_interface(a: &[u8], b: &[u8]) -> Vec<&'static str> {
    use crate::metadata::{changed_sections, section, section_name};
    let mut changed = changed_sections(a, b).expect("metadata");
    changed.retain(|s| !section::BY_KEY.contains(s));
    changed.into_iter().map(section_name).collect()
}

/// What moves to other lines, whole functions or a call in a published one,
/// leaves the interface alone, and so does the body of a published one.
#[test]
fn bodies_and_lines_are_no_part_of_the_interface() {
    for level in [0, 3] {
        let before = metadata("n", "\nw.number()", level);
        for (private, published) in [
            ("n\n\n", "\nw.number()"),
            ("n", "\n\n\nw.number()"),
            // A new type, a new closure and one more call.
            ("n", "let p = (n, (w, n)); run(|m| { p; m }) }"),
        ] {
            let published = published.trim_end_matches('}');
            let after = metadata(private, published, level);
            assert!(before != after, "-O{level} {published:?}");
            assert!(
                changed_interface(&before, &after).is_empty(),
                "-O{level} {published:?}"
            );
        }
    }
}

/// A crate's names do not count what is in the crates it depends on.
#[test]
fn symbols_do_not_change_with_a_new_item_in_a_dependency() {
    let top = "#![feature(no_core)]\n#![no_core]\nuse core::{Copy, FnOnce, Sized, Sync};\n\
         static HIDDEN: u32 = 1;\n\
         #[inline] pub fn read() -> u32 { HIDDEN }\n\
         pub fn pick<T: Copy>(a: T, _: T) -> T { a }\n\
         pub fn ordinary(n: u32) -> u32 { pick(n, core::run(|m| { core::opaque(m); n })) }\n";
    let bottom = "#[inline(never)] pub fn run<F: FnOnce(u32) -> u32>(f: F) -> u32 { f(1) }\n\
         #[inline(never)] pub fn opaque(n: u32) -> u32 { n }\n";
    let defined = |bottom: &str, level: u32| {
        let (_, text) = client(top, &hosted(bottom, level), level);
        let named = |line: &str| {
            let words = line.split([' ', '(']);
            let symbol = words
                .map(str::to_owned)
                .find(|word| word.starts_with("@rgc$3_746f70"));
            symbol.filter(|_| !line.starts_with(' '))
        };
        text.lines().filter_map(named).collect::<Vec<_>>()
    };
    for level in [0, 3] {
        let before = defined(bottom, level);
        assert!(before.len() > 3, "{before:?}");
        let new = format!("fn hidden() -> u32 {{ run(|m| m) }}\nstruct Hidden(u32);\n{bottom}");
        assert_eq!(before, defined(&new, level), "-O{level}");
    }
}

/// The map tells a function by the number that its symbol ends in.
#[test]
fn the_symbol_map_has_the_numbers_of_the_symbols() {
    let top = "#![feature(no_core)]\n#![no_core]\nuse core::{Copy, Sized, Sync};\n\
         pub fn ordinary(one: u32, two: u32) -> u32 { let kept = one; kept }\n\
         #[inline(never)] fn hidden(one: u32) -> u32 { one }\n\
         pub fn last(one: u32) -> u32 { ordinary(one, hidden(one)) }\n";
    let core = hosted("pub fn before(one: u32) -> u32 { one }\n", 0);
    let graph = Graph::of(&[("core", core.as_slice())]);
    let made = mapped_library(("top", top.into()), of_core(), graph, 0);
    let (_, text, map) = made.expect("a library");
    let own = |line: &&str| line.starts_with("function @rgc$3_746f70");
    let symbols: Vec<&str> = text.lines().filter(own).collect();
    assert_eq!(symbols.len(), 3, "{symbols:?}");
    for name in ["ordinary", "hidden", "last"] {
        let mut lines = map.lines().map(|line| line.split('\t').collect::<Vec<_>>());
        let line = lines.find(|line| line.get(1) == Some(&name));
        let number = line.expect("a line of the map")[0];
        let ends = [format!("$p${number}("), format!(".{number}(")];
        let named = |symbol: &&&str| ends.iter().any(|end| symbol.contains(end));
        assert_eq!(
            symbols.iter().filter(named).count(),
            1,
            "{name}: {symbols:?}"
        );
    }
}

/// A client of a library is current while what it asked by key has the same
/// answers: an instance it calls, the bodies that it compiled and their
/// lines.
#[test]
fn a_client_is_stale_when_what_it_asked_has_changed() {
    let bottom = "pub trait Named: Copy { fn number(&self) -> u32; }\n\
             impl Named for u32 { fn number(&self) -> u32 { *self } }\n\
             pub fn pick<T: Copy>(a: T, _: T) -> T { a }\n\
             pub fn early<T: Named>(a: T) -> T { a }\n\
             pub fn keep<T>(a: T) -> T { a }\n\
             pub fn next<T: Named>(a: T) -> T {\nkeep(1u8); a.number(); through(a, |n| n) }\n\
             fn through<T: Copy, F: FnOnce(T) -> T>(a: T, f: F) -> T { f(a) }\n\
             #[inline(never)] pub fn uses(n: u32) -> u32 { pick(n, n) }\n\
             pub fn last<T: Named>(a: T) -> T {\na.number(); a }\n\
             pub fn closed<T: Named>(a: T) -> T { through(a, |n| n) }\n";
    let top = "#![feature(no_core)]\n#![no_core]\nuse core::Sized;\n\
         pub fn top(n: u32) -> u32 { core::pick(core::next(n), n) }\n";
    let first = hosted(bottom, 0);
    let (metadata, _) = client(top, &first, 0);
    let interface = |core: &[u8]| Graph::of(&[("core", core)]).crates[0].interface;
    let stale = |core: &[u8]| Graph::of(&[("core", core), ("top", &metadata)]).stale();
    assert_eq!(stale(&first), Ok(()));
    let cases = [
        // What it calls and holds is where it was.
        ("{ pick(n, n) }", "{ pick(n, n);\npick(n, n) }", true),
        // Bodies that it did not compile.
        ("a.number(); a }", "a.number(); a.number(); a }", true),
        (
            "{ a }\npub fn keep",
            "{ (a, (a, 1u8)); a }\npub fn keep",
            true,
        ),
        ("(a, |n| n) }\n", "(a, |n| { (n, n); n }) }\n", true),
        // The instance is no longer there.
        ("{ pick(n, n) }", "{ n }", false),
        // A body that it compiled has moved, or is another.
        ("pub fn next", "\npub fn next", false),
        (
            "a.number(); through",
            "a.number(); a.number(); through",
            false,
        ),
        ("keep(1u8)", "keep(1u16)", false),
        // It compiled one that only another names, and a closure.
        ("{ f(a) }", "{ a; f(a) }", false),
        ("|n| n) }\nfn", "|n| { (n, n); n }) }\nfn", false),
    ];
    for (from, to, current) in cases {
        assert!(bottom.contains(from), "{from:?}");
        let now = match from.starts_with("(a, |n|") {
            // The last of them.
            true => bottom.rsplitn(2, from).collect::<Vec<_>>()[1].to_owned() + to,
            false => bottom.replacen(from, to, 1),
        };
        let now = hosted(&now, 0);
        assert!(now != first, "{to:?}");
        assert_eq!(
            changed_interface(&now, &first),
            Vec::<&str>::new(),
            "{to:?}"
        );
        assert_eq!(interface(&now), interface(&first), "{to:?}");
        assert_eq!(stale(&now).is_ok(), current, "{to:?}");
    }
}

/// A library tells its clients of what they reach. A new private item is
/// news to none, and one that a client names is still said to be private.
#[test]
fn a_private_item_is_no_part_of_the_interface() {
    let core = hosted(
        "impl Clone for u8 { fn clone(&self) -> u8 { *self } }\n\
         impl Copy for u8 {}\n",
        0,
    );
    let start = "#![feature(no_core)]\n#![no_core]\nuse core::{Copy, Sized};\n";
    let text = "mod held { pub struct Reached(pub(crate) u32); }\nuse held::Reached;\n\
         pub trait Named { type Out; fn number(&self) -> Self::Out; }\n\
         impl Named for Meter { type Out = Reached; fn number(&self) -> Reached { inner::made() } }\n\
         pub struct Meter { at: Reached }\n\
         impl Meter { pub fn new(n: u32) -> Meter { Meter { at: Reached(n) } } }\n\
         mod inner { pub fn made() -> super::Reached { super::Reached(LIMIT) } const LIMIT: u32 = 4; }\n\
         static HELD: u32 = 5;\n\
         pub fn read<T: Copy>(n: T) -> T { let _ = &HELD; helped(n) }\n\
         fn helped<T: Copy>(n: T) -> T { n }\n";
    let new = "fn hidden(n: u8) -> u8 { n }\nstruct Hidden(u8);\nconst HIDDEN: u8 = 1;\n\
         mod under { pub fn deep() {} }\nimpl Hidden { fn at(&self) -> u8 { self.0 } }\n\
         impl Clone for Hidden { fn clone(&self) -> Hidden { Hidden(self.0) } }\nuse core::Clone;\n";
    let more = "impl Meter { fn secret(&self) {} }\n";
    let middle = |text: &str| {
        let graph = Graph::of(&[("core", &core)]);
        library(("middle", format!("{start}{text}")), of_core(), graph, 0).0
    };
    let graph = |middle: &[u8]| Graph::of(&[("core", &core), ("middle", middle)]);
    let before = middle(text);
    let after = middle(&format!("{new}{text}{more}"));
    assert!(before != after);
    assert_eq!(changed_interface(&before, &after), Vec::<&str>::new());
    for each in [&before, &after] {
        assert_eq!(graph(each).verify(), Ok(()));
    }
    let client = |text: &str| {
        let text = format!("{start}{text}");
        try_library(("top", text), of_core(), graph(&after), 0).map(|_| ())
    };
    assert_eq!(
        client(
            "pub fn top(m: &middle::Meter, n: u32) -> u32 { middle::Named::number(m); middle::read(n) }"
        ),
        Ok(())
    );
    for (text, message) in [
        ("fn top() { middle::hidden(1u8); }", "private"),
        ("fn top(_: middle::Hidden) {}", "private"),
        ("fn top() { middle::under::deep(); }", "private"),
        ("use middle::hidden;", "private"),
        (
            "fn top(m: &middle::Meter) { middle::Meter::secret(m); }",
            "private",
        ),
        ("fn top() { middle::absent(); }", "unresolved"),
    ] {
        let error = client(text).expect_err(text);
        assert!(error.contains(message), "{text}: {error}");
    }
}

/// Private glob imports from imported crates are resolved lazily without
/// changing shadowing, trait method visibility, or ambiguity diagnostics.
#[test]
fn lazy_private_imported_glob_matches_eager_semantics() {
    let core = hosted(
        "impl Clone for u8 { fn clone(&self) -> u8 { *self } }\n\
         impl Copy for u8 {}\n\
         impl Clone for usize { fn clone(&self) -> usize { *self } }\n\
         impl Copy for usize {}\n",
        0,
    );
    let start = "#![feature(no_core)]\n#![no_core]\nuse core::{Copy, Sized};\n";
    let dep_a = library(
        (
            "dep_a",
            format!(
                "{start}\
                 pub const VAL: usize = 3;\n\
                 pub const SHARED: usize = 10;\n\
                 pub struct Item(pub usize);\n\
                 pub trait Measure {{ fn measure(&self) -> usize; }}\n\
                 impl Measure for Item {{ fn measure(&self) -> usize {{ let _ = VAL; self.0 }} }}\n"
            ),
        ),
        of_core(),
        Graph::of(&[("core", &core)]),
        3,
    )
    .0;
    let dep_b = library(
        (
            "dep_b",
            format!(
                "{start}\
                 pub const SHARED: usize = 20;\n\
                 pub const OTHER: usize = 5;\n"
            ),
        ),
        of_core(),
        Graph::of(&[("core", &core)]),
        3,
    )
    .0;
    let graph = Graph::of(&[("core", &core), ("dep_a", &dep_a), ("dep_b", &dep_b)]);

    // Private glob brings values, types, and traits into scope; a local item
    // shadows the glob; a child `use super::*;` materializes the parent's lazy glob.
    let ok_src = format!(
        "{start}\
         mod one {{\n\
             use dep_a::*;\n\
             pub fn check(x: &Item) -> (usize, usize) {{ (x.measure(), VAL) }}\n\
             pub mod child {{\n\
                 use super::*;\n\
                 pub fn from_parent() -> usize {{ VAL }}\n\
             }}\n\
         }}\n\
         mod shadowed {{\n\
             use dep_a::*;\n\
             const VAL: usize = 99;\n\
             pub fn check() -> usize {{ VAL }}\n\
         }}\n\
         mod both {{\n\
             use dep_a::*;\n\
             use dep_b::*;\n\
             pub fn check() -> (usize, usize) {{ (VAL, OTHER) }}\n\
         }}\n\
         pub fn run() -> (usize, usize, usize, usize) {{\n\
             let (a, _) = one::check(&dep_a::Item(1));\n\
             let (b, _) = both::check();\n\
             (a, one::child::from_parent(), shadowed::check(), b)\n\
         }}\n"
    );
    assert_eq!(
        try_library(("top", ok_src), of_core(), graph, 3).map(|_| ()),
        Ok(())
    );

    // Using an ambiguous name from two lazy private imported globs is still rejected.
    let graph2 = Graph::of(&[("core", &core), ("dep_a", &dep_a), ("dep_b", &dep_b)]);
    let ambig_src = format!(
        "{start}\
         mod clash {{\n\
             use dep_a::*;\n\
             use dep_b::*;\n\
             pub fn check() -> usize {{ SHARED }}\n\
         }}\n"
    );
    let err = try_library(("top", ambig_src), of_core(), graph2, 3)
        .expect_err("ambiguous lazy globs must fail");
    assert!(err.contains("ambiguous"), "{err}");
}

/// No processor of ours shifts bytes. By one count, they move with the lanes
/// of two bytes that hold them; by a count for each, one after another.
#[test]
fn bytes_shift_by_one_count_as_a_whole() {
    let made = |lane: &str, op: &str, count: &str| {
        let core = format!(
            "{CORE}#[rustc_intrinsic] pub const unsafe fn {op}<T>(x: T, y: T) -> T;
#[rustc_intrinsic] pub const unsafe fn simd_splat<T, U>(value: U) -> T;
#[repr(simd)] pub struct Bytes([{lane}; 16]);
#[inline(never)] pub fn shift(x: Bytes, y: Bytes, n: {lane}) -> Bytes {{
    unsafe {{ {op}(x, {count}) }}
}}
"
        );
        let core = core.replacen(
            "no_core,",
            "no_core, intrinsics, rustc_attrs, repr_simd,",
            1,
        );
        let role = SourceRole::Core {
            profile: Some(HOSTED_CORE_PROFILE.into()),
        };
        library(("core", core), role, Graph::default(), 0).1
    };
    for (lane, op, shift, signs) in [
        ("u8", "simd_shl", "psllw", 0),
        ("i8", "simd_shl", "psllw", 0),
        ("u8", "simd_shr", "psrlw", 0),
        ("i8", "simd_shr", "psrlw", 1),
    ] {
        let text = made(lane, op, "simd_splat(n)");
        assert_eq!(text.matches(shift).count(), 1, "{lane} {op}:\n{text}");
        assert_eq!(text.matches("psubb").count(), signs, "{lane} {op}:\n{text}");
        let text = made(lane, op, "y");
        assert!(!text.contains(shift), "{lane} {op}:\n{text}");
    }
}

#[test]
fn one_byte_all_over_an_array_is_one_fill() {
    for (array, element, fill) in [
        ("[u8; 79]", "0", true),
        ("[u32; 40]", "0", true),
        ("[[u16; 9]; 11]", "[0; 9]", true),
        ("[u8; 79]", "byte", true),
        ("[u32; 40]", "word", false),
        ("[u32; 40]", "1", false),
        ("[u8; 16]", "0", false),
    ] {
        let core = format!(
            "{CORE}#[inline(never)] pub fn make(byte: u8, word: u32) -> {array} {{
    let count = [{element}; {}];
    count
}}
",
            array.trim_end_matches(']').rsplit("; ").next().unwrap(),
        );
        let role = SourceRole::Core {
            profile: Some(HOSTED_CORE_PROFILE.into()),
        };
        let text = library(("core", core), role, Graph::default(), 0).1;
        assert_eq!(
            text.contains("call ptr @memset("),
            fill,
            "{element}:\n{text}"
        );
        assert_eq!(text.contains("cmp ult"), !fill, "{element}:\n{text}");
    }
}

#[test]
fn popcnt_bmi1_and_lzcnt_select_hardware_ops_or_portable_fallbacks() {
    use crate::isa::features::{Features, Table};
    let table = Table::of(Default::default());
    let src = format!(
        r#"{CORE}
#[rustc_intrinsic] pub const fn ctpop<T>(x: T) -> u32;
#[rustc_intrinsic] pub const fn ctlz<T>(x: T) -> u32;
#[rustc_intrinsic] pub const fn cttz<T>(x: T) -> u32;
#[rustc_intrinsic] pub const unsafe fn ctlz_nonzero<T>(x: T) -> u32;
#[rustc_intrinsic] pub const unsafe fn cttz_nonzero<T>(x: T) -> u32;
#[unsafe(no_mangle)] pub extern "C" fn pop_u8(x: u8) -> u32 {{ ctpop(x) }}
#[unsafe(no_mangle)] pub extern "C" fn pop_i16(x: i16) -> u32 {{ ctpop(x) }}
#[unsafe(no_mangle)] pub extern "C" fn pop_u32(x: u32) -> u32 {{ ctpop(x) }}
#[unsafe(no_mangle)] pub extern "C" fn pop_u64(x: u64) -> u32 {{ ctpop(x) }}
#[unsafe(no_mangle)] pub extern "C" fn pop_u128(x: u128) -> u32 {{ ctpop(x) }}
#[target_feature(enable = "popcnt")]
#[unsafe(no_mangle)] pub unsafe extern "C" fn pop_attr(x: u64) -> u32 {{ ctpop(x) }}
impl i64 {{
    pub const fn count_ones(self) -> u32 {{ ctpop(self) }}
    pub const fn trailing_ones(self) -> u32 {{ cttz(self) }}
}}
#[target_feature(enable = "popcnt")]
#[unsafe(no_mangle)] pub unsafe extern "C" fn pop_method(x: i64) -> u32 {{ x.count_ones() }}
#[target_feature(enable = "bmi1")]
#[unsafe(no_mangle)] pub unsafe extern "C" fn tz_method(x: i64) -> u32 {{ x.trailing_ones() }}
#[target_feature(enable = "popcnt")]
#[unsafe(no_mangle)] pub unsafe extern "C" fn other_method(x: i64) -> u32 {{ x.trailing_ones() }}
#[unsafe(no_mangle)] pub extern "C" fn plain_method(x: i64) -> u32 {{ x.count_ones() }}
#[unsafe(no_mangle)] pub extern "C" fn tz_u8(x: u8) -> u32 {{ cttz(x) }}
#[unsafe(no_mangle)] pub extern "C" fn tz_u32(x: u32) -> u32 {{ cttz(x) }}
#[unsafe(no_mangle)] pub extern "C" fn tz_u64(x: u64) -> u32 {{ cttz(x) }}
#[unsafe(no_mangle)] pub extern "C" fn lz_u8(x: u8) -> u32 {{ ctlz(x) }}
#[unsafe(no_mangle)] pub extern "C" fn lz_u32(x: u32) -> u32 {{ ctlz(x) }}
#[unsafe(no_mangle)] pub extern "C" fn lz_u64(x: u64) -> u32 {{ ctlz(x) }}
#[unsafe(no_mangle)] pub unsafe extern "C" fn lz_nz64(x: u64) -> u32 {{ unsafe {{ ctlz_nonzero(x) }} }}
"#
    )
    .replacen("no_core,", "no_core, intrinsics, rustc_attrs,", 1)
    .replacen("#![no_core]", "#![no_core]\n#![rustc_coherence_is_core]", 1);
    let lower_with = |names: &[&str]| {
        let role = SourceRole::Core {
            profile: Some(HOSTED_CORE_PROFILE.into()),
        };
        let set = if names.is_empty() {
            Features::default()
        } else {
            table.usual().union(table.set(names.iter().copied()))
        };
        mapped_library_with(("core", src.clone()), role, Graph::default(), 0, Some(set))
            .expect("bitops core lowers")
            .1
    };
    let fn_body = |ir: &str, name: &str| -> String {
        let needle = format!("function @{name}(");
        let start = ir
            .lines()
            .position(|l| l.starts_with(&needle))
            .unwrap_or_else(|| panic!("missing {needle} in:\n{ir}"));
        ir.lines()
            .skip(start)
            .take_while(|l| *l != "}")
            .collect::<Vec<_>>()
            .join("\n")
    };

    let base = lower_with(&[]);
    assert!(!fn_body(&base, "pop_u64").contains("unary popcount"));
    assert!(fn_body(&base, "pop_u32").contains("1431655765"));
    assert!(fn_body(&base, "pop_attr").contains("unary popcount i64"));
    assert!(fn_body(&base, "tz_u64").contains("cmp eq i64"));
    assert!(fn_body(&base, "tz_u64").contains("unary ctz i64"));
    assert!(fn_body(&base, "lz_u64").contains("cmp eq i64"));
    assert!(fn_body(&base, "lz_u64").contains("unary clz i64"));

    // A method of core is the instruction in a function that has the feature, and
    // in no other.
    assert!(fn_body(&base, "pop_method").contains("unary popcount i64"));
    assert!(fn_body(&base, "tz_method").contains("unary bitnot i64"));
    assert!(fn_body(&base, "tz_method").contains("unary tzcnt i64"));
    assert!(fn_body(&base, "other_method").contains("call "));
    assert!(fn_body(&base, "plain_method").contains("call "));

    let with_pop = lower_with(&["popcnt"]);
    assert!(fn_body(&with_pop, "pop_u8").contains("unary popcount u32"));
    assert!(fn_body(&with_pop, "pop_i16").contains("unary popcount u32"));
    assert!(fn_body(&with_pop, "pop_u32").contains("unary popcount u32"));
    assert!(!fn_body(&with_pop, "pop_u32").contains("1431655765"));
    assert!(fn_body(&with_pop, "pop_u64").contains("unary popcount i64"));
    assert_eq!(
        fn_body(&with_pop, "pop_u128")
            .matches("unary popcount i64")
            .count(),
        2
    );

    let with_bmi1 = lower_with(&["bmi1"]);
    assert!(fn_body(&with_bmi1, "tz_u8").contains("256"));
    assert!(fn_body(&with_bmi1, "tz_u8").contains("unary tzcnt u32"));
    assert!(fn_body(&with_bmi1, "tz_u32").contains("unary tzcnt u32"));
    assert!(!fn_body(&with_bmi1, "tz_u32").contains("4294967296"));
    assert!(fn_body(&with_bmi1, "tz_u64").contains("unary tzcnt i64"));
    assert!(!fn_body(&with_bmi1, "tz_u64").contains("cmp eq i64"));
    assert!(fn_body(&with_bmi1, "lz_u64").contains("unary clz i64"));

    let with_lzcnt = lower_with(&["lzcnt"]);
    assert!(fn_body(&with_lzcnt, "lz_u8").contains("unary lzcnt u32"));
    assert!(fn_body(&with_lzcnt, "lz_u8").contains("24"));
    assert!(fn_body(&with_lzcnt, "lz_u32").contains("unary lzcnt u32"));
    assert!(!fn_body(&with_lzcnt, "lz_u32").contains("binary sub"));
    assert!(fn_body(&with_lzcnt, "lz_u64").contains("unary lzcnt i64"));
    assert!(!fn_body(&with_lzcnt, "lz_u64").contains("cmp eq i64"));
    assert!(fn_body(&with_lzcnt, "lz_nz64").contains("unary lzcnt i64"));
    assert!(fn_body(&with_lzcnt, "tz_u64").contains("unary ctz i64"));
}
