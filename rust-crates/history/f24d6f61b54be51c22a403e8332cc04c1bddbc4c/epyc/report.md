# Compiling well-known crates

Measured compiler: urustc at `f24d6f61b`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 7763 64-Core Processor. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 2.28× |
| Compiling at `-O3` | 2.42× |
| CPU time of parallel builds at `-O0` | 2.32× |
| Elapsed time of parallel builds at `-O0` | 1.41× |
| CPU time of parallel builds at `-O3` | 2.79× |
| Elapsed time of parallel builds at `-O3` | 1.56× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `9233eccba` on AMD EPYC 7763 64-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 2.306× | 2.276× | -1.3% |
| Compiling at `-O3` | 2.323× | 2.417× | +4.1% |
| Standard library, CPU s | 44.9 | 43.8 | -2.4% |
| `-O3` image-0.25.6, CPU s | 13.3 | 11.9 | -10.2% |
| `-O3` cranelift-codegen-0.119.0, CPU s | 21.0 | 11.5 | -45.2% |
| `-O3` eza-0.21.2, CPU s | 4.6 | 3.5 | -24.7% |

37 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

## Parallel builds

Clean builds with 4 jobs, which give both the CPU time and the elapsed time. urustc compiles each crate as one unit with several threads. rustc has the 16 codegen units of Cargo’s default release profile, with ThinLTO between them at `-O3`, and in a second setting also a thread of its frontend for each job (`--jobs-frontend`, which is unstable). The speeds above are against the setting that ends first, here in bold.

At `-O0`, 20 crates. The speeds are geometric means, in which each crate counts once:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 181.5 | 1.00× | 83.5 | 1.00× |
| rustc, 16 units | 330.5 | 1.85× | 134.0 | 1.62× |
| **rustc, 16 units and the parallel frontend** | **396.4** | **2.32×** | **122.6** | **1.41×** |

At `-O3`, 20 crates. The speeds are geometric means, in which each crate counts once:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 323.1 | 1.00× | 145.9 | 1.00× |
| rustc, 16 units | 769.7 | 2.38× | 252.6 | 1.76× |
| **rustc, 16 units and the parallel frontend** | **838.7** | **2.79×** | **242.1** | **1.56×** |

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build each crate cold, in Cargo’s release profile with one codegen unit and no debug information. Then they take turns at compiling the crate alone, one process at a time. A speed is the geometric mean over the crates that both build.

## Crates at `-O0`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.06 | 0.06 | 1.02 | 98 | 169 |
| libc-0.2.172 | 0.14 | 0.32 | 0.43 | 72 | 231 |
| unicode-normalization-0.1.24 | 0.14 | 0.25 | 0.56 | 69 | 240 |
| typenum-1.18.0 | 0.15 | 0.40 | 0.37 | 64 | 217 |
| bitmaps-3.2.1 | 0.13 | 0.29 | 0.45 | 60 | 241 |
| serde-1.0.219 | 0.65 | 1.54 | 0.42 | 108 | 333 |
| serde_derive-1.0.219 | 0.73 | 1.64 | 0.44 | 123 | 326 |
| syn-2.0.101 | 0.47 | 1.35 | 0.35 | 92 | 314 |
| clap_derive-4.5.32 | 0.45 | 0.93 | 0.48 | 123 | 271 |
| html5ever-0.31.0 | 0.28 | 0.46 | 0.60 | 74 | 249 |
| hyper-1.6.0 | 0.38 | 0.89 | 0.43 | 89 | 296 |
| tokio-1.53.1 | 1.23 | 3.49 | 0.35 | 158 | 498 |
| stm32f4-0.15.1 | 0.88 | 2.89 | 0.30 | 129 | 476 |
| nalgebra-0.33.0 | 1.96 | 3.72 | 0.53 | 133 | 488 |
| diesel-2.2.10 | 1.93 | 5.94 | 0.32 | 184 | 681 |
| regex-automata-0.4.8 | 0.87 | 2.48 | 0.35 | 126 | 398 |
| ripgrep-14.1.1 | 0.74 | 1.70 | 0.44 | 178 | 351 |
| image-0.25.6 | 1.39 | 3.66 | 0.38 | 205 | 513 |
| cranelift-codegen-0.119.0 | 3.27 | 8.27 | 0.40 | 371 | 833 |
| eza-0.21.2 | 1.07 | 2.10 | 0.51 | 187 | 450 |

