# Component lessons

`urustc` decomposes parts of the compiler into standalone, offline-buildable workspaces with explicit interface contracts and compliance suites. A developer or coding agent can export a single subsystem, rebuild it from scratch against its tests, and verify it against the real compiler—without understanding or compiling the rest of the repository.

## Available exports

| Export | Scope | Command |
| --- | --- | --- |
| [utf8-decode](utf8-decode/) | UTF-8 scalar decoding & malformed-prefix diagnostics | `python3 tools/export_assignment.py utf8-decode target/student-utf8` |
| [rust-tokens](rust-tokens/) | Rust 2024 lexing, byte spans, and token boundaries | `python3 tools/export_assignment.py rust-tokens target/student-tokens` |
| [cpp-preamble](cpp-preamble/) | Reusing parsed declarations and type facts across C++ units | `python3 tools/export_assignment.py cpp-preamble target/student-preamble` |
| [foundations track](tracks/foundations.toml) | Ordered standalone track starting with `utf8-decode` | `python3 tools/export_assignment.py --track assignments/tracks/foundations.toml target/foundations` |
| [rust track](tracks/rust.toml) | Ordered standalone track (`utf8-decode` + `rust-tokens`) | `python3 tools/export_assignment.py --track assignments/tracks/rust.toml target/rust-lessons` |
| [rustgm course](rustgm.md) | Full 51-lesson Rust compiler course (bring your own compiler) | `python3 tools/export_assignment.py --course rustgm target/rust-course` |

See the [feature map](feature-map.md) for all C, C++, LowIR, backend, and Rust test suites, and [aarch64.md](aarch64.md) for the design of larger backend component exports.

## Worked examples

### 1. UTF-8 decoder (pure Rust Cargo workspace)

Export the lesson into a clean directory and run the compliance tests offline:

```sh
python3 tools/export_assignment.py utf8-decode target/student-utf8
cd target/student-utf8
cargo test --offline --locked
```

The starter compiles out of the box and fails six tests by design. Implement the decoder in `src/decode.rs` until all tests pass. From the repository root, run the exact same suite against `urustc`'s production implementation:

```sh
cargo test -p urc-common --test utf8_decode
```

### 2. Rust lexer (`rust-tokens`)

```sh
python3 tools/export_assignment.py rust-tokens target/student-tokens
cd target/student-tokens
perl test.pl --check
make test
```

Edit `src/lexer.rs`. The supplied driver handles file I/O, UTF-8 decoding, CRLF normalization, and output formatting; 49 of the 51 cases test the lexer itself using the same Perl runner and reference files as [validation/suite/rust-tokens](../validation/suite/rust-tokens/).

### 3. C++ header declaration reuse (`cpp-preamble`)

```sh
python3 tools/export_assignment.py cpp-preamble target/student-preamble
cargo test --manifest-path target/student-preamble/Cargo.toml --offline --locked
```

From the repository root, verify against the production C++ frontend and driver:

```sh
cargo test -p urc-frontend-cpp --test preamble_facts
cargo test -p urc-frontend-cpp --lib preamble_clients
python3 assignments/cpp-preamble/check_clients.py target/release/urc
```

## Export a track

A track exports an ordered sequence of standalone workspaces plus a linked `README.md` index. Use `--preview` to inspect what each lesson provides before writing files:

```sh
python3 tools/export_assignment.py --track assignments/tracks/rust.toml --preview
python3 tools/export_assignment.py --track assignments/tracks/rust.toml target/rust-lessons
```

To build a custom track, create a TOML file listing lesson IDs in order:

```toml
title = "Lexer foundations"
lessons = ["utf8-decode", "rust-tokens"]
```

To export the complete 51-lesson Rust compiler specification and test suite (for building a full Rust compiler rather than editing a scaffold), see the [Rust course guide](rustgm.md):

```sh
python3 tools/export_assignment.py --course rustgm --preview
python3 tools/export_assignment.py --course rustgm target/rust-course
```

## Designing new component lessons

Each standalone lesson lives in `assignments/<lesson-id>/` with a `README.md` brief and a `lesson.toml` manifest (see [utf8-decode/lesson.toml](utf8-decode/lesson.toml) and [lesson dependencies](feature-map.md#lesson-dependencies)). Follow four rules when carving out a new boundary:

1. **Supply mechanisms, withhold decisions.** Ship source for surrounding types, parsers, diagnostics, and test runners so the workspace compiles offline and can be inspected. Leave the target algorithm's implementation open behind explicit signatures.
2. **Prove replaceability.** Verify that all cases pass with the production implementation behind the interface, and fail predictably when that implementation is removed—with no accidental fallback to solved code.
3. **Export from an allowlist.** `lesson.toml` declares the exact `editable`, `files`, and `supplied` support modules to copy; exclude Git history, solved implementations, unrelated backends, and maintainer notes.
4. **Reintegrate at the boundary.** Apply only the allowed student/agent files onto a clean tree, rebuild `urustc`, and run both the focused lesson suite and full [validation suites](../doc/validation.md). Keep performance checks separate from correctness grading.
