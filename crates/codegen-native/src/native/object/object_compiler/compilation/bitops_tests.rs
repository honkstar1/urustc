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
