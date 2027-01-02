use super::{body_of, optimize, parse_program};
use crate::optimizer_h::OptimizerStats;
use crate::passes_h::with_function_context;
use crate::value_simplify_cpp::SIMPLIFY_VALUES;

fn finishes(source: &str) {
    let mut program = parse_program(source);
    let mut stats = OptimizerStats::default();
    with_function_context(&mut program, 0, &mut stats, 3, |c| {
        assert!(
            (SIMPLIFY_VALUES.run)(c).unwrap(),
            "nothing done in {source}"
        );
        c.version += 1;
        assert!(
            !(SIMPLIFY_VALUES.run)(c).unwrap(),
            "work left over in {source}"
        );
    });
}

#[test]
fn a_run_of_simplification_leaves_nothing_to_a_second_one() {
    // The remainder is a mask, which joins the mask before it.
    finishes(
        "
function @rest(%x : i32) -> i32 {
  block ^entry:
    %m = binary and i32 %x, 1023
    %r = binary mod i32 %m, 8
    return i32 %r
}",
    );
    // The part that is read is below two others.
    finishes(
        "
function @part(%a : u8, %b : u8, %c : u8) -> u8 {
  block ^entry:
    %a8 = convert zext i64 u8 %a
    %b8 = convert zext i64 u8 %b
    %c8 = convert zext i64 u8 %c
    %b1 = binary shl i64 %b8, 8
    %c2 = binary shl i64 %c8, 16
    %two = binary or i64 %a8, %b1
    %all = binary or i64 %two, %c2
    %r = convert trunc u8 i64 %all
    return u8 %r
}",
    );
    // The product has the order of operands that every product gets.
    finishes(
        "
function @both(%x : i32, %y : i32, %out : ptr) -> i32 {
  block ^entry:
    %r = binary mod i32 %x, %y
    %q = binary div i32 %x, %y
    store i32 %q, %out
    return i32 %r
}",
    );
    // The test names its value directly from the start.
    finishes(
        "
function @choice(%x : i32) -> i64 {
  block ^entry:
    %unused = binary add i32 %x, 0
    %some = cmp uge i32 %x, 5
    return i64 %some
}",
    );
}

/// Both numbers lie just above the middle of two `f32`, and lose that with a
/// step through an `f64`.
#[test]
fn a_known_integer_is_rounded_once() {
    for (op, integer, rounded) in [
        ("uitofp", "9223372586610589697", "9223373136366403584"),
        ("sitofp", "4611686293305294849", "4611686568183201792"),
    ] {
        let text = optimize(&format!(
            "
function @known() -> f32 {{
  block ^entry:
    %r = convert {op} f32 i64 {integer}
    return f32 %r
}}"
        ));
        assert!(text.contains(rounded), "{op} {integer} gives {text}");
    }
}

#[test]
fn copies_as_wide_as_a_register_are_loads_and_stores() {
    let source = r#"
declare function @memcpy(%dst : ptr, %src : ptr, %n : i64) -> ptr [unwind=no, linkage=c]

function @copy8_forward(%dst : ptr, %src : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %r = call ptr @memcpy(%dst, %src, 8)
    %v = load i64 %dst
    return i64 %v
}

function @copy4_forward(%dst : ptr, %src : ptr) -> u32 [no_inline=yes] {
  block ^entry:
    %r = call ptr @memcpy(%dst, %src, 4)
    %v = load u32 %dst
    return u32 %v
}
"#;
    let output = optimize(source);

    let copy8 = body_of(&output, "copy8_forward");
    assert!(
        !copy8.contains("call ptr @memcpy")
            && !copy8.contains("copyobj")
            && copy8.matches("load i64").count() == 1
            && copy8.matches("store i64").count() == 1,
        "expected 8-byte dynamic @memcpy to specialize to load+store and forward reload:\n{copy8}"
    );

    let copy4 = body_of(&output, "copy4_forward");
    assert!(
        !copy4.contains("call ptr @memcpy")
            && !copy4.contains("copyobj")
            && copy4.matches("load u32").count() == 1
            && copy4.matches("store u32").count() == 1,
        "expected 4-byte dynamic @memcpy to specialize to load+store and forward reload:\n{copy4}"
    );
}

