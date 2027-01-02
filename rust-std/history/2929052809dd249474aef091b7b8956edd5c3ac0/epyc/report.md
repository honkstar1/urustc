# Building Rust’s standard library

Measured compiler: urustc at `292905280`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 7763 64-Core Processor. Jobs: 1.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O3` | 1.40× |
| CPU time of parallel builds at `-O3` | 2.59× |
| Elapsed time of parallel builds at `-O3` | 2.19× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `1329681d9` on AMD EPYC 7763 64-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O3` | 1.435× | 1.401× | -2.4% |
| Standard library, CPU s | 44.9 | 47.0 | +4.7% |
| proc_macro, CPU s | 1.5 | 1.8 | +19.0% |
| libc, CPU s | 0.5 | 0.7 | +25.1% |
| rustc_demangle, CPU s | 0.4 | 0.4 | +12.8% |
| getopts, CPU s | 0.3 | 0.3 | +14.9% |
| hashbrown, CPU s | 0.2 | 0.3 | +77.7% |
| rustc_literal_escaper, CPU s | 0.1 | 0.1 | +18.8% |
| unwind, CPU s | 0.0 | 0.0 | +13.6% |
| rustc_std_workspace_core, CPU s | 0.0 | 0.0 | -13.8% |

10 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

## Parallel builds

Clean builds with 4 jobs, which give both the CPU time and the elapsed time. urustc compiles each crate as one unit with several threads. rustc has the 16 codegen units of Cargo’s default release profile, with ThinLTO between them at `-O3`, and in a second setting also a thread of its frontend for each job (`--jobs-frontend`, which is unstable). The speeds above are against the setting that ends first, here in bold.

At `-O3`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 25.9 | 1.00× | 9.8 | 1.00× |
| rustc, 16 units | 57.4 | 2.22× | 27.8 | 2.84× |
| **rustc, 16 units and the parallel frontend** | **67.1** | **2.59×** | **21.4** | **2.19×** |

Both compilers build the crates of `std` and `test` from the `rust-src` component, with the same features, at `-O3`, with one codegen unit and no debug information. rustc does that through Cargo’s `-Z build-std` and `RUSTC_BOOTSTRAP=1`, urustc as when it installs its library. They take turns at the whole library, one process at a time, and repeated builds by urustc must be identical. urustc always optimizes the library, so `-O0` is not measured.

## Crates

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (s) | rustc (s) | Ratio ↓ | urustc (MB) | rustc (MB) | Ratio ↓ | urustc (KB) | rustc (KB) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| core | 10.54 | 13.13 | 0.80 | 4.81 | 13.02 | 0.37 | 499 | 1,095 | 0.46 | 1,271 | 183 | 6.95 |
| std | 4.26 | 6.26 | 0.68 | 1.53 | 6.24 | 0.24 | 178 | 413 | 0.43 | 688 | 345 | 2.00 |
| test | 2.48 | 4.17 | 0.60 | 0.96 | 4.16 | 0.23 | 121 | 260 | 0.47 | 515 | 322 | 1.60 |
| proc_macro | 1.80 | 3.37 | 0.54 | 0.75 | 3.35 | 0.22 | 129 | 273 | 0.47 | 370 | 197 | 1.88 |
| alloc | 1.79 | 2.75 | 0.65 | 0.71 | 2.73 | 0.26 | 133 | 350 | 0.38 | 131 | 42 | 3.13 |
| libc | 0.67 | 0.66 | 1.01 | 0.34 | 0.66 | 0.52 | 100 | 246 | 0.41 | 152 | 1 | 103.98 |
| rustc_demangle | 0.42 | 0.60 | 0.70 | 0.20 | 0.59 | 0.33 | 70 | 164 | 0.42 | 43 | 33 | 1.30 |
| getopts | 0.35 | 0.49 | 0.71 | 0.16 | 0.49 | 0.34 | 72 | 171 | 0.42 | 53 | 27 | 1.95 |
| hashbrown | 0.35 | 0.49 | 0.71 | 0.16 | 0.48 | 0.34 | 79 | 201 | 0.39 | 12 | 1 | 9.29 |
| std_detect | 0.08 | 0.11 | 0.73 | 0.08 | 0.11 | 0.71 | 59 | 154 | 0.38 | 13 | 3 | 4.41 |
| rustc_literal_escaper | 0.09 | 0.06 | 1.42 | 0.08 | 0.06 | 1.24 | 55 | 144 | 0.38 | 8 | 0 | - |
| panic_unwind | 0.04 | 0.04 | 1.03 | 0.04 | 0.03 | 1.08 | 52 | 137 | 0.38 | 2 | 1 | 2.26 |
| unwind | 0.04 | 0.02 | 1.69 | 0.04 | 0.02 | 1.77 | 51 | 128 | 0.40 | 1 | 0 | - |
| panic_abort | 0.03 | 0.02 | 1.28 | 0.03 | 0.02 | 1.32 | 49 | 125 | 0.39 | 0 | 0 | 0.87 |
| rustc_std_workspace_std | 0.03 | 0.02 | 1.53 | 0.03 | 0.02 | 1.58 | 42 | 112 | 0.38 | 0 | 0 | - |
| rustc_std_workspace_core | 0.02 | 0.02 | 1.09 | 0.02 | 0.02 | 1.12 | 37 | 113 | 0.33 | 0 | 0 | - |
| cfg_if | 0.02 | 0.02 | 1.18 | 0.02 | 0.02 | 1.22 | 37 | 109 | 0.34 | 0 | 0 | - |
| rustc_std_workspace_alloc | 0.02 | 0.02 | 1.25 | 0.02 | 0.02 | 1.29 | 37 | 109 | 0.34 | 0 | 0 | - |
| **All** | 23.02 | 32.25 | 0.71 | 9.97 | 32.03 | 0.31 | 499 | 1,095 | 0.46 | 3,258 | 1,155 | 2.82 |

The last columns are the machine code and read-only data in the compiled library. urustc also compiles the functions marked `#[inline]` there, which rustc leaves to the programs that call them.

Not compared, because they are not in both libraries or urustc has its own source: `compiler_builtins` (urustc, 0.08 CPU s), `urustc_allocator` (urustc, 0.03 CPU s), `urustc_proc_macro_server` (urustc, 1.58 CPU s), `client` (rustc, 0.02 CPU s), `compiler_builtins` (rustc, 3.46 CPU s).


[CI run and complete artifacts](https://github.com/honkstar1/urustc/actions/runs/53260633985) · [Results](results.json)
