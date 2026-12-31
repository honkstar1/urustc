# Building urustc on Arm64 with rustc and with urustc

Measured compiler: urustc at `9233eccba`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Arm Neoverse N2 (implementer 0x41, part 0xd49, r0p0). Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `0a580a34d4801234f4c61721e0cd6b8c031aee81b9309304026504624b769103`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 5.63× |
| Compiling at `-O3` | 3.45× |
| CPU time of parallel builds at `-O0` | 5.30× |
| Elapsed time of parallel builds at `-O0` | 6.05× |
| CPU time of parallel builds at `-O3` | 3.69× |
| Elapsed time of parallel builds at `-O3` | 3.31× |
| Generated code at `-O3` | 0.95× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `b694319b6` on Arm Neoverse N2 (implementer 0x41, part 0xd49, r0p0). Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 5.598× | 5.634× | +0.7% |
| Compiling at `-O3` | 3.476× | 3.447× | -0.8% |
| CPU time of parallel builds at `-O0` | 6.245× | 5.297× | -15.2% |
| Elapsed time of parallel builds at `-O0` | 6.367× | 6.048× | -5.0% |
| CPU time of parallel builds at `-O3` | 3.816× | 3.688× | -3.3% |
| Elapsed time of parallel builds at `-O3` | 3.269× | 3.311× | +1.3% |
| Generated code at `-O3` | 0.948× | 0.952× | +0.5% |
| Standard library, CPU s | 25.7 | 26.3 | +2.5% |
| Build at `-O0`, CPU s | 50.0 | 55.6 | +11.3% |
| Build at `-O3`, CPU s | 178.7 | 181.5 | +1.6% |

## Parallel builds

Clean builds with 4 jobs, which give both the CPU time and the elapsed time. urustc compiles each crate as one unit with several threads. rustc has the 16 codegen units of Cargo’s default release profile, with ThinLTO between them at `-O3`, and in a second setting also a thread of its frontend for each job (`--jobs-frontend`, which is unstable). The speeds above are against the setting that ends first, here in bold.

At `-O0`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 55.6 | 1.00× | 17.4 | 1.00× |
| **rustc, 16 units** | **294.5** | **5.30×** | **105.0** | **6.05×** |
| rustc, 16 units and the parallel frontend | 331.4 | 5.96× | 109.1 | 6.28× |

At `-O3`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 181.5 | 1.00× | 56.1 | 1.00× |
| **rustc, 16 units** | **669.5** | **3.69×** | **185.8** | **3.31×** |
| rustc, 16 units and the parallel frontend | 689.4 | 3.80× | 205.9 | 3.67× |

