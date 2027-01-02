# Rust frontend architecture and invariants

[crates/frontend-rust](../crates/frontend-rust/) implements Rust 1.101.0 for Linux and macOS (x86-64, Arm64), 64-bit Windows (MinGW), WASI Preview 1, and `wasm32-unknown-unknown`, sharing `urustc`'s LowIR optimizer and native/Wasm backends. The [Rust course](../assignments/rustgm.md) and platform lessons ([rust-aarch64](../assignments/rust-aarch64/README.md), [rust-wasi](../assignments/rust-wasi/README.md), [rust-macos](../assignments/rust-macos/README.md), [rust-windows](../assignments/rust-windows/README.md)) define its compliance contract.

## Crate layout

| Responsibility | Location |
| --- | --- |
| Lexing, literals, token trees, attributes, parsing, macros, name resolution | `crates/frontend-rust/src/{lexer,literal,tree,attr,syntax,macros,expand,names}` |
| Type checking, traits, bodies, const eval, ownership, borrows, drops, lints | `crates/frontend-rust/src/{types,bodies,constants,ownership,regions,loans,drops,lints}` |
| Monomorphization & crate metadata | `crates/frontend-rust/src/{monomorphization,metadata}` |
| LowIR lowering (in-memory vectors + explicit text emission) | `crates/frontend-rust/src/lower` (`lowered/convert`, `lowered/text`) |
| Standard-library hooks (lang items, intrinsics, generated tables) | `crates/frontend-rust/src/sysroot` |
| CLI, incremental reuse, linking, sysroot builder, proc-macro host | `crates/driver/src/rust` |
| Thread-local arena allocator, stack & OS hooks | `crates/host` |
| Runtime support linked into Rust programs | `crates/runtime/src/rust` |

[tools/boundaries.py](../tools/boundaries.py) enforces that `frontend-rust` depends only on `urc-common` and `urc-lowir`; `urc-driver` wires it to the optimizer and backends. All `unsafe` code remains confined to `urc-memory`, `urc-host`, and `urc-c-api`.

## Key design invariants

