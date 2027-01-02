use super::*;

/// What a module shares with its host.
#[path = "tests/hosts.rs"]
mod hosts;

use crate::lowir_text_reader_cpp::read_program_text;

fn parse(source: &str) -> Program {
    let mut program = Program::new().unwrap();
    let text = ByteString::from_bytes(source.as_bytes()).unwrap();
    let name = ByteString::from_bytes(b"test.lowir").unwrap();
    let mut error = ByteString::new();
    let read = read_program_text(&mut program, &text, &name, &mut error);
    assert!(
        matches!(read, Ok(true)),
        "{}",
        String::from_utf8_lossy(error.as_bytes())
    );
    program
}

/// Functions of several sizes that call one another: enough that threads
/// finish them in another order than the program's.
fn program(count: usize) -> String {
    use std::fmt::Write;
    let mut text = String::from("target wasi 1\n\n");
    for k in 0..count {
        let global = format!("global @table.{k} : i32 [storage=readonly] = {}\n", k * k);
        text.push_str(&global);
    }
    for k in 0..count {
        write!(
            text,
            "function @sum.{k}(%from : ptr, %count : i32) -> i32 [binding=internal] {{
  slot $i : i32
  slot $sum : i32
  block ^entry:
    store i32 0, $i
    store i32 0, $sum
    jump ^test
  block ^test:
    %i = load i32 $i
    %more = cmp lt i32 %i, %count
    branch %more, ^step, ^done
  block ^step:
    %at = index i32 %from, %i
    %v0 = load i32 %at
    store i32 0, %at
"
        )
        .unwrap();
        let steps = k % 23;
        for step in 0..steps {
            let factor = step + k + 3;
            writeln!(
                text,
                "    %v{} = binary mul i32 %v{step}, {factor}",
                step + 1
            )
            .unwrap();
        }
        write!(
            text,
            "    %old = load i32 $sum
    %new = binary add i32 %old, %v{steps}
    store i32 %new, $sum
    %next = binary add i32 %i, 1
    store i32 %next, $i
    jump ^test
  block ^done:
    %result = load i32 $sum
    return i32 %result
}}
function @all.{k}(%from : ptr) -> i32 {{
  block ^entry:
    %sum = call i32 @sum.{k}(%from, {})
    %known = load i32 @table.{}
    %n = binary add i32 %sum, %known
    %other = call i32 @all.{}(%from)
    %both = binary xor i32 %n, %other
    return i32 %both
}}
",
            k + 1,
            (k * 7) % count,
            // Chains of calls, and now and then a circle.
            if k % 9 == 0 { (k + 8) % count } else { k - 1 },
        )
        .unwrap();
    }
    text
}

#[test]
fn an_object_is_the_same_whatever_the_number_of_threads() {
    let text = program(96);
    for level in 0..4 {
        let object = |count| compile(parse(&text), level, true, Threads::exactly(count)).unwrap();
        let one = object(1);
        for count in [2, 8] {
            assert!(object(count) == one, "level {level}, {count} threads");
        }
    }
}

#[test]
fn a_function_without_code_fails_on_every_number_of_threads() {
    let mut text = program(96);
    text.push_str(
        "declare function @strlen(%from : f64) -> i32 [linkage=c]
function @length(%from : f64) -> i32 {
  block ^entry:
    %length = call i32 @strlen(%from)
    return i32 %length
}
",
    );
    let failure = |count| compile(parse(&text), 0, true, Threads::exactly(count)).err();
    let one = failure(1);
    assert!(
        one.as_ref().is_some_and(|text| text.contains("strlen")),
        "{one:?}"
    );
    for count in [2, 8] {
        assert_eq!(failure(count), one);
    }
}

fn read_u32_leb(bytes: &[u8], pos: &mut usize) -> u32 {
    let mut out = 0u32;
    let mut shift = 0u32;
    loop {
        let byte = bytes[*pos];
        *pos += 1;
        out |= u32::from(byte & 0x7f) << shift;
        if (byte & 0x80) == 0 {
            return out;
        }
        shift += 7;
    }
}

