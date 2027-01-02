# Rust compiler course

The Rust compliance course spans [52 ordered lessons](#course-order): 46 lessons adapted from RustGM covering Rust from lexing through self-hosting, plus 6 `urustc` extensions for incremental builds, debug information, Linux Arm64, WASI, macOS, and Windows.

For isolated single-component workspaces with editable starter code (such as `utf8-decode` and `rust-tokens`), see [Component lessons](README.md). This guide covers exporting and running the full-compiler course.

## Export the full course

```sh
python3 tools/features.py --course rustgm                           # list lessons in order
python3 tools/export_assignment.py --course rustgm --preview        # inspect export contents
python3 tools/export_assignment.py --course rustgm target/rust-course
```

The export writes `01-rust-tokens` through `52-rust-frontend-acceptance` alongside handouts, fixtures, expected outputs, the shared test runner, and an offline Rust Reference copy. Any candidate compiler implementing the documented CLI can be graded against it.

## Running tests

Set `RUST_COMPILER` to the absolute path of the candidate compiler (default: `target/release/urustc`) and `BIN_DIR` to the directory holding `lowir`, `lowir2native`, and `urc` (default: `target/release`). Native execution tests also require a host C/C++ toolchain, and `rust-debug-info` GDB.

```sh
# Run the full course driver
python3 tools/rust_course.py

# Run specific lessons through make validation
make validation FEATURES="rust-literals rust-token-trees"

# Run a single lesson, single case, manifest-only, or hosted-only suite
make -C validation/suite/rust-crate-metadata test
make -C validation/suite/rust-literals test CASE=tests/spec/integers/zero.rs
make -C validation/suite/rust-frontend-acceptance test-manifest
make -C validation/suite/rust-unsafe-semantics test-hosted JOBS=16

# Run all 38 case manifests in one pass
perl validation/suite/rust-course/test.pl "$RUST_COMPILER" --bin-dir "$BIN_DIR" --all-manifests
```

Inside an exported course directory, use the numbered folders (`make -C 02-rust-literals test` and `perl rust-course/test.pl ... --all-manifests`).

### Test layers

Across the 52 lessons (one lesson, `rust-frontend-acceptance`, includes both a case manifest and a suite descriptor):

- **38 case manifests (~15,800 cases):** Verify exit status, diagnostics, canonical text/LowIR (with `--exact` for full LowIR text checks), pattern-coverage counters, and native execution.
- **15 suite descriptors:** Exercise `core`/`alloc`/`std` bootstrap, build scripts, upstream crate graphs, proc-macro hosts, derives, Cargo workspaces, incremental builds, debug information, cross-targets (Arm64, WASI, macOS, Windows), and two-stage [reproducible self-hosting](rust-frontend-acceptance/README.md#reproducible-builds).
- **1,800+ hosted programs (`tests/hosted-*.json`):** Compile and execute against the candidate's own standard library across Linux x86-64, Arm64, WASI, macOS, and Windows.
- **Maintainer checks (excluded from student exports):** [Backend probes & reduction records](../validation/suite/rust-course/maintainer/), [LowIR round-trip replay](../doc/rust-integration.md#rust-lowir-round-trip), and `tools/rust_placement.py --hosted`.

## Original sources

Lessons from `rust-core-bootstrap` onward compile Rust 1.101.0's `rust-src` library sources, and `rust-upstream-crates` / `rust-cargo-builds` compile locked crates from crates.io. Fetch both once:

```sh
rustup toolchain install 1.101.0 --profile minimal --component rust-src
python3 validation/suite/rust-course/graphs.py --fetch
```

Override locations with `RUST_SRC` (directory containing `library/`), `RUST_CRATES` (directory of `.crate` archives verified against [sources.json](../validation/suite/rust-course/sources.json)), and `RUST_WORK` (scratch root, default `target/rust-suites`).

During test runs, the harness copies the candidate compiler into a temporary sysroot, links `lib/rustlib/src/rust/library`, builds its libraries via `bin/urustc --urustc-build-sysroot` (stopping early with `--urustc-last-library=NAME` for `core`/`alloc` lessons), and caches the sysroot while the candidate binary is unchanged.

## Reviewing changes

Course dependency edges and unit membership are audited in [catalog.json](../validation/suite/rust-course/catalog.json) via [tools/compatibility.py](../tools/compatibility.py). See [validation/README.md](../validation/README.md#adding-a-regression) for adding regression cases or reviewing fixture updates.

## Course order

Each row names one test owner under `validation/suite/`. Rows marked `own` are `urustc` extensions added beyond RustGM. File and manifest counts reflect tracked entries under each lesson's `tests/` tree (`—` denotes suite-descriptor lessons).

| RustGM | Feature ID | Files | Manifest cases | Scope |
| --- | --- | ---: | ---: | --- |
| PA1 | [rust-tokens](rust-tokens/course.md) | 206 | 51 | Rust source normalization, token spans, identifiers and delimiters |
| PA2 | [rust-literals](rust-literals/README.md) | 575 | 142 | Literal values, escapes and suffixes |
| PA3 | [rust-token-trees](rust-token-trees/README.md) | 378 | 93 | Delimited trees and attributes |
| PA4 | [rust-expressions](rust-expressions/README.md) | 828 | 205 | Expression and statement parsing |
| PA5 | [rust-items-and-patterns](rust-items-and-patterns/README.md) | 986 | 246 | Items, type syntax and pattern parsing |
| PA6 | [rust-name-resolution](rust-name-resolution/README.md) | 1,160 | 272 | Modules, imports, namespaces and visibility |
| PA7 | [rust-macro-matching](rust-macro-matching/README.md) | 756 | 187 | Declarative macro matchers and captures |
| PA8 | [rust-macro-expansion](rust-macro-expansion/README.md) | 836 | 192 | Crate expansion and hygiene |
| PA9 | [rust-type-inference](rust-type-inference/README.md) | 879 | 207 | Type constraints and inference |
| PA10 | [rust-typed-bodies](rust-typed-bodies/README.md) | 392 | 96 | Control flow, places, temporaries and evaluation order |
| PA11 | [rust-procedural-lowering](rust-procedural-lowering/README.md) | 780 | 194 | Procedural Rust to the shared LowIR model |
| PA12 | [rust-aggregate-layout](rust-aggregate-layout/README.md) | 605 | 149 | Structs, enums and ABI layout |
| PA13 | [rust-pattern-matching](rust-pattern-matching/README.md) | 3,351 | 830 | Pattern semantics and match lowering |
| PA14 | [rust-moves](rust-moves/README.md) | 520 | 128 | Move paths and definite initialization |
| PA15 | [rust-lifetimes](rust-lifetimes/README.md) | 1,118 | 269 | Regions, elision and outlives contracts |
| PA16 | [rust-borrow-checking](rust-borrow-checking/README.md) | 1,952 | 477 | Loans, reborrows and conflicts |
| PA17 | [rust-drop](rust-drop/README.md) | 932 | 228 | Destruction, drop order and cleanup |
| PA18 | [rust-generics](rust-generics/README.md) | 2,401 | 590 | Generic functions and instantiation |
| PA19 | [rust-traits](rust-traits/README.md) | 5,508 | 1,370 | Traits, methods and lookup |
| PA20 | [rust-trait-solving](rust-trait-solving/README.md) | 8,487 | 2,056 | Obligations and resolution |
| PA21 | [rust-generic-bounds](rust-generic-bounds/README.md) | 4,656 | 1,142 | Variance, higher-ranked bounds, associated and opaque types |
| PA22 | [rust-unsized-types](rust-unsized-types/README.md) | 1,773 | 439 | Slices, metadata and unsizing |
| PA23 | [rust-trait-objects](rust-trait-objects/README.md) | 2,388 | 584 | Dynamic dispatch and trait object layout |
| PA24 | [rust-closures](rust-closures/README.md) | 7,076 | 1,716 | Captures, calls and closure lowering |
| PA25 | [rust-constant-evaluation](rust-constant-evaluation/README.md) | 2,789 | 534 | Const calls, statics and allocation provenance |
| PA26 | [rust-language-hooks](rust-language-hooks/README.md) | 5,800 | 996 | Operators, indexing, iteration, derives and formatting |
| PA27 | [rust-unsafe-semantics](rust-unsafe-semantics/README.md) | 2,520 | 445 | Raw pointers, unions, packed access and validity |
| PA28 | [rust-intrinsics-and-atomics](rust-intrinsics-and-atomics/README.md) | 3,862 | 633 | Memory operations, numeric intrinsics, atomics and volatile access |
| PA29 | [rust-crate-metadata](rust-crate-metadata/README.md) | 2,521 | 415 | Crate identity, separate compilation and generic exports |
| PA30 | [rust-ffi](rust-ffi/README.md) | 1,044 | 187 | Foreign interfaces and cross-language ABI checks |
| PA31 | [rust-library-bindings](rust-library-bindings/README.md) | 11,108 | 78 | Source-declared language items, builtins and runtime services |
| PA32 | [rust-core-bootstrap](rust-core-bootstrap/README.md) | 74 | — | Pinned core and independent consumers |
| PA33 | [rust-alloc-bootstrap](rust-alloc-bootstrap/README.md) | 60 | — | Allocator interfaces, alloc and containers |
| PA34 | [rust-crate-builds](rust-crate-builds/README.md) | 715 | 76 | Crate graphs, features, editions and the reference-hosted build driver |
| PA35 | [rust-std-bootstrap](rust-std-bootstrap/README.md) | 66 | — | Platform interfaces, standard library and native consumers |
| PA36 | [rust-build-scripts](rust-build-scripts/README.md) | 16 | — | Compile and execute build scripts with the candidate compiler |
| PA37 | [rust-upstream-crates](rust-upstream-crates/README.md) | 29 | — | Original upstream crate graphs using core, alloc and std |
| PA38 | [rust-proc-macro-host](rust-proc-macro-host/README.md) | 88 | — | Host tools and procedural macro execution |
| PA39 | [rust-derive-and-attributes](rust-derive-and-attributes/README.md) | 64 | — | Derive and attribute macro expansion |
| PA40 | [rust-panic-unwinding](rust-panic-unwinding/README.md) | 87 | 9 | Panic strategies, cleanup and runtime interfaces |
| PA41 | [rust-editions](rust-editions/README.md) | 1,980 | 460 | Edition differences and remaining attribute semantics |
| PA42 | [rust-target-features](rust-target-features/README.md) | 1,111 | 78 | Target configuration, SIMD, assembly and ABI obligations |
| PA43 | [rust-async-lowering](rust-async-lowering/README.md) | 259 | 22 | Suspension, liveness and future state machines |
| PA44 | [rust-async-ownership](rust-async-ownership/README.md) | 330 | 12 | Pinning, cancellation and borrowing across suspension |
| PA45 | [rust-cargo-builds](rust-cargo-builds/README.md) | 306 | — | Offline Cargo workspaces with the candidate as `RUSTC` |
| own | [rust-incremental-builds](rust-incremental-builds/README.md) | 22 | — | Interface-based incremental crate reuse |
| own | [rust-debug-info](rust-debug-info/README.md) | 12 | — | DWARF line tables, scopes, variables and types, checked with GDB |
| own | [rust-aarch64](rust-aarch64/README.md) | 55 | — | Arm64 Linux calls, NEON, assembly and Cargo builds |
| own | [rust-wasi](rust-wasi/README.md) | 73 | — | WASI and `wasm32-unknown-unknown`: 32-bit calls, imports, SIMD and Cargo builds |
| own | [rust-macos](rust-macos/README.md) | 21 | — | macOS Mach-O objects, sections, assembly and Cargo builds |
| own | [rust-windows](rust-windows/README.md) | 25 | — | 64-bit Windows COFF objects, unwind tables, import libraries and assembly |
| PA46 | [rust-frontend-acceptance](rust-frontend-acceptance/README.md) | 52 | 10 | Cross-feature programs, hosted execution and full self-hosting |
| **Total** | **52 groups** | **83,620** | **15,818** | 38 case manifests and 15 suite descriptors (1 lesson has both) |
