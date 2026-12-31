# Compiling well-known crates

Measured compiler: urustc at `4a37bb15d`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V45 96-Core Processor. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 2.52× |
| Compiling at `-O3` | 2.59× |
| CPU time of parallel builds at `-O0` | 2.32× |
| Elapsed time of parallel builds at `-O0` | 1.48× |
| CPU time of parallel builds at `-O3` | 2.70× |
| Elapsed time of parallel builds at `-O3` | 1.56× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `d0c3ed3a7` on AMD EPYC 9V45 96-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 2.526× | 2.521× | -0.2% |
| Compiling at `-O3` | 2.676× | 2.585× | -3.4% |
| Standard library, CPU s | 28.3 | 33.4 | +18.0% |
| `-O0` helloworld, CPU s | 0.0 | 0.0 | +15.2% |
| `-O0` libc-0.2.172, CPU s | 0.1 | 0.1 | +45.5% |
| `-O0` unicode-normalization-0.1.24, CPU s | 0.1 | 0.1 | +18.0% |
| `-O0` typenum-1.18.0, CPU s | 0.1 | 0.1 | +40.3% |
| `-O0` bitmaps-3.2.1, CPU s | 0.1 | 0.1 | +28.4% |
| `-O0` serde-1.0.219, CPU s | 0.4 | 0.5 | +37.1% |
| `-O0` serde_derive-1.0.219, CPU s | 0.5 | 0.6 | +31.1% |
| `-O0` syn-2.0.101, CPU s | 0.3 | 0.4 | +35.5% |
| `-O0` clap_derive-4.5.32, CPU s | 0.3 | 0.3 | +20.7% |
| `-O0` html5ever-0.31.0, CPU s | 0.2 | 0.2 | +28.7% |
| `-O0` hyper-1.6.0, CPU s | 0.2 | 0.3 | +40.9% |
| `-O0` tokio-1.53.1, CPU s | 0.7 | 1.0 | +41.6% |
| `-O0` stm32f4-0.15.1, CPU s | 0.5 | 0.7 | +47.4% |
| `-O0` nalgebra-0.33.0, CPU s | 1.0 | 1.3 | +33.7% |
| `-O0` diesel-2.2.10, CPU s | 1.2 | 1.5 | +26.4% |
| `-O0` regex-automata-0.4.8, CPU s | 0.5 | 0.7 | +37.7% |
| `-O0` ripgrep-14.1.1, CPU s | 0.4 | 0.7 | +49.7% |
| `-O0` image-0.25.6, CPU s | 0.8 | 1.1 | +33.0% |
| `-O0` cranelift-codegen-0.119.0, CPU s | 2.0 | 2.7 | +33.4% |
| `-O0` eza-0.21.2, CPU s | 0.6 | 0.8 | +30.6% |
| `-O3` helloworld, CPU s | 0.0 | 0.0 | +12.5% |
| `-O3` libc-0.2.172, CPU s | 0.1 | 0.1 | +25.3% |
| `-O3` unicode-normalization-0.1.24, CPU s | 0.1 | 0.1 | +19.2% |
| `-O3` typenum-1.18.0, CPU s | 0.1 | 0.1 | +28.7% |
| `-O3` bitmaps-3.2.1, CPU s | 0.1 | 0.1 | +17.2% |
| `-O3` serde-1.0.219, CPU s | 0.4 | 0.6 | +36.6% |
| `-O3` serde_derive-1.0.219, CPU s | 1.4 | 1.9 | +37.3% |
| `-O3` syn-2.0.101, CPU s | 1.1 | 1.4 | +33.6% |
| `-O3` clap_derive-4.5.32, CPU s | 0.9 | 1.2 | +40.3% |
| `-O3` html5ever-0.31.0, CPU s | 0.2 | 0.3 | +36.0% |
| `-O3` hyper-1.6.0, CPU s | 0.6 | 0.9 | +40.2% |
| `-O3` tokio-1.53.1, CPU s | 1.8 | 2.6 | +45.1% |
| `-O3` stm32f4-0.15.1, CPU s | 0.5 | 0.8 | +57.4% |
| `-O3` nalgebra-0.33.0, CPU s | 1.1 | 1.5 | +41.4% |
| `-O3` diesel-2.2.10, CPU s | 1.3 | 1.8 | +39.9% |
| `-O3` regex-automata-0.4.8, CPU s | 2.5 | 3.3 | +35.3% |
| `-O3` ripgrep-14.1.1, CPU s | 2.5 | 3.2 | +26.5% |
| `-O3` image-0.25.6, CPU s | 7.4 | 10.2 | +37.8% |
| `-O3` cranelift-codegen-0.119.0, CPU s | 7.3 | 18.3 | +150.4% |
| `-O3` eza-0.21.2, CPU s | 2.3 | 3.6 | +53.4% |

