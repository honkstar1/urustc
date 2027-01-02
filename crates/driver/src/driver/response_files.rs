//! `@file` arguments, read and split as Clang does it, and the choice of the
//! driver mode, which picks the quoting rules.

use crate::compat::{byte_string::ByteString, vector};
use crate::failure::Failure;

/// Whether the command line is a `cl` one: by the last `--driver-mode=`, or
/// else by the name of the program, as in `clang-cl.exe` and `urc-cl`.
pub fn cl_mode(program: &[u8], args: &[ByteString]) -> bool {
    if let Some(mode) = args
        .iter()
        .rev()
        .find_map(|arg| arg.as_bytes().strip_prefix(b"--driver-mode="))
    {
        return mode == b"cl";
    }
    let start = program
        .iter()
        .rposition(|&c| c == b'/' || c == b'\\')
        .map_or(0, |i| i + 1);
    let mut name = program[start..].to_ascii_lowercase();
    if name.ends_with(b".exe") {
        name.truncate(name.len() - 4);
    }
    name == b"cl" || name.ends_with(b"-cl")
}

/// Whether the command line is a `cl` one, and its arguments with the response
/// files read. As in Clang, a file may choose the mode too; it is then read
/// with that mode's quoting.
pub fn command_line(
    program: &[u8],
    args: Vec<ByteString>,
) -> Result<(bool, Vec<ByteString>), Failure> {
    let cl = cl_mode(program, &args);
    let original = vector::copy_strings(&args)?;
    let expanded = expand(args, cl)?;
    let chosen = cl_mode(program, &expanded);
    if chosen == cl {
        return Ok((cl, expanded));
    }
    Ok((chosen, expand(original, chosen)?))
}

/// Whether the command line, the program's name first, asks for a precompiled
/// header to be written.
pub fn writes_precompiled_header(words: impl Iterator<Item = std::ffi::OsString>) -> bool {
    let mut words = words.map(|word| ByteString::from_bytes(word.as_encoded_bytes()));
    let Some(Ok(program)) = words.next() else {
        return false;
    };
    let Ok(args) = words.collect::<Result<Vec<_>, _>>() else {
        return false;
    };
    // A failure is reported when the compile reads the file again.
    let Ok((cl, args)) = command_line(program.as_bytes(), args) else {
        return false;
    };
    if cl {
        let create = |arg: &ByteString| matches!(arg.as_bytes(), [b'/' | b'-', b'Y', b'c', ..]);
        return args.iter().any(create);
    }
    let header = |pair: &[ByteString]| {
        pair[0].as_bytes() == b"-x" && matches!(pair[1].as_bytes(), b"c++-header" | b"c-header")
    };
    args.windows(2).any(header)
}

/// `args` with every `@file` that names a readable file replaced by the
/// arguments in it. Names are relative to the working directory, and a name
/// of no file stays as it is.
pub fn expand(args: Vec<ByteString>, windows_quoting: bool) -> Result<Vec<ByteString>, Failure> {
    if !args.iter().any(|arg| arg.as_bytes().starts_with(b"@")) {
        return Ok(args);
    }
    let mut out = Vec::new();
    let mut open = Vec::new();
    for arg in &args {
        expand_into(arg.as_bytes(), windows_quoting, &mut open, &mut out)?;
    }
    Ok(out)
}

fn expand_into(
    arg: &[u8],
    windows_quoting: bool,
    open: &mut Vec<std::path::PathBuf>,
    out: &mut Vec<ByteString>,
) -> Result<(), Failure> {
    let file = arg
        .strip_prefix(b"@")
        .and_then(path_of)
        .filter(|path| path.is_file());
    let Some(path) = file else {
        vector::push(out, ByteString::from_bytes(arg)?)?;
        return Ok(());
    };
    let resolved = std::fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
    if open.contains(&resolved) {
        return Err(failure(b"recursive expansion of response file ", arg)?);
    }
    let Ok(bytes) = std::fs::read(&path) else {
        return Err(failure(b"cannot read response file ", arg)?);
    };
    let Some(text) = decode(bytes) else {
        return Err(failure(b"invalid UTF-16 in response file ", arg)?);
    };
    let words = if windows_quoting {
        split_windows(&text)
    } else {
        split_gnu(&text)
    };
    open.push(resolved);
    for word in words {
        expand_into(&word, windows_quoting, open, out)?;
    }
    open.pop();
    Ok(())
}

