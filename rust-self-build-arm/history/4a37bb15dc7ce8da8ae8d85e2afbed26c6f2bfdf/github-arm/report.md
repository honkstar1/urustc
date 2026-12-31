# Building urustc on Arm64 with rustc and with urustc

Measured compiler: urustc at `4a37bb15d`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Arm Neoverse N2 (implementer 0x41, part 0xd49, r0p0). Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `0a580a34d4801234f4c61721e0cd6b8c031aee81b9309304026504624b769103`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 5.48× |
| Compiling at `-O3` | 3.52× |
| CPU time of parallel builds at `-O0` | 6.12× |
| Elapsed time of parallel builds at `-O0` | 6.63× |
| CPU time of parallel builds at `-O3` | 3.78× |
| Elapsed time of parallel builds at `-O3` | 3.38× |
| Generated code at `-O3` | 0.96× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `9233eccba` on Arm Neoverse N2 (implementer 0x41, part 0xd49, r0p0). Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 5.634× | 5.481× | -2.7% |
| Compiling at `-O3` | 3.447× | 3.518× | +2.1% |
| CPU time of parallel builds at `-O0` | 5.297× | 6.122× | +15.6% |
| Elapsed time of parallel builds at `-O0` | 6.048× | 6.629× | +9.6% |
| CPU time of parallel builds at `-O3` | 3.688× | 3.776× | +2.4% |
| Elapsed time of parallel builds at `-O3` | 3.311× | 3.378× | +2.0% |
| Generated code at `-O3` | 0.952× | 0.964× | +1.2% |
| Standard library, CPU s | 26.3 | 27.8 | +5.5% |
| Build at `-O0`, CPU s | 55.6 | 54.7 | -1.6% |
| Build at `-O3`, CPU s | 181.5 | 186.4 | +2.7% |

## Parallel builds

Clean builds with 4 jobs, which give both the CPU time and the elapsed time. urustc compiles each crate as one unit with several threads. rustc has the 16 codegen units of Cargo’s default release profile, with ThinLTO between them at `-O3`, and in a second setting also a thread of its frontend for each job (`--jobs-frontend`, which is unstable). The speeds above are against the setting that ends first, here in bold.

At `-O0`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 54.7 | 1.00× | 17.3 | 1.00× |
| rustc, 16 units | 317.0 | 5.80× | 118.1 | 6.82× |
| **rustc, 16 units and the parallel frontend** | **334.8** | **6.12×** | **114.8** | **6.63×** |

At `-O3`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 186.4 | 1.00× | 57.3 | 1.00× |
| **rustc, 16 units** | **703.7** | **3.78×** | **193.5** | **3.38×** |
| rustc, 16 units and the parallel frontend | 739.8 | 3.97× | 221.3 | 3.86× |

