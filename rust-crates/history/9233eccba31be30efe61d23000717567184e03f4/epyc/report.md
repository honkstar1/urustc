# Compiling well-known crates

Measured compiler: urustc at `9233eccba`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 7763 64-Core Processor. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 2.31× |
| Compiling at `-O3` | 2.32× |
| CPU time of parallel builds at `-O0` | 2.32× |
| Elapsed time of parallel builds at `-O0` | 1.41× |
| CPU time of parallel builds at `-O3` | 2.73× |
| Elapsed time of parallel builds at `-O3` | 1.52× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `b694319b6` on INTEL(R) XEON(R) PLATINUM 8573C. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different processor).

## Parallel builds

Clean builds with 4 jobs, which give both the CPU time and the elapsed time. urustc compiles each crate as one unit with several threads. rustc has the 16 codegen units of Cargo’s default release profile, with ThinLTO between them at `-O3`, and in a second setting also a thread of its frontend for each job (`--jobs-frontend`, which is unstable). The speeds above are against the setting that ends first, here in bold.

At `-O0`, 20 crates. The speeds are geometric means, in which each crate counts once:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 185.5 | 1.00× | 85.1 | 1.00× |
| rustc, 16 units | 341.3 | 1.86× | 138.2 | 1.63× |
| **rustc, 16 units and the parallel frontend** | **406.7** | **2.32×** | **126.0** | **1.41×** |

At `-O3`, 20 crates. The speeds are geometric means, in which each crate counts once:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 341.3 | 1.00× | 160.0 | 1.00× |
| rustc, 16 units | 794.9 | 2.34× | 260.9 | 1.71× |
| **rustc, 16 units and the parallel frontend** | **860.8** | **2.73×** | **248.6** | **1.52×** |

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build each crate cold, in Cargo’s release profile with one codegen unit and no debug information. Then they take turns at compiling the crate alone, one process at a time. A speed is the geometric mean over the crates that both build.

## Crates at `-O0`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.07 | 0.07 | 0.97 | 99 | 170 |
| libc-0.2.172 | 0.14 | 0.34 | 0.41 | 71 | 231 |
| unicode-normalization-0.1.24 | 0.13 | 0.24 | 0.54 | 69 | 240 |
| typenum-1.18.0 | 0.15 | 0.43 | 0.36 | 65 | 217 |
| bitmaps-3.2.1 | 0.13 | 0.30 | 0.43 | 59 | 241 |
| serde-1.0.219 | 0.69 | 1.57 | 0.44 | 109 | 333 |
| serde_derive-1.0.219 | 0.76 | 1.70 | 0.44 | 124 | 326 |
| syn-2.0.101 | 0.49 | 1.41 | 0.35 | 92 | 314 |
| clap_derive-4.5.32 | 0.46 | 0.96 | 0.48 | 124 | 271 |
| html5ever-0.31.0 | 0.28 | 0.48 | 0.59 | 73 | 249 |
| hyper-1.6.0 | 0.40 | 0.94 | 0.42 | 88 | 296 |
| tokio-1.53.1 | 1.33 | 3.66 | 0.37 | 160 | 498 |
| stm32f4-0.15.1 | 0.92 | 3.02 | 0.30 | 129 | 476 |
| nalgebra-0.33.0 | 1.94 | 3.83 | 0.51 | 131 | 487 |
| diesel-2.2.10 | 1.97 | 6.21 | 0.32 | 185 | 681 |
| regex-automata-0.4.8 | 0.89 | 2.54 | 0.35 | 126 | 398 |
| ripgrep-14.1.1 | 0.77 | 1.75 | 0.44 | 177 | 351 |
| image-0.25.6 | 1.43 | 3.78 | 0.38 | 205 | 518 |
| cranelift-codegen-0.119.0 | 3.45 | 8.59 | 0.40 | 370 | 830 |
| eza-0.21.2 | 1.09 | 2.18 | 0.50 | 187 | 449 |

