# Change review and quality gates

Every compiler change in `urustc` is verified for correctness, code structure, thread determinism, and compile-time instruction cost before landing.

## Landing a change

1. **Reproduce at the owner.** Reduce a bug to the earliest owning [feature](../assignments/feature-map.md), establish the expected output independently, and include a nearby control case that must keep passing or failing. For performance changes, isolate the bottleneck on a reproducible input.
2. **Keep commits bisectable.** Fix the root cause cleanly without leaving superseded paths behind. Keep a bug fix and its regression test together; separate mechanical refactors and benchmark updates. Follow [validation/README.md](../validation/README.md#adding-a-regression) for any intentional expectation change.
3. **Verify locally.** Run affected feature suites, `make quality`, `make test`, and the [Rust check matrix](rust-integration.md#what-a-change-must-pass). For algorithmic complexity changes, verify scaling across sizes with [frontend_scaling](../validation/suite/benchmarks/frontend_scaling/README.md#rust); for optimizer/backend edits, also check generated program correctness, speed, and size.
4. **Gate compile speed.** Run [tools/compile_gate.py](#compile-instruction-budget) against the base commit before merging (docs- and test-only changes are exempt).
5. **Report clearly.** Record base and candidate commits, root cause, test coverage, any changed outputs, and measured costs in the PR description. Never count skipped or failed reference runs as passes.

## Local quality audits

```sh
make quality                                 # rustfmt, clippy (-D warnings), crate boundaries, unsafe & size caps
make check                                   # compile-check all workspace targets
python3 tools/check_threads.py target/release/urustc   # assert identical outputs & diagnostics across 1, 2, 8, 32 threads
```

`make quality` enforces strict file and function size caps (using module roles in [notes/rust-module-roles.json](../notes/rust-module-roles.json)), rejects formatting exemptions and legacy `_h.rs`/`_cpp.rs` filenames, and ensures `unsafe` never leaks outside `urc-memory`, `urc-host`, and `urc-c-api`. Run Miri when modifying unsafe ownership or aliasing code.

| Code unit | Max formatted code lines |
| --- | ---: |
| Implementation module | 3,000 |
| Interface module | 2,400 |
| Data-model module | 1,800 |
| Function, closure, or macro | 240 |
| Dispatch function (`match` with ≥8 arms) | 360 |

## Compile instruction budget

Every compiler change—including correctness fixes—is measured against its base commit on Linux x86-64 using `perf` user-instruction counters and GNU `time` (`URUSTC_THREADS=1`, pinned `rust-src`, and identical bundled LLD):

| Suite | Frozen workload |
| --- | --- |
| `cpp` | [semantic_overload.cpp + 51 headers](../validation/suite/benchmarks/self_compile/stable/FROZEN_HEADERS.md) → object at `-O0` and `-O3` |
| `rust` | Pinned Rust 1.101.0 `core` metadata + archive (`abort` profile) at `-O3` |
| `rust` | [models.rs](../validation/suite/benchmarks/rust-codegen/models.rs) (`rlib`) + [bench.rs](../validation/suite/benchmarks/rust-codegen/bench.rs) (compile & link), separately at `-O0` and `-O3` |

Build both revisions with the same toolchain and default release profile in separate target directories, then run `--suite rust`, `--suite cpp`, or `--suite both`:

```sh
# In base and candidate checkouts:
cargo build --release --locked -p urc-c-api --bin urc --bin urustc

# From the candidate checkout:
python3 tools/compile_gate.py ../base/target/release target/release \
  --suite both --output target/compile-review
```

`compile_gate.py` calibrates with two base runs, executes alternating `ABBA` and `BAAB` blocks, verifies identical outputs/diagnostics, and checks `samples.jsonl`:

- **Pass threshold:** The median candidate/base instruction ratio must be **≤ 1.005** on every workload and optimization level (gains on one workload cannot offset a regression on another).
- **Noise check:** Runs with missing counters or a within-side spread (`max/min − 1`) above **0.5%** are inconclusive and must be repeated on a quiet host.
- **Byte diffs first:** Investigate any changed output bytes before interpreting instruction counts; never alter frozen workloads to hide a regression.

## Compiler build options

For experiments changing how `urustc` itself is built (target CPU flags, LTO, linker order), keep compiler inputs and flags fixed and compare across link layouts; see [doc/build-options.md](build-options.md).
