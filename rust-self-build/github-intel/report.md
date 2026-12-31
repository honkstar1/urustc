# Building urustc with rustc and with urustc

Measured compiler: urustc at `f24d6f61b`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Intel(R) Xeon(R) 6975P-C. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 2.81× |
| Compiling at `-O3` | 2.50× |
| CPU time of parallel builds at `-O0` | 3.72× |
| Elapsed time of parallel builds at `-O0` | 3.46× |
| CPU time of parallel builds at `-O3` | 3.13× |
| Elapsed time of parallel builds at `-O3` | 2.89× |
| Generated code at `-O3` | 0.97× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `b694319b6` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 2.830× | 2.813× | -0.6% |
| Compiling at `-O3` | 2.330× | 2.504× | +7.5% |
| CPU time of parallel builds at `-O0` | 3.826× | 3.720× | -2.8% |
| Elapsed time of parallel builds at `-O0` | 3.444× | 3.456× | +0.3% |
| CPU time of parallel builds at `-O3` | 2.943× | 3.131× | +6.4% |
| Elapsed time of parallel builds at `-O3` | 2.822× | 2.895× | +2.6% |
| Generated code at `-O3` | 0.985× | 0.972× | -1.3% |
| Standard library, CPU s | 31.8 | 30.7 | -3.3% |
| Build at `-O0`, CPU s | 65.7 | 66.4 | +1.1% |
| Build at `-O3`, CPU s | 257.5 | 238.5 | -7.4% |

## Parallel builds

Clean builds with 4 jobs, which give both the CPU time and the elapsed time. urustc compiles each crate as one unit with several threads. rustc has the 16 codegen units of Cargo’s default release profile, with ThinLTO between them at `-O3`, and in a second setting also a thread of its frontend for each job (`--jobs-frontend`, which is unstable). The speeds above are against the setting that ends first, here in bold.

At `-O0`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 66.4 | 1.00× | 20.2 | 1.00× |
| rustc, 16 units | 217.2 | 3.27× | 74.1 | 3.67× |
| **rustc, 16 units and the parallel frontend** | **247.0** | **3.72×** | **69.7** | **3.46×** |

At `-O3`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 238.5 | 1.00× | 70.4 | 1.00× |
| **rustc, 16 units** | **746.9** | **3.13×** | **203.9** | **2.89×** |
| rustc, 16 units and the parallel frontend | 726.7 | 3.05× | 216.2 | 3.07× |

The workload is the clean release build of this repository’s compiler and stage tools (`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` changes the optimization level alone.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O0` | 186.8 | 66.4 | 2.81× | 101.5 | 20.2 | 5.03× |
| `-O3` | 597.2 | 238.5 | 2.50× | 297.6 | 70.4 | 4.22× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

urustc also builds its standard library once per installation: 30.7 CPU s, 9.3 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at `-O3`. All executables and libraries of every rebuild must be identical.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 248.091 | 254.245 | 0.98× |
| 2 | 235.671 | 243.339 | 0.97× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 0.997. A/A variation limits conclusions about small differences.

## Units at `-O0`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.8 lib | 16.22 | 49.12 | 0.33 | 1,319 | 3,507 |
| urc_frontend_cpp 0.18.8 lib | 9.94 | 79.45 | 0.13 | 836 | 6,732 |
| urc_lowir_opt 0.18.8 lib | 4.11 | 12.08 | 0.34 | 398 | 1,152 |
| urc_codegen_native 0.18.8 lib | 3.95 | 13.81 | 0.29 | 382 | 1,107 |
| urc_driver 0.18.8 lib | 1.99 | 5.91 | 0.34 | 235 | 675 |
| urc 0.18.8 bin | 1.24 | 1.39 | 0.89 | 741 | 1,012 |
| cppgm 0.18.8 bin | 1.20 | 1.37 | 0.88 | 739 | 1,008 |
| urustc 0.18.8 bin | 1.17 | 1.18 | 0.99 | 816 | 707 |
| lowir2native 0.18.8 bin | 1.10 | 1.05 | 1.05 | 670 | 537 |
| lowiropt 0.18.8 bin | 1.07 | 0.94 | 1.13 | 631 | 523 |
| preproc 0.18.8 bin | 1.04 | 0.96 | 1.08 | 626 | 510 |
| posttoken 0.18.8 bin | 1.03 | 0.94 | 1.09 | 622 | 506 |
| all 28 shared units | 52.15 | 181.13 | 0.29 | 1,319 | 6,732 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| abimangle 0.18.8 bin | 1.02 | 0.89 | 1.15 | 618 | 502 |
| lowiropt 0.18.8 bin | 1.07 | 0.94 | 1.13 | 631 | 523 |
| ppexpr 0.18.8 bin | 1.01 | 0.90 | 1.12 | 624 | 508 |
| posttoken 0.18.8 bin | 1.03 | 0.94 | 1.09 | 622 | 506 |
| preproc 0.18.8 bin | 1.04 | 0.96 | 1.08 | 626 | 510 |
| cargo_urc 0.18.8 bin | 1.02 | 0.95 | 1.08 | 626 | 497 |
| pptoken 0.18.8 bin | 1.01 | 0.95 | 1.06 | 622 | 499 |
| lowir 0.18.8 bin | 1.02 | 0.97 | 1.06 | 612 | 492 |

## Units at `-O3`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.8 lib | 98.94 | 296.81 | 0.33 | 1,375 | 4,144 |
| urc_frontend_cpp 0.18.8 lib | 36.22 | 97.17 | 0.37 | 917 | 2,588 |
| urc_lowir_opt 0.18.8 lib | 27.02 | 79.52 | 0.34 | 416 | 1,306 |
| urc_codegen_native 0.18.8 lib | 24.79 | 62.23 | 0.40 | 413 | 1,220 |
| urc_driver 0.18.8 lib | 12.29 | 31.60 | 0.39 | 281 | 764 |
| urc_codegen_wasm 0.18.8 lib | 5.18 | 12.32 | 0.42 | 135 | 446 |
| urc_lowir 0.18.8 lib | 2.60 | 6.98 | 0.37 | 115 | 382 |
| urc_asm 0.18.8 lib | 1.21 | 2.58 | 0.47 | 83 | 286 |
| urc_machine 0.18.8 lib | 0.96 | 2.31 | 0.41 | 80 | 275 |
| urc_memory 0.18.8 lib | 0.69 | 2.19 | 0.31 | 110 | 409 |
| urc_backend 0.18.8 lib | 0.50 | 1.00 | 0.50 | 74 | 251 |
| urc_common 0.18.8 lib | 0.43 | 0.95 | 0.46 | 77 | 268 |
| all 28 shared units | 214.31 | 598.72 | 0.36 | 1,375 | 4,144 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| abimangle 0.18.8 bin | 0.22 | 0.14 | 1.61 | 256 | 246 |
| ppexpr 0.18.8 bin | 0.22 | 0.14 | 1.54 | 254 | 248 |
| lowir 0.18.8 bin | 0.21 | 0.14 | 1.53 | 254 | 245 |
| posttoken 0.18.8 bin | 0.21 | 0.14 | 1.53 | 256 | 248 |
| preproc 0.18.8 bin | 0.22 | 0.14 | 1.53 | 257 | 248 |
| cppgm 0.18.8 bin | 0.27 | 0.18 | 1.51 | 292 | 248 |
| cargo_urc 0.18.8 bin | 0.23 | 0.16 | 1.48 | 254 | 238 |
| lowiropt 0.18.8 bin | 0.23 | 0.16 | 1.47 | 261 | 240 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52977589836) · [Results](results.json)
