use super::make_dependencies_h::MakeDependencies;
use crate::compat::{
    byte_string::{ByteString, StringError},
    output_stream::OutputStream,
};

pub fn quote_make_name(name: &ByteString) -> Result<ByteString, StringError> {
    let mut quoted = ByteString::new();
    let mut backslashes = 0;
    for &c in name.as_bytes() {
        if c == b' ' || c == b'\t' {
            quoted.resize(quoted.len() + backslashes + 1, b'\\')?;
        } else if c == b'#' {
            quoted.push_back(b'\\')?;
        } else if c == b'$' {
            quoted.push_back(b'$')?;
        }
        quoted.push_back(c)?;
        backslashes = if c == b'\\' { backslashes + 1 } else { 0 };
    }
    Ok(quoted)
}

pub fn write_make_rule(
    out: &mut dyn OutputStream,
    options: &MakeDependencies,
    default_target: &ByteString,
    source: &ByteString,
    headers: &[ByteString],
) -> Result<(), StringError> {
    if options.msvc_driver {
        return write_cl_rule(out, options, source, headers, cfg!(windows));
    }
    let mut column = 0;
    if options.targets.is_empty() {
        let quoted = quote_make_name(default_target)?;
        out.insert_bytes(quoted.as_bytes());
        column = quoted.len();
    } else {
        for target in &options.targets {
            if column != 0 {
                out.insert_char(b' ');
            }
            out.insert_bytes(target.as_bytes());
            column += target.len() + 1;
        }
    }
    out.insert_char(b':');
    column += 1;
    let mut prerequisite = |path: &ByteString| -> Result<(), StringError> {
        let quoted = quote_make_name(path)?;
        if column + 1 + quoted.len() > 75 {
            out.insert_bytes(b" \\\n");
            column = 0;
        }
        out.insert_char(b' ');
        out.insert_bytes(quoted.as_bytes());
        column += 1 + quoted.len();
        Ok(())
    };
    if !source.as_bytes().is_empty() {
        prerequisite(source)?;
    }
    for header in headers {
        prerequisite(header)?;
    }
    out.insert_char(b'\n');
    if options.phony {
        for header in headers {
            out.insert_bytes(quote_make_name(header)?.as_bytes());
            out.insert_bytes(b":\n");
        }
    }
    Ok(())
}

/// The dependencies as `cl /sourceDependencies` writes them: JSON with
/// absolute paths, each once.
pub fn write_source_dependencies(
    out: &mut dyn OutputStream,
    source: &ByteString,
    precompiled: &ByteString,
    headers: &[ByteString],
) {
    let quoted = |path: &ByteString| {
        let path = String::from_utf8_lossy(path.as_bytes()).into_owned();
        let mut text = String::from("\"");
        if !path.is_empty() {
            let full = std::path::absolute(&path).map_or(path, |p| p.to_string_lossy().into());
            for c in full.chars() {
                match c {
                    '"' | '\\' => text.extend(['\\', c]),
                    c if c < ' ' => text.push_str(&format!("\\u{:04x}", u32::from(c))),
                    c => text.push(c),
                }
            }
        }
        text.push('"');
        text
    };
    let mut seen = std::collections::BTreeSet::new();
    let mut includes = Vec::new();
    for header in headers {
        let name = quoted(header);
        let key = if cfg!(windows) {
            name.to_ascii_lowercase()
        } else {
            name.clone()
        };
        if seen.insert(key) {
            includes.push(format!("\n            {name}"));
        }
    }
    let end = if includes.is_empty() {
        ""
    } else {
        "\n        "
    };
    let text = format!(
        "{{\n    \"Version\": \"1.2\",\n    \"Data\": {{\n        \"Source\": {},\n        \
         \"ProvidedModule\": \"\",\n        \"PCH\": {},\n        \"Includes\": [{}{end}],\n        \
         \"ImportedModules\": [],\n        \"ImportedHeaderUnits\": []\n    }}\n}}",
        quoted(source),
        quoted(precompiled),
        includes.join(","),
    );
    out.insert_bytes(text.as_bytes());
}

/// The rule as Clang writes it for `clang-cl`: targets as given, paths without
/// a leading `./`, and continuation lines of two spaces. On a Windows host the
/// paths have backslashes, a file that differs only in case is named once,
/// and lines end with CR LF.
fn write_cl_rule(
    out: &mut dyn OutputStream,
    options: &MakeDependencies,
    source: &ByteString,
    headers: &[ByteString],
    windows: bool,
) -> Result<(), StringError> {
    let end: &[u8] = if windows { b"\r\n" } else { b"\n" };
    let mut column = 0;
    for target in &options.targets {
        if column != 0 && column + target.len() + 2 > 75 {
            out.insert_bytes(b" \\");
            out.insert_bytes(end);
            out.insert_bytes(b"  ");
            column = target.len() + 2;
        } else {
            if column != 0 {
                out.insert_char(b' ');
                column += 1;
            }
            column += target.len();
        }
        out.insert_bytes(target.as_bytes());
    }
    out.insert_char(b':');
    column += 1;
    let mut seen = std::collections::BTreeSet::new();
    let mut phony = Vec::new();
    for (index, path) in std::iter::once(source).chain(headers).enumerate() {
        let mut path = path.as_bytes();
        while let Some(rest) = path.strip_prefix(b"./") {
            path = rest;
            while let Some(rest) = path.strip_prefix(b"/") {
                path = rest;
            }
        }
        let mut name = path.to_vec();
        if windows {
            for c in &mut name {
                if *c == b'/' {
                    *c = b'\\';
                }
            }
        }
        let key = if windows {
            name.to_ascii_lowercase()
        } else {
            name.clone()
        };
        if path.is_empty() || !seen.insert(key) {
            continue;
        }
        if column + name.len() + 3 > 75 {
            out.insert_bytes(b" \\");
            out.insert_bytes(end);
            out.insert_char(b' ');
            column = 2;
        }
        let quoted = quote_make_name(&ByteString::from_bytes(&name)?)?;
        out.insert_char(b' ');
        out.insert_bytes(quoted.as_bytes());
        column += name.len() + 1;
        if index != 0 {
            phony.push(quoted);
        }
    }
    out.insert_bytes(end);
    if options.phony {
        for name in &phony {
            out.insert_bytes(name.as_bytes());
            out.insert_char(b':');
            out.insert_bytes(end);
        }
    }
    Ok(())
}
