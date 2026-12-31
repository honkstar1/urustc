# Incremental builds

When you edit a crate in a Cargo workspace, Cargo re-invokes the compiler for that crate and every crate that depends on it. With `-C incremental=DIR`, `urustc` caches each crate's outputs and checks whether the crate's inputs—including only the parts of upstream crates it actually depends on—still produce byte-identical output. Unchanged downstream libraries are restored immediately, and executables are relinked only when their own code, a dependency's code, or the link inputs changed.

Cargo passes `-C incremental` automatically for dev builds. Set `CARGO_INCREMENTAL=1` for incremental release builds, or `CARGO_INCREMENTAL=0` to force full recompilation.

## Using `cargo urc`

`cargo urc` wraps Cargo using the `urustc` binary beside it. Add `urustc`'s directory to `PATH` and [build the standard library](releases.md#compile-rust) once:

```sh
cargo urc build
cargo urc test -p app
cargo urc build --explain-reuse
```

`cargo urc` accepts every Cargo subcommand and flag, and differs from `RUSTC=urustc cargo` in three ways:

- Writes artifacts to `target/urc` so it does not overwrite `rustc` builds (override with `--target-dir`).
- Enables incremental reuse for `--release` builds by default.
- Evicts cached units unused for 30 days.

| Flag | Effect |
| --- | --- |
| `--explain-reuse` | Print whether each crate was compiled, reused, or relinked, and why |
| `--check-reuse` | Recompile reused crates in the background and fail if any output byte differs |
| `--no-reuse` | Disable cache reuse for this invocation (same as `CARGO_INCREMENTAL=0`) |

### Example: editing a private function

Suppose `app` depends on `mid`, which depends on `leaf`. After changing a private function body in `leaf/src/lib.rs`, running `cargo urc build --explain-reuse` prints:

```text
compiled  leaf  the file leaf/src/lib.rs
reused    mid   leaf was written again, with the same interface
linked    app   leaf has new code
1 compiled, 2 reused, 1 linked
```

`leaf` recompiles, `mid` is restored from cache in milliseconds because `leaf`'s public interface did not change, and `app` relinks against the updated `leaf` object without recompiling its own Rust code.

## What triggers a recompile

A crate is recompiled if any of the following change:

- **Toolchain or flags:** Compiler binary, sysroot, working directory, or flags (changing the incremental cache directory or diagnostic format does not invalidate).
- **Source content:** Any `.rs` file or file read by `include!`, `include_str!`, or `include_bytes!` whose contents changed (timestamps alone are ignored; files are re-hashed only when inode, size, or ctime changes).
- **Module discovery:** A new module file appearing at a path the compiler previously probed.
- **Environment & proc macros:** An `env!` / `option_env!` variable, a proc-macro crate's bytes, or (on Linux) files/directories/env vars read by a proc macro. Proc macros that read the clock, inspect all env vars, spawn processes, or touch the network always trigger recompilation when Cargo runs the crate.
- **Upstream crate interface:** Any part of a dependency that this crate actually relies on.

### Library edits and downstream impact

`urustc` splits crate metadata into a **public interface** (everything reachable from public items) and **by-key sections** (bodies and details looked up on demand):

| Edit in a library crate | Downstream crates |
| --- | --- |
| Body of a normal (non-inline, non-generic) function | **Reused** (executables relink) |
| Adding, moving, or changing comments/unused private items | **Reused** (no relink if code unchanged) |
| Shifting line numbers above a function | **Reused**, unless a dependent compiled that function's body |
| Body of a generic, `#[inline]`, or small cross-crate inlined function | **Recompiled** only if the dependent instantiated that body or closure |
| Public signature, type layout (including private fields), trait impl, macro, const value, or inline `const { .. }` | **Recompiled** |

**Linker notes:** Edits that leave generated code identical (such as comments or unused private items) skip relinking too. Linking always runs when `-C link-arg` may reference extra files or when the linker does not support `--dependency-file`. Replacing a system library outside standard search paths is not detected automatically.

## Reliability and troubleshooting

A reused build is guaranteed to be **byte-for-byte identical** to a clean build. Common failures recover automatically without user action:

| Condition | Compiler behavior |
| --- | --- |
| Missing, truncated, or corrupted cache file | Recompiles the crate cleanly |
| Interrupted build (`Ctrl-C` / kill) | Discards partial state; never leaves half-written entries |
| Concurrent builds sharing a cache | Atomic state directories; last completed build wins |
| Compilation error | Never cached; re-runs until fixed |

### Recovering from a suspected cache bug

If a binary behaves as if an edit did not take effect, clean and rebuild the affected crate:

```sh
cargo urc clean -p CRATE    # or: cargo urc clean (for the whole workspace)
cargo urc build
```

Note that `touch`, deleting only the `incremental/` directory, or passing `--no-reuse` will **not** repair a stale artifact that Cargo already considers up to date.

To pinpoint a cache mismatch, run `cargo urc build --check-reuse`. It recompiles every crate Cargo invokes, stops on the first byte difference, clears the stale entry, and saves both versions under the unit's `differs/` directory for bug reports.

**Platform notes:** On Linux, proc macros that bypass libc with raw syscalls are not tracked. On macOS and Windows, proc-macro reads are not intercepted, so crates that invoke proc macros always recompile when Cargo runs them.

You can safely delete the incremental cache directory at any time. To collect per-unit JSON timings (`crate`, `test`, `action`, `linked`, `reason`, `microseconds`), set `URUSTC_REUSE_REPORT=/path/to/log.jsonl`.

## Compiler internals

For contributors working on [`crates/driver/src/rust/reuse`](../crates/driver/src/rust/reuse/mod.rs):

- **Cache layout:** `DIR/<crate>-<hash>/state-<N>/` stores one complete build record, outputs, and source inode marks. Two states are retained so undoing an edit hits the prior state. `link-<output>` and `linked-<output>` track linker inputs and outputs.
- **Input tracking:** All file/env reads must go through [`files.rs`](../crates/driver/src/rust/files.rs) (and libc hooks in [`macro_reads.rs`](../crates/host/src/macro_reads.rs) for proc macros). Add a regression case in [`assignments/rust-incremental-builds`](../assignments/rust-incremental-builds/README.md) for any new input kind.
- **Metadata soundness:** Every metadata section belongs to the public interface unless listed in [`section::BY_KEY`](../crates/frontend-rust/src/metadata/mod.rs). Readers of by-key sections must record queries in [`asked.rs`](../crates/frontend-rust/src/metadata/asked.rs).
- **Deterministic IDs:** Exported declarations are numbered by their position in [`reach.rs`](../crates/frontend-rust/src/metadata/reach.rs)—never by AST node ID, hash-map iteration order, or thread scheduling.

Verify metadata reachability with `URUSTC_VERIFY_METADATA=1`, and test incremental correctness with the validation suites and randomized edit fuzzer:

```sh
make validation FEATURES="rust-incremental-builds rust-cargo-builds"
python3 tools/reuse_edits.py WORKSPACE --urustc target/release/urustc --count 1000
```
