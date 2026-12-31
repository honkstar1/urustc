# Rust hosted and cross-target tests

11,035 / 11,035 passed.

Compiler: [`f24d6f61b`](https://github.com/urustc/urustc/commit/f24d6f61b54be51c22a403e8332cc04c1bddbc4c) · [CI report](https://github.com/urustc/urustc/actions/runs/52969459474)

Hosted and cross-target Rust checks over the compiled standard library across Linux x86-64, Arm64, WASI, macOS, and Windows, plus Cargo and incremental builds.

| Suite | Passed |
| --- | ---: |
| `rust-core-bootstrap` | 25 |
| `rust-alloc-bootstrap` | 28 |
| `rust-crate-builds` | 1 |
| `rust-std-bootstrap` | 30 |
| `rust-build-scripts` | 7 |
| `rust-upstream-crates` | 12 |
| `rust-proc-macro-host` | 52 |
| `rust-derive-and-attributes` | 38 |
| `rust-panic-unwinding` | 21 |
| `rust-editions` | 47 |
| `rust-target-features` | 116 |
| `rust-async-lowering` | 40 |
| `rust-async-ownership` | 53 |
| `rust-cargo-builds` | 1,869 |
| `rust-incremental-builds` | 36 |
| `rust-aarch64` | 1,716 |
| `rust-wasi` | 1,654 |
| `rust-macos` | 3,492 |
| `rust-windows` | 1,796 |
| `rust-frontend-acceptance` | 2 |