type TableLimits = (u8, u32, Option<u32>);
type ElemSegment = (u32, Vec<u32>);

fn inspect_table_and_elements(wasm: &[u8]) -> (TableLimits, Vec<ElemSegment>) {
    assert_eq!(&wasm[0..4], b"\0asm");
    let mut pos = 8;
    let mut table = None;
    let mut elems = Vec::new();
    while pos < wasm.len() {
        let section_id = wasm[pos];
        pos += 1;
        let len = read_u32_leb(wasm, &mut pos) as usize;
        let end = pos + len;
        if section_id == 4 {
            let count = read_u32_leb(wasm, &mut pos);
            assert_eq!(count, 1);
            assert_eq!(wasm[pos], 0x70);
            pos += 1;
            let flags = wasm[pos];
            pos += 1;
            let min = read_u32_leb(wasm, &mut pos);
            let max = if (flags & 1) != 0 {
                Some(read_u32_leb(wasm, &mut pos))
            } else {
                None
            };
            table = Some((flags, min, max));
        } else if section_id == 9 {
            let segs = read_u32_leb(wasm, &mut pos);
            for _ in 0..segs {
                let flags = read_u32_leb(wasm, &mut pos);
                if flags == 0 {
                    assert_eq!(wasm[pos], 0x41);
                    pos += 1;
                    let _offset = read_u32_leb(wasm, &mut pos);
                    assert_eq!(wasm[pos], 0x0b);
                    pos += 1;
                } else if flags == 3 {
                    assert_eq!(wasm[pos], 0x00);
                    pos += 1;
                } else {
                    panic!("unexpected elem segment flags {flags}");
                }
                let n = read_u32_leb(wasm, &mut pos);
                let mut indices = Vec::new();
                for _ in 0..n {
                    indices.push(read_u32_leb(wasm, &mut pos));
                }
                elems.push((flags, indices));
            }
        }
        pos = end;
    }
    (table.expect("table section"), elems)
}

