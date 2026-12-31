use super::*;
use crate::optimizer_h::{OptimizerOptions, optimize_program};

fn compile_lowir_o3(source: &str, run_opt: bool) -> ObjectFile {
    let mut program = Program::new().unwrap();
    let mut error = ByteString::new();
    let text = ByteString::from_bytes(source.as_bytes()).unwrap();
    let name = ByteString::from_bytes(b"bitops_bulk.lowir").unwrap();
    assert!(
        matches!(
            read_program_text(&mut program, &text, &name, &mut error),
            Ok(true)
        ),
        "{}",
        String::from_utf8_lossy(error.as_bytes())
    );
    if run_opt {
        let mut opts = OptimizerOptions {
            level: 3,
            ..Default::default()
        };
        opts.configure_target(Target::Linux);
        optimize_program(&mut program, &opts, None).unwrap();
    }
    let mut out = ObjectFile::new().unwrap();
    let ok = compile_object(
        &mut program,
        &mut out,
        &mut error,
        None,
        (EhModel::Host, 3, true),
        (Target::Linux, true, false),
        X86CodeOptions::default(),
    )
    .unwrap();
    assert!(ok, "{}", String::from_utf8_lossy(error.as_bytes()));
    out
}

fn sym_bytes<'a>(out: &'a ObjectFile, want: &[u8]) -> &'a [u8] {
    let text = out
        .sections
        .iter()
        .find(|s| s.kind == SectionKind::Text)
        .expect(".text missing");
    let sym = out
        .symbols
        .iter()
        .find(|s| {
            CStr::from_bytes_until_nul(&out.strings[s.name as usize..])
                .unwrap()
                .to_bytes()
                == want
        })
        .unwrap_or_else(|| panic!("missing symbol {}", String::from_utf8_lossy(want)));
    &text.bytes[sym.value as usize..(sym.value + sym.size) as usize]
}

fn has_subslice(haystack: &[u8], needle: &[u8]) -> bool {
    haystack.windows(needle.len()).any(|w| w == needle)
}

#[test]
fn popcnt_tzcnt_lzcnt_emit_hardware_opcodes_and_preserve_zero_semantics() {
    let source = r#"
function @pop32(%x : u32) -> u32 [no_inline=yes] {
  block ^entry:
    %c = unary popcount u32 %x
    return u32 %c
}
function @pop64(%x : i64) -> u32 [no_inline=yes] {
  block ^entry:
    %c = unary popcount i64 %x
    %t = convert trunc u32 i64 %c
    return u32 %t
}
function @tz32(%x : u32) -> u32 [no_inline=yes] {
  block ^entry:
    %c = unary tzcnt u32 %x
    return u32 %c
}
function @tz64(%x : i64) -> u32 [no_inline=yes] {
  block ^entry:
    %c = unary tzcnt i64 %x
    %t = convert trunc u32 i64 %c
    return u32 %t
}
function @lz32(%x : u32) -> u32 [no_inline=yes] {
  block ^entry:
    %c = unary lzcnt u32 %x
    return u32 %c
}
function @lz64(%x : i64) -> u32 [no_inline=yes] {
  block ^entry:
    %c = unary lzcnt i64 %x
    %t = convert trunc u32 i64 %c
    return u32 %t
}
function @clz64_portable(%x : i64) -> u32 [no_inline=yes] {
  block ^entry:
    %c = unary clz i64 %x
    %t = convert trunc u32 i64 %c
    return u32 %t
}
function @tz_zero_const() -> u32 [no_inline=yes] {
  block ^entry:
    %c = unary tzcnt u32 0
    return u32 %c
}
function @lz_zero_const64() -> i64 [no_inline=yes] {
  block ^entry:
    %c = unary lzcnt i64 0
    return i64 %c
}
function @tz64_can_be_64(%x : i64) -> i1 [no_inline=yes] {
  block ^entry:
    %c = unary tzcnt i64 %x
    %eq = cmp eq i64 %c, 64
    return i1 %eq
}
function @lz32_can_be_32(%x : u32) -> i1 [no_inline=yes] {
  block ^entry:
    %c = unary lzcnt u32 %x
    %eq = cmp eq u32 %c, 32
    return i1 %eq
}
"#;
    let out = compile_lowir_o3(source, true);

    // 32-bit and 64-bit popcnt: F3 0F B8 /r and F3 48 0F B8 /r
    assert!(has_subslice(sym_bytes(&out, b"pop32"), &[0xf3, 0x0f, 0xb8]));
    assert!(has_subslice(
        sym_bytes(&out, b"pop64"),
        &[0xf3, 0x48, 0x0f, 0xb8]
    ));

    // 32-bit and 64-bit tzcnt: F3 0F BC /r and F3 48 0F BC /r
    assert!(has_subslice(sym_bytes(&out, b"tz32"), &[0xf3, 0x0f, 0xbc]));
    assert!(has_subslice(
        sym_bytes(&out, b"tz64"),
        &[0xf3, 0x48, 0x0f, 0xbc]
    ));

    // 32-bit and 64-bit lzcnt: F3 0F BD /r and F3 48 0F BD /r, WITHOUT xor $31/$63
    let lz32 = sym_bytes(&out, b"lz32");
    assert!(has_subslice(lz32, &[0xf3, 0x0f, 0xbd]), "{lz32:02x?}");
    assert!(!has_subslice(lz32, &[0x83, 0xf0, 0x1f]), "{lz32:02x?}");
    let lz64 = sym_bytes(&out, b"lz64");
    assert!(has_subslice(lz64, &[0xf3, 0x48, 0x0f, 0xbd]), "{lz64:02x?}");
    assert!(!has_subslice(lz64, &[0x83, 0xf0, 0x3f]), "{lz64:02x?}");
    assert!(
        !has_subslice(lz64, &[0x48, 0x83, 0xf0, 0x3f]),
        "{lz64:02x?}"
    );

    // Portable clz still emits BSR (0F BD without F3) + XOR $63.
    let clz_port = sym_bytes(&out, b"clz64_portable");
    assert!(
        has_subslice(clz_port, &[0x48, 0x0f, 0xbd]),
        "{clz_port:02x?}"
    );
    assert!(!has_subslice(clz_port, &[0xf3, 0x48, 0x0f, 0xbd]));

    // Constant folding on 0 returns operand width (32 and 64): `movl $32/$64, %eax; ret`.
    assert_eq!(
        sym_bytes(&out, b"tz_zero_const"),
        &[0xb8, 32, 0, 0, 0, 0xc3]
    );
    assert_eq!(
        sym_bytes(&out, b"lz_zero_const64"),
        &[0xb8, 64, 0, 0, 0, 0xc3]
    );

    // `value_simplify` must know `tzcnt` / `lzcnt` can return 64 / 32 on zero
    // (must NOT fold `tzcnt(x) == 64` or `lzcnt(x) == 32` to `xor %eax, %eax`).
    let eq64 = sym_bytes(&out, b"tz64_can_be_64");
    assert!(has_subslice(eq64, &[0xf3, 0x48, 0x0f, 0xbc]), "{eq64:02x?}");
    let eq32 = sym_bytes(&out, b"lz32_can_be_32");
    assert!(has_subslice(eq32, &[0xf3, 0x0f, 0xbd]), "{eq32:02x?}");
}

