//! Locate Apple headers when the release builder's SDK is absent.
use super::{ByteString, Entries, IsVersion, OlderVersion, StringError, vector};
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

fn directories(paths: &[u8]) -> impl Iterator<Item = &Path> {
    paths
        .split(|&b| b == b'\n')
        .filter(|p| !p.is_empty())
        .map(|p| Path::new(OsStr::from_bytes(p)))
}

fn clang_headers(path: &Path) -> bool {
    path.ends_with("include")
        && path
            .parent()
            .and_then(Path::parent)
            .is_some_and(|p| p.ends_with("lib/clang"))
}

fn sdk_headers(path: &Path) -> bool {
    path.ends_with("usr/include")
        && path
            .parent()
            .and_then(Path::parent)
            .and_then(Path::extension)
            == Some(OsStr::new("sdk"))
}

fn resource_directory(toolchain: &Path) -> Result<Option<PathBuf>, StringError> {
    let root = toolchain.join("usr/lib/clang");
    let mut newest = None;
    for version in Entries(&ByteString::from_bytes(root.as_os_str().as_bytes())?)? {
        if IsVersion(&version)
            && newest
                .as_ref()
                .is_none_or(|(old, _)| OlderVersion(old, &version))
        {
            let include = root
                .join(OsStr::from_bytes(version.as_bytes()))
                .join("include");
            if include.is_dir() {
                newest = Some((version, include));
            }
        }
    }
    Ok(newest.map(|(_, path)| path))
}

fn installation(
    paths: &[u8],
    developer: &Path,
    sdk: Option<&Path>,
    output: &mut Vec<ByteString>,
) -> Result<bool, StringError> {
    let tools = developer.join("Toolchains/XcodeDefault.xctoolchain");
    let xcode = tools.is_dir();
    let tools = if xcode { &tools } else { developer };
    let sdk = sdk.map(Path::to_owned).unwrap_or_else(|| {
        developer.join(if xcode {
            "Platforms/MacOSX.platform/Developer/SDKs/MacOSX.sdk"
        } else {
            "SDKs/MacOSX.sdk"
        })
    });
    // Keep the captured order and the C / C++ distinction. Only publish a
    // complete replacement so a partial installation cannot mask the next one.
    let mut resolved = Vec::new();
    for path in directories(paths) {
        let replacement = if path.ends_with("include/c++/v1") {
            let library = sdk.join("usr/include/c++/v1");
            if library.is_dir() {
                library
            } else {
                tools.join("usr/include/c++/v1")
            }
        } else if sdk_headers(path) {
            sdk.join("usr/include")
        } else if clang_headers(path) {
            let Some(include) = resource_directory(tools)? else {
                return Ok(false);
            };
            include
        } else {
            vector::emplace_string_bytes(&mut resolved, path.as_os_str().as_bytes())?;
            continue;
        };
        if !replacement.is_dir() {
            return Ok(false);
        }
        vector::emplace_string_bytes(&mut resolved, replacement.as_os_str().as_bytes())?;
    }
    for directory in resolved {
        vector::push(output, directory)?;
    }
    Ok(true)
}

pub(super) fn relocate(paths: &[u8], output: &mut Vec<ByteString>) -> Result<bool, StringError> {
    if !directories(paths).any(|p| {
        (sdk_headers(p) || clang_headers(p) || p.ends_with("include/c++/v1")) && !p.is_dir()
    }) {
        return Ok(false);
    }
    let absolute = |name| {
        std::env::var_os(name)
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
    };
    let developer = absolute("DEVELOPER_DIR").map(|dir| {
        if dir.extension() == Some(OsStr::new("app")) {
            dir.join("Contents/Developer")
        } else {
            dir
        }
    });
    let sdk = absolute("SDKROOT").filter(|p| p.join("usr/include").is_dir());
    let defaults = [
        Path::new("/var/db/xcode_select_link"),
        Path::new("/Library/Developer/CommandLineTools"),
        Path::new("/Applications/Xcode.app/Contents/Developer"),
    ];
    for root in developer.as_deref().into_iter().chain(defaults) {
        if root.is_dir() && installation(paths, root, sdk.as_deref(), output)? {
            return Ok(true);
        }
    }
    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_line_tools_replace_a_missing_xcode_sdk() {
        let root = std::env::temp_dir().join(format!("urc-sdk-{}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        let c = root.join("SDKs/MacOSX.sdk/usr/include");
        let libcxx = c.join("c++/v1");
        let builtin = root.join("usr/lib/clang/17/include");
        std::fs::create_dir_all(&builtin).unwrap();
        std::fs::create_dir_all(root.join("usr/lib/clang/9/include")).unwrap();
        std::fs::create_dir_all(&c).unwrap();
        let paths = b"/old/MacOSX.sdk/usr/include/c++/v1\n/usr/local/include\n/old/usr/lib/clang/16/include\n/old/MacOSX.sdk/usr/include";
        let mut dirs = Vec::new();
        assert!(!installation(paths, &root, None, &mut dirs).unwrap());
        assert!(dirs.is_empty());
        std::fs::create_dir_all(&libcxx).unwrap();
        assert!(installation(paths, &root, None, &mut dirs).unwrap());
        assert_eq!(
            dirs.iter()
                .map(|p| Path::new(OsStr::from_bytes(p.as_bytes())))
                .collect::<Vec<_>>(),
            [&libcxx, Path::new("/usr/local/include"), &builtin, &c]
        );
        dirs.clear();
        let c_only = b"/old/usr/lib/clang/16/include\n/old/MacOSX.sdk/usr/include";
        assert!(installation(c_only, &root, None, &mut dirs).unwrap());
        assert_eq!(dirs.len(), 2);
        assert_eq!(dirs[0].as_bytes(), builtin.as_os_str().as_bytes());
        std::fs::remove_dir_all(root).unwrap();
    }
}
