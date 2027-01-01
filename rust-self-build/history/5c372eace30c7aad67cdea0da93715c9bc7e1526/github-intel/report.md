# Building urustc with rustc and with urustc

Measured compiler: urustc at `5c372eace`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 2.53× |
| Compiling at `-O3` | 2.27× |
| CPU time of parallel builds at `-O0` | 3.26× |
| Elapsed time of parallel builds at `-O0` | 3.46× |
| CPU time of parallel builds at `-O3` | 2.97× |
| Elapsed time of parallel builds at `-O3` | 3.07× |
| Generated code at `-O3` | 1.00× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `ec5ef690e` on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 2.698× | 2.529× | -6.3% |
| Compiling at `-O3` | 2.249× | 2.268× | +0.9% |
| Generated code at `-O3` | 1.014× | 1.000× | -1.5% |
| Standard library, CPU s | 43.5 | 43.5 | +0.0% |
| Build at `-O0`, CPU s | 86.0 | 94.1 | +9.5% |
| Build at `-O3`, CPU s | 325.3 | 337.3 | +3.7% |

## Parallel builds

Clean builds with 4 jobs, which give both the CPU time and the elapsed time. urustc compiles each crate as one unit with several threads. rustc has the 16 codegen units of Cargo’s default release profile, with ThinLTO between them at `-O3`, and in a second setting also a thread of its frontend for each job (`--jobs-frontend`, which is unstable). The speeds above are against the setting that ends first, here in bold.

At `-O0`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 94.1 | 1.00× | 28.0 | 1.00× |
| rustc, 16 units | 277.5 | 2.95× | 97.8 | 3.49× |
| **rustc, 16 units and the parallel frontend** | **306.4** | **3.26×** | **96.9** | **3.46×** |

At `-O3`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 337.3 | 1.00× | 88.7 | 1.00× |
| **rustc, 16 units** | **1000.3** | **2.97×** | **272.1** | **3.07×** |
| rustc, 16 units and the parallel frontend | 1039.7 | 3.08× | 277.1 | 3.12× |

The workload is the clean release build of this repository’s compiler and stage tools (`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` changes the optimization level alone.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O0` | 238.0 | 94.1 | 2.53× | 129.5 | 28.0 | 4.62× |
| `-O3` | 765.3 | 337.3 | 2.27× | 388.4 | 88.7 | 4.38× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

urustc also builds its standard library once per installation: 43.5 CPU s, 13.3 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at `-O3`. All executables and libraries of every rebuild must be identical.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 338.491 | 337.606 | 1.00× |
| 2 | 338.973 | 340.156 | 1.00× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 1.004. A/A variation limits conclusions about small differences.

## Units at `-O0`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.19.0 lib | 22.11 | 63.35 | 0.35 | 1,331 | 3,626 |
| urc_frontend_cpp 0.19.0 lib | 12.33 | 105.31 | 0.12 | 819 | 6,659 |
| urc_codegen_native 0.19.0 lib | 7.00 | 15.09 | 0.46 | 385 | 1,124 |
| urc_lowir_opt 0.19.0 lib | 5.71 | 15.87 | 0.36 | 398 | 1,174 |
| urc_driver 0.19.0 lib | 2.29 | 8.19 | 0.28 | 235 | 666 |
| urc 0.19.0 bin | 1.61 | 1.74 | 0.93 | 752 | 1,024 |
| cppgm 0.19.0 bin | 1.58 | 1.76 | 0.90 | 755 | 1,025 |
| lowir2native 0.19.0 bin | 1.47 | 1.31 | 1.12 | 682 | 557 |
| urustc 0.19.0 bin | 1.44 | 1.60 | 0.90 | 825 | 723 |
| urc_codegen_wasm 0.19.0 lib | 1.42 | 3.88 | 0.37 | 125 | 420 |
| lowiropt 0.19.0 bin | 1.37 | 1.24 | 1.10 | 646 | 531 |
| preproc 0.19.0 bin | 1.35 | 1.22 | 1.11 | 635 | 519 |
| all 28 shared units | 70.39 | 235.16 | 0.30 | 1,331 | 6,659 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| ppexpr 0.19.0 bin | 1.34 | 1.19 | 1.12 | 630 | 516 |
| abimangle 0.19.0 bin | 1.34 | 1.19 | 1.12 | 626 | 517 |
| lowir2native 0.19.0 bin | 1.47 | 1.31 | 1.12 | 682 | 557 |
| preproc 0.19.0 bin | 1.35 | 1.22 | 1.11 | 635 | 519 |
| lowiropt 0.19.0 bin | 1.37 | 1.24 | 1.10 | 646 | 531 |
| pptoken 0.19.0 bin | 1.30 | 1.18 | 1.10 | 627 | 516 |
| posttoken 0.19.0 bin | 1.29 | 1.23 | 1.05 | 638 | 511 |
| lowir 0.19.0 bin | 1.26 | 1.20 | 1.05 | 619 | 503 |

## Units at `-O3`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.19.0 lib | 123.17 | 370.33 | 0.33 | 1,425 | 4,298 |
| urc_frontend_cpp 0.19.0 lib | 50.49 | 129.99 | 0.39 | 896 | 2,610 |
| urc_lowir_opt 0.19.0 lib | 36.84 | 104.10 | 0.35 | 429 | 1,329 |
| urc_codegen_native 0.19.0 lib | 32.86 | 82.26 | 0.40 | 418 | 1,235 |
| urc_driver 0.19.0 lib | 16.29 | 40.82 | 0.40 | 270 | 770 |
| urc_codegen_wasm 0.19.0 lib | 7.11 | 16.87 | 0.42 | 135 | 448 |
| urc_lowir 0.19.0 lib | 2.98 | 7.33 | 0.41 | 118 | 387 |
| urc_asm 0.19.0 lib | 1.53 | 3.31 | 0.46 | 86 | 289 |
| urc_machine 0.19.0 lib | 1.30 | 3.09 | 0.42 | 82 | 278 |
| urc_memory 0.19.0 lib | 0.94 | 2.77 | 0.34 | 111 | 403 |
| urc_backend 0.19.0 lib | 0.65 | 1.40 | 0.47 | 75 | 251 |
| urc_common 0.19.0 lib | 0.63 | 1.35 | 0.46 | 80 | 274 |
| all 28 shared units | 279.57 | 767.84 | 0.36 | 1,425 | 4,298 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc 0.19.0 bin | 0.36 | 0.21 | 1.75 | 289 | 248 |
| posttoken 0.19.0 bin | 0.31 | 0.18 | 1.67 | 255 | 249 |
| ppexpr 0.19.0 bin | 0.30 | 0.18 | 1.66 | 254 | 240 |
| abimangle 0.19.0 bin | 0.29 | 0.18 | 1.59 | 255 | 251 |
| lowir 0.19.0 bin | 0.29 | 0.19 | 1.58 | 254 | 248 |
| preproc 0.19.0 bin | 0.29 | 0.19 | 1.56 | 256 | 241 |
| pptoken 0.19.0 bin | 0.29 | 0.19 | 1.53 | 254 | 248 |
| lowiropt 0.19.0 bin | 0.31 | 0.20 | 1.52 | 260 | 248 |


[CI run and complete artifacts](https://github.com/honkstar1/urustc/actions/runs/53202787784) · [Results](results.json)
