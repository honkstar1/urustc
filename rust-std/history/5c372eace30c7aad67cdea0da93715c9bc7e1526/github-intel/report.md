# Building Rust’s standard library

Measured compiler: urustc at `5c372eace`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: INTEL(R) XEON(R) PLATINUM 8573C. Jobs: 1.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O3` | 1.48× |
| CPU time of parallel builds at `-O3` | 2.64× |
| Elapsed time of parallel builds at `-O3` | 2.28× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `4a37bb15d` on INTEL(R) XEON(R) PLATINUM 8573C. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O3` | 1.503× | 1.478× | -1.7% |
| CPU time of parallel builds at `-O3` | 2.694× | 2.635× | -2.2% |
| Elapsed time of parallel builds at `-O3` | 2.338× | 2.280× | -2.5% |
| Standard library, CPU s | 43.3 | 43.5 | +0.5% |
| std_detect, CPU s | 0.1 | 0.1 | -10.5% |
| panic_unwind, CPU s | 0.0 | 0.0 | -10.3% |
| rustc_std_workspace_core, CPU s | 0.0 | 0.0 | +15.4% |
| rustc_std_workspace_alloc, CPU s | 0.0 | 0.0 | +14.3% |

14 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

## Parallel builds

Clean builds with 4 jobs, which give both the CPU time and the elapsed time. urustc compiles each crate as one unit with several threads. rustc has the 16 codegen units of Cargo’s default release profile, with ThinLTO between them at `-O3`, and in a second setting also a thread of its frontend for each job (`--jobs-frontend`, which is unstable). The speeds above are against the setting that ends first, here in bold.

At `-O3`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 24.6 | 1.00× | 9.2 | 1.00× |
| rustc, 16 units | 55.2 | 2.25× | 26.3 | 2.87× |
| **rustc, 16 units and the parallel frontend** | **64.8** | **2.64×** | **21.0** | **2.28×** |

Both compilers build the crates of `std` and `test` from the `rust-src` component, with the same features, at `-O3`, with one codegen unit and no debug information. rustc does that through Cargo’s `-Z build-std` and `RUSTC_BOOTSTRAP=1`, urustc as when it installs its library. They take turns at the whole library, one process at a time, and repeated builds by urustc must be identical. urustc always optimizes the library, so `-O0` is not measured.

## Crates

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (s) | rustc (s) | Ratio ↓ | urustc (MB) | rustc (MB) | Ratio ↓ | urustc (KB) | rustc (KB) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| core | 9.40 | 12.65 | 0.74 | 4.35 | 12.56 | 0.35 | 493 | 1,103 | 0.45 | 1,271 | 183 | 6.95 |
| std | 4.30 | 6.45 | 0.67 | 1.45 | 6.43 | 0.23 | 179 | 411 | 0.44 | 688 | 345 | 2.00 |
| test | 2.64 | 4.37 | 0.60 | 0.89 | 4.36 | 0.20 | 121 | 260 | 0.47 | 515 | 322 | 1.60 |
| proc_macro | 1.84 | 3.53 | 0.52 | 0.74 | 3.52 | 0.21 | 130 | 271 | 0.48 | 370 | 197 | 1.88 |
| alloc | 1.68 | 2.76 | 0.61 | 0.68 | 2.73 | 0.25 | 137 | 353 | 0.39 | 131 | 42 | 3.13 |
| rustc_demangle | 0.43 | 0.62 | 0.70 | 0.20 | 0.62 | 0.32 | 69 | 162 | 0.43 | 43 | 33 | 1.30 |
| libc | 0.60 | 0.61 | 0.99 | 0.30 | 0.60 | 0.51 | 97 | 246 | 0.40 | 152 | 1 | 103.98 |
| getopts | 0.35 | 0.51 | 0.68 | 0.16 | 0.51 | 0.32 | 73 | 171 | 0.42 | 53 | 27 | 1.95 |
| hashbrown | 0.31 | 0.49 | 0.64 | 0.19 | 0.48 | 0.38 | 76 | 200 | 0.38 | 12 | 1 | 9.29 |
| std_detect | 0.07 | 0.11 | 0.63 | 0.06 | 0.11 | 0.59 | 59 | 152 | 0.39 | 13 | 3 | 4.41 |
| rustc_literal_escaper | 0.08 | 0.06 | 1.39 | 0.07 | 0.06 | 1.19 | 55 | 144 | 0.38 | 8 | 0 | - |
| panic_unwind | 0.03 | 0.04 | 0.79 | 0.03 | 0.03 | 0.85 | 51 | 137 | 0.37 | 2 | 1 | 2.26 |
| unwind | 0.03 | 0.02 | 1.46 | 0.03 | 0.02 | 1.53 | 51 | 128 | 0.40 | 1 | 0 | - |
| panic_abort | 0.02 | 0.02 | 0.89 | 0.02 | 0.02 | 0.94 | 48 | 125 | 0.39 | 0 | 0 | 0.87 |
| rustc_std_workspace_std | 0.02 | 0.02 | 1.19 | 0.02 | 0.02 | 1.32 | 42 | 112 | 0.38 | 0 | 0 | - |
| cfg_if | 0.02 | 0.02 | 1.07 | 0.02 | 0.02 | 1.14 | 37 | 109 | 0.34 | 0 | 0 | - |
| rustc_std_workspace_core | 0.02 | 0.01 | 1.17 | 0.02 | 0.01 | 1.24 | 37 | 113 | 0.33 | 0 | 0 | - |
| rustc_std_workspace_alloc | 0.02 | 0.01 | 1.13 | 0.02 | 0.01 | 1.19 | 37 | 109 | 0.34 | 0 | 0 | - |
| **All** | 21.86 | 32.30 | 0.68 | 9.26 | 32.12 | 0.29 | 493 | 1,103 | 0.45 | 3,258 | 1,155 | 2.82 |

The last columns are the machine code and read-only data in the compiled library. urustc also compiles the functions marked `#[inline]` there, which rustc leaves to the programs that call them.

Not compared, because they are not in both libraries or urustc has its own source: `compiler_builtins` (urustc, 0.08 CPU s), `urustc_allocator` (urustc, 0.02 CPU s), `urustc_proc_macro_server` (urustc, 1.66 CPU s), `client` (rustc, 0.02 CPU s), `compiler_builtins` (rustc, 2.99 CPU s).


[CI run and complete artifacts](https://github.com/honkstar1/urustc/actions/runs/53202787784) · [Results](results.json)
