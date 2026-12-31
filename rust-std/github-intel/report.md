# Building Rust’s standard library

Measured compiler: urustc at `4a37bb15d`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: INTEL(R) XEON(R) PLATINUM 8573C. Jobs: 1.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O3` | 1.50× |
| CPU time of parallel builds at `-O3` | 2.69× |
| Elapsed time of parallel builds at `-O3` | 2.34× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `9233eccba` on INTEL(R) XEON(R) PLATINUM 8573C. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O3` | 1.494× | 1.503× | +0.6% |
| CPU time of parallel builds at `-O3` | 2.717× | 2.694× | -0.8% |
| Elapsed time of parallel builds at `-O3` | 2.315× | 2.338× | +1.0% |
| Standard library, CPU s | 42.9 | 43.3 | +0.9% |
| std_detect, CPU s | 0.1 | 0.1 | +11.3% |
| panic_unwind, CPU s | 0.0 | 0.0 | +11.9% |
| unwind, CPU s | 0.0 | 0.0 | -15.7% |
| panic_abort, CPU s | 0.0 | 0.0 | -13.7% |

14 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

## Parallel builds

Clean builds with 4 jobs, which give both the CPU time and the elapsed time. urustc compiles each crate as one unit with several threads. rustc has the 16 codegen units of Cargo’s default release profile, with ThinLTO between them at `-O3`, and in a second setting also a thread of its frontend for each job (`--jobs-frontend`, which is unstable). The speeds above are against the setting that ends first, here in bold.

At `-O3`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 24.3 | 1.00× | 9.1 | 1.00× |
| rustc, 16 units | 55.8 | 2.30× | 26.6 | 2.92× |
| **rustc, 16 units and the parallel frontend** | **65.4** | **2.69×** | **21.3** | **2.34×** |

Both compilers build the crates of `std` and `test` from the `rust-src` component, with the same features, at `-O3`, with one codegen unit and no debug information. rustc does that through Cargo’s `-Z build-std` and `RUSTC_BOOTSTRAP=1`, urustc as when it installs its library. They take turns at the whole library, one process at a time, and repeated builds by urustc must be identical. urustc always optimizes the library, so `-O0` is not measured.

## Crates

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (s) | rustc (s) | Ratio ↓ | urustc (MB) | rustc (MB) | Ratio ↓ | urustc (KB) | rustc (KB) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| core | 9.05 | 12.89 | 0.70 | 4.25 | 12.79 | 0.33 | 508 | 1,100 | 0.46 | 1,271 | 183 | 6.95 |
| std | 4.42 | 6.48 | 0.68 | 1.50 | 6.46 | 0.23 | 182 | 413 | 0.44 | 696 | 345 | 2.02 |
| test | 2.69 | 4.41 | 0.61 | 0.94 | 4.40 | 0.21 | 128 | 260 | 0.49 | 516 | 322 | 1.60 |
| proc_macro | 1.86 | 3.53 | 0.53 | 0.82 | 3.51 | 0.23 | 128 | 270 | 0.47 | 369 | 197 | 1.88 |
| alloc | 1.71 | 2.82 | 0.61 | 0.71 | 2.80 | 0.26 | 135 | 350 | 0.39 | 132 | 42 | 3.16 |
| libc | 0.59 | 0.64 | 0.92 | 0.33 | 0.63 | 0.52 | 99 | 246 | 0.40 | 152 | 1 | 104.25 |
| rustc_demangle | 0.44 | 0.63 | 0.70 | 0.21 | 0.63 | 0.33 | 69 | 164 | 0.42 | 43 | 33 | 1.31 |
| getopts | 0.36 | 0.52 | 0.70 | 0.20 | 0.51 | 0.39 | 71 | 171 | 0.42 | 54 | 27 | 1.96 |
| hashbrown | 0.33 | 0.50 | 0.68 | 0.17 | 0.49 | 0.34 | 74 | 200 | 0.37 | 12 | 1 | 9.31 |
| std_detect | 0.08 | 0.11 | 0.70 | 0.07 | 0.11 | 0.67 | 58 | 152 | 0.38 | 13 | 3 | 4.42 |
| rustc_literal_escaper | 0.08 | 0.06 | 1.37 | 0.07 | 0.06 | 1.18 | 54 | 144 | 0.37 | 8 | 0 | - |
| panic_unwind | 0.03 | 0.04 | 0.87 | 0.03 | 0.03 | 0.93 | 51 | 137 | 0.37 | 2 | 1 | 2.26 |
| unwind | 0.03 | 0.02 | 1.34 | 0.03 | 0.02 | 1.41 | 51 | 129 | 0.40 | 1 | 0 | - |
| panic_abort | 0.02 | 0.02 | 0.93 | 0.02 | 0.02 | 0.99 | 48 | 125 | 0.39 | 0 | 0 | 0.87 |
| rustc_std_workspace_std | 0.02 | 0.02 | 1.23 | 0.02 | 0.02 | 1.32 | 42 | 112 | 0.38 | 0 | 0 | - |
| cfg_if | 0.02 | 0.02 | 1.07 | 0.02 | 0.01 | 1.14 | 37 | 109 | 0.34 | 0 | 0 | - |
| rustc_std_workspace_core | 0.01 | 0.01 | 1.01 | 0.02 | 0.01 | 1.07 | 37 | 113 | 0.33 | 0 | 0 | - |
| rustc_std_workspace_alloc | 0.01 | 0.01 | 0.99 | 0.02 | 0.01 | 1.05 | 37 | 109 | 0.34 | 0 | 0 | - |
| **All** | 21.77 | 32.71 | 0.67 | 9.42 | 32.53 | 0.29 | 508 | 1,100 | 0.46 | 3,269 | 1,155 | 2.83 |

The last columns are the machine code and read-only data in the compiled library. urustc also compiles the functions marked `#[inline]` there, which rustc leaves to the programs that call them.

Not compared, because they are not in both libraries or urustc has its own source: `compiler_builtins` (urustc, 0.08 CPU s), `urustc_allocator` (urustc, 0.02 CPU s), `urustc_proc_macro_server` (urustc, 1.40 CPU s), `client` (rustc, 0.02 CPU s), `compiler_builtins` (rustc, 3.03 CPU s).


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52942221194) · [Results](results.json)
