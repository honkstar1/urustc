# Downloads and usage guide

Each release publishes eight archives named `urustc-<tag>-<variant>.tar.gz` alongside `SHA256SUMS` and per-archive `-provenance.json` records.

| Variant | Contents |
| --- | --- |
| `linux-x86_64` | Native compilers (`urustc`, `urc`), stage tools, and `liburc_c_api` for x86-64 Linux (Ubuntu 24.04) |
| `linux-aarch64` | Native compilers, stage tools, and `liburc_c_api` for Arm64 Linux (Ubuntu 24.04) |
| `macos-x86_64` | Native compilers, stage tools, and `liburc_c_api` for Intel macOS |
| `macos-arm64` | Native compilers, stage tools, and `liburc_c_api` for Apple Silicon macOS |
| `windows-x86_64` | `urustc` and `cargo urc` for 64-bit Windows (Rust only; requires MinGW-w64) |
| `wasm32-wasip1` | Ten WASI Preview 1 modules (`urustc.wasm`, `urc.wasm`, and eight stage tools) |
| `source` | Offline-buildable Rust workspace, lockfile, runtime, and public headers |
| `source-with-tests` | `source` plus Rust integration tests, compliance suite, benchmarks, and lesson exporter |

Verify downloaded archives against `SHA256SUMS` before unpacking:

```sh
sha256sum -c --ignore-missing SHA256SUMS   # Linux
shasum -a 256 <archive>                    # macOS (compare against SHA256SUMS)
# PowerShell: Get-FileHash <archive>
```

## Compile Rust

`bin/urustc` accepts Rust 1.101.0 `rustc` flags and compiles for the host target (Linux or macOS on x86-64 or Arm64). On macOS, install Apple's command-line tools first (`xcode-select --install`).

### 1. Build the standard library (once per package)

`urustc` compiles its own `core`, `alloc`, and `std` from the pinned Rust 1.101.0 `rust-src` component. From the unpacked release directory:

```sh
rustup toolchain install 1.101.0 --profile minimal --component rust-src
mkdir -p lib/rustlib/src
ln -s "$(rustc +1.101.0 --print sysroot)/lib/rustlib/src/rust" lib/rustlib/src/rust
bin/urustc --urustc-build-sysroot
```

### 2. Compile a file or Cargo workspace

```sh
bin/urustc --edition=2024 hello.rs         # standalone executable (linked with host cc)
bin/urc --edition=2024 hello.rs            # urc dispatches .rs (or -x rust) to the same frontend

export PATH="$PWD/bin:$PATH"
cargo urc build                            # Cargo build with interface-based incremental reuse
cargo urc build --explain-reuse
```

See [Incremental builds](incremental-builds.md) for `cargo urc` options. To use plain Cargo without `cargo urc`, set `RUSTC=/absolute/path/to/bin/urustc`.

### Cross-compilation and static libraries

Build the target's standard library once, then pass `--target` (and a target linker where needed):

```sh
# Linux x86-64 -> Linux Arm64
bin/urustc --target aarch64-unknown-linux-gnu --urustc-build-sysroot
bin/urustc --target aarch64-unknown-linux-gnu -Clinker=aarch64-linux-gnu-gcc hello.rs

# WebAssembly (WASI Preview 1) — urustc links the module itself using WASI SDK's libc
export WASI_SDK_PATH=/path/to/wasi-sdk
bin/urustc --target wasm32-wasip1 --urustc-build-sysroot
bin/urustc --target wasm32-wasip1 hello.rs
wasmtime hello.wasm

# WebAssembly for browsers and other hosts — no SDK needed
bin/urustc --target wasm32-unknown-unknown --urustc-build-sysroot
bin/urustc --target wasm32-unknown-unknown --crate-type=cdylib shapes.rs
```

