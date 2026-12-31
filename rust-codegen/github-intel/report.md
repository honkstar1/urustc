# Rust code generation against rustc

Measured compiler: urustc at `f24d6f61b`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: INTEL(R) XEON(R) PLATINUM 8573C. Jobs: 1.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 1.18× |
| Generated code at `-O0` | 0.69× |
| Compiling at `-O3` | 1.28× |
| Generated code at `-O3` | 1.10× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `4a37bb15d` on AMD EPYC 9V45 96-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different processor).

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| `-O3` run hash, M instr | 428.4 | 400.4 | -6.5% |

53 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

Each compiler builds the programs of [benchmarks/rust-codegen](https://github.com/urustc/urustc/tree/main/validation/suite/benchmarks/rust-codegen), which must print the same. Times are medians of alternating runs, and speeds are their geometric means. Compilation includes all seven builds and their links. Only the runtime mean omits `minimal` and `table`, which end within milliseconds. Cachegrind counted the instructions.

## Programs at `-O0`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.5 | 0.5 | 0.96 | 0.3 | 0.3 | 0.95 |
| control | 405.0 | 341.0 | 1.19 | 5,500.3 | 4,100.3 | 1.34 |
| scan | 480.7 | 141.9 | 3.39 | 3,090.7 | 2,099.5 | 1.47 |
| empty | 885.2 | 269.9 | 3.28 | 6,989.6 | 3,629.2 | 1.93 |
| rows | 157.3 | 54.8 | 2.87 | 1,389.3 | 859.6 | 1.62 |
| tree | 297.9 | 106.6 | 2.79 | 2,401.8 | 1,328.8 | 1.81 |
| lookup | 389.4 | 257.8 | 1.51 | 5,453.0 | 3,332.4 | 1.64 |
| active | 336.0 | 249.7 | 1.35 | 4,655.8 | 3,369.8 | 1.38 |
| snapshot | 73.9 | 55.1 | 1.34 | 2,428.9 | 2,324.5 | 1.04 |
| hash | 65.2 | 135.9 | 0.48 | 832.5 | 1,559.7 | 0.53 |
| undo | 31.7 | 18.0 | 1.76 | 1,121.6 | 256.2 | 4.38 |
| journal | 25.8 | 18.4 | 1.40 | 1,326.4 | 286.0 | 4.64 |
| journal-call | 26.0 | 18.7 | 1.39 | 1,327.2 | 286.8 | 4.63 |
| table | 0.6 | 0.6 | 1.04 | 0.6 | 0.5 | 1.33 |
| lowering-lookup | 88.3 | 131.3 | 0.67 | 820.6 | 969.2 | 0.85 |
| lowering-insert | 26.7 | 66.9 | 0.40 | 318.4 | 667.1 | 0.48 |
| lowering-contains | 44.0 | 36.5 | 1.20 | 301.2 | 474.8 | 0.63 |
| lowering-words | 32.1 | 13.5 | 2.39 | 268.4 | 169.2 | 1.59 |
| lowering-tree | 11.3 | 8.9 | 1.27 | 123.5 | 86.9 | 1.42 |
| lowering-vectors | 29.3 | 25.9 | 1.13 | 256.5 | 241.5 | 1.06 |
| lowering-library | 14.5 | 6.7 | 2.16 | 102.1 | 66.1 | 1.55 |

## Compilation at `-O0`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 24.1 | 23.3 | 1.03 | - | - | - |
| minimal | 46.9 | 49.6 | 0.94 | 162.6 | 321.9 | 0.51 |
| bench | 105.9 | 129.8 | 0.82 | 290.7 | 406.9 | 0.71 |
| journal | 60.8 | 69.0 | 0.88 | 196.1 | 338.8 | 0.58 |
| journal-call | 60.6 | 69.9 | 0.87 | 196.1 | 338.8 | 0.58 |
| table | 64.4 | 85.9 | 0.75 | 175.8 | 333.3 | 0.53 |
| lowering | 126.9 | 182.3 | 0.70 | 368.1 | 469.3 | 0.78 |

## Programs at `-O3`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.6 | 0.6 | 0.97 | 0.3 | 0.3 | 0.96 |
| control | 113.2 | 113.7 | 1.00 | 375.3 | 350.3 | 1.07 |
| scan | 2.0 | 14.9 | 0.14 | 31.1 | 196.3 | 0.16 |
| empty | 16.5 | 14.6 | 1.13 | 334.9 | 324.5 | 1.03 |
| rows | 23.4 | 24.4 | 0.96 | 444.0 | 444.0 | 1.00 |
| tree | 45.8 | 47.9 | 0.96 | 745.2 | 744.2 | 1.00 |
| lookup | 21.8 | 25.5 | 0.86 | 438.6 | 429.2 | 1.02 |
| active | 22.8 | 25.2 | 0.90 | 426.2 | 465.4 | 0.92 |
| snapshot | 49.0 | 48.7 | 1.01 | 2,246.2 | 2,244.5 | 1.00 |
| hash | 20.3 | 15.8 | 1.29 | 400.4 | 316.6 | 1.26 |
| undo | 13.9 | 12.2 | 1.14 | 158.0 | 160.6 | 0.98 |
| journal | 13.0 | 11.0 | 1.18 | 158.6 | 160.4 | 0.99 |
| journal-call | 12.8 | 11.2 | 1.14 | 159.2 | 161.2 | 0.99 |
| table | 0.6 | 0.6 | 0.94 | 0.3 | 0.3 | 0.95 |
| lowering-lookup | 35.1 | 33.1 | 1.06 | 133.7 | 120.1 | 1.11 |
| lowering-insert | 11.6 | 11.1 | 1.05 | 98.2 | 87.9 | 1.12 |
| lowering-contains | 5.0 | 6.2 | 0.81 | 96.5 | 102.0 | 0.95 |
| lowering-words | 2.8 | 2.9 | 1.00 | 36.6 | 46.8 | 0.78 |
| lowering-tree | 4.0 | 5.1 | 0.78 | 31.8 | 37.8 | 0.84 |
| lowering-vectors | 5.9 | 5.4 | 1.10 | 48.9 | 45.7 | 1.07 |
| lowering-library | 3.2 | 3.2 | 1.00 | 22.3 | 21.9 | 1.02 |

## Compilation at `-O3`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 25.8 | 23.3 | 1.11 | - | - | - |
| minimal | 48.2 | 51.5 | 0.94 | 162.0 | 321.5 | 0.50 |
| bench | 273.8 | 469.8 | 0.58 | 200.4 | 351.2 | 0.57 |
| journal | 98.1 | 115.3 | 0.85 | 172.2 | 328.2 | 0.52 |
| journal-call | 93.7 | 116.3 | 0.81 | 172.3 | 328.3 | 0.52 |
| table | 69.7 | 94.2 | 0.74 | 172.8 | 332.4 | 0.52 |
| lowering | 441.4 | 756.8 | 0.58 | 231.0 | 372.4 | 0.62 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52977589836) · [Results](results.json)
