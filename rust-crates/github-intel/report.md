# Compiling well-known crates

Measured compiler: urustc at `5c372eace`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: INTEL(R) XEON(R) PLATINUM 8573C. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 2.36× |
| Compiling at `-O3` | 2.48× |
| CPU time of parallel builds at `-O0` | 2.40× |
| Elapsed time of parallel builds at `-O0` | 1.44× |
| CPU time of parallel builds at `-O3` | 2.85× |
| Elapsed time of parallel builds at `-O3` | 1.58× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `b694319b6` on INTEL(R) XEON(R) PLATINUM 8573C. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 2.454× | 2.362× | -3.7% |
| Compiling at `-O3` | 2.412× | 2.478× | +2.8% |
| Standard library, CPU s | 43.4 | 34.8 | -19.8% |
| `-O0` helloworld, CPU s | 0.1 | 0.0 | -20.6% |
| `-O0` libc-0.2.172, CPU s | 0.1 | 0.1 | -19.6% |
| `-O0` unicode-normalization-0.1.24, CPU s | 0.1 | 0.1 | -19.5% |
| `-O0` typenum-1.18.0, CPU s | 0.1 | 0.1 | -14.0% |
| `-O0` bitmaps-3.2.1, CPU s | 0.1 | 0.1 | -13.0% |
| `-O0` serde-1.0.219, CPU s | 0.6 | 0.5 | -17.1% |
| `-O0` serde_derive-1.0.219, CPU s | 0.7 | 0.6 | -16.6% |
| `-O0` syn-2.0.101, CPU s | 0.5 | 0.4 | -18.3% |
| `-O0` clap_derive-4.5.32, CPU s | 0.4 | 0.4 | -19.1% |
| `-O0` html5ever-0.31.0, CPU s | 0.3 | 0.2 | -15.6% |
| `-O0` hyper-1.6.0, CPU s | 0.4 | 0.3 | -18.1% |
| `-O0` tokio-1.53.1, CPU s | 1.2 | 0.9 | -23.8% |
| `-O0` stm32f4-0.15.1, CPU s | 0.8 | 0.6 | -21.8% |
| `-O0` diesel-2.2.10, CPU s | 1.8 | 1.3 | -26.3% |
| `-O0` regex-automata-0.4.8, CPU s | 0.8 | 0.7 | -19.7% |
| `-O0` ripgrep-14.1.1, CPU s | 0.8 | 0.6 | -20.1% |
| `-O0` image-0.25.6, CPU s | 1.4 | 1.1 | -21.7% |
| `-O0` cranelift-codegen-0.119.0, CPU s | 3.2 | 2.5 | -20.8% |
| `-O0` eza-0.21.2, CPU s | 1.0 | 0.8 | -18.3% |
| `-O3` helloworld, CPU s | 0.1 | 0.0 | -22.3% |
| `-O3` libc-0.2.172, CPU s | 0.1 | 0.1 | -12.8% |
| `-O3` unicode-normalization-0.1.24, CPU s | 0.2 | 0.1 | -19.9% |
| `-O3` typenum-1.18.0, CPU s | 0.1 | 0.1 | -14.2% |
| `-O3` bitmaps-3.2.1, CPU s | 0.2 | 0.1 | -17.9% |
| `-O3` serde-1.0.219, CPU s | 0.8 | 0.6 | -19.5% |
| `-O3` serde_derive-1.0.219, CPU s | 2.7 | 2.2 | -18.5% |
| `-O3` syn-2.0.101, CPU s | 2.0 | 1.6 | -19.1% |
| `-O3` clap_derive-4.5.32, CPU s | 1.7 | 1.4 | -19.0% |
| `-O3` html5ever-0.31.0, CPU s | 0.4 | 0.4 | -10.5% |
| `-O3` hyper-1.6.0, CPU s | 1.1 | 0.9 | -16.2% |
| `-O3` tokio-1.53.1, CPU s | 3.0 | 2.4 | -19.1% |
| `-O3` stm32f4-0.15.1, CPU s | 0.8 | 0.7 | -18.7% |
| `-O3` diesel-2.2.10, CPU s | 2.1 | 1.6 | -24.5% |
| `-O3` regex-automata-0.4.8, CPU s | 4.3 | 3.4 | -20.9% |
| `-O3` ripgrep-14.1.1, CPU s | 4.3 | 3.5 | -17.6% |
| `-O3` image-0.25.6, CPU s | 14.3 | 10.9 | -23.5% |
| `-O3` cranelift-codegen-0.119.0, CPU s | 20.1 | 10.1 | -49.5% |
| `-O3` eza-0.21.2, CPU s | 4.7 | 3.1 | -34.7% |

