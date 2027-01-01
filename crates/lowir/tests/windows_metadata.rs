//! What only a COFF object states survives the text form, and the validator
//! refuses it where it means nothing.

use urc_common::compat::byte_string::ByteString;
use urc_lowir::lowir_program_h::Program;
use urc_lowir::lowir_text_reader_cpp::read_program_text;
use urc_lowir::lowir_text_writer_cpp::write_program;
use urc_lowir::lowir_validator_h::{Diagnostic, validate_constructed_program};

const TARGET: &str = "target windows_msvc 1\n";

const PROGRAM: &str = r#"declare global @"?imported@@3HA" [binding=strong, dll=import]

global @table [storage=readonly, binding=weak, dll=export] = {
  ptr addr prefix @"??_R4S@@6B@"
  ptr addr @"?f@S@@UEAAXXZ"
}
global @"??_R4S@@6B@" [storage=readonly, binding=weak] = {
  i32 addr @table
}
global @pointer : ptr [storage=readonly, section=".CRT$XCU", binding=internal, tls_for=@table, object_root=yes] = addr @"?f@S@@UEAAXXZ"

function @"?f@S@@UEAAXXZ"(%result : ptr [classes=result_after_this], %self : ptr) -> ptr [convention=win64, binding=strong, no_optimize=yes] {
  block ^eh.block:
    jump ^eh.block__1
  block ^eh.block__1:
    return ptr %result
}

linker_options " /DEFAULTLIB:\"a b.lib\" /EXPORT:?f@S@@UEAAXXZ"
"#;

fn read(source: &str) -> Result<Program, String> {
    let mut program = Program::new().unwrap();
    let mut error = ByteString::new();
    let text = ByteString::from_bytes(source.as_bytes()).unwrap();
    let name = ByteString::from_bytes(b"test.lowir").unwrap();
    match read_program_text(&mut program, &text, &name, &mut error) {
        Ok(true) => {}
        _ => return Err(String::from_utf8_lossy(error.as_bytes()).into_owned()),
    }
    let mut diagnostic = Diagnostic::default();
    if validate_constructed_program(&program, &mut diagnostic, true).unwrap() {
        Ok(program)
    } else {
        Err(String::from("invalid"))
    }
}

fn written(program: &Program) -> String {
    let mut out = ByteString::new();
    write_program(program, &mut out).unwrap();
    String::from_utf8(out.as_bytes().to_vec()).unwrap()
}

#[test]
fn windows_metadata_round_trips() {
    let program = read(&format!("{TARGET}\n{PROGRAM}")).unwrap();
    assert_eq!(
        program.linker_options,
        br#" /DEFAULTLIB:"a b.lib" /EXPORT:?f@S@@UEAAXXZ"#
    );
    let text = written(&program);
    for part in [
        "dll=import",
        "dll=export",
        "ptr addr prefix @\"??_R4S@@6B@\"",
        "i32 addr @table",
        "tls_for=@table",
        "classes=result_after_this",
        "no_optimize=yes",
        "^eh.block__1",
        "linker_options \" /DEFAULTLIB:\\\"a b.lib\\\"",
    ] {
        assert!(text.contains(part), "{part} is missing from\n{text}");
    }
    assert_eq!(written(&read(&text).unwrap()), text);
}

#[test]
fn misplaced_windows_metadata_is_refused() {
    for source in [
        "global @g : i32 [no_optimize=yes] = 0\n",
        "global @g : i32 [binding=internal, dll=export] = 0\n",
        "global @g : i32 [dll=both] = 0\n",
        "global @g = {\n  i8 1\n  ptr addr prefix @g\n}\n",
        "declare function @f(%a : ptr, %r : ptr [classes=result_address]) -> void [convention=win64]\n",
        "declare function @f(%r : ptr [classes=result_address]) -> void\n",
    ] {
        assert!(read(&format!("{TARGET}\n{source}")).is_err(), "{source}");
    }
    assert!(read("target linux 1\n\nlinker_options \" /x\"\n").is_err());
}
