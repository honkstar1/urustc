# WebAssembly (WASI) compiler guide

`urustc` and `urc` compile to standalone WASI Preview 1 modules (`urustc.wasm`, `urc.wasm`) that export `memory` and `_start` and import only `wasi_snapshot_preview1`. The compiler's host (WASI/browser) and target architecture (`wasm32-wasip1`, `x86_64`, `aarch64`, etc.) are independent.

## Build the WASI modules

Prerequisites: the pinned Rust toolchain (`rust-toolchain.toml`), a host C++ compiler, and WASI SDK 34 (`WASI_SDK_PATH`).

```sh
rustup target add wasm32-wasip1
WASI_SDK_PATH=/path/to/wasi-sdk make wasm                                 # builds target/wasm32-wasip1/release/urc.wasm
WASI_SDK_PATH=/path/to/wasi-sdk sh tools/wasm.sh urustc                   # builds urustc.wasm
WASI_SDK_PATH=/path/to/wasi-sdk sh tools/wasm.sh --all-tools              # builds all 10 release modules
```

### Multithreaded Wasm build

Build `urustc.wasm` with `wasm32-wasip1-threads` to compile across multiple Web Workers (imports shared memory up to 3 GiB and `wasi.thread-spawn`):

```sh
rustup target add wasm32-wasip1-threads
WASI_SDK_PATH=/path/to/wasi-sdk sh tools/wasm.sh --threads urustc
```

Wasmtime 50+ does not support `wasi-threads`; run threaded modules in a browser or under Node via [tools/run_wasm_threads.mjs](../tools/run_wasm_threads.mjs). Control worker count with `URUSTC_THREADS` or `URUSTC_MAX_THREADS`.

**Incremental caching in WASI:** Because a Wasm module cannot hash its own binary, set `URUSTC_COMPILER_ID` (or provide `/compiler-id`) to a unique identifier per compiler build; otherwise incremental builds recompile every crate.

## Compile Rust

> For compiling Rust *programs* targeting WASI with a native `urustc`, see [Compile Rust](releases.md#compile-rust). This section covers running `urustc.wasm` itself.

`urustc.wasm` accepts the same flags as native `urustc`, defaults to targeting Linux x86-64, and writes byte-identical outputs. Because Wasmtime does not follow symlinks outside preopened directories, mount `rust-src` explicitly via `--dir`:

```sh
mkdir -p lib/rustlib/src
sources="$(rustc +1.101.0 --print sysroot)/lib/rustlib/src/rust"

# Build the x86-64 Linux sysroot once, then compile a library
wasmtime --dir . --dir "$sources::lib/rustlib/src/rust" urustc.wasm --urustc-build-sysroot
wasmtime --dir . urustc.wasm --edition=2024 --crate-type=lib -O example.rs
```

Because `urustc` includes a built-in Wasm linker, `urustc.wasm` can build and link WASI executables end to end when given a WASI SDK:

```sh
wasmtime --dir . --dir "$sources::lib/rustlib/src/rust" urustc.wasm --target wasm32-wasip1 --urustc-build-sysroot
wasmtime --dir . --dir "$WASI_SDK_PATH::/sdk" --env WASI_SDK_PATH=/sdk \
  urustc.wasm --target wasm32-wasip1 --edition=2024 -O hello.rs
wasmtime hello.wasm
```

### Runtime limits

- **No subprocesses:** `urustc.wasm` cannot spawn a host linker or proc-macro server, so linking Linux executables/`cdylib`/`proc-macro` crates and expanding proc macros are rejected (`--emit=metadata` and `--emit=llvm-ir` still work).
- **Memory & stack:** Linear memory is capped at 4 GiB. Wasmtime's default 512 KiB call stack handles ordinary crates and `std`; deeply nested expressions or recursive `const fn` may need `-W max-wasm-stack=16777216`.

### Verify byte-equality with native builds

Compare WASI modules against native binaries from the same revision across `std` and hosted Rust lessons (add `--threads` to test a threaded `urustc.wasm` under Node):

```sh
python3 tools/check_wasm_rust.py native/bin wasm/bin
```

## Browser embedding

Each compilation creates a fresh Wasm instance from a cached `WebAssembly.Module` against a virtual filesystem (no stack snapshotting is required). For historical browser profiling of `urc.wasm`, see [doc/wasm-profile.md](wasm-profile.md).

## Compare with the frozen cppgm compiler

The [historical compatibility workflow](../.github/workflows/compatibility.yml) verifies that `urc.wasm` rebuilds all 547 objects of the frozen `cppgm v0.13.11` WASI release and that the rebuilt C++ compiler reproduces the archived module (`aa850c7e7391f6e4679527bd9765aaf4a4e928682804def100d9a6a870dc848b`):

```sh
python3 tools/verify_wasm.py target/wasm32-wasip1/release/urc.wasm /path/to/cppgm-v0.13.11-wasm32-wasip1 --jobs 4
```
