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
