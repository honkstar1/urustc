# Compiling well-known crates

Measured compiler: urustc at `292905280`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Intel(R) Xeon(R) 6975P-C. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 2.42× |
| Compiling at `-O3` | 2.52× |
| CPU time of parallel builds at `-O0` | 2.43× |
| Elapsed time of parallel builds at `-O0` | 1.47× |
| CPU time of parallel builds at `-O3` | 2.87× |
| Elapsed time of parallel builds at `-O3` | 1.59× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `67b440b29` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 2.451× | 2.424× | -1.1% |
| Compiling at `-O3` | 2.425× | 2.524× | +4.1% |
| Standard library, CPU s | 31.2 | 31.3 | +0.4% |
| `-O0` helloworld, CPU s | 0.0 | 0.0 | +11.8% |
| `-O0` serde-1.0.219, CPU s | 0.4 | 0.5 | +10.1% |
| `-O0` nalgebra-0.33.0, CPU s | 1.3 | 1.6 | +28.4% |
| `-O3` nalgebra-0.33.0, CPU s | 1.4 | 1.7 | +23.3% |
| `-O3` cranelift-codegen-0.119.0, CPU s | 15.2 | 9.6 | -36.7% |
| `-O3` eza-0.21.2, CPU s | 3.4 | 2.7 | -20.4% |

34 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

## Parallel builds

Clean builds with 4 jobs, which give both the CPU time and the elapsed time. urustc compiles each crate as one unit with several threads. rustc has the 16 codegen units of Cargo’s default release profile, with ThinLTO between them at `-O3`, and in a second setting also a thread of its frontend for each job (`--jobs-frontend`, which is unstable). The speeds above are against the setting that ends first, here in bold.

At `-O0`, 20 crates. The speeds are geometric means, in which each crate counts once:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 121.3 | 1.00× | 57.7 | 1.00× |
| rustc, 16 units | 230.9 | 1.93× | 96.2 | 1.70× |
| **rustc, 16 units and the parallel frontend** | **278.4** | **2.43×** | **87.0** | **1.47×** |

At `-O3`, 20 crates. The speeds are geometric means, in which each crate counts once:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 226.9 | 1.00× | 106.6 | 1.00× |
| rustc, 16 units | 580.6 | 2.44× | 191.7 | 1.79× |
| **rustc, 16 units and the parallel frontend** | **628.8** | **2.87×** | **182.9** | **1.59×** |

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build each crate cold, in Cargo’s release profile with one codegen unit and no debug information. Then they take turns at compiling the crate alone, one process at a time. A speed is the geometric mean over the crates that both build.

## Crates at `-O0`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.04 | 0.05 | 0.94 | 98 | 169 |
| libc-0.2.172 | 0.09 | 0.23 | 0.40 | 71 | 231 |
| unicode-normalization-0.1.24 | 0.10 | 0.19 | 0.51 | 70 | 240 |
| typenum-1.18.0 | 0.10 | 0.29 | 0.36 | 66 | 217 |
| bitmaps-3.2.1 | 0.09 | 0.21 | 0.40 | 60 | 241 |
| serde-1.0.219 | 0.47 | 1.13 | 0.42 | 108 | 333 |
| serde_derive-1.0.219 | 0.54 | 1.27 | 0.42 | 124 | 326 |
| syn-2.0.101 | 0.34 | 1.07 | 0.32 | 92 | 314 |
| clap_derive-4.5.32 | 0.33 | 0.74 | 0.45 | 124 | 270 |
| html5ever-0.31.0 | 0.19 | 0.35 | 0.54 | 73 | 249 |
| hyper-1.6.0 | 0.28 | 0.71 | 0.40 | 88 | 296 |
| tokio-1.53.1 | 0.88 | 2.75 | 0.32 | 158 | 498 |
| stm32f4-0.15.1 | 0.59 | 1.99 | 0.29 | 128 | 476 |
| nalgebra-0.33.0 | 1.61 | 2.85 | 0.57 | 131 | 487 |
| diesel-2.2.10 | 1.24 | 4.32 | 0.29 | 185 | 681 |
| regex-automata-0.4.8 | 0.62 | 1.95 | 0.32 | 125 | 398 |
| ripgrep-14.1.1 | 0.55 | 1.28 | 0.43 | 180 | 352 |
| image-0.25.6 | 1.02 | 2.75 | 0.37 | 201 | 518 |
| cranelift-codegen-0.119.0 | 2.37 | 6.29 | 0.38 | 365 | 838 |
| eza-0.21.2 | 0.77 | 1.65 | 0.46 | 186 | 450 |