#[test]
fn search_loop_unrolls_64bit_usize_induction_variable() {
    let source = r#"
function @search_usize_ult(%a : ptr, %b : ptr, %n : i64, %key : u32) -> i32 [no_inline=yes] {
  block ^entry:
    %empty = cmp eq i64 %n, 0
    branch %empty, ^miss, ^loop

  block ^loop:
    %i = phi i64 [^entry: 0, ^latch: %next]
    %pa = index u32 %a, %i
    %va = load u32 %pa
    %nz = cmp ne u32 %va, 0
    branch %nz, ^guard, ^latch

  block ^guard:
    %pb = index u32 %b, %i
    %vb = load u32 %pb
    %eq = cmp eq u32 %vb, %key
    branch %eq, ^hit, ^latch

  block ^latch:
    %next = binary add i64 %i, 1
    %more = cmp ult i64 %next, %n
    branch %more, ^loop, ^miss

  block ^hit:
    return i32 1

  block ^miss:
    return i32 0
}

function @search_i64_lt(%a : ptr, %b : ptr, %n : i64, %key : u32) -> i32 [no_inline=yes] {
  block ^entry:
    %pos = cmp gt i64 %n, 0
    branch %pos, ^loop, ^miss

  block ^loop:
    %i = phi i64 [^entry: 0, ^latch: %next]
    %pa = index u32 %a, %i
    %va = load u32 %pa
    %nz = cmp ne u32 %va, 0
    branch %nz, ^guard, ^latch

  block ^guard:
    %pb = index u32 %b, %i
    %vb = load u32 %pb
    %eq = cmp eq u32 %vb, %key
    branch %eq, ^hit, ^latch

  block ^latch:
    %next = binary add i64 %i, 1
    %more = cmp lt i64 %next, %n
    branch %more, ^loop, ^miss

  block ^hit:
    return i32 1

  block ^miss:
    return i32 0
}
"#;
    let output = optimize(source);
    for name in ["search_usize_ult", "search_i64_lt"] {
        let body = body_of(&output, name);
        assert!(
            body.matches("load u32").count() >= 8,
            "expected 64-bit search loop @{name} to unroll 4-wide (4*2 + 2 tail loads):\n{body}"
        );
        assert!(
            !body.contains("convert zext i64 i64") && !body.contains("convert sext i64 i64"),
            "must not emit identity 64->64 integer conversions in @{name}:\n{body}"
        );
    }
}

#[test]
fn a_count_of_bits_stays_behind_its_test() {
    // The loop does not change the count, but a program may run the instruction
    // only where its test found the processor to have it.
    let output = optimize(
        r#"
function @looped(%n : i64, %y : i64, %has : i1, %p : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^each
  block ^each:
    %i = phi i64 [^entry: 0, ^next: %i1]
    %sum = phi i64 [^entry: 0, ^next: %sum1]
    %at = index i64 %p, %i
    %v = load volatile i64 %at
    branch %has, ^with, ^next
  block ^with:
    %c = unary popcount i64 %y
    jump ^next
  block ^next:
    %k = phi i64 [^each: 1000, ^with: %c]
    %a = binary add i64 %sum, %k
    %sum1 = binary add i64 %a, %v
    %i1 = binary add i64 %i, 1
    %more = cmp ult i64 %i1, %n
    branch %more, ^each, ^done
  block ^done:
    return i64 %sum1
}
function @chosen(%y : i64, %has : i1) -> i64 [no_inline=yes] {
  block ^entry:
    branch %has, ^with, ^join
  block ^with:
    %c = unary popcount i64 %y
    jump ^join
  block ^join:
    %k = phi i64 [^entry: 7, ^with: %c]
    return i64 %k
}
"#,
    );
    for name in ["looped", "chosen"] {
        let body = body_of(&output, name);
        assert!(!body.contains("select"), "{body}");
        let entry = body.split("block ^").nth(1).unwrap();
        assert!(!entry.contains("popcount"), "{body}");
        assert!(entry.contains("branch %has"), "{body}");
        assert!(body.contains("popcount"), "{body}");
    }
}
