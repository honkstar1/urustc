# Building urustc on Arm64 with rustc and with urustc

Measured compiler: urustc at `5c372eace`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Arm Neoverse N2 (implementer 0x41, part 0xd49, r0p0). Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `0a580a34d4801234f4c61721e0cd6b8c031aee81b9309304026504624b769103`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 5.12× |
| Compiling at `-O3` | 3.58× |
| CPU time of parallel builds at `-O0` | 5.12× |
| Elapsed time of parallel builds at `-O0` | 6.13× |
| CPU time of parallel builds at `-O3` | 3.80× |
| Elapsed time of parallel builds at `-O3` | 3.63× |
| Generated code at `-O3` | 0.96× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `4a37bb15d` on Arm Neoverse N2 (implementer 0x41, part 0xd49, r0p0). Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 5.481× | 5.116× | -6.7% |
| Compiling at `-O3` | 3.518× | 3.581× | +1.8% |
| CPU time of parallel builds at `-O0` | 6.122× | 5.118× | -16.4% |
| Elapsed time of parallel builds at `-O0` | 6.629× | 6.129× | -7.5% |
| CPU time of parallel builds at `-O3` | 3.776× | 3.805× | +0.7% |
| Elapsed time of parallel builds at `-O3` | 3.378× | 3.634× | +7.6% |
| Generated code at `-O3` | 0.964× | 0.960× | -0.5% |
| Standard library, CPU s | 27.8 | 24.8 | -10.6% |
| Build at `-O0`, CPU s | 54.7 | 52.0 | -5.0% |
| Build at `-O3`, CPU s | 186.4 | 182.3 | -2.2% |

## Parallel builds

Clean builds with 4 jobs, which give both the CPU time and the elapsed time. urustc compiles each crate as one unit with several threads. rustc has the 16 codegen units of Cargo’s default release profile, with ThinLTO between them at `-O3`, and in a second setting also a thread of its frontend for each job (`--jobs-frontend`, which is unstable). The speeds above are against the setting that ends first, here in bold.

At `-O0`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 52.0 | 1.00× | 16.0 | 1.00× |
| **rustc, 16 units** | **265.9** | **5.12×** | **98.0** | **6.13×** |
| rustc, 16 units and the parallel frontend | 287.8 | 5.54× | 114.2 | 7.14× |

At `-O3`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 182.3 | 1.00× | 52.9 | 1.00× |
| **rustc, 16 units** | **693.7** | **3.80×** | **192.4** | **3.63×** |
| rustc, 16 units and the parallel frontend | 711.6 | 3.90× | 215.1 | 4.06× |

