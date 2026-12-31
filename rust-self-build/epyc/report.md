# Building urustc with rustc and with urustc

Measured compiler: urustc at `4a37bb15d`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V45 96-Core Processor. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 3.03× |
| Compiling at `-O3` | 2.41× |
| CPU time of parallel builds at `-O0` | 3.83× |
| Elapsed time of parallel builds at `-O0` | 4.15× |
| CPU time of parallel builds at `-O3` | 3.13× |
| Elapsed time of parallel builds at `-O3` | 2.90× |
| Generated code at `-O3` | 0.99× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `9233eccba` on AMD EPYC 9V45 96-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 3.168× | 3.029× | -4.4% |
| Compiling at `-O3` | 2.394× | 2.408× | +0.5% |
| CPU time of parallel builds at `-O0` | 4.207× | 3.833× | -8.9% |
| Elapsed time of parallel builds at `-O0` | 4.303× | 4.147× | -3.6% |
| CPU time of parallel builds at `-O3` | 2.978× | 3.130× | +5.1% |
| Elapsed time of parallel builds at `-O3` | 2.872× | 2.905× | +1.1% |
| Generated code at `-O3` | 1.005× | 0.987× | -1.8% |
| Standard library, CPU s | 31.2 | 28.4 | -8.8% |
| Build at `-O0`, CPU s | 58.5 | 58.7 | +0.5% |
| Build at `-O3`, CPU s | 216.7 | 213.2 | -1.6% |

## Parallel builds

Clean builds with 4 jobs, which give both the CPU time and the elapsed time. urustc compiles each crate as one unit with several threads. rustc has the 16 codegen units of Cargo’s default release profile, with ThinLTO between them at `-O3`, and in a second setting also a thread of its frontend for each job (`--jobs-frontend`, which is unstable). The speeds above are against the setting that ends first, here in bold.

At `-O0`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 58.7 | 1.00× | 18.4 | 1.00× |
| **rustc, 16 units** | **225.2** | **3.83×** | **76.4** | **4.15×** |
| rustc, 16 units and the parallel frontend | 201.8 | 3.44× | 85.8 | 4.66× |

At `-O3`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 213.2 | 1.00× | 60.6 | 1.00× |
| rustc, 16 units | 646.7 | 3.03× | 176.9 | 2.92× |
| **rustc, 16 units and the parallel frontend** | **667.4** | **3.13×** | **176.1** | **2.90×** |

The workload is the clean release build of this repository’s compiler and stage tools (`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` changes the optimization level alone.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O0` | 178.0 | 58.7 | 3.03× | 100.4 | 18.4 | 5.45× |
| `-O3` | 513.3 | 213.2 | 2.41× | 258.0 | 60.6 | 4.26× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

urustc also builds its standard library once per installation: 28.4 CPU s, 8.8 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at `-O3`. All executables and libraries of every rebuild must be identical.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 212.081 | 214.738 | 0.99× |
| 2 | 215.774 | 218.786 | 0.99× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 1.012. A/A variation limits conclusions about small differences.

## Units at `-O0`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.7 lib | 14.59 | 44.19 | 0.33 | 1,318 | 3,505 |
| urc_frontend_cpp 0.18.7 lib | 10.11 | 86.73 | 0.12 | 836 | 6,660 |
| urc_codegen_native 0.18.7 lib | 4.53 | 13.01 | 0.35 | 382 | 1,109 |
| urc_lowir_opt 0.18.7 lib | 3.96 | 11.28 | 0.35 | 395 | 1,147 |
| urc_driver 0.18.7 lib | 1.93 | 5.32 | 0.36 | 234 | 677 |
| urc 0.18.7 bin | 1.10 | 1.34 | 0.82 | 739 | 1,009 |
| cppgm 0.18.7 bin | 1.09 | 1.30 | 0.84 | 740 | 1,011 |
| urustc 0.18.7 bin | 1.07 | 1.30 | 0.82 | 816 | 704 |
| lowir2native 0.18.7 bin | 0.99 | 1.02 | 0.97 | 666 | 543 |
| lowiropt 0.18.7 bin | 0.92 | 0.93 | 0.98 | 635 | 504 |
| urc_codegen_wasm 0.18.7 lib | 0.88 | 2.59 | 0.34 | 126 | 419 |
| preproc 0.18.7 bin | 0.87 | 0.85 | 1.02 | 634 | 515 |
| all 28 shared units | 48.97 | 180.28 | 0.27 | 1,318 | 6,660 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| ppexpr 0.18.7 bin | 0.87 | 0.84 | 1.03 | 623 | 502 |
| preproc 0.18.7 bin | 0.87 | 0.85 | 1.02 | 634 | 515 |
| abimangle 0.18.7 bin | 0.83 | 0.83 | 1.01 | 625 | 505 |
| lowiropt 0.18.7 bin | 0.92 | 0.93 | 0.98 | 635 | 504 |
| lowir 0.18.7 bin | 0.86 | 0.88 | 0.97 | 619 | 491 |
| lowir2native 0.18.7 bin | 0.99 | 1.02 | 0.97 | 666 | 543 |
| pptoken 0.18.7 bin | 0.85 | 0.88 | 0.97 | 613 | 495 |
| posttoken 0.18.7 bin | 0.83 | 0.90 | 0.92 | 626 | 501 |

## Units at `-O3`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.7 lib | 86.29 | 255.31 | 0.34 | 1,373 | 4,146 |
| urc_frontend_cpp 0.18.7 lib | 33.83 | 83.75 | 0.40 | 917 | 2,593 |
| urc_lowir_opt 0.18.7 lib | 22.22 | 65.81 | 0.34 | 414 | 1,300 |
| urc_codegen_native 0.18.7 lib | 21.35 | 52.52 | 0.41 | 413 | 1,220 |
| urc_driver 0.18.7 lib | 13.48 | 25.92 | 0.52 | 281 | 760 |
| urc_codegen_wasm 0.18.7 lib | 4.59 | 10.63 | 0.43 | 135 | 446 |
| urc_lowir 0.18.7 lib | 2.10 | 4.95 | 0.42 | 115 | 383 |
| urc_asm 0.18.7 lib | 1.00 | 2.19 | 0.46 | 85 | 286 |
| urc_machine 0.18.7 lib | 0.86 | 1.93 | 0.44 | 80 | 275 |
| urc_memory 0.18.7 lib | 0.62 | 1.89 | 0.32 | 110 | 407 |
| urc_backend 0.18.7 lib | 0.43 | 0.84 | 0.51 | 74 | 245 |
| urustc 0.18.7 bin | 0.41 | 0.38 | 1.08 | 328 | 274 |
| all 28 shared units | 190.45 | 509.73 | 0.37 | 1,373 | 4,146 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| posttoken 0.18.7 bin | 0.21 | 0.15 | 1.39 | 256 | 247 |
| ppexpr 0.18.7 bin | 0.21 | 0.15 | 1.37 | 254 | 248 |
| abimangle 0.18.7 bin | 0.21 | 0.16 | 1.34 | 256 | 242 |
| lowir 0.18.7 bin | 0.21 | 0.15 | 1.34 | 254 | 249 |
| pptoken 0.18.7 bin | 0.21 | 0.15 | 1.33 | 254 | 247 |
| preproc 0.18.7 bin | 0.20 | 0.16 | 1.31 | 257 | 249 |
| lowir2native 0.18.7 bin | 0.23 | 0.18 | 1.27 | 274 | 247 |
| urc 0.18.7 bin | 0.26 | 0.21 | 1.27 | 291 | 248 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52942221194) · [Results](results.json)