2 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

## Parallel builds

Clean builds with 4 jobs, which give both the CPU time and the elapsed time. urustc compiles each crate as one unit with several threads. rustc has the 16 codegen units of Cargo’s default release profile, with ThinLTO between them at `-O3`, and in a second setting also a thread of its frontend for each job (`--jobs-frontend`, which is unstable). The speeds above are against the setting that ends first, here in bold.

At `-O0`, 20 crates. The speeds are geometric means, in which each crate counts once:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 134.5 | 1.00× | 63.2 | 1.00× |
| rustc, 16 units | 250.4 | 1.89× | 102.8 | 1.66× |
| **rustc, 16 units and the parallel frontend** | **303.1** | **2.40×** | **94.1** | **1.44×** |

At `-O3`, 20 crates. The speeds are geometric means, in which each crate counts once:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 254.4 | 1.00× | 118.2 | 1.00× |
| rustc, 16 units | 641.9 | 2.43× | 209.4 | 1.77× |
| **rustc, 16 units and the parallel frontend** | **696.4** | **2.85×** | **201.6** | **1.58×** |

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build each crate cold, in Cargo’s release profile with one codegen unit and no debug information. Then they take turns at compiling the crate alone, one process at a time. A speed is the geometric mean over the crates that both build.

## Crates at `-O0`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.04 | 0.04 | 0.99 | 98 | 169 |
| libc-0.2.172 | 0.10 | 0.24 | 0.43 | 71 | 231 |
| unicode-normalization-0.1.24 | 0.09 | 0.18 | 0.51 | 70 | 240 |
| typenum-1.18.0 | 0.11 | 0.30 | 0.38 | 65 | 217 |
| bitmaps-3.2.1 | 0.09 | 0.22 | 0.42 | 60 | 241 |
| serde-1.0.219 | 0.48 | 1.18 | 0.41 | 108 | 335 |
| serde_derive-1.0.219 | 0.61 | 1.38 | 0.44 | 123 | 326 |
| syn-2.0.101 | 0.37 | 1.10 | 0.34 | 92 | 314 |
| clap_derive-4.5.32 | 0.36 | 0.78 | 0.46 | 124 | 270 |
| html5ever-0.31.0 | 0.22 | 0.38 | 0.57 | 73 | 249 |
| hyper-1.6.0 | 0.30 | 0.75 | 0.40 | 88 | 296 |
| tokio-1.53.1 | 0.93 | 2.90 | 0.32 | 158 | 498 |
| stm32f4-0.15.1 | 0.60 | 2.03 | 0.30 | 127 | 476 |
| nalgebra-0.33.0 | 1.67 | 2.88 | 0.58 | 131 | 488 |
| diesel-2.2.10 | 1.34 | 4.62 | 0.29 | 185 | 681 |
| regex-automata-0.4.8 | 0.68 | 2.01 | 0.34 | 125 | 397 |
| ripgrep-14.1.1 | 0.61 | 1.40 | 0.43 | 178 | 351 |
| image-0.25.6 | 1.08 | 2.96 | 0.36 | 201 | 515 |
| cranelift-codegen-0.119.0 | 2.53 | 6.75 | 0.37 | 365 | 834 |
| eza-0.21.2 | 0.84 | 1.70 | 0.49 | 188 | 450 |

## Their dependencies at `-O0`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.22 | 0.41 | 0.54 | 0.5 | 0.8 |
| serde_derive-1.0.219 | 5 | 0.64 | 1.78 | 0.36 | 1.5 | 3.0 |
| syn-2.0.101 | 4 | 0.26 | 0.50 | 0.53 | 0.9 | 1.8 |
| clap_derive-4.5.32 | 6 | 0.86 | 2.63 | 0.33 | 1.5 | 2.8 |
| html5ever-0.31.0 | 39 | 3.78 | 8.15 | 0.46 | 2.9 | 4.0 |
| hyper-1.6.0 | 31 | 3.37 | 7.43 | 0.45 | 2.4 | 4.3 |
| tokio-1.53.1 | 24 | 2.31 | 5.48 | 0.42 | 2.8 | 5.7 |
| stm32f4-0.15.1 | 23 | 1.86 | 4.28 | 0.43 | 2.5 | 5.0 |
| nalgebra-0.33.0 | 26 | 3.78 | 9.39 | 0.40 | 3.8 | 6.9 |
| diesel-2.2.10 | 16 | 3.16 | 8.04 | 0.39 | 4.6 | 10.2 |
| regex-automata-0.4.8 | 3 | 0.88 | 2.39 | 0.37 | 1.3 | 3.1 |
| ripgrep-14.1.1 | 37 | 6.34 | 14.20 | 0.45 | 3.6 | 6.3 |
| image-0.25.6 | 82 | 13.19 | 28.86 | 0.46 | 7.5 | 12.3 |
| cranelift-codegen-0.119.0 | 26 | 4.82 | 10.81 | 0.45 | 6.7 | 11.5 |
| eza-0.21.2 | 139 | 21.43 | 46.06 | 0.47 | 18.5 | 24.9 |

