# Rust code generation against rustc

Measured compiler: urustc at `292905280`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V45 96-Core Processor. Jobs: 1.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 1.18× |
| Generated code at `-O0` | 0.67× |
| Compiling at `-O3` | 1.31× |
| Generated code at `-O3` | 1.15× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `4a37bb15d` on AMD EPYC 9V45 96-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.213× | 1.179× | -2.8% |
| Generated code at `-O0` | 0.669× | 0.665× | -0.6% |
| Compiling at `-O3` | 1.307× | 1.315× | +0.6% |
| Generated code at `-O3` | 1.150× | 1.152× | +0.2% |
| Standard library, CPU s | 30.2 | 28.2 | -6.5% |
| `-O3` run hash, M instr | 428.4 | 400.4 | -6.5% |
| `-O3` run lowering-lookup, M instr | 133.7 | 127.5 | -4.6% |
| `-O3` run lowering-library, M instr | 22.3 | 21.8 | -2.0% |

51 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

Each compiler builds the programs of [benchmarks/rust-codegen](https://github.com/urustc/urustc/tree/main/validation/suite/benchmarks/rust-codegen), which must print the same. Times are medians of alternating runs, and speeds are their geometric means. Compilation includes all seven builds and their links. Only the runtime mean omits `minimal` and `table`, which end within milliseconds. Cachegrind counted the instructions.

## Programs at `-O0`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.6 | 0.6 | 1.01 | 0.3 | 0.3 | 0.96 |
| control | 395.6 | 322.7 | 1.23 | 5,500.3 | 4,100.3 | 1.34 |
| scan | 356.0 | 99.5 | 3.58 | 3,090.7 | 2,099.5 | 1.47 |
| empty | 689.9 | 225.9 | 3.05 | 6,989.6 | 3,629.2 | 1.93 |
| rows | 120.9 | 39.5 | 3.06 | 1,389.4 | 859.6 | 1.62 |
| tree | 237.4 | 78.9 | 3.01 | 2,401.1 | 1,328.8 | 1.81 |
| lookup | 381.4 | 225.6 | 1.69 | 5,453.0 | 3,332.4 | 1.64 |
| active | 311.5 | 210.4 | 1.48 | 4,655.8 | 3,369.8 | 1.38 |
| snapshot | 40.5 | 25.7 | 1.58 | 2,428.9 | 2,324.5 | 1.04 |
| hash | 40.5 | 95.7 | 0.42 | 832.5 | 1,559.7 | 0.53 |
| undo | 24.4 | 14.7 | 1.66 | 1,121.4 | 256.2 | 4.38 |
| journal | 20.8 | 15.2 | 1.36 | 1,326.2 | 286.0 | 4.64 |
| journal-call | 20.7 | 15.3 | 1.35 | 1,327.0 | 286.8 | 4.63 |
| table | 0.7 | 0.6 | 1.06 | 0.6 | 0.5 | 1.33 |
| lowering-lookup | 86.7 | 120.0 | 0.72 | 814.5 | 969.2 | 0.84 |
| lowering-insert | 24.6 | 65.2 | 0.38 | 318.4 | 667.0 | 0.48 |
| lowering-contains | 35.0 | 28.8 | 1.21 | 303.6 | 474.8 | 0.64 |
| lowering-words | 24.8 | 9.6 | 2.59 | 269.1 | 169.2 | 1.59 |
| lowering-tree | 11.3 | 7.2 | 1.57 | 123.4 | 86.9 | 1.42 |
| lowering-vectors | 26.7 | 21.6 | 1.24 | 256.7 | 241.5 | 1.06 |
| lowering-library | 11.5 | 5.2 | 2.21 | 102.3 | 66.1 | 1.55 |

## Compilation at `-O0`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 23.6 | 22.2 | 1.07 | - | - | - |
| minimal | 41.2 | 45.7 | 0.90 | 161.9 | 321.9 | 0.50 |
| bench | 83.5 | 104.3 | 0.80 | 289.9 | 406.9 | 0.71 |
| journal | 54.8 | 62.4 | 0.88 | 195.3 | 338.8 | 0.58 |
| journal-call | 53.7 | 62.3 | 0.86 | 195.4 | 338.8 | 0.58 |
| table | 56.6 | 74.1 | 0.76 | 175.1 | 333.3 | 0.53 |
| lowering | 101.5 | 142.6 | 0.71 | 367.1 | 469.3 | 0.78 |

## Programs at `-O3`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.6 | 0.6 | 0.99 | 0.3 | 0.3 | 0.96 |
| control | 91.0 | 91.0 | 1.00 | 375.3 | 350.3 | 1.07 |
| scan | 1.5 | 9.7 | 0.16 | 31.1 | 196.3 | 0.16 |
| empty | 11.6 | 11.1 | 1.04 | 334.9 | 324.5 | 1.03 |
| rows | 15.2 | 16.1 | 0.95 | 444.0 | 444.0 | 1.00 |
| tree | 29.9 | 32.4 | 0.92 | 745.1 | 744.2 | 1.00 |
| lookup | 17.8 | 21.2 | 0.84 | 438.6 | 429.2 | 1.02 |
| active | 16.5 | 20.5 | 0.80 | 426.2 | 465.4 | 0.92 |
| snapshot | 20.3 | 20.2 | 1.00 | 2,246.2 | 2,244.5 | 1.00 |
| hash | 14.5 | 12.8 | 1.13 | 400.4 | 316.6 | 1.26 |
| undo | 10.9 | 9.9 | 1.11 | 157.8 | 160.6 | 0.98 |
| journal | 10.8 | 9.7 | 1.11 | 158.4 | 160.4 | 0.99 |
| journal-call | 10.7 | 10.0 | 1.07 | 159.0 | 161.2 | 0.99 |
| table | 0.6 | 0.6 | 0.99 | 0.3 | 0.3 | 0.95 |
| lowering-lookup | 27.7 | 27.0 | 1.03 | 127.5 | 120.1 | 1.06 |
| lowering-insert | 10.9 | 10.4 | 1.05 | 98.2 | 87.9 | 1.12 |
| lowering-contains | 3.9 | 5.3 | 0.74 | 96.5 | 102.0 | 0.95 |
| lowering-words | 1.9 | 2.4 | 0.81 | 36.6 | 46.8 | 0.78 |
| lowering-tree | 3.2 | 4.4 | 0.72 | 31.7 | 37.8 | 0.84 |
| lowering-vectors | 4.8 | 4.6 | 1.05 | 48.9 | 45.7 | 1.07 |
| lowering-library | 2.4 | 2.6 | 0.96 | 21.8 | 21.9 | 1.00 |

## Compilation at `-O3`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 25.8 | 22.3 | 1.16 | - | - | - |
| minimal | 44.2 | 49.8 | 0.89 | 161.3 | 321.5 | 0.50 |
| bench | 205.0 | 362.6 | 0.57 | 199.5 | 351.2 | 0.57 |
| journal | 79.6 | 99.5 | 0.80 | 171.4 | 328.2 | 0.52 |
| journal-call | 77.3 | 99.6 | 0.78 | 171.5 | 328.3 | 0.52 |
| table | 60.9 | 82.5 | 0.74 | 172.1 | 332.4 | 0.52 |
| lowering | 319.4 | 576.0 | 0.55 | 229.4 | 372.4 | 0.62 |


[CI run and complete artifacts](https://github.com/honkstar1/urustc/actions/runs/53260633985) · [Results](results.json)