#[test]
fn indirect_function_table_contains_only_address_taken_functions() {
    let with_indirect = r#"
target wasi 1

function @direct_a(%x : i32) -> i32 [binding=internal, no_inline=yes] {
  block ^entry:
    %r = binary add i32 %x, 1
    return i32 %r
}
function @direct_b(%x : i32) -> i32 [binding=internal, no_inline=yes] {
  block ^entry:
    %r = binary add i32 %x, 2
    return i32 %r
}
function @direct_c(%x : i32) -> i32 [binding=internal, no_inline=yes] {
  block ^entry:
    %r = binary add i32 %x, 3
    return i32 %r
}
function @cb_a(%x : i32) -> i32 [binding=internal, no_inline=yes] {
  block ^entry:
    %r = binary mul i32 %x, 5
    return i32 %r
}
function @cb_b(%x : i32) -> i32 [binding=internal, no_inline=yes] {
  block ^entry:
    %r = binary mul i32 %x, 7
    return i32 %r
}
function @dispatch(%flag : i1, %x : i32) -> i32 {
  block ^entry:
    %a = call i32 @direct_a(%x)
    %b = call i32 @direct_b(%a)
    %c = call i32 @direct_c(%b)
    %pa = addr @cb_a
    %pb = addr @cb_b
    %fn = select ptr %flag, %pa, %pb
    %d = call i32 %fn(%c) as (%arg : i32) -> i32
    return i32 %d
}
"#;
    let obj = compile(parse(with_indirect), 2, true, Threads::exactly(1)).unwrap();
    let mut module = Module::default();
    module.object("indirect.o", obj).unwrap();
    let linked = module
        .link(&Form {
            stack: 65536,
            target: Target::Wasi,
            command: false,
            shared: Shared::default(),
            features: None,
            exports: &[String::from("dispatch")],
            kept: &[],
        })
        .unwrap();
    let ((flags, min, max), elems) = inspect_table_and_elements(&linked);
    assert_eq!(flags, 1, "bounded table when not exported and not grown");
    assert_eq!(min, 3, "null slot 0 + 2 address-taken callbacks only");
    assert_eq!(max, Some(3));
    assert_eq!(elems.len(), 1);
    assert_eq!(elems[0].0, 0);
    assert_eq!(elems[0].1.len(), 2);

    let mut export_options = Options {
        target: Target::Wasi,
        wasm_stack_size: 65536,
        no_startfiles: true,
        exports: vec![ByteString::from_bytes(b"dispatch").unwrap()],
        ..Options::default()
    };
    export_options.wasm_link.export_table = true;
    let mut exported = Bytes::default();
    link_objects(&module.0.objects, &export_options, &mut exported).unwrap();
    let ((exp_flags, exp_min, exp_max), exp_elems) = inspect_table_and_elements(&exported.data);
    assert_eq!(exp_flags, 0, "exported table remains growable");
    assert_eq!(exp_min, 3);
    assert_eq!(exp_max, None);
    assert_eq!(exp_elems.len(), 1);
    assert_eq!(exp_elems[0].0, 0);
    assert_eq!(exp_elems[0].1.len(), 2);

    let direct_only = r#"
target wasi 1

function @helper(%x : i32) -> i32 [binding=internal, no_inline=yes] {
  block ^entry:
    %r = binary add i32 %x, 11
    return i32 %r
}
function @entry(%x : i32) -> i32 {
  block ^entry:
    %r = call i32 @helper(%x)
    return i32 %r
}
"#;
    let obj = compile(parse(direct_only), 2, true, Threads::exactly(1)).unwrap();
    let mut module = Module::default();
    module.object("direct.o", obj).unwrap();
    let linked = module
        .link(&Form {
            stack: 65536,
            target: Target::Wasi,
            command: false,
            shared: Shared::default(),
            features: None,
            exports: &[String::from("entry")],
            kept: &[],
        })
        .unwrap();
    let ((flags, min, max), elems) = inspect_table_and_elements(&linked);
    assert_eq!(flags, 1);
    assert_eq!(min, 1, "only null slot 0 when no function address is taken");
    assert_eq!(max, Some(1));
    assert!(
        elems.is_empty(),
        "no active elem segment when table has no entries"
    );

    // Function pointers stored only in static data (e.g. vtables) also reserve
    // compact table slots without pulling direct-only helpers into the table.
    let vtable_only = r#"
target wasi 1

function @direct_helper(%x : i32) -> i32 [binding=internal, no_inline=yes] {
  block ^entry:
    %r = binary add i32 %x, 1
    return i32 %r
}
function @vt_a(%x : i32) -> i32 [binding=internal, no_inline=yes] {
  block ^entry:
    %r = binary mul i32 %x, 9
    return i32 %r
}
function @vt_b(%x : i32) -> i32 [binding=internal, no_inline=yes] {
  block ^entry:
    %r = binary mul i32 %x, 13
    return i32 %r
}
global @vtable : obj<8x4> [storage=readonly] = {
  ptr addr @vt_a
  ptr addr @vt_b
}
function @invoke(%idx : i32, %x : i32) -> i32 {
  block ^entry:
    %h = call i32 @direct_helper(%x)
    %vp = addr @vtable
    %slot = index ptr %vp, %idx
    %fn = load ptr %slot
    %r = call i32 %fn(%h) as (%arg : i32) -> i32
    return i32 %r
}
"#;
    let obj = compile(parse(vtable_only), 2, true, Threads::exactly(1)).unwrap();
    let mut module = Module::default();
    module.object("vtable.o", obj).unwrap();
    let linked = module
        .link(&Form {
            stack: 65536,
            target: Target::Wasi,
            command: false,
            shared: Shared::default(),
            features: None,
            exports: &[String::from("invoke")],
            kept: &[],
        })
        .unwrap();
    let ((vt_flags, vt_min, vt_max), vt_elems) = inspect_table_and_elements(&linked);
    assert_eq!(vt_flags, 1);
    assert_eq!(vt_min, 3, "null slot 0 + 2 vtable functions only");
    assert_eq!(vt_max, Some(3));
    assert_eq!(vt_elems.len(), 1);
    assert_eq!(vt_elems[0].0, 0);
    assert_eq!(vt_elems[0].1.len(), 2);
}

