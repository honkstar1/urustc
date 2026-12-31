# Rust code generation against rustc

Measured compiler: urustc at `4a37bb15d`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V45 96-Core Processor. Jobs: 1.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 1.21× |
| Generated code at `-O0` | 0.67× |
| Compiling at `-O3` | 1.31× |
| Generated code at `-O3` | 1.15× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `766be12ee` on AMD EPYC 9V45 96-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.252× | 1.213× | -3.1% |
| Generated code at `-O0` | 0.673× | 0.669× | -0.6% |
| Compiling at `-O3` | 1.400× | 1.307× | -6.7% |
| Generated code at `-O3` | 0.998× | 1.150× | +15.2% |
| Standard library, CPU s | 30.5 | 30.2 | -1.1% |
| `-O3` run scan, M instr | 548.7 | 31.1 | -94.3% |

53 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

Each compiler builds the programs of [benchmarks/rust-codegen](https://github.com/urustc/urustc/tree/main/validation/suite/benchmarks/rust-codegen), which must print the same. Times are medians of alternating runs, and speeds are their geometric means. Compilation includes all seven builds and their links. Only the runtime mean omits `minimal` and `table`, which end within milliseconds. Cachegrind counted the instructions.

## Programs at `-O0`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.6 | 0.6 | 0.98 | 0.3 | 0.3 | 0.95 |
| control | 389.8 | 340.4 | 1.15 | 5,500.3 | 4,100.3 | 1.34 |
| scan | 370.7 | 104.3 | 3.56 | 3,090.7 | 2,099.5 | 1.47 |
| empty | 716.9 | 236.2 | 3.04 | 6,989.6 | 3,629.2 | 1.93 |
| rows | 121.5 | 40.4 | 3.00 | 1,389.3 | 859.6 | 1.62 |
| tree | 239.5 | 79.4 | 3.02 | 2,401.8 | 1,328.8 | 1.81 |
| lookup | 382.2 | 222.7 | 1.72 | 5,453.0 | 3,332.4 | 1.64 |
| active | 300.5 | 210.0 | 1.43 | 4,655.8 | 3,369.8 | 1.38 |
| snapshot | 40.5 | 25.4 | 1.59 | 2,428.9 | 2,324.5 | 1.04 |
| hash | 42.8 | 99.1 | 0.43 | 832.5 | 1,559.7 | 0.53 |
| undo | 25.0 | 15.2 | 1.65 | 1,121.6 | 256.2 | 4.38 |
| journal | 20.6 | 15.2 | 1.35 | 1,326.4 | 286.0 | 4.64 |
| journal-call | 21.7 | 16.0 | 1.35 | 1,327.2 | 286.8 | 4.63 |
| table | 0.7 | 0.7 | 1.05 | 0.6 | 0.5 | 1.33 |
| lowering-lookup | 88.7 | 120.3 | 0.74 | 820.6 | 969.2 | 0.85 |
| lowering-insert | 24.3 | 63.8 | 0.38 | 320.7 | 667.1 | 0.48 |
| lowering-contains | 34.8 | 28.7 | 1.21 | 301.2 | 474.8 | 0.63 |
| lowering-words | 25.4 | 10.0 | 2.54 | 268.4 | 169.2 | 1.59 |
| lowering-tree | 11.6 | 7.6 | 1.53 | 123.5 | 86.9 | 1.42 |
| lowering-vectors | 27.4 | 21.8 | 1.26 | 256.5 | 241.5 | 1.06 |
| lowering-library | 11.4 | 5.2 | 2.19 | 102.1 | 66.1 | 1.55 |

## Compilation at `-O0`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 24.9 | 24.5 | 1.01 | - | - | - |
| minimal | 44.6 | 51.2 | 0.87 | 162.6 | 321.9 | 0.51 |
| bench | 94.2 | 121.4 | 0.78 | 290.7 | 406.9 | 0.71 |
| journal | 60.4 | 70.5 | 0.86 | 196.1 | 338.8 | 0.58 |
| journal-call | 60.9 | 69.7 | 0.87 | 196.1 | 338.8 | 0.58 |
| table | 63.7 | 85.7 | 0.74 | 175.8 | 333.3 | 0.53 |
| lowering | 112.8 | 165.6 | 0.68 | 368.1 | 469.3 | 0.78 |

## Programs at `-O3`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.6 | 0.6 | 1.00 | 0.3 | 0.3 | 0.96 |
| control | 90.8 | 90.8 | 1.00 | 375.3 | 350.3 | 1.07 |
| scan | 1.5 | 9.7 | 0.16 | 31.1 | 196.3 | 0.16 |
| empty | 11.9 | 11.0 | 1.08 | 334.9 | 324.5 | 1.03 |
| rows | 15.2 | 16.3 | 0.94 | 444.0 | 444.0 | 1.00 |
| tree | 30.8 | 33.0 | 0.93 | 745.2 | 744.2 | 1.00 |
| lookup | 18.0 | 21.5 | 0.84 | 438.6 | 429.2 | 1.02 |
| active | 15.8 | 20.5 | 0.77 | 426.2 | 465.4 | 0.92 |
| snapshot | 20.7 | 20.5 | 1.01 | 2,246.2 | 2,244.5 | 1.00 |
| hash | 15.5 | 12.8 | 1.21 | 428.4 | 316.6 | 1.35 |
| undo | 10.8 | 10.0 | 1.08 | 158.0 | 160.6 | 0.98 |
| journal | 11.2 | 9.8 | 1.14 | 158.6 | 160.4 | 0.99 |
| journal-call | 11.4 | 10.6 | 1.08 | 159.2 | 161.2 | 0.99 |
| table | 0.6 | 0.6 | 0.98 | 0.3 | 0.3 | 0.95 |
| lowering-lookup | 28.3 | 27.9 | 1.01 | 133.7 | 120.1 | 1.11 |
| lowering-insert | 11.1 | 10.3 | 1.07 | 99.9 | 87.9 | 1.14 |
| lowering-contains | 3.9 | 5.4 | 0.73 | 96.5 | 102.0 | 0.95 |
| lowering-words | 1.9 | 2.4 | 0.80 | 36.6 | 46.8 | 0.78 |
| lowering-tree | 3.2 | 4.5 | 0.71 | 31.8 | 37.8 | 0.84 |
| lowering-vectors | 4.9 | 4.7 | 1.05 | 48.9 | 45.7 | 1.07 |
| lowering-library | 2.5 | 2.5 | 0.97 | 22.3 | 21.9 | 1.02 |

## Compilation at `-O3`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 26.0 | 23.1 | 1.12 | - | - | - |
| minimal | 46.2 | 50.7 | 0.91 | 162.0 | 321.5 | 0.50 |
| bench | 210.3 | 372.3 | 0.56 | 200.5 | 351.2 | 0.57 |
| journal | 81.8 | 103.5 | 0.79 | 172.2 | 328.2 | 0.52 |
| journal-call | 80.6 | 102.3 | 0.79 | 172.3 | 328.3 | 0.52 |
| table | 66.3 | 87.7 | 0.76 | 172.8 | 332.4 | 0.52 |
| lowering | 345.8 | 610.8 | 0.57 | 231.0 | 372.4 | 0.62 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52942221194) · [Results](results.json)
