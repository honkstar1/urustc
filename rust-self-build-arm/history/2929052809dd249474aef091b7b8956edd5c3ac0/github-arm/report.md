# Building urustc on Arm64 with rustc and with urustc

Measured compiler: urustc at `292905280`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Arm Neoverse V3 (implementer 0x41, part 0xd84, r0p1). Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `0a580a34d4801234f4c61721e0cd6b8c031aee81b9309304026504624b769103`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 4.70× |
| Compiling at `-O3` | 3.16× |
| CPU time of parallel builds at `-O0` | 5.20× |
| Elapsed time of parallel builds at `-O0` | 5.09× |
| CPU time of parallel builds at `-O3` | 3.34× |
| Elapsed time of parallel builds at `-O3` | 3.07× |
| Generated code at `-O3` | 0.97× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `f24d6f61b` on Arm Neoverse V3 (implementer 0x41, part 0xd84, r0p1). Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 5.017× | 4.700× | -6.3% |
| Compiling at `-O3` | 3.239× | 3.164× | -2.3% |
| CPU time of parallel builds at `-O0` | 5.596× | 5.204× | -7.0% |
| Elapsed time of parallel builds at `-O0` | 4.997× | 5.086× | +1.8% |
| CPU time of parallel builds at `-O3` | 3.457× | 3.340× | -3.4% |
| Elapsed time of parallel builds at `-O3` | 3.227× | 3.071× | -4.8% |
| Generated code at `-O3` | 0.957× | 0.967× | +1.1% |
| Standard library, CPU s | 18.2 | 17.9 | -1.8% |
| Build at `-O0`, CPU s | 37.3 | 36.8 | -1.3% |
| Build at `-O3`, CPU s | 132.4 | 136.3 | +3.0% |

## Parallel builds

Clean builds with 4 jobs, which give both the CPU time and the elapsed time. urustc compiles each crate as one unit with several threads. rustc has the 16 codegen units of Cargo’s default release profile, with ThinLTO between them at `-O3`, and in a second setting also a thread of its frontend for each job (`--jobs-frontend`, which is unstable). The speeds above are against the setting that ends first, here in bold.

At `-O0`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 36.8 | 1.00× | 12.2 | 1.00× |
| rustc, 16 units | 174.4 | 4.74× | 63.0 | 5.16× |
| **rustc, 16 units and the parallel frontend** | **191.6** | **5.20×** | **62.1** | **5.09×** |

At `-O3`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 136.3 | 1.00× | 39.7 | 1.00× |
| **rustc, 16 units** | **455.1** | **3.34×** | **122.0** | **3.07×** |
| rustc, 16 units and the parallel frontend | 474.4 | 3.48× | 123.8 | 3.12× |