#[test]
fn variable_rotates_fold_across_u8_u16_u32_i64_and_negated_counts() {
    let source = r#"
function @rotl8(%x : u8, %s : u32) -> u8 [no_inline=yes] {
  block ^entry:
    %st = convert trunc u8 u32 %s
    %sm = binary and u8 %st, 7
    %sub = binary sub u8 8, %sm
    %rm = binary and u8 %sub, 7
    %l = binary shl u8 %x, %sm
    %r = binary ushr u8 %x, %rm
    %o = binary or u8 %l, %r
    return u8 %o
}
function @rotr16(%x : u16, %s : u32) -> u16 [no_inline=yes] {
  block ^entry:
    %st = convert trunc u16 u32 %s
    %sm = binary and u16 %st, 15
    %sub = binary sub u16 16, %sm
    %rm = binary and u16 %sub, 15
    %r = binary ushr u16 %x, %sm
    %l = binary shl u16 %x, %rm
    %o = binary or u16 %r, %l
    return u16 %o
}
function @rotl32(%x : u32, %s : u32) -> u32 [no_inline=yes] {
  block ^entry:
    %sm = binary and u32 %s, 31
    %sub = binary sub u32 32, %sm
    %rm = binary and u32 %sub, 31
    %l = binary shl u32 %x, %sm
    %r = binary ushr u32 %x, %rm
    %o = binary or u32 %l, %r
    return u32 %o
}
function @rotr64(%x : i64, %s : u32) -> i64 [no_inline=yes] {
  block ^entry:
    %sz = convert zext i64 u32 %s
    %sm = binary and i64 %sz, 63
    %sub = binary sub i64 64, %sm
    %rm = binary and i64 %sub, 63
    %r = binary ushr i64 %x, %sm
    %l = binary shl i64 %x, %rm
    %o = binary or i64 %r, %l
    return i64 %o
}
function @rotl64_neg(%x : i64, %s : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %neg = unary neg i64 %s
    %rm = binary and i64 %neg, 63
    %l = binary shl i64 %x, %s
    %r = binary ushr i64 %x, %rm
    %o = binary or i64 %l, %r
    return i64 %o
}
function @rotr64_mem_u8(%x : i64, %sp : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %s = load u8 %sp
    %sz = convert zext i64 u8 %s
    %sm = binary and i64 %sz, 63
    %sub = binary sub i64 64, %sm
    %rm = binary and i64 %sub, 63
    %r = binary ushr i64 %x, %sm
    %l = binary shl i64 %x, %rm
    %o = binary or i64 %r, %l
    return i64 %o
}
"#;
    for run_opt in [false, true] {
        let out = compile_lowir_o3(source, run_opt);

        // u8 rotate_left: `rolb %cl, %al` (D2 C0)
        let r8 = sym_bytes(&out, b"rotl8");
        assert!(has_subslice(r8, &[0xd2, 0xc0]), "opt={run_opt}: {r8:02x?}");
        assert!(r8.len() <= 14, "opt={run_opt}: {r8:02x?}");

        // u16 rotate_right: `rorw %cl, %ax` (66 D3 C8)
        let r16 = sym_bytes(&out, b"rotr16");
        assert!(
            has_subslice(r16, &[0x66, 0xd3, 0xc8]),
            "opt={run_opt}: {r16:02x?}"
        );
        assert!(r16.len() <= 14, "opt={run_opt}: {r16:02x?}");

        // u32 rotate_left: `roll %cl, %eax` (D3 C0)
        let r32 = sym_bytes(&out, b"rotl32");
        assert!(
            has_subslice(r32, &[0xd3, 0xc0]),
            "opt={run_opt}: {r32:02x?}"
        );
        assert!(r32.len() <= 10, "opt={run_opt}: {r32:02x?}");

        // i64 rotate_right: `rorq %cl, %rax` (48 D3 C8)
        let r64 = sym_bytes(&out, b"rotr64");
        assert!(
            has_subslice(r64, &[0x48, 0xd3, 0xc8]),
            "opt={run_opt}: {r64:02x?}"
        );
        assert!(r64.len() <= 12, "opt={run_opt}: {r64:02x?}");

        // i64 rotate_left with (-s) & 63: `rolq %cl, %rax` (48 D3 C0)
        let r64n = sym_bytes(&out, b"rotl64_neg");
        assert!(
            has_subslice(r64n, &[0x48, 0xd3, 0xc0]),
            "opt={run_opt}: {r64n:02x?}"
        );
        assert!(r64n.len() <= 12, "opt={run_opt}: {r64n:02x?}");

        // Folded narrow `u8` memory shift count must emit a 1-byte `movzbl (%rsi), %ecx`
        // (0F B6 0E), never an 8-byte OOB `movq (%rsi), %rcx` (48 8B 0E).
        let r64m = sym_bytes(&out, b"rotr64_mem_u8");
        assert!(
            has_subslice(r64m, &[0x0f, 0xb6, 0x0e]),
            "opt={run_opt}: {r64m:02x?}"
        );
        assert!(
            !has_subslice(r64m, &[0x48, 0x8b, 0x0e]),
            "opt={run_opt}: {r64m:02x?}"
        );
        assert!(
            has_subslice(r64m, &[0x48, 0xd3, 0xc8]),
            "opt={run_opt}: {r64m:02x?}"
        );
    }
}