The workload is the clean release build of this repository’s compiler and stage tools (`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` changes the optimization level alone.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O0` | 265.8 | 52.0 | 5.12× | 164.8 | 16.0 | 10.30× |
| `-O3` | 653.0 | 182.3 | 3.58× | 369.2 | 52.9 | 6.97× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

urustc also builds its standard library once per installation: 24.8 CPU s, 7.9 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at `-O3`. All executables and libraries of every rebuild must be identical.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 186.242 | 193.112 | 0.96× |
| 2 | 182.677 | 191.212 | 0.96× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 0.998. A/A variation limits conclusions about small differences.

## Units at `-O0`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.19.0 lib | 15.37 | 64.07 | 0.24 | 1,590 | 3,625 |
| urc_frontend_cpp 0.19.0 lib | 9.69 | 138.43 | 0.07 | 859 | 6,492 |
| urc_lowir_opt 0.19.0 lib | 3.83 | 15.42 | 0.25 | 452 | 1,150 |
| urc_codegen_native 0.19.0 lib | 3.49 | 13.51 | 0.26 | 425 | 1,105 |
| urc_driver 0.19.0 lib | 1.53 | 6.38 | 0.24 | 247 | 673 |
| urustc 0.19.0 bin | 1.05 | 1.39 | 0.75 | 1,043 | 731 |
| urc 0.19.0 bin | 0.99 | 1.63 | 0.61 | 917 | 1,056 |
| cppgm 0.19.0 bin | 0.99 | 1.56 | 0.63 | 905 | 1,055 |
| lowir2native 0.19.0 bin | 0.86 | 1.03 | 0.84 | 780 | 551 |
| lowiropt 0.19.0 bin | 0.76 | 0.89 | 0.85 | 723 | 515 |
| preproc 0.19.0 bin | 0.72 | 0.89 | 0.81 | 715 | 503 |
| posttoken 0.19.0 bin | 0.71 | 0.81 | 0.87 | 702 | 502 |
| all 28 shared units | 46.18 | 260.04 | 0.18 | 1,590 | 6,492 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| posttoken 0.19.0 bin | 0.71 | 0.81 | 0.87 | 702 | 502 |
| pptoken 0.19.0 bin | 0.70 | 0.82 | 0.86 | 694 | 501 |
| lowiropt 0.19.0 bin | 0.76 | 0.89 | 0.85 | 723 | 515 |
| lowir2native 0.19.0 bin | 0.86 | 1.03 | 0.84 | 780 | 551 |
| cargo_urc 0.19.0 bin | 0.70 | 0.85 | 0.82 | 706 | 493 |
| preproc 0.19.0 bin | 0.72 | 0.89 | 0.81 | 715 | 503 |
| ppexpr 0.19.0 bin | 0.69 | 0.86 | 0.80 | 711 | 507 |
| lowir 0.19.0 bin | 0.69 | 0.86 | 0.80 | 681 | 497 |

## Units at `-O3`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.19.0 lib | 85.76 | 366.52 | 0.23 | 1,466 | 5,022 |
| urc_frontend_cpp 0.19.0 lib | 29.55 | 99.19 | 0.30 | 908 | 2,562 |
| urc_lowir_opt 0.19.0 lib | 20.08 | 74.34 | 0.27 | 439 | 1,324 |
| urc_codegen_native 0.19.0 lib | 17.37 | 57.14 | 0.30 | 420 | 1,207 |
| urc_driver 0.19.0 lib | 8.47 | 27.46 | 0.31 | 275 | 753 |
| urc_codegen_wasm 0.19.0 lib | 3.73 | 11.76 | 0.32 | 134 | 421 |
| urc_lowir 0.19.0 lib | 2.15 | 7.20 | 0.30 | 117 | 378 |
| urc_asm 0.19.0 lib | 1.04 | 2.98 | 0.35 | 84 | 259 |
| urc_memory 0.19.0 lib | 0.75 | 2.76 | 0.27 | 113 | 395 |
| urc_machine 0.19.0 lib | 0.69 | 2.15 | 0.32 | 78 | 248 |
| urc_common 0.19.0 lib | 0.44 | 1.32 | 0.33 | 76 | 245 |
| urc_backend 0.19.0 lib | 0.35 | 1.04 | 0.34 | 72 | 236 |
| all 28 shared units | 173.22 | 657.20 | 0.26 | 1,466 | 5,022 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| pptoken 0.19.0 bin | 0.17 | 0.13 | 1.30 | 248 | 208 |
| lowir 0.19.0 bin | 0.17 | 0.13 | 1.26 | 245 | 213 |
| posttoken 0.19.0 bin | 0.17 | 0.13 | 1.26 | 244 | 207 |
| ppexpr 0.19.0 bin | 0.17 | 0.13 | 1.25 | 248 | 214 |
| lowiropt 0.19.0 bin | 0.19 | 0.15 | 1.23 | 250 | 211 |
| preproc 0.19.0 bin | 0.17 | 0.14 | 1.22 | 249 | 214 |
| abimangle 0.19.0 bin | 0.17 | 0.14 | 1.20 | 247 | 216 |
| urc 0.19.0 bin | 0.22 | 0.19 | 1.16 | 280 | 215 |


[CI run and complete artifacts](https://github.com/honkstar1/urustc/actions/runs/53202787784) · [Results](results.json)
