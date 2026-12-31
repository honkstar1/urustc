# Building urustc on Arm64 with rustc and with urustc

Measured compiler: urustc at `f24d6f61b`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Arm Neoverse V3 (implementer 0x41, part 0xd84, r0p1). Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `0a580a34d4801234f4c61721e0cd6b8c031aee81b9309304026504624b769103`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 5.02× |
| Compiling at `-O3` | 3.24× |
| CPU time of parallel builds at `-O0` | 5.60× |
| Elapsed time of parallel builds at `-O0` | 5.00× |
| CPU time of parallel builds at `-O3` | 3.46× |
| Elapsed time of parallel builds at `-O3` | 3.23× |
| Generated code at `-O3` | 0.96× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `4a37bb15d` on Arm Neoverse N2 (implementer 0x41, part 0xd49, r0p0). Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different processor).

## Parallel builds

Clean builds with 4 jobs, which give both the CPU time and the elapsed time. urustc compiles each crate as one unit with several threads. rustc has the 16 codegen units of Cargo’s default release profile, with ThinLTO between them at `-O3`, and in a second setting also a thread of its frontend for each job (`--jobs-frontend`, which is unstable). The speeds above are against the setting that ends first, here in bold.

At `-O0`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 37.3 | 1.00× | 12.4 | 1.00× |
| rustc, 16 units | 191.4 | 5.13× | 68.6 | 5.53× |
| **rustc, 16 units and the parallel frontend** | **208.7** | **5.60×** | **62.0** | **5.00×** |

At `-O3`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 132.4 | 1.00× | 38.9 | 1.00× |
| **rustc, 16 units** | **457.6** | **3.46×** | **125.5** | **3.23×** |
| rustc, 16 units and the parallel frontend | 475.3 | 3.59× | 143.2 | 3.68× |

The workload is the clean release build of this repository’s compiler and stage tools (`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` changes the optimization level alone.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O0` | 187.1 | 37.3 | 5.02× | 123.8 | 12.4 | 9.97× |
| `-O3` | 428.8 | 132.4 | 3.24× | 238.9 | 38.9 | 6.14× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

urustc also builds its standard library once per installation: 18.2 CPU s, 5.8 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at `-O3`. All executables and libraries of every rebuild must be identical.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 132.761 | 138.757 | 0.96× |
| 2 | 132.379 | 138.405 | 0.96× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 1.002. A/A variation limits conclusions about small differences.

## Units at `-O0`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.8 lib | 10.83 | 40.03 | 0.27 | 1,531 | 3,501 |
| urc_frontend_cpp 0.18.8 lib | 7.06 | 116.14 | 0.06 | 856 | 6,487 |
| urc_lowir_opt 0.18.8 lib | 2.81 | 10.00 | 0.28 | 440 | 1,159 |
| urc_codegen_native 0.18.8 lib | 2.58 | 8.96 | 0.29 | 421 | 1,080 |
| urc_driver 0.18.8 lib | 1.13 | 4.14 | 0.27 | 242 | 682 |
| cppgm 0.18.8 bin | 0.86 | 1.33 | 0.65 | 894 | 1,087 |
| urustc 0.18.8 bin | 0.85 | 1.06 | 0.80 | 1,023 | 713 |
| urc 0.18.8 bin | 0.84 | 1.26 | 0.66 | 892 | 1,087 |
| lowir2native 0.18.8 bin | 0.73 | 0.81 | 0.90 | 767 | 546 |
| lowiropt 0.18.8 bin | 0.65 | 0.73 | 0.88 | 712 | 494 |
| lowir 0.18.8 bin | 0.61 | 0.68 | 0.91 | 669 | 489 |
| pptoken 0.18.8 bin | 0.61 | 0.67 | 0.91 | 687 | 489 |
| all 28 shared units | 34.46 | 195.32 | 0.18 | 1,531 | 6,487 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| cargo_urc 0.18.8 bin | 0.60 | 0.64 | 0.93 | 693 | 488 |
| posttoken 0.18.8 bin | 0.59 | 0.64 | 0.92 | 688 | 483 |
| preproc 0.18.8 bin | 0.59 | 0.65 | 0.91 | 704 | 494 |
| lowir 0.18.8 bin | 0.61 | 0.68 | 0.91 | 669 | 489 |
| ppexpr 0.18.8 bin | 0.58 | 0.65 | 0.91 | 693 | 538 |
| pptoken 0.18.8 bin | 0.61 | 0.67 | 0.91 | 687 | 489 |
| abimangle 0.18.8 bin | 0.59 | 0.65 | 0.90 | 689 | 485 |
| lowir2native 0.18.8 bin | 0.73 | 0.81 | 0.90 | 767 | 546 |

## Units at `-O3`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.8 lib | 61.76 | 230.79 | 0.27 | 1,411 | 4,869 |
| urc_frontend_cpp 0.18.8 lib | 21.69 | 65.32 | 0.33 | 932 | 2,605 |
| urc_lowir_opt 0.18.8 lib | 14.55 | 47.99 | 0.30 | 423 | 1,276 |
| urc_codegen_native 0.18.8 lib | 12.80 | 37.39 | 0.34 | 417 | 1,184 |
| urc_driver 0.18.8 lib | 6.34 | 17.92 | 0.35 | 284 | 745 |
| urc_codegen_wasm 0.18.8 lib | 2.73 | 7.32 | 0.37 | 135 | 463 |
| urc_lowir 0.18.8 lib | 1.50 | 4.52 | 0.33 | 117 | 367 |
| urc_asm 0.18.8 lib | 0.78 | 1.97 | 0.40 | 82 | 258 |
| urc_memory 0.18.8 lib | 0.51 | 1.65 | 0.31 | 109 | 396 |
| urc_machine 0.18.8 lib | 0.51 | 1.38 | 0.37 | 76 | 243 |
| urc_common 0.18.8 lib | 0.29 | 0.77 | 0.38 | 76 | 241 |
| urustc 0.18.8 bin | 0.26 | 0.29 | 0.90 | 319 | 287 |
| all 28 shared units | 125.85 | 419.82 | 0.30 | 1,411 | 4,869 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| lowir 0.18.8 bin | 0.13 | 0.09 | 1.42 | 243 | 208 |
| posttoken 0.18.8 bin | 0.13 | 0.09 | 1.37 | 244 | 215 |
| ppexpr 0.18.8 bin | 0.13 | 0.10 | 1.37 | 245 | 214 |
| pptoken 0.18.8 bin | 0.13 | 0.09 | 1.35 | 244 | 212 |
| abimangle 0.18.8 bin | 0.13 | 0.10 | 1.31 | 243 | 216 |
| preproc 0.18.8 bin | 0.13 | 0.10 | 1.30 | 245 | 214 |
| lowiropt 0.18.8 bin | 0.14 | 0.11 | 1.26 | 249 | 213 |
| cargo_urc 0.18.8 bin | 0.13 | 0.11 | 1.23 | 241 | 211 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52977589836) · [Results](results.json)