/// The command line to record in an object, as a tool needs it that compiles
/// `source` again: the arguments without the source, which is recorded beside
/// them. Only the response files that name the source are written out.
pub fn recorded_command(program: &[u8], args: Vec<ByteString>, source: &[u8]) -> Vec<u8> {
    let windows_quoting = vector::copy_strings(&args)
        .ok()
        .and_then(|args| command_line(program, args).ok())
        .is_some_and(|(cl, _)| cl);
    let mut words = Vec::new();
    for arg in &args {
        without_source(arg.as_bytes(), windows_quoting, source, 0, &mut words);
    }
    let words: Vec<_> = words.iter().map(|word| quoted(word)).collect();
    words.join(&b' ')
}

/// Appends `arg` to `out`, a response file as such unless it names the source.
/// Says whether it did.
fn without_source(
    arg: &[u8],
    windows_quoting: bool,
    source: &[u8],
    depth: usize,
    out: &mut Vec<Vec<u8>>,
) -> bool {
    if arg == source {
        return true;
    }
    let text = arg
        .strip_prefix(b"@")
        .filter(|_| depth < 16)
        .and_then(path_of)
        .and_then(|path| std::fs::read(path).ok())
        .and_then(decode);
    if let Some(text) = text {
        let words = if windows_quoting {
            split_windows(&text)
        } else {
            split_gnu(&text)
        };
        let mut inner = Vec::new();
        let mut named = false;
        for word in words {
            named |= without_source(&word, windows_quoting, source, depth + 1, &mut inner);
        }
        if named {
            out.append(&mut inner);
            return true;
        }
    }
    out.push(arg.to_vec());
    false
}

/// A word as the quoting of Windows command lines reads it back.
fn quoted(word: &[u8]) -> Vec<u8> {
    if !word.is_empty() && !word.iter().any(|c| matches!(c, b' ' | b'\t' | b'"')) {
        return word.to_vec();
    }
    let mut out = vec![b'"'];
    let mut backslashes = 0;
    for &c in word {
        if c == b'"' {
            out.extend(std::iter::repeat_n(b'\\', backslashes + 1));
        }
        backslashes = if c == b'\\' { backslashes + 1 } else { 0 };
        out.push(c);
    }
    out.extend(std::iter::repeat_n(b'\\', backslashes));
    out.push(b'"');
    out
}

fn failure(prefix: &[u8], arg: &[u8]) -> Result<Failure, Failure> {
    let mut message = prefix.to_vec();
    message.extend_from_slice(arg);
    Ok(Failure::invocation(&message)?)
}

#[cfg(unix)]
fn path_of(name: &[u8]) -> Option<std::path::PathBuf> {
    use std::os::unix::ffi::OsStrExt;
    Some(std::ffi::OsStr::from_bytes(name).into())
}

#[cfg(not(unix))]
fn path_of(name: &[u8]) -> Option<std::path::PathBuf> {
    std::str::from_utf8(name).ok().map(Into::into)
}

/// The file's text without a byte order mark, UTF-16 converted to UTF-8.
fn decode(bytes: Vec<u8>) -> Option<Vec<u8>> {
    let big_endian = match bytes.get(..2) {
        Some([0xff, 0xfe]) => false,
        Some([0xfe, 0xff]) => true,
        _ => {
            return Some(match bytes.strip_prefix(b"\xef\xbb\xbf") {
                Some(rest) => rest.to_vec(),
                None => bytes,
            });
        }
    };
    let units = bytes[2..].chunks(2).map(|pair| {
        let pair = [pair[0], pair.get(1).copied().unwrap_or(0)];
        if big_endian {
            u16::from_be_bytes(pair)
        } else {
            u16::from_le_bytes(pair)
        }
    });
    let text: Result<String, _> = char::decode_utf16(units).collect();
    text.ok().map(String::into_bytes)
}

fn is_space(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\r' | b'\n' | 0)
}