With Cargo, `wasm32-unknown-unknown` also builds crates that use [`wasm-bindgen`](https://crates.io/crates/wasm-bindgen). Run the `wasm-bindgen` command on the module as after rustc.

On macOS, the host `cc` links both `aarch64-apple-darwin` and `x86_64-apple-darwin`. Cross-compiling to macOS from Linux requires Clang, LLD, and an Apple SDK.

To link a Rust `staticlib` into a C or C++ program, write its required system libraries to a response file:

```sh
bin/urustc --crate-type=staticlib --print=native-static-libs=needs shelf.rs
cc main.c libshelf.a @needs
```

### Compile Rust on Windows

The Windows package targets `x86_64-pc-windows-gnu` and requires `x86_64-w64-mingw32-gcc` (MinGW-w64) on `PATH`. From PowerShell in the unpacked directory:

```powershell
rustup toolchain install 1.101.0 --profile minimal --component rust-src
$sources = "$(rustc +1.101.0 --print sysroot)\lib\rustlib\src\rust"
New-Item -ItemType Junction -Force -Path lib\rustlib\src\rust -Target $sources
bin\urustc --urustc-build-sysroot
bin\urustc --edition=2024 hello.rs
```

With `bin` on `PATH`, `cargo urc build` works with any host Cargo. You can also cross-compile for `x86_64-pc-windows-gnu` from Linux with MinGW-w64 installed.

- **Removing the directory:** Delete the `lib\rustlib\src\rust` junction first so tools do not traverse into rustup's toolchain sources.
- **GNU ld TLS workaround:** Older MinGW GNU `ld` builds (such as 2.41.90 on Ubuntu 24.04) emit broken base relocations for TLS. `urustc` repairs executables and DLLs it links; when linking a `urustc` static library into a C program with that linker, pass `-Wl,--disable-reloc-section`.

## Compile C and C++

Native Linux and macOS archives include `bin/urc` (with `bin/cppgm` as an alias), the eight pipeline stage tools, and `install-wasm-headers`. Hosted programs use the system C++ headers and linker:

```sh
bin/urc --version
printf 'int main() { return 0; }\n' > hello.cpp
bin/urc -O3 hello.cpp -o hello
./hello
```

### Embedding the LowIR C library

The archives ship `include/lowir_interface.h` along with static (`lib/liburc_c_api.a`) and shared (`liburc_c_api.so` / `.dylib`) libraries at **ABI 9** (backward-compatible with ABI 2–9; symbols retain the `cppgm_lowir_*` prefix for ABI compatibility; check `cppgm_lowir_abi_version()` at runtime if using ABI 7 x86-64 FMA, ABI 8 AArch64 `f16` / rounding ops or ABI 9 `tzcnt` / `lzcnt`). Link with `-Llib -lurc_c_api` and `'-Wl,-rpath,$ORIGIN/lib'` (Linux) or `-Wl,-rpath,@loader_path/lib` (macOS).

On Linux x86-64 and AArch64, split functions and globals into separate sections so `ld`/`lld` can dead-strip unused code with `-Wl,--gc-sections`:

```c
uint32_t flags = CPPGM_COMPILE_FUNCTION_SECTIONS | CPPGM_COMPILE_DATA_SECTIONS;
if (!cppgm_lowir_compile_with_flags(module, 3, CPPGM_CODE_PIC, flags)) {
    fprintf(stderr, "%s\n", cppgm_lowir_error(module));
}
```

## Run the WASI download

The `wasm32-wasip1` archive contains `bin/urc.wasm`, `bin/urustc.wasm`, and the stage tools:

```sh
wasmtime --dir . bin/urc.wasm --emit-lowir hello.cpp -o hello.lowir
```

See the [WASI guide](wasm.md) for building Wasm modules, threading, and [compiling Rust with `urustc.wasm`](wasm.md#compile-rust).

## Build from source

Install the Rust toolchain pinned in `rust-toolchain.toml`, Make, and a host C++ compiler (`g++` or `clang++`). Both `source` and `source-with-tests` build completely offline:

```sh
cargo build --release --locked --workspace --offline
make library
target/release/urc --version
```

From a source checkout, pass `-Icrates/c-api/include` when compiling LowIR C clients. With `source-with-tests`, run workspace tests or targeted compliance checks (see [Tests and benchmarks](validation.md)):

```sh
cargo test --locked --workspace --offline
make validation BIN_DIR=target/release FEATURES="preprocessing-tokens cpp-syntax"
```

### Bootstrapping with a released `urustc`

CI and release builds compile `urustc` using the prior release pinned in [tools/released_compiler.json](../tools/released_compiler.json). You can do the same locally:

```sh
export RUSTC=$(python3 tools/released_compiler.py target/released)
cargo build --release --locked --workspace --bins --offline
make library
```

On Windows, clone with sparse checkout to skip two C-frontend test files whose names contain backslashes (Developer Mode is required for symlinks):

```sh
git clone --no-checkout -c core.autocrlf=false -c core.symlinks=true -c core.protectNTFS=false https://github.com/urustc/urustc
cd urustc
git sparse-checkout set --no-cone '/*' '!/validation/suite/c-frontend/'
git checkout
```

### Maintainer releases

Rehearse a release without publishing via `gh workflow run release.yml --ref main` (artifacts upload to `verified-downloads`). To publish a release, bump the version in `Cargo.toml`, refresh `Cargo.lock`, rehearse the commit, and push a matching `vX.Y.Z` tag; see [release.yml](../.github/workflows/release.yml) for the full verification pipeline.
