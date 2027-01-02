use super::*;

const PARTS: &str = r#"
target wasm32 1
import @tick "host" "tick"
declare function @tick(%n : i32) -> i32 [unwind=no]
global @order : obj<4x4> [section=.init_array, storage=readonly] = {
  ptr addr @begin
}
global @full : obj<8x4> = {
  i32 7
  i32 9
}
global @empty : obj<64x4> = {
  zero 64
}
function @begin() -> void [binding=internal] {
  block ^entry:
    %at = addr @empty
    store i32 5, %at
    return void
}
function @get(%n : i32) -> i32 {
  block ^entry:
    %a = addr @empty
    %x = load i32 %a
    %b = addr @full
    %y = load i32 %b
    %z = call i32 @tick(%n)
    %s = binary add i32 %x, %y
    %r = binary add i32 %s, %z
    return i32 %r
}
function @lanes(%p : ptr) -> v128 {
  block ^entry:
    %v = load v128 %p
    return v128 %v
}
"#;

/// A second object that imports the same function of the host.
const MORE: &str = r#"
target wasm32 1
import @tock "host" "tick"
declare function @tock(%n : i32) -> i32 [unwind=no]
function @more(%n : i32) -> i32 {
  block ^entry:
    %r = call i32 @tock(%n)
    return i32 %r
}
"#;

const ALONE: &str = r#"
target wasm32 1
declare function @nowhere(%n : i32) -> i32 [unwind=no]
function @alone(%n : i32) -> i32 {
  block ^entry:
    %r = call i32 @nowhere(%n)
    return i32 %r
}
"#;

const V128: u8 = 0x7b;
const MEMORY_FILL: [u8; 3] = [0xfc, 0x0b, 0];

fn linked(sources: &[&str], exports: &[&str], shared: Shared) -> Result<Vec<u8>, String> {
    let mut module = Module::default();
    for source in sources {
        let object = compile(parse(source), 2, false, Threads::exactly(1))?;
        module.object("part.o", object)?;
    }
    let exports: Vec<String> = exports.iter().map(|&name| name.into()).collect();
    module.link(&Form {
        stack: 65536,
        target: Target::Wasm32,
        command: false,
        shared,
        features: Some(&["sign-ext"]),
        exports: &exports,
        kept: &[],
    })
}

/// The contents of section `kind`, after the name of a custom one.
fn section<'w>(wasm: &'w [u8], kind: u8, name: &str) -> Option<&'w [u8]> {
    let mut at = 8;
    while at < wasm.len() {
        let found = wasm[at];
        at += 1;
        let size = read_u32_leb(wasm, &mut at) as usize;
        let contents = &wasm[at..at + size];
        at += size;
        if found == kind
            && contents
                .get(1..)
                .is_some_and(|rest| kind != 0 || rest.starts_with(name.as_bytes()))
        {
            return Some(contents);
        }
    }
    None
}

fn names(wasm: &[u8], kind: u8, name: &str) -> usize {
    let contents = section(wasm, kind, "").unwrap_or_default();
    contents
        .windows(name.len())
        .filter(|part| *part == name.as_bytes())
        .count()
}

/// The index of the function that the host sees as `name`.
fn exported(wasm: &[u8], name: &str) -> u32 {
    let contents = section(wasm, 7, "").unwrap();
    let found = contents
        .windows(name.len())
        .position(|part| part == name.as_bytes());
    let mut at = found.unwrap() + name.len();
    assert_eq!(contents[at], 0, "a function");
    at += 1;
    read_u32_leb(contents, &mut at)
}

fn count(wasm: &[u8], kind: u8) -> u32 {
    read_u32_leb(section(wasm, kind, "").unwrap(), &mut 0)
}

#[test]
fn an_exported_function_calls_the_constructors_first() {
    // The host's function, `begin`, `get`, what calls `begin`, and what the host calls.
    let wasm = linked(&[PARTS], &["get"], Shared::default()).unwrap();
    assert_eq!((count(&wasm, 3), exported(&wasm, "get")), (4, 4));
    assert_eq!(section(&wasm, 8, ""), None);
    // A host that can call the constructors does so itself.
    let wasm = linked(&[PARTS], &["get", CONSTRUCTORS], Shared::default()).unwrap();
    assert_eq!((count(&wasm, 3), exported(&wasm, CONSTRUCTORS)), (3, 3));
    assert!(exported(&wasm, "get") < 3);
}

#[test]
fn objects_share_the_import_of_one_function() {
    let wasm = linked(&[PARTS, MORE], &["get", "more"], Shared::default()).unwrap();
    assert_eq!((count(&wasm, 2), names(&wasm, 2, "tick")), (1, 1));
    // One of another type is another import, for the host to accept or not.
    let wider = MORE.replace("i32", "i64");
    let wasm = linked(&[PARTS, &wider], &["get", "more"], Shared::default()).unwrap();
    assert_eq!((count(&wasm, 2), names(&wasm, 2, "tick")), (2, 2));
}

#[test]
fn a_module_says_what_its_linked_functions_need() {
    let features = |wasm: &[u8]| {
        let stated = section(wasm, 0, "target_features").unwrap();
        stated.windows(7).any(|part| part == b"simd128")
    };
    let types = |wasm: &[u8]| section(wasm, 1, "").unwrap().contains(&V128);
    let without = linked(&[PARTS], &["get"], Shared::default()).unwrap();
    assert_eq!((features(&without), types(&without)), (false, false));
    let with = linked(&[PARTS], &["get", "lanes"], Shared::default()).unwrap();
    assert_eq!((features(&with), types(&with)), (true, true));
}