- **Direct in-memory LowIR with a public text contract.** Lowering populates shared `crates/lowir` vectors directly without serializing text, while [`round_trip.py`](#rust-lowir-round-trip) proves that `--emit-lowir --object-view` produces byte-identical objects.
- **Deterministic, host-independent outputs.** Emitted objects depend only on sources and flags—never on thread count, host compiler, or hash iteration order.
- **On-demand & early metadata.** Metadata is written before optimization starts so Cargo can unblock downstream crates immediately; consumers decode bodies and impls lazily.
- **Shared generic instances at `-O0`.** Unoptimized builds reuse monomorphized instances already emitted by upstream crates.
- **Lock-free thread arena.** Compiler binaries install a lock-free per-thread arena ([`thread_arena.rs`](../crates/host/src/thread_arena.rs)); library callers keep their own allocator.
- **Generated language tables.** Separate Unicode tables ([`rust_unicode.py`](../tools/rust_unicode.py)) keep Rust 1.101.0 (Unicode 17.0) and C++ (Unicode 15.1) compliant; intrinsics, lang items, attributes, and lints are generated from `rust-src` via [`rust_tables.py`](../tools/rust_tables.py).

## Rust LowIR round trip

Every optimization performed on a Rust crate must be reproducible purely from its public LowIR text—with zero private frontend state.

[round_trip.py](../validation/suite/rust-course/maintainer/round_trip.py) compiles each accepted LowIR case at `-O0` through `-O3` five ways and asserts **byte-for-byte identical objects** (including relocations, bindings, and unwind tables):

1. Direct compilation with observation disabled.
2. Direct compilation with `URUSTC_LOWIR_PROGRAM=PATH` capturing the in-memory program.
3. Replaying that captured program with `urc -fno-plt -c`.
4. Compiling the public `--emit-lowir --object-view` text with `urc -fno-plt -c`.
5. Running `lowiropt -O0` on the public text, then compiling with `urc -fno-plt -c`.

```sh
cargo build --release --locked -p urc-c-api --bin urustc --bin urc --bin lowiropt
python3 validation/suite/rust-course/maintainer/round_trip.py target/release --jobs 8
python3 validation/suite/rust-course/maintainer/round_trip.py target/release --feature rust-drop --level 3

# Also test archives, cdylib, and executables against an installed sysroot:
cargo build --release --locked -p urc-driver --example rust_lowir_replay
python3 validation/suite/rust-course/maintainer/round_trip.py target/release --sysroot "$SYSROOT" --jobs 8
```

Pass `--against PATH_TO_PREVIOUS_URUSTC` to diff objects and listings against an earlier compiler binary.

## What a change must pass

| Scope of change | Required checks |
| --- | --- |
| Any | Unit tests, affected course lessons, `make quality` (formatting, Clippy, size, boundary, unsafe audits) |
| Language, metadata, or lowering | Hosted programs over `rust-src`, `tools/rust_placement.py --hosted`, and `round_trip.py` |
| Shared LowIR / backend / runtime | C++ compliance suite and `tools/compile_gate.py` instruction budget |
| Release | Two-stage [self-hosting check](../assignments/rust-frontend-acceptance/README.md#reproducible-builds) (byte-identical compiler + full lesson re-run), which CI makes on `main`: tag a commit after its run there has passed |

## Known limits

- **Debug information:** `-C debuginfo` and `-g` write DWARF 4 for x86-64 Linux and are accepted without effect for other targets. `-C split-debuginfo` is accepted, but the information stays in the program. `-C dwarf-version` is rejected, and `#[debugger_visualizer]` files are not embedded. In optimized programs the debugger shows the variables that are still in memory; rustc also describes those in registers. The sysroot's own functions have no lines, and a method of a trait's `impl` is shown as `<Type as Trait>::method`. See [rust-debug-info](../assignments/rust-debug-info/README.md).
- **Backtraces:** `std` builds without `backtrace`, so a panic prints no stack, whatever `RUST_BACKTRACE` says.
- **Accepted no-op / unsupported flags:** `-C codegen-units` and `-C lto` are accepted as no-ops; `--emit=asm`, coverage, and PGO are rejected because codegen emits objects directly.
- **Language edge cases:** Type-level constants (such as array lengths) cannot write through raw pointers; the `unused_unsafe` lint is not emitted.
- **WebAssembly targets:** Panics always abort, and `asm!` accepts empty templates only. Modules for WASI may use `v128` SIMD instructions (requiring a SIMD128 host). Those for `wasm32-unknown-unknown` use them only with `-C target-feature=+simd128` or in functions that enable it, and in `core::simd`. Other WebAssembly features of the default CPU, such as `bulk-memory` and `sign-ext`, can't be turned off. Modules have no `name` section. See [wasm.md](wasm.md#compile-rust) for `urustc.wasm` host limits.
- **WebAssembly link arguments:** `-C link-arg` supports `-z stack-size=N`, `--export=NAME`, `--initial-memory=N`, `--max-memory=N`, `--import-memory`, `--export-memory`, `--export-table`, `--growable-table`, `--allow-undefined`, `--import-undefined` and `-s`. Shared memories and imported tables are refused.
- **macOS host:** `f128` math falls back to `f64` precision; Cargo jobserver integration is unavailable (single-threaded inside Cargo builds); proc-macro file reads are not intercepted so crates using proc macros recompile on every Cargo invocation.
- **Windows (MinGW) host & target:** Rust only (no C/C++); single-threaded inside Cargo builds; crates using proc macros always recompile; module assembly omits `.seh_*`; DLLs always relink; `cfg(target_has_reliable_f16)` is unset and MinGW `round`/`fma` are less exact than Linux glibc.

See [Tests and benchmarks](validation.md) for reproducing Rust compile and runtime benchmarks (`rust-self-build`, `rust-codegen`, `rust-std`, `rust-crates`, `rust-runtime`, and `frontend_scaling`).
