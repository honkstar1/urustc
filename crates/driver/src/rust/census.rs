//! The option census: every name rustc 1.101's stable command line knows,
//! with what this compiler does for it. A name with an entry in that is
//! not implemented yet is rejected by name; a name rustc does not know
//! is rustc's own error.

/// What becomes of a known name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    /// Implemented, or accepted because it has no observable effect here.
    Accepted,
    /// Known to rustc, not supported by this compiler.
    Rejected,
    /// Unstable in rustc: an error on the stable channel.
    Unstable,
    /// Removed from rustc.
    Removed,
}

use Class::{Accepted, Rejected, Removed, Unstable};

/// `-C` settings.
pub const CODEGEN: &[(&str, Class)] = &[
    ("ar", Removed),
    ("code-model", Rejected),
    ("codegen-units", Accepted),
    ("collapse-macro-debuginfo", Accepted),
    ("control-flow-guard", Rejected),
    ("debug-assertions", Accepted),
    ("debuginfo", Accepted),
    ("default-linker-libraries", Rejected),
    ("dlltool", Rejected),
    ("dwarf-version", Rejected),
    ("embed-bitcode", Accepted),
    ("embed-metadata", Accepted),
    ("extra-filename", Accepted),
    ("force-frame-pointers", Rejected),
    ("force-unwind-tables", Rejected),
    ("help", Rejected),
    ("incremental", Accepted),
    ("inline-threshold", Removed),
    ("instrument-coverage", Rejected),
    ("jump-tables", Rejected),
    ("link-arg", Accepted),
    ("link-args", Accepted),
    ("link-dead-code", Rejected),
    ("link-self-contained", Accepted),
    ("linker", Accepted),
    ("linker-features", Rejected),
    ("linker-flavor", Accepted),
    ("linker-plugin-lto", Accepted),
    ("llvm-args", Rejected),
    ("lto", Accepted),
    ("metadata", Accepted),
    ("no-prepopulate-passes", Rejected),
    ("no-redzone", Rejected),
    ("no-stack-check", Removed),
    ("no-vectorize-loops", Rejected),
    ("no-vectorize-slp", Rejected),
    ("opt-level", Accepted),
    ("overflow-checks", Accepted),
    ("panic", Accepted),
    ("passes", Rejected),
    ("prefer-dynamic", Accepted),
    ("profile-generate", Rejected),
    ("profile-sample-use", Rejected),
    ("profile-use", Rejected),
    ("relocation-model", Accepted),
    ("relro-level", Rejected),
    ("remark", Rejected),
    ("rpath", Accepted),
    ("save-temps", Accepted),
    ("soft-float", Removed),
    ("split-debuginfo", Accepted),
    ("strip", Accepted),
    ("symbol-mangling-version", Rejected),
    ("target-cpu", Accepted),
    ("target-feature", Accepted),
    ("unsafe-allow-abi-mismatch", Rejected),
];

/// `--print` kinds.
pub const PRINT: &[(&str, Class)] = &[
    ("all-target-specs-json", Unstable),
    ("backend-has-mnemonic", Unstable),
    ("backend-has-zstd", Unstable),
    ("calling-conventions", Rejected),
    ("cfg", Accepted),
    ("check-cfg", Unstable),
    ("code-models", Rejected),
    ("crate-name", Accepted),
    ("crate-root-lint-levels", Unstable),
    ("deployment-target", Accepted),
    ("file-names", Accepted),
    ("host-tuple", Accepted),
    ("link-args", Accepted),
    ("native-static-libs", Accepted),
    ("relocation-models", Rejected),
    ("split-debuginfo", Accepted),
    ("stack-protector-strategies", Rejected),
    ("supported-crate-types", Unstable),
    ("sysroot", Accepted),
    ("target-cpus", Rejected),
    ("target-features", Accepted),
    ("target-libdir", Accepted),
    ("target-list", Accepted),
    ("target-spec-json", Unstable),
    ("target-spec-json-schema", Unstable),
    ("tls-models", Rejected),
    ("wasm-proc-macro-tuple", Unstable),
];

/// `--emit` kinds.
pub const EMIT: &[(&str, Class)] = &[
    ("asm", Rejected),
    ("dep-info", Accepted),
    ("link", Accepted),
    ("llvm-bc", Rejected),
    ("llvm-ir", Accepted),
    ("metadata", Accepted),
    ("mir", Rejected),
    ("obj", Accepted),
    ("thin-link-bitcode", Rejected),
];

/// `--json` settings.
pub const JSON: &[(&str, Class)] = &[
    ("artifacts", Accepted),
    ("diagnostic-rendered-ansi", Accepted),
    ("diagnostic-short", Accepted),
    ("future-incompat", Accepted),
    ("timings", Rejected),
    ("unused-externs", Accepted),
    ("unused-externs-silent", Accepted),
];

/// The class of `name` in `table`.
pub fn class(table: &[(&str, Class)], name: &str) -> Option<Class> {
    (table.iter())
        .find(|(known, _)| *known == name)
        .map(|&(_, class)| class)
}

/// The names of `table` rustc accepts on its stable channel, quoted, for
/// an error about a name it does not know.
pub fn known(table: &[(&str, Class)]) -> String {
    let names: Vec<String> = (table.iter())
        .filter(|(_, class)| matches!(class, Accepted | Rejected))
        .map(|(name, _)| format!("`{name}`"))
        .collect();
    names.join(", ")
}

#[cfg(test)]
mod tests {
    use super::{CODEGEN, Class, EMIT, JSON, PRINT, class};

    #[test]
    fn the_tables_are_sorted_sets() {
        for table in [CODEGEN, PRINT, EMIT, JSON] {
            assert!(table.windows(2).all(|pair| pair[0].0 < pair[1].0));
        }
        assert_eq!(class(CODEGEN, "opt-level"), Some(Class::Accepted));
        assert_eq!(class(CODEGEN, "opt"), None);
    }
}