#[test]
fn avx2_functions_copy_and_clear_32_bytes_at_once() {
    let source = r#"
function @copy_24(%to : ptr, %from : ptr) -> void [avx2=yes, no_inline=yes] {
  block ^entry:
    copyobj 24x8 %from, %to
    return void
}
function @copy_56(%to : ptr, %from : ptr) -> void [avx2=yes, no_inline=yes] {
  block ^entry:
    copyobj 56x8 %from, %to
    return void
}
function @copy_496(%to : ptr, %from : ptr) -> void [avx2=yes, no_inline=yes] {
  block ^entry:
    copyobj 496x8 %from, %to
    return void
}
function @clear_80(%to : ptr) -> void [avx2=yes, no_inline=yes] {
  block ^entry:
    zeroinit 80x8 %to
    return void
}
function @clear_words(%to : ptr) -> void [avx2=yes, no_inline=yes] {
  block ^entry:
    store i64 0, %to
    %p8 = index u8 %to, 8
    store i64 0, %p8
    %p16 = index u8 %to, 16
    store i64 0, %p16
    %p24 = index u8 %to, 24
    store i64 0, %p24
    return void
}
function @without(%to : ptr, %from : ptr) -> void [no_inline=yes] {
  block ^entry:
    copyobj 64x8 %from, %to
    return void
}
"#;
    let out = compile_lowir_o3(source, false);
    let count = |name: &str, pattern: [u8; 3]| {
        let code = sym_bytes(&out, name.as_bytes());
        code.windows(3).filter(|w| *w == pattern).count()
    };
    // (Loads and stores of 32 bytes and of 16, and how often the upper halves
    // are cleared. 496 bytes are a loop over 64 and a rest of 48.)
    for (name, wide, narrow, clears) in [
        ("copy_24", [0, 0], [1, 1], 0),
        ("copy_56", [1, 1], [1, 1], 1),
        ("copy_496", [3, 3], [1, 1], 1),
        ("clear_80", [0, 2], [0, 1], 1),
        ("clear_words", [0, 1], [0, 0], 1),
        ("without", [0, 0], [0, 0], 0),
    ] {
        for (k, op) in [0x10, 0x11].into_iter().enumerate() {
            assert_eq!(count(name, [0xc5, 0xfc, op]), wide[k], "{name} {op:x}");
            assert_eq!(count(name, [0xc5, 0xf8, op]), narrow[k], "{name} {op:x}");
        }
        assert_eq!(count(name, [0xc5, 0xf8, 0x77]), clears, "{name}");
    }
}