## Their dependencies at `-O0`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.28 | 0.49 | 0.56 | 0.7 | 1.0 |
| serde_derive-1.0.219 | 5 | 0.82 | 2.33 | 0.35 | 2.0 | 3.7 |
| syn-2.0.101 | 4 | 0.36 | 0.62 | 0.59 | 1.2 | 2.3 |
| clap_derive-4.5.32 | 6 | 1.18 | 3.37 | 0.35 | 2.0 | 3.6 |
| html5ever-0.31.0 | 39 | 5.53 | 11.05 | 0.50 | 3.9 | 5.3 |
| hyper-1.6.0 | 31 | 4.88 | 10.05 | 0.49 | 3.3 | 5.5 |
| tokio-1.53.1 | 24 | 3.32 | 7.58 | 0.44 | 4.0 | 7.4 |
| stm32f4-0.15.1 | 23 | 2.65 | 5.82 | 0.46 | 3.5 | 7.0 |
| nalgebra-0.33.0 | 26 | 5.61 | 13.37 | 0.42 | 5.1 | 9.5 |
| diesel-2.2.10 | 16 | 4.25 | 10.64 | 0.40 | 6.4 | 13.4 |
| regex-automata-0.4.8 | 3 | 1.19 | 3.04 | 0.39 | 1.7 | 4.1 |
| ripgrep-14.1.1 | 37 | 9.17 | 19.28 | 0.48 | 4.9 | 8.5 |
| image-0.25.6 | 82 | 18.73 | 39.57 | 0.47 | 10.2 | 16.5 |
| cranelift-codegen-0.119.0 | 26 | 6.90 | 14.93 | 0.46 | 9.3 | 15.5 |
| eza-0.21.2 | 139 | 30.69 | 64.47 | 0.48 | 24.2 | 33.9 |

## Crates at `-O3`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.06 | 0.06 | 0.99 | 97 | 170 |
| libc-0.2.172 | 0.14 | 0.35 | 0.40 | 76 | 230 |
| unicode-normalization-0.1.24 | 0.16 | 0.32 | 0.51 | 72 | 239 |
| typenum-1.18.0 | 0.16 | 0.46 | 0.34 | 67 | 219 |
| bitmaps-3.2.1 | 0.17 | 0.41 | 0.41 | 64 | 241 |
| serde-1.0.219 | 0.87 | 1.84 | 0.47 | 113 | 343 |
| serde_derive-1.0.219 | 2.51 | 6.31 | 0.40 | 129 | 345 |
| syn-2.0.101 | 1.94 | 5.02 | 0.39 | 98 | 324 |
| clap_derive-4.5.32 | 1.59 | 4.15 | 0.38 | 123 | 286 |
| html5ever-0.31.0 | 0.41 | 0.78 | 0.53 | 80 | 260 |
| hyper-1.6.0 | 1.09 | 2.48 | 0.44 | 97 | 323 |
| tokio-1.53.1 | 3.06 | 7.23 | 0.42 | 172 | 513 |
| stm32f4-0.15.1 | 1.00 | 3.25 | 0.31 | 140 | 483 |
| nalgebra-0.33.0 | 2.11 | 5.24 | 0.40 | 143 | 536 |
| diesel-2.2.10 | 2.26 | 7.14 | 0.32 | 194 | 701 |
| regex-automata-0.4.8 | 4.10 | 8.90 | 0.46 | 145 | 437 |
| ripgrep-14.1.1 | 4.02 | 11.93 | 0.34 | 147 | 392 |
| image-0.25.6 | 13.28 | 38.38 | 0.35 | 297 | 685 |
| cranelift-codegen-0.119.0 | 20.97 | 36.25 | 0.58 | 377 | 916 |
| eza-0.21.2 | 4.63 | 9.02 | 0.51 | 172 | 479 |

## Their dependencies at `-O3`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.31 | 0.62 | 0.50 | 0.8 | 1.2 |
| serde_derive-1.0.219 | 5 | 0.83 | 2.41 | 0.35 | 3.7 | 8.4 |
| syn-2.0.101 | 4 | 1.09 | 1.81 | 0.60 | 2.8 | 6.2 |
| clap_derive-4.5.32 | 6 | 1.15 | 3.42 | 0.34 | 3.1 | 6.7 |
| html5ever-0.31.0 | 39 | 6.19 | 12.71 | 0.49 | 4.1 | 6.0 |
| hyper-1.6.0 | 31 | 7.66 | 15.61 | 0.49 | 4.6 | 8.3 |
| tokio-1.53.1 | 24 | 4.25 | 9.49 | 0.45 | 5.8 | 11.2 |
| stm32f4-0.15.1 | 23 | 2.65 | 5.86 | 0.45 | 3.6 | 7.2 |
| nalgebra-0.33.0 | 26 | 7.17 | 17.77 | 0.40 | 5.6 | 12.1 |
| diesel-2.2.10 | 16 | 4.31 | 10.59 | 0.41 | 6.6 | 14.2 |
| regex-automata-0.4.8 | 3 | 3.50 | 9.00 | 0.39 | 5.4 | 11.5 |
| ripgrep-14.1.1 | 37 | 24.41 | 49.65 | 0.49 | 12.5 | 28.5 |
| image-0.25.6 | 82 | 33.05 | 82.94 | 0.40 | 24.2 | 57.7 |
| cranelift-codegen-0.119.0 | 26 | 8.63 | 19.44 | 0.44 | 27.1 | 44.0 |
| eza-0.21.2 | 139 | 53.62 | 103.50 | 0.52 | 47.2 | 65.3 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52910826791) · [Results](results.json)
