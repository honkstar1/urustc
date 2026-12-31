# Building Rust’s standard library

Measured compiler: urustc at `9233eccba`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: INTEL(R) XEON(R) PLATINUM 8573C. Jobs: 1.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O3` | 1.49× |
| CPU time of parallel builds at `-O3` | 2.72× |
| Elapsed time of parallel builds at `-O3` | 2.32× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `b694319b6` on AMD EPYC 9V74 80-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different processor).

## Parallel builds

Clean builds with 4 jobs, which give both the CPU time and the elapsed time. urustc compiles each crate as one unit with several threads. rustc has the 16 codegen units of Cargo’s default release profile, with ThinLTO between them at `-O3`, and in a second setting also a thread of its frontend for each job (`--jobs-frontend`, which is unstable). The speeds above are against the setting that ends first, here in bold.

At `-O3`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 23.8 | 1.00× | 9.0 | 1.00× |
| rustc, 16 units | 55.4 | 2.32× | 26.3 | 2.92× |
| **rustc, 16 units and the parallel frontend** | **64.8** | **2.72×** | **20.9** | **2.32×** |

Both compilers build the crates of `std` and `test` from the `rust-src` component, with the same features, at `-O3`, with one codegen unit and no debug information. rustc does that through Cargo’s `-Z build-std` and `RUSTC_BOOTSTRAP=1`, urustc as when it installs its library. They take turns at the whole library, one process at a time, and repeated builds by urustc must be identical. urustc always optimizes the library, so `-O0` is not measured.

## Crates

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (s) | rustc (s) | Ratio ↓ | urustc (MB) | rustc (MB) | Ratio ↓ | urustc (KB) | rustc (KB) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| core | 8.98 | 12.59 | 0.71 | 4.24 | 12.50 | 0.34 | 506 | 1,108 | 0.46 | 1,271 | 183 | 6.95 |
| std | 4.36 | 6.40 | 0.68 | 1.48 | 6.38 | 0.23 | 184 | 413 | 0.45 | 696 | 345 | 2.02 |
| test | 2.67 | 4.37 | 0.61 | 0.93 | 4.36 | 0.21 | 128 | 260 | 0.49 | 516 | 322 | 1.60 |
| proc_macro | 1.82 | 3.50 | 0.52 | 0.73 | 3.49 | 0.21 | 122 | 271 | 0.45 | 369 | 197 | 1.88 |
| alloc | 1.69 | 2.75 | 0.61 | 0.70 | 2.73 | 0.26 | 136 | 350 | 0.39 | 132 | 42 | 3.16 |
| rustc_demangle | 0.43 | 0.62 | 0.70 | 0.20 | 0.62 | 0.32 | 67 | 162 | 0.42 | 43 | 33 | 1.31 |
| libc | 0.57 | 0.61 | 0.93 | 0.30 | 0.60 | 0.50 | 98 | 246 | 0.40 | 152 | 1 | 104.25 |
| getopts | 0.36 | 0.52 | 0.69 | 0.17 | 0.51 | 0.33 | 70 | 171 | 0.41 | 54 | 27 | 1.96 |
| hashbrown | 0.33 | 0.48 | 0.69 | 0.21 | 0.48 | 0.44 | 72 | 200 | 0.36 | 12 | 1 | 9.31 |
| std_detect | 0.07 | 0.11 | 0.63 | 0.06 | 0.11 | 0.59 | 59 | 152 | 0.39 | 13 | 3 | 4.42 |
| rustc_literal_escaper | 0.08 | 0.06 | 1.28 | 0.07 | 0.06 | 1.10 | 54 | 144 | 0.37 | 8 | 0 | - |
| panic_unwind | 0.03 | 0.03 | 0.80 | 0.03 | 0.03 | 0.85 | 51 | 137 | 0.37 | 2 | 1 | 2.26 |
| unwind | 0.04 | 0.02 | 1.63 | 0.04 | 0.02 | 1.73 | 51 | 129 | 0.40 | 1 | 0 | - |
| panic_abort | 0.02 | 0.02 | 1.09 | 0.02 | 0.02 | 1.16 | 48 | 125 | 0.38 | 0 | 0 | 0.87 |
| rustc_std_workspace_std | 0.02 | 0.02 | 1.26 | 0.02 | 0.02 | 1.34 | 42 | 112 | 0.38 | 0 | 0 | - |
| rustc_std_workspace_core | 0.01 | 0.01 | 0.98 | 0.02 | 0.01 | 1.05 | 37 | 113 | 0.33 | 0 | 0 | - |
| cfg_if | 0.02 | 0.01 | 1.11 | 0.02 | 0.01 | 1.18 | 37 | 109 | 0.34 | 0 | 0 | - |
| rustc_std_workspace_alloc | 0.01 | 0.01 | 1.04 | 0.02 | 0.01 | 1.11 | 37 | 109 | 0.34 | 0 | 0 | - |
| **All** | 21.51 | 32.13 | 0.67 | 9.24 | 31.96 | 0.29 | 506 | 1,108 | 0.46 | 3,269 | 1,155 | 2.83 |

The last columns are the machine code and read-only data in the compiled library. urustc also compiles the functions marked `#[inline]` there, which rustc leaves to the programs that call them.

Not compared, because they are not in both libraries or urustc has its own source: `compiler_builtins` (urustc, 0.08 CPU s), `urustc_allocator` (urustc, 0.02 CPU s), `urustc_proc_macro_server` (urustc, 1.38 CPU s), `client` (rustc, 0.02 CPU s), `compiler_builtins` (rustc, 2.96 CPU s).


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52910826791) · [Results](results.json)