The workload is the clean release build of this repository’s compiler and stage tools (`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` changes the optimization level alone.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O0` | 299.8 | 54.7 | 5.48× | 191.4 | 17.3 | 11.05× |
| `-O3` | 655.6 | 186.4 | 3.52× | 368.3 | 57.3 | 6.43× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

urustc also builds its standard library once per installation: 27.8 CPU s, 8.8 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at `-O3`. All executables and libraries of every rebuild must be identical.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 190.116 | 197.475 | 0.96× |
| 2 | 189.591 | 196.320 | 0.97× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 1.005. A/A variation limits conclusions about small differences.

## Units at `-O0`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.7 lib | 16.17 | 67.45 | 0.24 | 1,530 | 3,498 |
| urc_frontend_cpp 0.18.7 lib | 10.34 | 166.16 | 0.06 | 858 | 6,485 |
| urc_lowir_opt 0.18.7 lib | 4.08 | 15.88 | 0.26 | 438 | 1,126 |
| urc_codegen_native 0.18.7 lib | 3.83 | 14.72 | 0.26 | 422 | 1,079 |
| urc_driver 0.18.7 lib | 1.68 | 6.76 | 0.25 | 241 | 638 |
| urustc 0.18.7 bin | 1.12 | 1.36 | 0.82 | 1,041 | 721 |
| urc 0.18.7 bin | 1.08 | 1.58 | 0.68 | 898 | 1,038 |
| cppgm 0.18.7 bin | 1.08 | 1.63 | 0.66 | 940 | 1,040 |
| lowir2native 0.18.7 bin | 0.91 | 0.92 | 0.99 | 768 | 544 |
| lowiropt 0.18.7 bin | 0.83 | 0.97 | 0.85 | 710 | 495 |
| lowir 0.18.7 bin | 0.78 | 0.81 | 0.96 | 669 | 491 |
| ppexpr 0.18.7 bin | 0.76 | 0.87 | 0.88 | 701 | 488 |
| all 28 shared units | 49.29 | 294.19 | 0.17 | 1,530 | 6,485 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| lowir2native 0.18.7 bin | 0.91 | 0.92 | 0.99 | 768 | 544 |
| lowir 0.18.7 bin | 0.78 | 0.81 | 0.96 | 669 | 491 |
| ppexpr 0.18.7 bin | 0.76 | 0.87 | 0.88 | 701 | 488 |
| pptoken 0.18.7 bin | 0.75 | 0.86 | 0.87 | 686 | 490 |
| cargo_urc 0.18.7 bin | 0.75 | 0.88 | 0.86 | 694 | 489 |
| posttoken 0.18.7 bin | 0.76 | 0.89 | 0.85 | 685 | 493 |
| preproc 0.18.7 bin | 0.75 | 0.88 | 0.85 | 703 | 492 |
| lowiropt 0.18.7 bin | 0.83 | 0.97 | 0.85 | 710 | 495 |

## Units at `-O3`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.7 lib | 87.99 | 356.52 | 0.25 | 1,409 | 4,837 |
| urc_frontend_cpp 0.18.7 lib | 31.56 | 107.01 | 0.29 | 930 | 2,560 |
| urc_lowir_opt 0.18.7 lib | 19.75 | 73.42 | 0.27 | 423 | 1,270 |
| urc_codegen_native 0.18.7 lib | 17.74 | 57.68 | 0.31 | 419 | 1,184 |
| urc_driver 0.18.7 lib | 9.96 | 29.52 | 0.34 | 285 | 745 |
| urc_codegen_wasm 0.18.7 lib | 3.87 | 11.10 | 0.35 | 136 | 422 |
| urc_lowir 0.18.7 lib | 2.03 | 6.97 | 0.29 | 116 | 358 |
| urc_asm 0.18.7 lib | 1.06 | 3.11 | 0.34 | 82 | 258 |
| urc_memory 0.18.7 lib | 0.77 | 2.82 | 0.27 | 112 | 395 |
| urc_machine 0.18.7 lib | 0.68 | 2.04 | 0.33 | 76 | 242 |
| urc_common 0.18.7 lib | 0.40 | 1.25 | 0.32 | 75 | 238 |
| urustc 0.18.7 bin | 0.35 | 0.43 | 0.82 | 319 | 244 |
| all 28 shared units | 178.96 | 655.71 | 0.27 | 1,409 | 4,837 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| pptoken 0.18.7 bin | 0.17 | 0.13 | 1.26 | 244 | 214 |
| abimangle 0.18.7 bin | 0.17 | 0.14 | 1.17 | 251 | 215 |
| ppexpr 0.18.7 bin | 0.17 | 0.14 | 1.17 | 246 | 214 |
| preproc 0.18.7 bin | 0.17 | 0.14 | 1.17 | 249 | 214 |
| lowir 0.18.7 bin | 0.16 | 0.14 | 1.17 | 241 | 211 |
| posttoken 0.18.7 bin | 0.16 | 0.14 | 1.16 | 244 | 255 |
| cppgm 0.18.7 bin | 0.23 | 0.20 | 1.15 | 274 | 214 |
| lowiropt 0.18.7 bin | 0.18 | 0.16 | 1.14 | 246 | 213 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52942221194) · [Results](results.json)