#[test]
fn ref_func_uses_declarative_elem_and_table_grow_keeps_table_unbounded() {
    use super::super::{
        wasm_mir_h::{Relocation, RelocationKind},
        wasm_module_h::Signature,
        wasm_object_h::{ObjectChunk, ObjectFunction, ObjectSymbol},
    };

    // Build a minimal relocatable object with:
    //  func 0 (@target): () -> ()
    //  func 1 (@grow_and_ref): () -> () containing:
    //    ref.func @target ; drop ; ref.null func ; i32.const 1 ; table.grow 0 ; drop ; end
    let mut obj = Object {
        table_count: 1,
        memory_count: 1,
        types: vec![Signature::default()],
        declared_functions: vec![1, 0],
        ..Default::default()
    };

    let mut target_code = ObjectChunk::default();
    target_code.bytes.data = vec![0x00, 0x0b]; // 0 locals, end
    obj.functions.push(ObjectFunction {
        imported: false,
        code: target_code,
        name: ByteString::from_bytes(b"target").unwrap(),
        module: ByteString::new(),
        r#type: 0,
    });

    // Body: 0 locals | ref.func (0xd2) + 5-byte LEB | drop (0x1a)
    //       | ref.null func (0xd0 0x70) | i32.const 1 (0x41 0x01)
    //       | table.grow (0xfc 0x0f) + 5-byte LEB | drop (0x1a) | end (0x0b)
    let mut grow_code = ObjectChunk::default();
    grow_code.bytes.data = vec![
        0x00, // 0 local groups
        0xd2, 0x80, 0x80, 0x80, 0x80, 0x00, // ref.func @target (reloc at offset 2)
        0x1a, // drop
        0xd0, 0x70, // ref.null func
        0x41, 0x01, // i32.const 1
        0xfc, 0x0f, 0x80, 0x80, 0x80, 0x80, 0x00, // table.grow 0 (reloc at offset 14)
        0x1a, // drop
        0x0b, // end
    ];
    grow_code.relocations.push(Relocation {
        kind: RelocationKind::FunctionIndex,
        offset: 2,
        index: 0,
        addend: 0,
    });
    grow_code.relocations.push(Relocation {
        kind: RelocationKind::TableNumber,
        offset: 14,
        index: 2,
        addend: 0,
    });
    obj.functions.push(ObjectFunction {
        imported: false,
        code: grow_code,
        name: ByteString::from_bytes(b"grow_and_ref").unwrap(),
        module: ByteString::new(),
        r#type: 0,
    });

    obj.symbols.push(ObjectSymbol {
        kind: 0,
        flags: 0,
        name: ByteString::from_bytes(b"target").unwrap(),
        index: 0,
        offset: 0,
        size: 0,
    });
    obj.symbols.push(ObjectSymbol {
        kind: 0,
        flags: 0,
        name: ByteString::from_bytes(b"grow_and_ref").unwrap(),
        index: 1,
        offset: 0,
        size: 0,
    });
    obj.symbols.push(ObjectSymbol {
        kind: 5,
        flags: 0x10,
        name: ByteString::from_bytes(b"__indirect_function_table").unwrap(),
        index: 0,
        offset: 0,
        size: 0,
    });

    let options = Options {
        target: Target::Wasi,
        wasm_stack_size: 65536,
        no_startfiles: true,
        exports: vec![ByteString::from_bytes(b"grow_and_ref").unwrap()],
        ..Options::default()
    };
    let mut linked = Bytes::default();
    link_objects(&[obj], &options, &mut linked).unwrap();
    let ((flags, min, max), elems) = inspect_table_and_elements(&linked.data);
    assert_eq!(flags, 0, "table.grow keeps table[0] unbounded");
    assert_eq!(min, 1, "ref.func alone does not allocate a table[0] slot");
    assert_eq!(max, None);
    assert_eq!(elems.len(), 1);
    assert_eq!(
        elems[0].0, 3,
        "declarative elem segment declares ref.func target"
    );
    assert_eq!(elems[0].1.len(), 1);
}