/// The Microsoft C run-time's rules: backslashes are literal except before a
/// quote, and `""` inside quotes is a quote.
fn split_windows(text: &[u8]) -> Vec<Vec<u8>> {
    let mut words = Vec::new();
    let mut word = Vec::new();
    let (mut started, mut quoted) = (false, false);
    let mut i = 0;
    while i < text.len() {
        let c = text[i];
        if c == b'\\' {
            let end = i + text[i..].iter().take_while(|&&c| c == b'\\').count();
            let count = end - i;
            started = true;
            if text.get(end) == Some(&b'"') {
                word.resize(word.len() + count / 2, b'\\');
                i = end;
                if count % 2 != 0 {
                    word.push(b'"');
                    i += 1;
                }
            } else {
                word.resize(word.len() + count, b'\\');
                i = end;
            }
            continue;
        }
        if c == b'"' {
            if quoted && text.get(i + 1) == Some(&b'"') {
                word.push(b'"');
                i += 1;
            } else {
                quoted = !quoted;
            }
            started = true;
        } else if is_space(c) && !quoted {
            if started {
                words.push(std::mem::take(&mut word));
                started = false;
            }
        } else {
            word.push(c);
            started = true;
        }
        i += 1;
    }
    if started {
        words.push(word);
    }
    words
}

/// The GNU rules: a backslash escapes the next byte, and `'` and `"` quote.
fn split_gnu(text: &[u8]) -> Vec<Vec<u8>> {
    let mut words = Vec::new();
    let mut word = Vec::new();
    let mut started = false;
    let mut quote = None;
    let mut bytes = text.iter().copied();
    while let Some(c) = bytes.next() {
        if c == b'\\' {
            word.push(bytes.next().unwrap_or(c));
            started = true;
        } else if quote == Some(c) {
            quote = None;
        } else if quote.is_some() {
            word.push(c);
        } else if c == b'"' || c == b'\'' {
            quote = Some(c);
            started = true;
        } else if is_space(c) {
            if started {
                words.push(std::mem::take(&mut word));
                started = false;
            }
        } else {
            word.push(c);
            started = true;
        }
    }
    if started {
        words.push(word);
    }
    words
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(words: Vec<Vec<u8>>) -> Vec<String> {
        words
            .into_iter()
            .map(|word| String::from_utf8(word).unwrap())
            .collect()
    }

    #[test]
    fn windows_quoting_keeps_path_backslashes() {
        let text = br#"/I "a b\c" /D"X=\"y\"" d:\e\ "f\\" "g""h" """#;
        assert_eq!(
            words(split_windows(text)),
            ["/I", r"a b\c", r#"/DX="y""#, "d:\\e\\", "f\\", "g\"h", ""]
        );
    }

    #[test]
    fn gnu_quoting_treats_backslashes_as_escapes() {
        assert_eq!(
            words(split_gnu(br#"-I 'a b' -D"X=\"y\"" c\ d e\\f ''"#)),
            ["-I", "a b", r#"-DX="y""#, "c d", r"e\f", ""]
        );
    }

    #[test]
    fn quoted_words_are_read_back() {
        for word in ["a", "", "a b", r#"-DX="y z""#, r"c\d\", r"e f\", r#"g\"h"#] {
            assert_eq!(words(split_windows(&quoted(word.as_bytes()))), [word]);
        }
    }

    #[test]
    fn byte_order_marks_are_removed_and_utf16_is_converted() {
        assert_eq!(decode(b"\xef\xbb\xbf-c".to_vec()).unwrap(), b"-c");
        assert_eq!(decode(b"\xff\xfe-\0c\0".to_vec()).unwrap(), b"-c");
        assert_eq!(decode(b"\xfe\xff\0-\0c".to_vec()).unwrap(), b"-c");
    }

    #[test]
    fn the_mode_follows_the_option_and_then_the_program_name() {
        let option = |text: &str| vec![ByteString::from_bytes(text.as_bytes()).unwrap()];
        for program in ["urc-cl", "C:\\x\\Clang-CL.exe", "/usr/bin/cl"] {
            assert!(cl_mode(program.as_bytes(), &[]), "{program}");
        }
        for program in ["urc", "urc.exe", "/opt/acl/urc", "cppgm"] {
            assert!(!cl_mode(program.as_bytes(), &[]), "{program}");
        }
        assert!(cl_mode(b"urc", &option("--driver-mode=cl")));
        assert!(!cl_mode(b"urc-cl", &option("--driver-mode=gcc")));
    }
}