The workload is the clean release build of this repository’s compiler and stage tools (`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` changes the optimization level alone.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O0` | 173.0 | 36.8 | 4.70× | 110.7 | 12.2 | 9.06× |
| `-O3` | 431.2 | 136.3 | 3.16× | 243.8 | 39.7 | 6.14× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

urustc also builds its standard library once per installation: 17.9 CPU s, 5.6 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at `-O3`. All executables and libraries of every rebuild must be identical.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 137.969 | 142.470 | 0.97× |
| 2 | 137.736 | 142.690 | 0.97× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 0.996. A/A variation limits conclusions about small differences.

## Units at `-O0`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.19.1 lib | 10.35 | 38.31 | 0.27 | 1,588 | 3,626 |
| urc_frontend_cpp 0.19.1 lib | 6.43 | 99.86 | 0.06 | 865 | 6,494 |
| urc_lowir_opt 0.19.1 lib | 2.61 | 9.33 | 0.28 | 454 | 1,196 |
| urc_codegen_native 0.19.1 lib | 2.43 | 8.31 | 0.29 | 426 | 1,110 |
| urc_driver 0.19.1 lib | 1.06 | 3.72 | 0.29 | 246 | 688 |
| cppgm 0.19.1 bin | 0.81 | 1.20 | 0.68 | 902 | 1,098 |
| urc 0.19.1 bin | 0.81 | 1.24 | 0.65 | 910 | 1,056 |
| urustc 0.19.1 bin | 0.81 | 1.07 | 0.76 | 1,049 | 732 |
| lowir2native 0.19.1 bin | 0.69 | 0.73 | 0.95 | 780 | 605 |
| lowiropt 0.19.1 bin | 0.61 | 0.71 | 0.86 | 727 | 509 |
| pptoken 0.19.1 bin | 0.59 | 0.69 | 0.86 | 693 | 496 |
| abimangle 0.19.1 bin | 0.57 | 0.62 | 0.92 | 706 | 498 |
| all 28 shared units | 32.52 | 174.94 | 0.19 | 1,588 | 6,494 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| lowir2native 0.19.1 bin | 0.69 | 0.73 | 0.95 | 780 | 605 |
| abimangle 0.19.1 bin | 0.57 | 0.62 | 0.92 | 706 | 498 |
| preproc 0.19.1 bin | 0.57 | 0.64 | 0.89 | 702 | 503 |
| lowir 0.19.1 bin | 0.57 | 0.64 | 0.89 | 682 | 490 |
| posttoken 0.19.1 bin | 0.56 | 0.63 | 0.89 | 694 | 496 |
| ppexpr 0.19.1 bin | 0.56 | 0.64 | 0.89 | 705 | 494 |
| cargo_urc 0.19.1 bin | 0.57 | 0.64 | 0.88 | 709 | 494 |
| lowiropt 0.19.1 bin | 0.61 | 0.71 | 0.86 | 727 | 509 |

## Units at `-O3`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.19.1 lib | 63.79 | 235.01 | 0.27 | 1,464 | 5,060 |
| urc_frontend_cpp 0.19.1 lib | 21.40 | 64.06 | 0.33 | 906 | 2,560 |
| urc_lowir_opt 0.19.1 lib | 15.19 | 49.02 | 0.31 | 438 | 1,334 |
| urc_codegen_native 0.19.1 lib | 12.99 | 37.57 | 0.35 | 420 | 1,210 |
| urc_driver 0.19.1 lib | 6.35 | 17.89 | 0.35 | 278 | 755 |
| urc_codegen_wasm 0.19.1 lib | 2.94 | 7.89 | 0.37 | 141 | 484 |
| urc_lowir 0.19.1 lib | 1.59 | 4.79 | 0.33 | 118 | 386 |
| urc_asm 0.19.1 lib | 0.81 | 2.03 | 0.40 | 84 | 260 |
| urc_machine 0.19.1 lib | 0.52 | 1.43 | 0.36 | 79 | 251 |
| urc_memory 0.19.1 lib | 0.50 | 1.58 | 0.32 | 110 | 396 |
| urc_common 0.19.1 lib | 0.32 | 0.85 | 0.37 | 76 | 246 |
| urustc 0.19.1 bin | 0.27 | 0.29 | 0.96 | 323 | 244 |
| all 28 shared units | 128.79 | 425.03 | 0.30 | 1,464 | 5,060 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| preproc 0.19.1 bin | 0.13 | 0.09 | 1.40 | 247 | 253 |
| abimangle 0.19.1 bin | 0.13 | 0.09 | 1.37 | 245 | 212 |
| lowir 0.19.1 bin | 0.13 | 0.10 | 1.31 | 244 | 210 |
| pptoken 0.19.1 bin | 0.12 | 0.09 | 1.31 | 247 | 214 |
| ppexpr 0.19.1 bin | 0.12 | 0.10 | 1.30 | 248 | 213 |
| posttoken 0.19.1 bin | 0.13 | 0.10 | 1.30 | 248 | 212 |
| lowiropt 0.19.1 bin | 0.14 | 0.11 | 1.26 | 249 | 215 |
| urc 0.19.1 bin | 0.17 | 0.14 | 1.22 | 279 | 214 |


[CI run and complete artifacts](https://github.com/honkstar1/urustc/actions/runs/53260633985) · [Results](results.json)