## Parallel builds

Clean builds with 4 jobs, which give both the CPU time and the elapsed time. urustc compiles each crate as one unit with several threads. rustc has the 16 codegen units of Cargo’s default release profile, with ThinLTO between them at `-O3`, and in a second setting also a thread of its frontend for each job (`--jobs-frontend`, which is unstable). The speeds above are against the setting that ends first, here in bold.

At `-O0`, 20 crates. The speeds are geometric means, in which each crate counts once:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 138.1 | 1.00× | 64.0 | 1.00× |
| rustc, 16 units | 263.3 | 1.93× | 110.1 | 1.74× |
| **rustc, 16 units and the parallel frontend** | **306.6** | **2.32×** | **97.6** | **1.48×** |

At `-O3`, 20 crates. The speeds are geometric means, in which each crate counts once:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 263.7 | 1.00× | 126.5 | 1.00× |
| rustc, 16 units | 626.6 | 2.38× | 210.7 | 1.77× |
| **rustc, 16 units and the parallel frontend** | **680.1** | **2.70×** | **199.8** | **1.56×** |

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build each crate cold, in Cargo’s release profile with one codegen unit and no debug information. Then they take turns at compiling the crate alone, one process at a time. A speed is the geometric mean over the crates that both build.

## Crates at `-O0`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.05 | 0.06 | 0.87 | 98 | 169 |
| libc-0.2.172 | 0.12 | 0.30 | 0.40 | 72 | 231 |
| unicode-normalization-0.1.24 | 0.10 | 0.19 | 0.50 | 69 | 240 |
| typenum-1.18.0 | 0.13 | 0.41 | 0.31 | 64 | 217 |
| bitmaps-3.2.1 | 0.10 | 0.25 | 0.39 | 59 | 241 |
| serde-1.0.219 | 0.51 | 1.33 | 0.38 | 108 | 333 |
| serde_derive-1.0.219 | 0.60 | 1.47 | 0.40 | 123 | 326 |
| syn-2.0.101 | 0.38 | 1.19 | 0.32 | 92 | 314 |
| clap_derive-4.5.32 | 0.35 | 0.81 | 0.43 | 124 | 270 |
| html5ever-0.31.0 | 0.20 | 0.41 | 0.50 | 74 | 250 |
| hyper-1.6.0 | 0.31 | 0.81 | 0.39 | 89 | 296 |
| tokio-1.53.1 | 1.01 | 3.22 | 0.31 | 158 | 498 |
| stm32f4-0.15.1 | 0.72 | 2.20 | 0.33 | 129 | 476 |
| nalgebra-0.33.0 | 1.32 | 2.95 | 0.45 | 131 | 488 |
| diesel-2.2.10 | 1.46 | 5.10 | 0.29 | 185 | 681 |
| regex-automata-0.4.8 | 0.73 | 2.26 | 0.32 | 126 | 398 |
| ripgrep-14.1.1 | 0.67 | 1.55 | 0.43 | 177 | 352 |
| image-0.25.6 | 1.09 | 3.05 | 0.36 | 205 | 518 |
| cranelift-codegen-0.119.0 | 2.65 | 7.37 | 0.36 | 371 | 826 |
| eza-0.21.2 | 0.83 | 1.84 | 0.45 | 188 | 450 |

## Their dependencies at `-O0`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.19 | 0.40 | 0.49 | 0.5 | 0.8 |
| serde_derive-1.0.219 | 5 | 0.68 | 1.88 | 0.36 | 1.6 | 3.4 |
| syn-2.0.101 | 4 | 0.28 | 0.51 | 0.54 | 1.0 | 1.9 |
| clap_derive-4.5.32 | 6 | 0.86 | 2.64 | 0.32 | 1.5 | 3.0 |
| html5ever-0.31.0 | 39 | 3.90 | 8.52 | 0.46 | 2.9 | 4.3 |
| hyper-1.6.0 | 31 | 3.48 | 8.17 | 0.43 | 2.5 | 4.6 |
| tokio-1.53.1 | 24 | 2.42 | 5.78 | 0.42 | 3.0 | 6.2 |
| stm32f4-0.15.1 | 23 | 1.92 | 4.49 | 0.43 | 2.8 | 5.6 |
| nalgebra-0.33.0 | 26 | 3.65 | 9.63 | 0.38 | 3.5 | 7.0 |
| diesel-2.2.10 | 16 | 3.02 | 7.85 | 0.38 | 4.6 | 10.6 |
| regex-automata-0.4.8 | 3 | 0.90 | 2.59 | 0.35 | 1.4 | 3.5 |
| ripgrep-14.1.1 | 37 | 6.75 | 15.58 | 0.43 | 3.9 | 7.2 |
| image-0.25.6 | 82 | 13.59 | 34.11 | 0.40 | 7.9 | 14.6 |
| cranelift-codegen-0.119.0 | 26 | 4.63 | 11.59 | 0.40 | 6.6 | 12.3 |
| eza-0.21.2 | 139 | 21.23 | 48.05 | 0.44 | 18.1 | 25.6 |

