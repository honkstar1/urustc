# Building urustc with rustc and with urustc

Measured compiler: urustc at `292905280`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V45 96-Core Processor. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 2.94× |
| Compiling at `-O3` | 2.54× |
| CPU time of parallel builds at `-O0` | 4.44× |
| Elapsed time of parallel builds at `-O0` | 4.22× |
| CPU time of parallel builds at `-O3` | 3.24× |
| Elapsed time of parallel builds at `-O3` | 3.36× |
| Generated code at `-O3` | 0.98× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `4a37bb15d` on AMD EPYC 9V45 96-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 3.029× | 2.941× | -2.9% |
| Compiling at `-O3` | 2.408× | 2.539× | +5.5% |
| CPU time of parallel builds at `-O0` | 3.833× | 4.438× | +15.8% |
| Elapsed time of parallel builds at `-O0` | 4.147× | 4.224× | +1.8% |
| CPU time of parallel builds at `-O3` | 3.130× | 3.241× | +3.5% |
| Elapsed time of parallel builds at `-O3` | 2.905× | 3.363× | +15.8% |
| Generated code at `-O3` | 0.987× | 0.980× | -0.7% |
| Standard library, CPU s | 28.4 | 30.9 | +8.8% |
| Build at `-O0`, CPU s | 58.7 | 62.0 | +5.5% |
| Build at `-O3`, CPU s | 213.2 | 229.0 | +7.4% |

## Parallel builds

Clean builds with 4 jobs, which give both the CPU time and the elapsed time. urustc compiles each crate as one unit with several threads. rustc has the 16 codegen units of Cargo’s default release profile, with ThinLTO between them at `-O3`, and in a second setting also a thread of its frontend for each job (`--jobs-frontend`, which is unstable). The speeds above are against the setting that ends first, here in bold.

At `-O0`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 62.0 | 1.00× | 18.8 | 1.00× |
| rustc, 16 units | 230.7 | 3.72× | 81.6 | 4.33× |
| **rustc, 16 units and the parallel frontend** | **275.1** | **4.44×** | **79.5** | **4.22×** |

At `-O3`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 229.0 | 1.00× | 61.0 | 1.00× |
| **rustc, 16 units** | **742.2** | **3.24×** | **205.3** | **3.36×** |
| rustc, 16 units and the parallel frontend | 736.3 | 3.22× | 219.6 | 3.60× |

