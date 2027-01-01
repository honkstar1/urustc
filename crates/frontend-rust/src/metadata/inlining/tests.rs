use super::{Expanded, Expansion, Request};
use crate::bodies::BodyKind;
use crate::configuration::Config;
use crate::expand::{expand_crate, tests::Memory};
use crate::names::{NONE, RootSource};
use urc_common::compat::threads::Threads;

const SOURCE: &str = "
fn one() -> u32 { 1 }
fn two() -> u32 { one() + one() }
const PAIR: (u32, u32) = (3, 4);
fn three() -> u32 { let more = |n: u32| n + 1; more(2) }
fn pass<F: Fn(u32) -> u32>(f: F) -> F { f }
fn keep() { pass(|n| n + 2); }
fn four() { keep() }
fn main() { let _ = (two(), three(), four(), PAIR); }
";

#[test]
fn only_a_body_that_can_be_expanded_is_worth_another_encoding() {
    let root = RootSource {
        text: SOURCE.into(),
        path: "<stdin>".into(),
        identity: None,
    };
    let (name, config) = ("<anon>".into(), Config::course(&[]));
    let files = &mut Memory::default();
    let expanded = expand_crate(root, name, files, &config, None, Default::default(), &[]);
    let expanded: &'static _ = Box::leak(Box::new(expanded.unwrap_or_else(|_| panic!("a crate"))));
    let k = &expanded.krate;
    let checked = crate::types::check_crate(
        expanded,
        (false, true),
        (false, false, false, false),
        |_, _, _, _, _| Ok(None),
        &mut |_, _| Ok(()),
        (None, (false, false)),
        Threads::ONE,
    );
    let (mut typed, _) = checked.unwrap_or_else(|_| panic!("a typed crate"));
    let views = (
        false,
        crate::bodies::Outline::None,
        crate::bodies::Edges::None,
    );
    let without = (None, &Default::default());
    let (bodies, _) = crate::bodies::build_crate_with(
        (&expanded.krate, &expanded.state),
        &typed,
        None,
        without,
        views,
    );
    let count = bodies.bodies.len();
    let first = |wanted: &dyn Fn(BodyKind, &str) -> bool| {
        let found = bodies.bodies.iter().position(|body| {
            let name = k.name(k.defs[body.def as usize].name);
            wanted(body.kind, name)
        });
        found.expect("a body") as u32
    };
    let function = |wanted: &str| {
        first(&|kind, name| matches!(kind, BodyKind::Function { .. }) && name == wanted)
    };
    let closure = |owner: &str| {
        let found = bodies.bodies.iter().position(|body| {
            body.closure != NONE && k.name(k.defs[body.def as usize].name) == owner
        });
        found.expect("a closure") as u32
    };
    let initializer = first(&|kind, _| matches!(kind, BodyKind::Initializer(_)));
    let into = Expanded::default();
    let request = Request {
        count,
        linkage: &Default::default(),
        coherence: &Default::default(),
        inherits: vec![false; count],
        checks: false,
        staged: false,
        promoted: &Default::default(),
    };
    let expected = |_: &crate::types::Typed, at: usize| {
        let at = at as u32;
        at == function("one") || at == function("three") || at == function("four")
    };
    let mut expansion = Expansion::new((k, &mut typed), (&bodies, &into), request, expected);
    assert!(into.get(function("one")).is_some());
    assert!(into.get(function("three")).is_some());
    assert!(into.get(closure("three")).is_some());
    // Its type is in the body of `four` now.
    assert!(into.get(closure("keep")).is_some());
    assert!(!expansion.catch_up(&mut typed));
    // The encoder asks for it as for any body, and writes it as it is.
    assert!(into.get(initializer).is_none());
    assert!(!expansion.catch_up(&mut typed));
    assert!(into.get(function("two")).is_none());
    assert!(expansion.catch_up(&mut typed));
    assert!(into.get(function("two")).is_some());
    assert!(!expansion.catch_up(&mut typed));
}

#[test]
fn body_trusts_flags_unsafe_ops_and_skipped_assoc_const() {
    let src = "
pub trait HasConst { const VAL: usize; }
pub union Bits { pub a: u32, pub b: [u8; 4] }
pub const unsafe fn dangerous(p: *const u8) -> u8 { *p }
pub const fn safe_add(a: usize, b: usize) -> usize { a + b }
pub const fn ptr_deref(p: *const u8) -> u8 { unsafe { *p } }
pub const fn union_read(u: Bits) -> u32 { unsafe { u.a } }
pub const fn calls_unsafe(p: *const u8) -> u8 { unsafe { dangerous(p) } }
pub const fn skipped_assoc<T: HasConst>(take: bool) -> usize { if take { T::VAL } else { 0 } }
pub const fn entry_assoc<T: HasConst>(take: bool) -> usize { let x = T::VAL; if take { x } else { 1 } }
";
    let root = RootSource {
        text: src.into(),
        path: "<stdin>".into(),
        identity: None,
    };
    let (name, config) = ("<anon>".into(), Config::course(&[]));
    let files = &mut Memory::default();
    let expanded = expand_crate(root, name, files, &config, None, Default::default(), &[]);
    let expanded: &'static _ = Box::leak(Box::new(expanded.unwrap_or_else(|_| panic!("a crate"))));
    let k = &expanded.krate;
    let checked = crate::types::check_crate(
        expanded,
        (false, true),
        (false, false, false, false),
        |_, _, _, _, _| Ok(None),
        &mut |_, _| Ok(()),
        (None, (false, false)),
        Threads::ONE,
    );
    let (mut typed, _) = checked.unwrap_or_else(|_| panic!("a typed crate"));
    let views = (
        false,
        crate::bodies::Outline::None,
        crate::bodies::Edges::None,
    );
    let without = (None, &Default::default());
    let (bodies, _) = crate::bodies::build_crate_with(
        (&expanded.krate, &expanded.state),
        &typed,
        None,
        without,
        views,
    );
    let count = bodies.bodies.len();
    let function = |wanted: &str| {
        bodies
            .bodies
            .iter()
            .position(|body| {
                matches!(body.kind, BodyKind::Function { .. })
                    && k.name(k.defs[body.def as usize].name) == wanted
            })
            .expect(wanted) as u32
    };
    let into = Expanded::default();
    let request = Request {
        count,
        linkage: &Default::default(),
        coherence: &Default::default(),
        inherits: vec![false; count],
        checks: false,
        staged: false,
        promoted: &Default::default(),
    };
    let _expansion = Expansion::new((k, &mut typed), (&bodies, &into), request, |_, _| true);
    assert!(!into.get(function("safe_add")).expect("safe_add").trusts);
    assert!(into.get(function("ptr_deref")).expect("ptr_deref").trusts);
    assert!(into.get(function("union_read")).expect("union_read").trusts);
    assert!(
        into.get(function("calls_unsafe"))
            .expect("calls_unsafe")
            .trusts
    );
    assert!(
        into.get(function("skipped_assoc"))
            .expect("skipped_assoc")
            .trusts
    );
    assert!(
        !into
            .get(function("entry_assoc"))
            .expect("entry_assoc")
            .trusts
    );
}
