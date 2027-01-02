//! The order of functions in an object.

use super::tests::frame_pair_program;
use super::*;

/// Windows names an address without debug information by the nearest symbol
/// before it, so the parts outlined of a function follow it.
#[test]
fn outlined_exception_parts_follow_their_function_on_windows() {
    let compile = |first: usize, target: Target| {
        let part = |owner: usize, k: usize| format!("__urc_eh${}${k}", first + owner);
        // (Symbols are numbered as the text first names them.)
        let (inner, late, seh) = (part(1, 0), part(0, 1), format!("__urc_seh${first}$filter"));
        let source = format!(
            r#"
function @first() -> void {{
  block ^entry:
    call void @{seh}()
    call void @{late}()
    return void
}}
function @second() -> void {{
  block ^entry:
    return void
}}
function @{inner}() -> void [binding=internal] {{
  block ^entry:
    return void
}}
function @{seh}() -> void [binding=internal] {{
  block ^entry:
    call void @{inner}()
    return void
}}
function @{late}() -> void [binding=internal] {{
  block ^entry:
    return void
}}
"#
        );
        let mut program = frame_pair_program(&source);
        program.target = target;
        let index = program
            .symbols
            .iter()
            .position(|symbol| program.spelling_bytes(symbol.name) == b"first")
            .unwrap();
        let mut error = ByteString::new();
        let mut out = ObjectFile::new().unwrap();
        let ok = compile_object(
            &mut program,
            &mut out,
            &mut error,
            None,
            (EhModel::Host, 0, false),
            (target, false, false),
            Default::default(),
        );
        assert!(ok.unwrap(), "{}", String::from_utf8_lossy(error.as_bytes()));
        let mut placed: Vec<(u64, String)> = out
            .symbols
            .iter()
            .filter(|symbol| symbol.size != 0)
            .map(|symbol| {
                let name = CStr::from_bytes_until_nul(&out.strings[symbol.name as usize..])
                    .unwrap()
                    .to_string_lossy()
                    .trim_start_matches('@')
                    .to_owned();
                (symbol.value, name)
            })
            .collect();
        placed.sort();
        let names: Vec<String> = placed.into_iter().map(|(_, name)| name).collect();
        (index, names, [seh, inner, late])
    };
    let (first, ..) = compile(0, Target::Linux);
    let (_, placed, [seh, inner, late]) = compile(first, Target::WindowsMsvc);
    let wanted = ["first", &seh, &inner, &late, "second"];
    assert_eq!(placed, wanted);
}

/// The code of each function named in `wanted`, compiled for Windows.
fn windows_code<const N: usize>(source: &str, wanted: [&str; N]) -> [Vec<u8>; N] {
    let mut program = frame_pair_program(source);
    program.target = Target::WindowsMsvc;
    let (mut out, mut error) = (ObjectFile::new().unwrap(), ByteString::new());
    let ok = compile_object(
        &mut program,
        &mut out,
        &mut error,
        None,
        (EhModel::Host, 2, false),
        (Target::WindowsMsvc, false, false),
        Default::default(),
    );
    assert!(ok.unwrap(), "{}", String::from_utf8_lossy(error.as_bytes()));
    wanted.map(|wanted| {
        let symbol = (out.symbols.iter())
            .find(|symbol| {
                let name = CStr::from_bytes_until_nul(&out.strings[symbol.name as usize..]);
                name.unwrap().to_bytes() == wanted.as_bytes()
            })
            .unwrap();
        let at = symbol.value as usize;
        out.sections[symbol.section as usize].bytes[at..at + symbol.size as usize].to_vec()
    })
}

/// A caller of Windows' convention relies on `xmm14` and `xmm15`, with which
/// the emitter works elsewhere. Where others are free it saves neither, and a
/// function takes no room for what it does not save.
#[test]
fn windows_functions_save_no_vector_register_for_the_emitter() {
    let source = r#"
declare function @other(%arg0 : f64) -> f64 [convention=win64]
function @wide(%x : f32) -> i64 [convention=win64] {
  block ^entry:
    %r = convert fptoui i64 f32 %x
    return i64 %r
}
function @twice(%a : f64, %b : f64) -> f64 [convention=win64] {
  block ^entry:
    %d = binary sub f64 %a, %b
    %r = call f64 @other(%d)
    %s = binary sub f64 %r, 1
    return f64 %s
}
"#;
    let [wide, twice] = windows_code(source, ["wide", "twice"]);
    // cvttss2si reads the argument in place, so nothing touches the stack.
    assert!(!(wide.windows(3)).any(|at| at == [0x48, 0x83, 0xec] || at == [0x48, 0x81, 0xec]));
    // sub rsp, 40: the callee's 32 bytes, and 8 that align the stack.
    assert_eq!(twice[..4], [0x48, 0x83, 0xec, 0x28]);
}

