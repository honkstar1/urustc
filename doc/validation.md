# Tests and benchmarks

[validation/](../validation/) holds `urustc`'s compliance cases, expected outputs, benchmark workloads, and runners.

## Running tests

### Workspace tests and quality audits

```sh
cargo test --locked --workspace         # Rust unit and integration tests
make quality                            # rustfmt, clippy, crate boundaries, unsafe & size audits
python3 -m unittest discover -s tools   # Python tool and exporter tests
```

### Rust compliance suites

Run individual Rust lessons or the full 51-lesson Rust course (requires the pinned Rust 1.101.0 `rust-src` component; see the [Rust course guide](../assignments/rustgm.md#running-tests) for hosted, bootstrap, and self-hosting suites):

```sh
make validation FEATURES="rust-tokens rust-incremental-builds"
python3 tools/rust_course.py
```

Verify byte-identical Rust LowIR round-trips with [`round_trip.py`](rust-integration.md#rust-lowir-round-trip).

### C and C++ compliance suites

Install the host dependencies listed in [Tests](../.github/workflows/tests.yml) (plus Valgrind for LowIR/machine optimization instruction-count checks), install the Wasm test tools once, and run the strict suite or specific [features](../assignments/feature-map.md):

```sh
perl validation/suite/scripts/install_wasm_tools.pl --prefix "$PWD/target/wasm-tools"
export PATH="$PWD/target/wasm-tools/bin:$PATH"

make validation                                                 # 35 core C/C++ compliance features (PA1–PA35)
make validation BIN_DIR=target/release FEATURES="template-deduction lowir"
python3 tools/validation.py --bin-dir target/release --feature c-frontend --feature compiler-performance
```

`make validation` stages a fresh isolated copy (including uncommitted local edits) and verifies staged binaries with SHA-256. To keep a persistent staging directory for repeated C/C++ runs or LowIR C API checks:

```sh
python3 tools/validation.py --stage target/validation --libraries
cd target/validation
export CPPGM_SKIP_DEV_REBUILD=1 CPPGM_LOWIR_DIRECT_TEXT_COMPARE=1
make test-lowir-library-nobuild
make -C pa38 test
```

`make validation FEATURES="x86_64-windows"` checks the Windows target. It compiles and refuses without further setup, and links and runs when the variables in [its README](../validation/suite/x86_64-windows/README.md#run-the-checks) name a linker.

### CI coverage

The test-count badges at the top of [README.md](../README.md) break down each published CI category separately (Rust manifests, Rust hosted & cross-target checks, C++ strict compliance, C / AArch64 / i386 suites, and workspace unit & doc tests)—click any badge for its per-suite report. Across workflows, [Tests](../.github/workflows/tests.yml) runs:

| Lane | Coverage |
| --- | --- |
| Workspace & audits | Formatting, Clippy, size/boundary/unsafe/dependency audits, Python tests, debug & release unit tests, standalone lesson exports |
| Rust course | All 51 lessons over `rust-src` and locked crates, language rules, random programs against `rustc`, one thread against several |
| Self-hosting | Two-stage self-hosting and every lesson again with the self-built compiler. Runs on `main`, weekly and on demand, not on pull requests: start it with `gh workflow run tests.yml --ref BRANCH` |
| Host matrix | Ubuntu 24.04 & 26.04 with both GCC/libstdc++ and Clang/libc++ (strict C++ report, debug info, target features) |
| Targets & C API | C frontend & interop (PA38), Arm64 (PA39), i386 (PA40), incremental reuse, preprocessing stage tools, static/shared LowIR C API |
| Language & fuzz suites | Pinned GCC/Clang suites, C tests, Boost replay; scheduled runs add Csmith, GCC torture, musl, and LLVM runtime tests |
| [Historical compatibility](../.github/workflows/compatibility.yml) | Frozen `cppgm` PA35 fixed-point bootstrap, baseline replay, and 547-object WASI reproduction |

## Reproducing benchmarks

### Rust suites

All Rust benchmark suites run via [tools/rust_benchmarks.py](../tools/rust_benchmarks.py) against the pinned `rustc 1.101.0` toolchain, linking both compilers with the same bundled LLD for fair comparisons:

```sh
# 21 small codegen cases (~15 min)
python3 tools/rust_benchmarks.py codegen \
  --compiler target/release/urustc --output target/bench-codegen

# 20 rustc-perf crates (cold + per-crate alternating runs)
python3 tools/rust_benchmarks.py crates \
  --compiler target/release/urustc --jobs 4 --output target/bench-crates

# Self-build (rustc vs urustc, plus paired self-hosted rebuilds; ~2 h on 4 CPUs)
python3 tools/rust_benchmarks.py self-build \
  --compiler target/release/urustc --jobs 4 --output target/bench-self
```

| Suite | Measures | Details |
| --- | --- | --- |
| `rust-self-build` / `-arm` / `-wasm` | Clean `-O0`/`-O3` builds of `urustc` (1 unit & parallel 16-CGU) plus byte-identical self-hosted rebuilds | [rust-cargo README](../validation/suite/benchmarks/rust-cargo/README.md#building-urustc-itself) |
| `rust-codegen` | 21 focused codegen cases at `-O0`/`-O3` (CPU time & Cachegrind instructions) | [rust-codegen README](../validation/suite/benchmarks/rust-codegen/README.md) |
| `rust-std` | Building `core`, `alloc`, `std`, `proc_macro`, and `test` at `-O3` vs `-Z build-std` | [rust-std README](../validation/suite/benchmarks/rust-std/README.md) |
| `rust-crates` | 20 well-known `rustc-perf` crates at `-O0`/`-O3` (cold & isolated) | [rust-crates README](../validation/suite/benchmarks/rust-crates/README.md) |
| `rust-runtime` / `rust-wasm` / `rust-arm` | Compiling and running 12 `rustc-perf` programs on Linux x86-64, WASI, and Arm64 | [rust-runtime README](../validation/suite/benchmarks/rust-runtime/README.md) |

To gate a local compiler patch against the compile-time instruction budget (`≤1.005×`), run `tools/compile_gate.py` (see [Change review](change-review.md#compile-instruction-budget)).

### C, C++, and Wasm suites

Hosted C/C++/Wasm suites (`public`, `internal`, `index-cpp`, `boost`, `godot`, `simdjson`, `wasm`, `wasm-selfbuild`, `compiler-performance`, and `llvm`) are driven by [tools/benchmark.sh](../tools/benchmark.sh) inside a staged validation tree (`python3 tools/validation.py --stage target/validation --libraries`).

### CI benchmark publication

After [Tests](../.github/workflows/tests.yml) passes on `main` (or on a PR with the `run-benchmarks` label), [Benchmark queue](../.github/workflows/benchmark-queue.yml) dispatches up to eight suites in parallel against the tested release archive. Only `main` runs publish SVGs and full reports to the [benchmark-badges branch](https://github.com/urustc/urustc/tree/benchmark-badges) via [tools/publish.sh](../tools/publish.sh); failed runs leave prior validated badges intact. Click any badge in [README.md](../README.md) for host details, linker hashes, and exact commit provenance.

## Historical compatibility

Ordinary validation and benchmarks never require a `cppgm` checkout or release. Two optional commands check equivalence against the frozen `cppgm v0.13.11` baseline recorded in [validation/baseline.json](../validation/baseline.json).

### Original student assignments

Fetch the pinned `cppgm-assignments` commit (requires network) and run its C++ harness with the Rust tools:

```sh
make course-test
make course-test PA="1 2 3 4 16 38" BIN_DIR="$PWD/target/release"
```

### Historical comparisons

Replay the original Git-archived test suite and verify the PA35 C++ fixed-point bootstrap (confirming the self-built compiler converges and reproduces all 547 objects and the binary identically to the host C++ compiler):

```sh
python3 tools/compatibility.py
python3 tools/validation.py --baseline
python3 tools/validation.py --baseline --stage target/compatibility \
  python3 "$PWD/tools/bootstrap.py" --historical --jobs 4
```

For the matching WASI 547-object comparison, see [wasm.md](wasm.md#compare-with-the-frozen-cppgm-compiler).