The workload is the clean release build of this repository’s compiler and stage tools (`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` changes the optimization level alone.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O0` | 182.3 | 62.0 | 2.94× | 101.8 | 18.8 | 5.41× |
| `-O3` | 581.6 | 229.0 | 2.54× | 297.6 | 61.0 | 4.87× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

urustc also builds its standard library once per installation: 30.9 CPU s, 9.9 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at `-O3`. All executables and libraries of every rebuild must be identical.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 218.507 | 219.568 | 1.00× |
| 2 | 215.481 | 223.053 | 0.97× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 0.986. A/A variation limits conclusions about small differences.

## Units at `-O0`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.19.1 lib | 14.85 | 48.85 | 0.30 | 1,333 | 3,627 |
| urc_frontend_cpp 0.19.1 lib | 10.46 | 91.20 | 0.11 | 819 | 6,737 |
| urc_codegen_native 0.19.1 lib | 4.59 | 13.57 | 0.34 | 385 | 1,126 |
| urc_lowir_opt 0.19.1 lib | 3.91 | 11.94 | 0.33 | 398 | 1,176 |
| urc_driver 0.19.1 lib | 1.94 | 5.77 | 0.34 | 235 | 686 |
| urc 0.19.1 bin | 1.19 | 1.50 | 0.79 | 756 | 1,027 |
| cppgm 0.19.1 bin | 1.17 | 1.46 | 0.80 | 756 | 1,033 |
| urustc 0.19.1 bin | 1.10 | 1.45 | 0.75 | 824 | 730 |
| lowir2native 0.19.1 bin | 1.02 | 1.13 | 0.90 | 685 | 557 |
| lowiropt 0.19.1 bin | 0.97 | 1.07 | 0.91 | 647 | 522 |
| ppexpr 0.19.1 bin | 0.93 | 0.98 | 0.95 | 632 | 509 |
| urc_codegen_wasm 0.19.1 lib | 0.92 | 3.03 | 0.30 | 130 | 432 |
| all 28 shared units | 50.56 | 193.21 | 0.26 | 1,333 | 6,737 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| cargo_urc 0.19.1 bin | 0.91 | 0.93 | 0.97 | 635 | 512 |
| ppexpr 0.19.1 bin | 0.93 | 0.98 | 0.95 | 632 | 509 |
| preproc 0.19.1 bin | 0.91 | 0.96 | 0.95 | 636 | 525 |
| pptoken 0.19.1 bin | 0.90 | 0.97 | 0.93 | 629 | 511 |
| posttoken 0.19.1 bin | 0.91 | 1.00 | 0.91 | 630 | 511 |
| abimangle 0.19.1 bin | 0.90 | 0.99 | 0.91 | 628 | 508 |
| lowiropt 0.19.1 bin | 0.97 | 1.07 | 0.91 | 647 | 522 |
| lowir2native 0.19.1 bin | 1.02 | 1.13 | 0.90 | 685 | 557 |

## Units at `-O3`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.19.1 lib | 86.61 | 274.30 | 0.32 | 1,422 | 4,301 |
| urc_frontend_cpp 0.19.1 lib | 35.69 | 92.57 | 0.39 | 897 | 2,604 |
| urc_lowir_opt 0.19.1 lib | 24.58 | 70.78 | 0.35 | 429 | 1,330 |
| urc_codegen_native 0.19.1 lib | 22.05 | 55.81 | 0.40 | 418 | 1,238 |
| urc_driver 0.19.1 lib | 11.07 | 22.92 | 0.48 | 272 | 772 |
| urc_codegen_wasm 0.19.1 lib | 4.96 | 11.92 | 0.42 | 141 | 460 |
| urc_lowir 0.19.1 lib | 2.11 | 6.65 | 0.32 | 118 | 388 |
| urc_asm 0.19.1 lib | 1.11 | 2.45 | 0.45 | 88 | 290 |
| urc_machine 0.19.1 lib | 0.84 | 2.19 | 0.38 | 82 | 278 |
| urc_memory 0.19.1 lib | 0.70 | 2.01 | 0.35 | 111 | 408 |
| urc_backend 0.19.1 lib | 0.48 | 0.94 | 0.51 | 75 | 251 |
| urc_common 0.19.1 lib | 0.46 | 0.97 | 0.47 | 81 | 275 |
| all 28 shared units | 194.16 | 547.06 | 0.35 | 1,422 | 4,301 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| cargo_urc 0.19.1 bin | 0.22 | 0.15 | 1.50 | 255 | 239 |
| posttoken 0.19.1 bin | 0.22 | 0.16 | 1.37 | 255 | 248 |
| pptoken 0.19.1 bin | 0.21 | 0.16 | 1.32 | 255 | 249 |
| abimangle 0.19.1 bin | 0.21 | 0.16 | 1.29 | 256 | 249 |
| lowir 0.19.1 bin | 0.21 | 0.16 | 1.28 | 255 | 247 |
| ppexpr 0.19.1 bin | 0.21 | 0.17 | 1.26 | 254 | 248 |
| lowiropt 0.19.1 bin | 0.23 | 0.19 | 1.21 | 260 | 248 |
| cppgm 0.19.1 bin | 0.27 | 0.24 | 1.13 | 290 | 248 |


[CI run and complete artifacts](https://github.com/honkstar1/urustc/actions/runs/53260633985) · [Results](results.json)
