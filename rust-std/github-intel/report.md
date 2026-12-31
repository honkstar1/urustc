# Building Rust’s standard library

Measured compiler: urustc at `f24d6f61b`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Intel(R) Xeon(R) 6975P-C. Jobs: 1.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O3` | 1.60× |
| CPU time of parallel builds at `-O3` | 2.84× |
| Elapsed time of parallel builds at `-O3` | 2.46× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `b694319b6` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O3` | 1.601× | 1.595× | -0.4% |
| CPU time of parallel builds at `-O3` | 2.776× | 2.837× | +2.2% |
| Elapsed time of parallel builds at `-O3` | 2.369× | 2.464× | +4.0% |
| Standard library, CPU s | 30.8 | 30.0 | -2.6% |
| proc_macro, CPU s | 1.2 | 1.3 | +10.5% |
| rustc_demangle, CPU s | 0.3 | 0.3 | +12.0% |
| getopts, CPU s | 0.2 | 0.3 | +16.0% |
| hashbrown, CPU s | 0.1 | 0.2 | +69.6% |
| std_detect, CPU s | 0.0 | 0.1 | +14.4% |
| unwind, CPU s | 0.0 | 0.0 | -16.3% |

12 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

## Parallel builds

Clean builds with 4 jobs, which give both the CPU time and the elapsed time. urustc compiles each crate as one unit with several threads. rustc has the 16 codegen units of Cargo’s default release profile, with ThinLTO between them at `-O3`, and in a second setting also a thread of its frontend for each job (`--jobs-frontend`, which is unstable). The speeds above are against the setting that ends first, here in bold.

At `-O3`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 17.2 | 1.00× | 6.4 | 1.00× |
| rustc, 16 units | 41.4 | 2.41× | 19.8 | 3.09× |
| **rustc, 16 units and the parallel frontend** | **48.7** | **2.84×** | **15.8** | **2.46×** |

Both compilers build the crates of `std` and `test` from the `rust-src` component, with the same features, at `-O3`, with one codegen unit and no debug information. rustc does that through Cargo’s `-Z build-std` and `RUSTC_BOOTSTRAP=1`, urustc as when it installs its library. They take turns at the whole library, one process at a time, and repeated builds by urustc must be identical. urustc always optimizes the library, so `-O0` is not measured.

## Crates

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (s) | rustc (s) | Ratio ↓ | urustc (MB) | rustc (MB) | Ratio ↓ | urustc (KB) | rustc (KB) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| core | 6.36 | 9.64 | 0.66 | 2.92 | 9.54 | 0.31 | 505 | 1,152 | 0.44 | 1,271 | 183 | 6.95 |
| std | 3.06 | 4.79 | 0.64 | 1.05 | 4.77 | 0.22 | 182 | 413 | 0.44 | 696 | 345 | 2.02 |
| test | 1.90 | 3.24 | 0.59 | 0.66 | 3.23 | 0.21 | 128 | 260 | 0.49 | 516 | 322 | 1.60 |
| proc_macro | 1.29 | 2.67 | 0.48 | 0.53 | 2.66 | 0.20 | 125 | 273 | 0.46 | 369 | 197 | 1.88 |
| alloc | 1.19 | 2.07 | 0.57 | 0.49 | 2.05 | 0.24 | 132 | 352 | 0.38 | 132 | 42 | 3.16 |
| rustc_demangle | 0.31 | 0.47 | 0.66 | 0.15 | 0.46 | 0.32 | 69 | 162 | 0.43 | 43 | 33 | 1.31 |
| libc | 0.41 | 0.43 | 0.96 | 0.22 | 0.42 | 0.52 | 99 | 246 | 0.40 | 152 | 1 | 104.25 |
| getopts | 0.26 | 0.39 | 0.67 | 0.12 | 0.38 | 0.32 | 71 | 171 | 0.42 | 54 | 27 | 1.96 |
| hashbrown | 0.23 | 0.36 | 0.63 | 0.11 | 0.36 | 0.30 | 73 | 201 | 0.36 | 12 | 1 | 9.30 |
| std_detect | 0.05 | 0.08 | 0.65 | 0.05 | 0.08 | 0.61 | 58 | 154 | 0.38 | 13 | 3 | 4.42 |
| rustc_literal_escaper | 0.06 | 0.05 | 1.18 | 0.05 | 0.05 | 1.04 | 54 | 144 | 0.37 | 8 | 0 | - |
| panic_unwind | 0.02 | 0.03 | 0.82 | 0.02 | 0.03 | 0.85 | 51 | 137 | 0.37 | 2 | 1 | 2.26 |
| unwind | 0.02 | 0.02 | 1.40 | 0.02 | 0.02 | 1.45 | 51 | 129 | 0.39 | 1 | 0 | - |
| panic_abort | 0.01 | 0.01 | 0.88 | 0.01 | 0.01 | 0.91 | 48 | 126 | 0.38 | 0 | 0 | 0.87 |
| rustc_std_workspace_std | 0.01 | 0.01 | 1.04 | 0.01 | 0.01 | 1.09 | 42 | 112 | 0.37 | 0 | 0 | - |
| rustc_std_workspace_core | 0.01 | 0.01 | 0.94 | 0.01 | 0.01 | 0.99 | 37 | 113 | 0.33 | 0 | 0 | - |
| rustc_std_workspace_alloc | 0.01 | 0.01 | 0.87 | 0.01 | 0.01 | 0.90 | 36 | 109 | 0.33 | 0 | 0 | - |
| cfg_if | 0.01 | 0.01 | 1.02 | 0.01 | 0.01 | 1.06 | 37 | 109 | 0.34 | 0 | 0 | - |
| **All** | 15.21 | 24.27 | 0.63 | 6.45 | 24.11 | 0.27 | 505 | 1,152 | 0.44 | 3,268 | 1,155 | 2.83 |

The last columns are the machine code and read-only data in the compiled library. urustc also compiles the functions marked `#[inline]` there, which rustc leaves to the programs that call them.

Not compared, because they are not in both libraries or urustc has its own source: `compiler_builtins` (urustc, 0.06 CPU s), `urustc_allocator` (urustc, 0.02 CPU s), `urustc_proc_macro_server` (urustc, 0.98 CPU s), `client` (rustc, 0.01 CPU s), `compiler_builtins` (rustc, 2.25 CPU s).


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52977589836) · [Results](results.json)