#[test]
fn a_memory_of_the_host_is_cleared_at_the_start() {
    let memory = WasmMemory {
        imported: true,
        ..WasmMemory::default()
    };
    let shared = Shared {
        memory,
        ..Shared::default()
    };
    let wasm = linked(&[PARTS], &["get"], shared).unwrap();
    assert_eq!(
        (names(&wasm, 2, "memory"), names(&wasm, 7, "memory")),
        (1, 0)
    );
    assert_eq!(section(&wasm, 5, ""), None);
    // After the function that the host calls.
    assert_eq!(
        section(&wasm, 8, ""),
        Some(&[exported(&wasm, "get") as u8 + 1][..])
    );
    let code = section(&wasm, 10, "").unwrap();
    assert!(code.windows(3).any(|part| *part == MEMORY_FILL));
    // This one has no data.
    let wasm = linked(&[MORE], &["more"], shared).unwrap();
    assert_eq!(section(&wasm, 8, ""), None);
}

#[test]
fn a_memory_has_the_size_that_is_asked_for() {
    let sized = |initial, maximum| {
        let memory = WasmMemory {
            initial,
            maximum,
            ..WasmMemory::default()
        };
        let shared = Shared {
            memory,
            ..Shared::default()
        };
        let wasm = linked(&[PARTS], &["get"], shared)?;
        Ok::<_, String>(section(&wasm, 5, "").unwrap().to_vec())
    };
    // The stack has the first page, and the data the second.
    assert_eq!(sized(None, None), Ok(vec![1, 0, 2]));
    assert_eq!(sized(Some(5 << 16), None), Ok(vec![1, 0, 5]));
    assert_eq!(sized(None, Some(2 << 16)), Ok(vec![1, 1, 2, 2]));
    for (initial, maximum) in [
        (Some(1 << 16), None),
        (Some(100_000), None),
        (Some(5 << 16), Some(4 << 16)),
        (Some(1 << 33), None),
    ] {
        assert!(sized(initial, maximum).is_err(), "{initial:?} {maximum:?}");
    }
}

#[test]
fn the_host_has_undefined_functions_only_if_asked() {
    let found = linked(&[ALONE], &["alone"], Shared::default());
    assert!(found.unwrap_err().contains("nowhere"));
    let shared = Shared {
        undefined: true,
        ..Shared::default()
    };
    let wasm = linked(&[ALONE], &["alone"], shared).unwrap();
    assert_eq!((names(&wasm, 2, "env"), names(&wasm, 2, "nowhere")), (1, 1));
}

/// Describes a type as the functions of `wasm-bindgen` do, which hand over a part of
/// their frame.
const DESCRIPTION: &str = r#"
target wasm32 1
import @describe "__wbindgen_placeholder__" "__wbindgen_describe"
import @cast "__wbindgen_placeholder__" "__wbindgen_describe_cast"
declare function @describe(%n : i32) -> void [unwind=no]
declare function @cast(%n : i32, %p : ptr) -> ptr [unwind=no]
function @description(%a : i32, %b : i32) -> i32 {
  slot $both : obj<8x4>
  block ^entry:
    call void @describe(15)
    %first = addr $both
    store i32 %a, %first
    %second = index i8 %first, 4
    store i32 %b, %second
    %p = call ptr @cast(48, %first)
    %r = load i32 %p
    return i32 %r
}
"#;

/// `i32.load`, `drop`.
const PROBE: [u8; 4] = [0x28, 2, 0, 0x1a];
/// `i32.lt_s`, `if`, `unreachable`, `end`.
const TEST: [u8; 5] = [0x48, 4, 0x40, 0, 0x0b];

/// An unoptimized program loads each parameter from where it has put it.
#[test]
fn eight_bytes_are_stored_and_not_loaded() {
    let source = r#"
target wasm32 1
import @cast "__wbindgen_placeholder__" "__wbindgen_describe_cast"
declare function @cast(%p : ptr) -> i32 [unwind=no]
function @description(%a : f64, %b : i64) -> i32 {
  slot $a : f64
  slot $b : i64
  slot $both : obj<16x8>
  block ^entry:
    store f64 %a, $a
    store i64 %b, $b
    %x = load f64 $a
    %y = load i64 $b
    store f64 %x, $both
    %first = addr $both
    %second = index i8 %first, 8
    store i64 %y, %second
    %r = call i32 @cast(%first)
    return i32 %r
}
"#;
    for level in 0..4 {
        let object = compile(parse(source), level, false, Threads::exactly(1)).unwrap();
        // The operation, the alignment it counts on (none), and the offset.
        let has = |code: u8| {
            let mut parts = object.windows(3);
            parts.any(|part| part[..2] == [code, 0] && part[2] <= 48 && part[2] % 8 == 0)
        };
        assert!(has(0x39) && has(0x37), "stores at level {level}");
        assert!(!has(0x2b) && !has(0x29), "loads at level {level}");
    }
}

#[test]
fn a_small_frame_is_tested_without_a_branch() {
    let found = |source: &str, level| {
        let object = compile(parse(source), level, false, Threads::exactly(1)).unwrap();
        let has = |code: &[u8]| object.windows(code.len()).any(|part| part == code);
        (has(&PROBE), has(&TEST))
    };
    let sized = |bytes: u32| DESCRIPTION.replace("<8x4>", &format!("<{bytes}x4>"));
    for level in 0..4 {
        assert_eq!(found(DESCRIPTION, level), (true, false), "level {level}");
        assert_eq!(found(&sized(1 << 16), level), (true, false));
        // A larger one may begin where a large memory still is.
        assert_eq!(found(&sized((1 << 16) + 16), level), (false, true));
        // The stack of a program for WASI may be elsewhere.
        let wasi = DESCRIPTION.replace("wasm32 1", "wasi 1");
        assert_eq!(found(&wasi, level), (false, true));
    }
}