## Their dependencies at `-O0`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.27 | 0.48 | 0.57 | 0.7 | 1.0 |
| serde_derive-1.0.219 | 5 | 0.81 | 2.26 | 0.36 | 1.9 | 3.6 |
| syn-2.0.101 | 4 | 0.36 | 0.60 | 0.60 | 1.2 | 2.2 |
| clap_derive-4.5.32 | 6 | 1.13 | 3.29 | 0.34 | 1.9 | 3.5 |
| html5ever-0.31.0 | 39 | 5.47 | 10.75 | 0.51 | 3.8 | 5.2 |
| hyper-1.6.0 | 31 | 4.84 | 9.65 | 0.50 | 3.2 | 5.3 |
| tokio-1.53.1 | 24 | 3.28 | 7.44 | 0.44 | 3.8 | 7.1 |
| stm32f4-0.15.1 | 23 | 2.63 | 5.58 | 0.47 | 3.5 | 6.7 |
| nalgebra-0.33.0 | 26 | 5.41 | 12.85 | 0.42 | 5.0 | 9.2 |
| diesel-2.2.10 | 16 | 4.19 | 10.38 | 0.40 | 6.2 | 12.8 |
| regex-automata-0.4.8 | 3 | 1.20 | 2.97 | 0.41 | 1.7 | 3.8 |
| ripgrep-14.1.1 | 37 | 9.00 | 18.73 | 0.48 | 4.9 | 8.2 |
| image-0.25.6 | 82 | 18.26 | 38.61 | 0.47 | 10.0 | 16.0 |
| cranelift-codegen-0.119.0 | 26 | 6.83 | 14.26 | 0.48 | 9.1 | 15.0 |
| eza-0.21.2 | 139 | 29.92 | 62.31 | 0.48 | 24.0 | 32.5 |

## Crates at `-O3`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.06 | 0.06 | 1.00 | 98 | 170 |
| libc-0.2.172 | 0.14 | 0.33 | 0.42 | 76 | 230 |
| unicode-normalization-0.1.24 | 0.17 | 0.31 | 0.53 | 75 | 240 |
| typenum-1.18.0 | 0.15 | 0.41 | 0.37 | 67 | 219 |
| bitmaps-3.2.1 | 0.16 | 0.39 | 0.42 | 64 | 241 |
| serde-1.0.219 | 0.83 | 1.74 | 0.48 | 113 | 343 |
| serde_derive-1.0.219 | 2.38 | 6.22 | 0.38 | 130 | 345 |
| syn-2.0.101 | 1.83 | 4.86 | 0.38 | 99 | 324 |
| clap_derive-4.5.32 | 1.48 | 3.91 | 0.38 | 123 | 285 |
| html5ever-0.31.0 | 0.41 | 0.74 | 0.55 | 80 | 260 |
| hyper-1.6.0 | 1.05 | 2.43 | 0.43 | 97 | 323 |
| tokio-1.53.1 | 2.93 | 6.96 | 0.42 | 173 | 513 |
| stm32f4-0.15.1 | 0.94 | 3.15 | 0.30 | 140 | 483 |
| nalgebra-0.33.0 | 2.06 | 4.98 | 0.41 | 144 | 536 |
| diesel-2.2.10 | 2.17 | 6.61 | 0.33 | 194 | 701 |
| regex-automata-0.4.8 | 3.83 | 8.76 | 0.44 | 145 | 437 |
| ripgrep-14.1.1 | 3.90 | 11.73 | 0.33 | 146 | 392 |
| image-0.25.6 | 11.93 | 37.78 | 0.32 | 297 | 685 |
| cranelift-codegen-0.119.0 | 11.49 | 35.53 | 0.32 | 377 | 901 |
| eza-0.21.2 | 3.49 | 8.74 | 0.40 | 172 | 479 |

## Their dependencies at `-O3`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.31 | 0.58 | 0.52 | 0.7 | 1.2 |
| serde_derive-1.0.219 | 5 | 0.81 | 2.25 | 0.36 | 3.6 | 8.1 |
| syn-2.0.101 | 4 | 1.03 | 1.92 | 0.54 | 2.7 | 5.9 |
| clap_derive-4.5.32 | 6 | 1.14 | 3.34 | 0.34 | 2.9 | 6.5 |
| html5ever-0.31.0 | 39 | 5.96 | 12.11 | 0.49 | 4.1 | 5.8 |
| hyper-1.6.0 | 31 | 7.47 | 15.21 | 0.49 | 4.5 | 7.8 |
| tokio-1.53.1 | 24 | 4.13 | 9.24 | 0.45 | 5.6 | 10.8 |
| stm32f4-0.15.1 | 23 | 2.61 | 5.63 | 0.46 | 3.5 | 6.9 |
| nalgebra-0.33.0 | 26 | 6.98 | 17.28 | 0.40 | 5.4 | 11.8 |
| diesel-2.2.10 | 16 | 4.17 | 10.40 | 0.40 | 6.4 | 13.5 |
| regex-automata-0.4.8 | 3 | 3.52 | 9.10 | 0.39 | 5.1 | 11.4 |
| ripgrep-14.1.1 | 37 | 23.60 | 49.94 | 0.47 | 12.0 | 26.8 |
| image-0.25.6 | 82 | 31.91 | 80.61 | 0.40 | 22.9 | 56.9 |
| cranelift-codegen-0.119.0 | 26 | 8.33 | 18.72 | 0.45 | 17.6 | 42.6 |
| eza-0.21.2 | 139 | 54.13 | 99.28 | 0.55 | 46.0 | 62.6 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52977589836) · [Results](results.json)