The workload is the clean release build of this repository’s compiler and stage tools (`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` changes the optimization level alone.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O0` | 313.3 | 55.6 | 5.63× | 203.8 | 17.4 | 11.74× |
| `-O3` | 625.7 | 181.5 | 3.45× | 349.6 | 56.1 | 6.23× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

urustc also builds its standard library once per installation: 26.3 CPU s, 8.5 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at `-O3`. All executables and libraries of every rebuild must be identical.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 187.380 | 197.459 | 0.95× |
| 2 | 186.070 | 194.656 | 0.96× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 1.009. A/A variation limits conclusions about small differences.

## Units at `-O0`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.6 lib | 15.19 | 64.00 | 0.24 | 1,528 | 3,497 |
| urc_frontend_cpp 0.18.6 lib | 10.05 | 163.85 | 0.06 | 857 | 6,495 |
| urc_lowir_opt 0.18.6 lib | 3.82 | 15.64 | 0.24 | 439 | 1,128 |
| urc_codegen_native 0.18.6 lib | 3.55 | 13.91 | 0.25 | 420 | 1,077 |
| urc_driver 0.18.6 lib | 1.58 | 6.53 | 0.24 | 241 | 661 |
| urustc 0.18.6 bin | 1.04 | 1.40 | 0.75 | 1,041 | 719 |
| urc 0.18.6 bin | 1.01 | 1.66 | 0.61 | 889 | 1,038 |
| cppgm 0.18.6 bin | 1.00 | 1.68 | 0.60 | 893 | 1,035 |
| lowir2native 0.18.6 bin | 0.83 | 0.97 | 0.86 | 768 | 540 |
| lowiropt 0.18.6 bin | 0.79 | 0.97 | 0.82 | 710 | 494 |
| abimangle 0.18.6 bin | 0.73 | 0.85 | 0.86 | 683 | 494 |
| ppexpr 0.18.6 bin | 0.73 | 0.92 | 0.79 | 690 | 495 |
| all 28 shared units | 46.48 | 286.96 | 0.16 | 1,528 | 6,495 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| lowir2native 0.18.6 bin | 0.83 | 0.97 | 0.86 | 768 | 540 |
| abimangle 0.18.6 bin | 0.73 | 0.85 | 0.86 | 683 | 494 |
| posttoken 0.18.6 bin | 0.71 | 0.85 | 0.83 | 685 | 490 |
| lowiropt 0.18.6 bin | 0.79 | 0.97 | 0.82 | 710 | 494 |
| cargo_urc 0.18.6 bin | 0.70 | 0.87 | 0.81 | 693 | 494 |
| pptoken 0.18.6 bin | 0.70 | 0.87 | 0.80 | 686 | 485 |
| ppexpr 0.18.6 bin | 0.73 | 0.92 | 0.79 | 690 | 495 |
| preproc 0.18.6 bin | 0.72 | 0.92 | 0.78 | 706 | 490 |

## Units at `-O3`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.6 lib | 86.98 | 361.25 | 0.24 | 1,416 | 4,836 |
| urc_frontend_cpp 0.18.6 lib | 30.25 | 101.82 | 0.30 | 927 | 2,560 |
| urc_lowir_opt 0.18.6 lib | 19.53 | 70.87 | 0.28 | 418 | 1,267 |
| urc_codegen_native 0.18.6 lib | 17.65 | 55.17 | 0.32 | 418 | 1,185 |
| urc_driver 0.18.6 lib | 9.59 | 28.27 | 0.34 | 284 | 744 |
| urc_codegen_wasm 0.18.6 lib | 3.77 | 10.74 | 0.35 | 137 | 427 |
| urc_lowir 0.18.6 lib | 2.06 | 6.72 | 0.31 | 113 | 358 |
| urc_asm 0.18.6 lib | 1.07 | 3.01 | 0.36 | 82 | 257 |
| urc_memory 0.18.6 lib | 0.76 | 2.87 | 0.27 | 109 | 395 |
| urc_machine 0.18.6 lib | 0.68 | 2.04 | 0.34 | 77 | 256 |
| urc_common 0.18.6 lib | 0.41 | 1.18 | 0.34 | 75 | 282 |
| urustc 0.18.6 bin | 0.35 | 0.49 | 0.71 | 317 | 242 |
| all 28 shared units | 175.86 | 648.47 | 0.27 | 1,416 | 4,836 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| preproc 0.18.6 bin | 0.17 | 0.17 | 1.00 | 241 | 214 |
| abimangle 0.18.6 bin | 0.16 | 0.16 | 0.99 | 241 | 216 |
| posttoken 0.18.6 bin | 0.16 | 0.16 | 0.98 | 245 | 214 |
| ppexpr 0.18.6 bin | 0.16 | 0.17 | 0.97 | 241 | 214 |
| pptoken 0.18.6 bin | 0.16 | 0.17 | 0.95 | 244 | 212 |
| lowir 0.18.6 bin | 0.16 | 0.17 | 0.94 | 240 | 213 |
| lowir2native 0.18.6 bin | 0.20 | 0.21 | 0.93 | 257 | 213 |
| lowiropt 0.18.6 bin | 0.18 | 0.19 | 0.90 | 249 | 209 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52910826791) · [Results](results.json)