## Crates at `-O3`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.05 | 0.05 | 0.91 | 98 | 170 |
| libc-0.2.172 | 0.11 | 0.31 | 0.35 | 76 | 230 |
| unicode-normalization-0.1.24 | 0.12 | 0.26 | 0.48 | 72 | 240 |
| typenum-1.18.0 | 0.12 | 0.39 | 0.31 | 67 | 219 |
| bitmaps-3.2.1 | 0.12 | 0.32 | 0.37 | 67 | 241 |
| serde-1.0.219 | 0.61 | 1.44 | 0.42 | 113 | 343 |
| serde_derive-1.0.219 | 1.93 | 5.39 | 0.36 | 130 | 345 |
| syn-2.0.101 | 1.42 | 4.25 | 0.33 | 98 | 324 |
| clap_derive-4.5.32 | 1.22 | 3.52 | 0.35 | 122 | 288 |
| html5ever-0.31.0 | 0.32 | 0.72 | 0.44 | 80 | 260 |
| hyper-1.6.0 | 0.88 | 2.39 | 0.37 | 97 | 323 |
| tokio-1.53.1 | 2.57 | 6.95 | 0.37 | 172 | 513 |
| stm32f4-0.15.1 | 0.81 | 2.66 | 0.31 | 140 | 483 |
| nalgebra-0.33.0 | 1.52 | 4.35 | 0.35 | 143 | 536 |
| diesel-2.2.10 | 1.76 | 6.12 | 0.29 | 194 | 701 |
| regex-automata-0.4.8 | 3.32 | 8.32 | 0.40 | 146 | 437 |
| ripgrep-14.1.1 | 3.18 | 10.36 | 0.31 | 146 | 389 |
| image-0.25.6 | 10.16 | 33.68 | 0.30 | 297 | 684 |
| cranelift-codegen-0.119.0 | 18.30 | 32.99 | 0.55 | 377 | 916 |
| eza-0.21.2 | 3.57 | 7.45 | 0.48 | 172 | 480 |

## Their dependencies at `-O3`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.22 | 0.48 | 0.46 | 0.6 | 1.0 |
| serde_derive-1.0.219 | 5 | 0.64 | 1.78 | 0.36 | 2.9 | 7.3 |
| syn-2.0.101 | 4 | 0.77 | 1.47 | 0.52 | 2.1 | 5.4 |
| clap_derive-4.5.32 | 6 | 0.86 | 2.65 | 0.32 | 2.3 | 5.7 |
| html5ever-0.31.0 | 39 | 4.56 | 9.90 | 0.46 | 3.4 | 4.9 |
| hyper-1.6.0 | 31 | 5.82 | 13.71 | 0.42 | 3.6 | 7.3 |
| tokio-1.53.1 | 24 | 3.16 | 7.80 | 0.40 | 4.8 | 10.3 |
| stm32f4-0.15.1 | 23 | 2.16 | 4.88 | 0.44 | 3.1 | 6.2 |
| nalgebra-0.33.0 | 26 | 5.47 | 13.30 | 0.41 | 4.2 | 9.9 |
| diesel-2.2.10 | 16 | 3.50 | 8.83 | 0.40 | 5.5 | 12.6 |
| regex-automata-0.4.8 | 3 | 2.68 | 7.93 | 0.34 | 4.2 | 9.2 |
| ripgrep-14.1.1 | 37 | 17.84 | 41.20 | 0.43 | 9.5 | 24.8 |
| image-0.25.6 | 82 | 25.07 | 68.22 | 0.37 | 19.4 | 49.0 |
| cranelift-codegen-0.119.0 | 26 | 6.28 | 15.07 | 0.42 | 23.1 | 35.8 |
| eza-0.21.2 | 139 | 38.84 | 80.55 | 0.48 | 35.4 | 51.5 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52942221194) · [Results](results.json)