/// Windows' convention preserves `rdi` and `rsi`, so a value stays in one over
/// a call, and a function whose last act is a call needs no frame.
#[test]
fn windows_functions_keep_values_and_end_in_a_jump() {
    let source = r#"
declare function @other(%arg0 : i32) -> i32 [convention=win64]
function @both(%a : i32, %b : i32) -> i32 [convention=win64] {
  block ^entry:
    %x = call i32 @other(%a)
    %y = call i32 @other(%b)
    %s = binary add i32 %x, %y
    return i32 %s
}
declare function @elsewhere(%arg0 : i32) -> i32
function @mixed(%a : i32, %b : i32) -> i32 [convention=win64] {
  block ^entry:
    %x = call i32 @elsewhere(%a)
    %y = binary add i32 %x, %b
    %r = call i32 @elsewhere(%y)
    return i32 %r
}
function @last(%a : i32) -> i32 [convention=win64] {
  block ^entry:
    %r = call i32 @other(%a)
    return i32 %r
}
"#;
    let [both, last, mixed] = windows_code(source, ["both", "last", "mixed"]);
    // push rsi; push rbx; sub rsp, 40
    assert_eq!(both[..6], [0x56, 0x53, 0x48, 0x83, 0xec, 0x28]);
    // jmp other
    assert_eq!((last.len(), last[0]), (5, 0xe9));
    // push rdi; push rsi; push rbx: a call of the other convention changes
    // `rdi` and `rsi`, and returns here for their sake.
    assert_eq!(mixed[..3], [0x57, 0x56, 0x53]);
    assert!(!mixed.contains(&0xe9));
}

/// A section of a COFF file, as a linker reads it.
struct CoffPart {
    name: String,
    /// One of several definitions, or one the linker may drop.
    comdat: bool,
    /// The COMDAT selection, and the section it goes with when it is
    /// associative.
    selection: u8,
    leader: usize,
}

fn coff_parts(file: &[u8]) -> Vec<CoffPart> {
    let half = |at: usize| usize::from(u16::from_le_bytes([file[at], file[at + 1]]));
    let word = |at: usize| u32::from_le_bytes(file[at..at + 4].try_into().unwrap()) as usize;
    let (count, symbols) = (half(2), word(8));
    let names = symbols + word(12) * 18;
    let text = |at: usize, most: usize| {
        let bytes = &file[at..(at + most).min(file.len())];
        let end = bytes.iter().position(|&byte| byte == 0);
        String::from_utf8_lossy(&bytes[..end.unwrap_or(most)]).into_owned()
    };
    let mut parts: Vec<CoffPart> = (0..count)
        .map(|k| {
            let at = 20 + k * 40;
            let short = text(at, 8);
            CoffPart {
                name: match short.strip_prefix('/') {
                    Some(far) => text(names + far.parse::<usize>().unwrap(), 64),
                    None => short,
                },
                comdat: word(at + 36) & 0x1000 != 0,
                selection: 0,
                leader: 0,
            }
        })
        .collect();
    let mut k = 0;
    while k < word(12) {
        let at = symbols + k * 18;
        let (section, class, more) = (half(at + 12), file[at + 16], usize::from(file[at + 17]));
        // A static symbol at the start with a further record defines a section.
        if class == 3 && more != 0 && word(at + 8) == 0 {
            let part = &mut parts[section - 1];
            (part.leader, part.selection) = (half(at + 18 + 12), file[at + 18 + 14]);
        }
        k += 1 + more;
    }
    parts
}

/// With a section per function, Microsoft's linkers drop and fold any
/// function, so each is a COMDAT with its unwind tables beside it. One that
/// moves nothing has none: the system takes it for a leaf.
#[test]
fn windows_linkers_can_drop_and_fold_each_function() {
    use crate::coff_object_writer_cpp::{CoffLinker, encode_coff_object};
    let source = r#"
declare function @other() -> i32
function @strong() -> i32 {
  block ^entry:
    %r = call i32 @other()
    %s = binary add i32 %r, 1
    return i32 %s
}
function @local() -> i32 [binding=internal, no_inline=yes] {
  block ^entry:
    %r = call i32 @other()
    %s = binary add i32 %r, 2
    return i32 %s
}
function @leaf() -> i32 {
  block ^entry:
    return i32 3
}
function @user() -> i32 {
  block ^entry:
    %r = call i32 @local()
    %s = binary add i32 %r, 4
    return i32 %s
}
"#;
    let parts = |function_sections: bool| {
        let mut program = frame_pair_program(source);
        program.target = Target::WindowsMsvc;
        let (mut out, mut error) = (ObjectFile::new().unwrap(), ByteString::new());
        let ok = compile_object(
            &mut program,
            &mut out,
            &mut error,
            None,
            (EhModel::Host, 2, false),
            (Target::WindowsMsvc, false, function_sections),
            Default::default(),
        );
        assert!(ok.unwrap(), "{}", String::from_utf8_lossy(error.as_bytes()));
        let mut file = Vec::new();
        assert!(encode_coff_object(&out, CoffLinker::Microsoft, &mut file, &mut error).unwrap());
        coff_parts(&file)
    };
    let of = |parts: &[CoffPart], kind: &str| -> Vec<usize> {
        (0..parts.len())
            .filter(|&k| parts[k].name.split('$').next() == Some(kind))
            .collect()
    };
    let apart = parts(true);
    // (An empty ".text" may come first.)
    let functions: Vec<usize> = of(&apart, ".text")
        .into_iter()
        .filter(|&k| apart[k].comdat)
        .collect();
    assert_eq!(functions.len(), 4);
    for &k in &functions {
        assert_eq!(apart[k].selection, 1, "no second definition is allowed");
    }
    for kind in [".pdata", ".xdata"] {
        let tables = of(&apart, kind);
        assert_eq!(tables.len(), 3, "{kind}");
        for k in tables {
            let table = &apart[k];
            assert!(table.comdat, "{kind}");
            assert_eq!(table.selection, 5, "{kind} goes with its function");
            assert!(functions.contains(&(table.leader - 1)), "{kind}");
        }
    }
    // In one section there is nothing to choose between.
    let together = parts(false);
    assert!(together.iter().all(|part| !part.comdat));
}