## Their dependencies at `-O0`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.19 | 0.38 | 0.51 | 0.5 | 0.8 |
| serde_derive-1.0.219 | 5 | 0.56 | 1.61 | 0.35 | 1.4 | 2.7 |
| syn-2.0.101 | 4 | 0.24 | 0.46 | 0.53 | 0.9 | 1.7 |
| clap_derive-4.5.32 | 6 | 0.77 | 2.39 | 0.32 | 1.4 | 2.6 |
| html5ever-0.31.0 | 39 | 3.42 | 7.38 | 0.46 | 2.6 | 3.7 |
| hyper-1.6.0 | 31 | 2.99 | 6.86 | 0.44 | 2.2 | 3.9 |
| tokio-1.53.1 | 24 | 2.13 | 5.01 | 0.43 | 2.6 | 5.4 |
| stm32f4-0.15.1 | 23 | 1.62 | 3.88 | 0.42 | 2.3 | 4.6 |
| nalgebra-0.33.0 | 26 | 3.56 | 8.82 | 0.40 | 3.6 | 6.5 |
| diesel-2.2.10 | 16 | 2.89 | 7.41 | 0.39 | 4.3 | 9.6 |
| regex-automata-0.4.8 | 3 | 0.81 | 2.16 | 0.37 | 1.2 | 3.0 |
| ripgrep-14.1.1 | 37 | 5.66 | 12.87 | 0.44 | 3.3 | 5.9 |
| image-0.25.6 | 82 | 11.62 | 26.37 | 0.44 | 6.7 | 11.3 |
| cranelift-codegen-0.119.0 | 26 | 4.15 | 10.00 | 0.42 | 6.3 | 10.7 |
| eza-0.21.2 | 139 | 19.09 | 42.62 | 0.45 | 16.6 | 23.0 |

## Crates at `-O3`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.04 | 0.05 | 0.88 | 98 | 170 |
| libc-0.2.172 | 0.10 | 0.25 | 0.42 | 76 | 230 |
| unicode-normalization-0.1.24 | 0.12 | 0.24 | 0.50 | 76 | 239 |
| typenum-1.18.0 | 0.11 | 0.30 | 0.36 | 67 | 219 |
| bitmaps-3.2.1 | 0.12 | 0.30 | 0.40 | 65 | 241 |
| serde-1.0.219 | 0.59 | 1.33 | 0.44 | 113 | 343 |
| serde_derive-1.0.219 | 2.02 | 5.11 | 0.39 | 129 | 345 |
| syn-2.0.101 | 1.44 | 4.10 | 0.35 | 100 | 324 |
| clap_derive-4.5.32 | 1.26 | 3.32 | 0.38 | 123 | 286 |
| html5ever-0.31.0 | 0.30 | 0.63 | 0.49 | 82 | 260 |
| hyper-1.6.0 | 0.85 | 2.07 | 0.41 | 97 | 323 |
| tokio-1.53.1 | 2.25 | 5.95 | 0.38 | 172 | 513 |
| stm32f4-0.15.1 | 0.63 | 2.13 | 0.30 | 139 | 483 |
| nalgebra-0.33.0 | 1.71 | 3.83 | 0.45 | 142 | 536 |
| diesel-2.2.10 | 1.43 | 4.86 | 0.29 | 194 | 701 |
| regex-automata-0.4.8 | 3.16 | 7.41 | 0.43 | 145 | 437 |
| ripgrep-14.1.1 | 3.18 | 9.93 | 0.32 | 147 | 392 |
| image-0.25.6 | 9.93 | 31.69 | 0.31 | 297 | 684 |
| cranelift-codegen-0.119.0 | 9.61 | 31.41 | 0.31 | 371 | 920 |
| eza-0.21.2 | 2.74 | 7.15 | 0.38 | 171 | 480 |

## Their dependencies at `-O3`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.23 | 0.48 | 0.48 | 0.6 | 0.9 |
| serde_derive-1.0.219 | 5 | 0.58 | 1.69 | 0.34 | 2.9 | 6.7 |
| syn-2.0.101 | 4 | 0.78 | 1.39 | 0.56 | 2.0 | 4.8 |
| clap_derive-4.5.32 | 6 | 0.79 | 2.44 | 0.32 | 2.3 | 5.3 |
| html5ever-0.31.0 | 39 | 4.01 | 8.69 | 0.46 | 2.9 | 4.2 |
| hyper-1.6.0 | 31 | 5.12 | 11.85 | 0.43 | 3.2 | 6.2 |
| tokio-1.53.1 | 24 | 2.84 | 6.80 | 0.42 | 4.2 | 8.9 |
| stm32f4-0.15.1 | 23 | 1.75 | 4.08 | 0.43 | 2.4 | 5.0 |
| nalgebra-0.33.0 | 26 | 4.51 | 12.19 | 0.37 | 4.0 | 8.4 |
| diesel-2.2.10 | 16 | 2.90 | 7.40 | 0.39 | 4.5 | 9.9 |
| regex-automata-0.4.8 | 3 | 2.61 | 7.16 | 0.37 | 3.9 | 9.2 |
| ripgrep-14.1.1 | 37 | 17.23 | 38.51 | 0.45 | 9.2 | 21.7 |
| image-0.25.6 | 82 | 22.76 | 60.12 | 0.38 | 17.2 | 45.5 |
| cranelift-codegen-0.119.0 | 26 | 5.53 | 13.81 | 0.40 | 13.4 | 36.0 |
| eza-0.21.2 | 139 | 31.90 | 73.71 | 0.43 | 31.7 | 47.4 |


[CI run and complete artifacts](https://github.com/honkstar1/urustc/actions/runs/53260633985) · [Results](results.json)