## Crates at `-O3`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.04 | 0.05 | 0.87 | 99 | 170 |
| libc-0.2.172 | 0.11 | 0.27 | 0.43 | 76 | 230 |
| unicode-normalization-0.1.24 | 0.13 | 0.26 | 0.50 | 76 | 239 |
| typenum-1.18.0 | 0.12 | 0.32 | 0.38 | 67 | 219 |
| bitmaps-3.2.1 | 0.13 | 0.33 | 0.39 | 65 | 241 |
| serde-1.0.219 | 0.62 | 1.37 | 0.45 | 113 | 345 |
| serde_derive-1.0.219 | 2.19 | 5.43 | 0.40 | 129 | 345 |
| syn-2.0.101 | 1.58 | 4.33 | 0.36 | 100 | 324 |
| clap_derive-4.5.32 | 1.37 | 3.54 | 0.39 | 123 | 288 |
| html5ever-0.31.0 | 0.35 | 0.65 | 0.54 | 81 | 259 |
| hyper-1.6.0 | 0.94 | 2.23 | 0.42 | 97 | 323 |
| tokio-1.53.1 | 2.44 | 6.29 | 0.39 | 173 | 513 |
| stm32f4-0.15.1 | 0.67 | 2.39 | 0.28 | 138 | 483 |
| nalgebra-0.33.0 | 1.86 | 4.13 | 0.45 | 142 | 536 |
| diesel-2.2.10 | 1.56 | 5.35 | 0.29 | 194 | 702 |
| regex-automata-0.4.8 | 3.44 | 7.99 | 0.43 | 145 | 437 |
| ripgrep-14.1.1 | 3.54 | 10.73 | 0.33 | 146 | 390 |
| image-0.25.6 | 10.91 | 34.10 | 0.32 | 297 | 684 |
| cranelift-codegen-0.119.0 | 10.13 | 32.06 | 0.32 | 371 | 917 |
| eza-0.21.2 | 3.06 | 7.71 | 0.40 | 170 | 480 |

## Their dependencies at `-O3`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.26 | 0.51 | 0.52 | 0.6 | 1.0 |
| serde_derive-1.0.219 | 5 | 0.61 | 1.78 | 0.34 | 3.1 | 7.0 |
| syn-2.0.101 | 4 | 0.84 | 1.66 | 0.51 | 2.2 | 5.1 |
| clap_derive-4.5.32 | 6 | 0.85 | 2.63 | 0.32 | 2.5 | 5.6 |
| html5ever-0.31.0 | 39 | 4.38 | 9.37 | 0.47 | 3.1 | 4.5 |
| hyper-1.6.0 | 31 | 5.77 | 13.00 | 0.44 | 3.6 | 6.8 |
| tokio-1.53.1 | 24 | 3.18 | 7.20 | 0.44 | 4.6 | 9.4 |
| stm32f4-0.15.1 | 23 | 1.92 | 4.37 | 0.44 | 2.6 | 5.3 |
| nalgebra-0.33.0 | 26 | 5.21 | 13.38 | 0.39 | 4.4 | 9.4 |
| diesel-2.2.10 | 16 | 3.40 | 8.37 | 0.41 | 5.2 | 11.0 |
| regex-automata-0.4.8 | 3 | 3.35 | 7.89 | 0.42 | 4.1 | 10.1 |
| ripgrep-14.1.1 | 37 | 19.67 | 41.82 | 0.47 | 10.3 | 24.3 |
| image-0.25.6 | 82 | 25.93 | 66.77 | 0.39 | 19.7 | 49.5 |
| cranelift-codegen-0.119.0 | 26 | 6.49 | 14.95 | 0.43 | 14.5 | 37.3 |
| eza-0.21.2 | 139 | 35.93 | 79.13 | 0.45 | 35.3 | 51.1 |


[CI run and complete artifacts](https://github.com/honkstar1/urustc/actions/runs/53202787784) · [Results](results.json)
