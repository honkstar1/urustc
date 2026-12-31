# Building urustc with rustc and with urustc

Measured compiler: urustc at `9233eccba`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V45 96-Core Processor. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 3.17× |
| Compiling at `-O3` | 2.39× |
| CPU time of parallel builds at `-O0` | 4.21× |
| Elapsed time of parallel builds at `-O0` | 4.30× |
| CPU time of parallel builds at `-O3` | 2.98× |
| Elapsed time of parallel builds at `-O3` | 2.87× |
| Generated code at `-O3` | 1.01× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `1329681d9` on AMD EPYC 9V45 96-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 3.116× | 3.168× | +1.7% |
| Compiling at `-O3` | 2.456× | 2.394× | -2.5% |
| Generated code at `-O3` | 0.989× | 1.005× | +1.6% |
| Standard library, CPU s | 29.3 | 31.2 | +6.5% |
| Build at `-O0`, CPU s | 60.4 | 58.5 | -3.1% |
| Build at `-O3`, CPU s | 209.6 | 216.7 | +3.4% |

## Parallel builds

Clean builds with 4 jobs, which give both the CPU time and the elapsed time. urustc compiles each crate as one unit with several threads. rustc has the 16 codegen units of Cargo’s default release profile, with ThinLTO between them at `-O3`, and in a second setting also a thread of its frontend for each job (`--jobs-frontend`, which is unstable). The speeds above are against the setting that ends first, here in bold.

At `-O0`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 58.5 | 1.00× | 18.4 | 1.00× |
| rustc, 16 units | 228.3 | 3.90× | 80.4 | 4.37× |
| **rustc, 16 units and the parallel frontend** | **246.0** | **4.21×** | **79.2** | **4.30×** |

At `-O3`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 216.7 | 1.00× | 61.2 | 1.00× |
| **rustc, 16 units** | **645.3** | **2.98×** | **175.7** | **2.87×** |
| rustc, 16 units and the parallel frontend | 656.8 | 3.03× | 196.3 | 3.21× |

The workload is the clean release build of this repository’s compiler and stage tools (`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` changes the optimization level alone.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O0` | 185.3 | 58.5 | 3.17× | 106.5 | 18.4 | 5.79× |
| `-O3` | 518.9 | 216.7 | 2.39× | 267.2 | 61.2 | 4.37× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

urustc also builds its standard library once per installation: 31.2 CPU s, 10.0 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at `-O3`. All executables and libraries of every rebuild must be identical.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 226.729 | 230.036 | 0.99× |
| 2 | 230.552 | 224.756 | 1.03× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 0.989. A/A variation limits conclusions about small differences.

## Units at `-O0`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.6 lib | 14.65 | 44.05 | 0.33 | 1,318 | 3,503 |
| urc_frontend_cpp 0.18.6 lib | 8.65 | 84.14 | 0.10 | 836 | 6,659 |
| urc_codegen_native 0.18.6 lib | 3.83 | 10.57 | 0.36 | 382 | 1,108 |
| urc_lowir_opt 0.18.6 lib | 3.58 | 11.15 | 0.32 | 395 | 1,154 |
| urc_driver 0.18.6 lib | 1.42 | 5.39 | 0.26 | 234 | 679 |
| cppgm 0.18.6 bin | 1.19 | 1.30 | 0.91 | 739 | 1,015 |
| urc 0.18.6 bin | 1.15 | 1.29 | 0.89 | 738 | 1,018 |
| urustc 0.18.6 bin | 1.07 | 1.23 | 0.87 | 816 | 710 |
| lowir2native 0.18.6 bin | 0.98 | 0.98 | 1.01 | 665 | 541 |
| ppexpr 0.18.6 bin | 0.94 | 0.83 | 1.13 | 623 | 508 |
| abimangle 0.18.6 bin | 0.92 | 0.84 | 1.10 | 625 | 510 |
| preproc 0.18.6 bin | 0.91 | 0.85 | 1.07 | 634 | 518 |
| all 28 shared units | 46.30 | 174.25 | 0.27 | 1,318 | 6,659 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| ppexpr 0.18.6 bin | 0.94 | 0.83 | 1.13 | 623 | 508 |
| abimangle 0.18.6 bin | 0.92 | 0.84 | 1.10 | 625 | 510 |
| preproc 0.18.6 bin | 0.91 | 0.85 | 1.07 | 634 | 518 |
| posttoken 0.18.6 bin | 0.89 | 0.83 | 1.06 | 630 | 508 |
| lowir 0.18.6 bin | 0.86 | 0.83 | 1.04 | 619 | 499 |
| cargo_urc 0.18.6 bin | 0.89 | 0.87 | 1.02 | 633 | 503 |
| pptoken 0.18.6 bin | 0.84 | 0.83 | 1.02 | 621 | 506 |
| lowir2native 0.18.6 bin | 0.98 | 0.98 | 1.01 | 665 | 541 |

## Units at `-O3`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.6 lib | 87.39 | 248.37 | 0.35 | 1,373 | 4,144 |
| urc_frontend_cpp 0.18.6 lib | 33.81 | 86.84 | 0.39 | 916 | 2,592 |
| urc_lowir_opt 0.18.6 lib | 22.51 | 65.69 | 0.34 | 415 | 1,297 |
| urc_codegen_native 0.18.6 lib | 21.52 | 52.62 | 0.41 | 413 | 1,219 |
| urc_driver 0.18.6 lib | 12.85 | 23.04 | 0.56 | 281 | 760 |
| urc_codegen_wasm 0.18.6 lib | 4.73 | 10.71 | 0.44 | 135 | 448 |
| urc_lowir 0.18.6 lib | 2.27 | 5.94 | 0.38 | 116 | 382 |
| urc_asm 0.18.6 lib | 1.03 | 2.11 | 0.49 | 83 | 285 |
| urc_machine 0.18.6 lib | 0.84 | 1.99 | 0.42 | 80 | 275 |
| urc_memory 0.18.6 lib | 0.64 | 1.87 | 0.34 | 109 | 410 |
| urc_backend 0.18.6 lib | 0.41 | 0.88 | 0.47 | 74 | 248 |
| urustc 0.18.6 bin | 0.40 | 0.39 | 1.04 | 329 | 275 |
| all 28 shared units | 191.68 | 503.97 | 0.38 | 1,373 | 4,144 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| lowiropt 0.18.6 bin | 0.22 | 0.16 | 1.44 | 260 | 247 |
| preproc 0.18.6 bin | 0.20 | 0.15 | 1.40 | 256 | 248 |
| abimangle 0.18.6 bin | 0.21 | 0.15 | 1.40 | 256 | 249 |
| ppexpr 0.18.6 bin | 0.20 | 0.15 | 1.38 | 255 | 247 |
| posttoken 0.18.6 bin | 0.20 | 0.15 | 1.35 | 256 | 248 |
| urc 0.18.6 bin | 0.23 | 0.17 | 1.33 | 289 | 248 |
| cppgm 0.18.6 bin | 0.27 | 0.20 | 1.33 | 291 | 248 |
| lowir 0.18.6 bin | 0.20 | 0.15 | 1.32 | 252 | 248 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52910826791) · [Results](results.json)
