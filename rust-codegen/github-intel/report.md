# Rust code generation against rustc

Measured compiler: urustc at `5c372eace`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Intel(R) Xeon(R) 6975P-C. Jobs: 1.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 1.22× |
| Generated code at `-O0` | 0.68× |
| Compiling at `-O3` | 1.35× |
| Generated code at `-O3` | 1.10× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `9233eccba` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.200× | 1.216× | +1.3% |
| Generated code at `-O0` | 0.687× | 0.684× | -0.4% |
| Compiling at `-O3` | 1.327× | 1.353× | +1.9% |
| Generated code at `-O3` | 1.101× | 1.096× | -0.5% |
| Standard library, CPU s | 31.7 | 30.8 | -2.8% |
| `-O3` run hash, M instr | 428.4 | 400.4 | -6.5% |
| `-O3` run lowering-lookup, M instr | 133.7 | 127.5 | -4.6% |
| `-O3` run lowering-library, M instr | 22.3 | 21.8 | -2.0% |

51 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

Each compiler builds the programs of [benchmarks/rust-codegen](https://github.com/urustc/urustc/tree/main/validation/suite/benchmarks/rust-codegen), which must print the same. Times are medians of alternating runs, and speeds are their geometric means. Compilation includes all seven builds and their links. Only the runtime mean omits `minimal` and `table`, which end within milliseconds. Cachegrind counted the instructions.

## Programs at `-O0`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.5 | 0.5 | 0.98 | 0.3 | 0.3 | 0.96 |
| control | 260.9 | 243.4 | 1.07 | 5,500.3 | 4,100.3 | 1.34 |
| scan | 447.0 | 96.5 | 4.63 | 3,090.7 | 2,099.5 | 1.47 |
| empty | 818.5 | 245.2 | 3.34 | 6,989.6 | 3,629.2 | 1.93 |
| rows | 143.7 | 48.4 | 2.97 | 1,389.4 | 859.6 | 1.62 |
| tree | 274.6 | 97.3 | 2.82 | 2,401.1 | 1,328.8 | 1.81 |
| lookup | 366.0 | 233.9 | 1.56 | 5,453.0 | 3,332.4 | 1.64 |
| active | 278.8 | 233.7 | 1.19 | 4,655.8 | 3,369.8 | 1.38 |
| snapshot | 67.8 | 50.6 | 1.34 | 2,428.9 | 2,324.5 | 1.04 |
| hash | 48.3 | 113.1 | 0.43 | 832.5 | 1,559.7 | 0.53 |
| undo | 29.2 | 16.8 | 1.74 | 1,121.4 | 256.2 | 4.38 |
| journal | 24.4 | 17.3 | 1.41 | 1,326.2 | 286.0 | 4.64 |
| journal-call | 24.3 | 17.4 | 1.40 | 1,327.0 | 286.8 | 4.63 |
| table | 0.6 | 0.5 | 1.14 | 0.6 | 0.5 | 1.33 |
| lowering-lookup | 79.6 | 118.0 | 0.67 | 814.5 | 969.2 | 0.84 |
| lowering-insert | 23.9 | 61.0 | 0.39 | 318.3 | 666.8 | 0.48 |
| lowering-contains | 40.6 | 33.3 | 1.22 | 303.6 | 474.8 | 0.64 |
| lowering-words | 29.4 | 11.8 | 2.49 | 269.1 | 169.2 | 1.59 |
| lowering-tree | 10.4 | 8.0 | 1.31 | 123.4 | 86.9 | 1.42 |
| lowering-vectors | 26.3 | 23.0 | 1.14 | 256.7 | 241.5 | 1.06 |
| lowering-library | 13.4 | 6.1 | 2.20 | 102.3 | 66.1 | 1.55 |

## Compilation at `-O0`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 20.6 | 20.9 | 0.99 | - | - | - |
| minimal | 38.3 | 43.9 | 0.87 | 161.9 | 321.9 | 0.50 |
| bench | 90.8 | 117.6 | 0.77 | 289.9 | 406.9 | 0.71 |
| journal | 57.5 | 64.7 | 0.89 | 195.3 | 338.8 | 0.58 |
| journal-call | 55.6 | 65.2 | 0.85 | 195.4 | 338.8 | 0.58 |
| table | 57.8 | 77.7 | 0.74 | 175.1 | 333.3 | 0.53 |
| lowering | 111.3 | 163.8 | 0.68 | 367.1 | 469.3 | 0.78 |

## Programs at `-O3`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.5 | 0.5 | 0.99 | 0.3 | 0.3 | 0.96 |
| control | 104.9 | 104.8 | 1.00 | 375.3 | 350.3 | 1.07 |
| scan | 1.8 | 13.8 | 0.13 | 31.1 | 196.3 | 0.16 |
| empty | 13.2 | 12.1 | 1.09 | 334.9 | 324.5 | 1.03 |
| rows | 20.5 | 21.7 | 0.94 | 444.0 | 444.0 | 1.00 |
| tree | 41.0 | 43.0 | 0.95 | 745.1 | 744.2 | 1.00 |
| lookup | 28.0 | 23.9 | 1.17 | 438.6 | 429.2 | 1.02 |
| active | 19.1 | 23.5 | 0.81 | 426.2 | 465.4 | 0.92 |
| snapshot | 45.3 | 45.3 | 1.00 | 2,246.2 | 2,244.5 | 1.00 |
| hash | 18.6 | 14.7 | 1.26 | 400.4 | 316.6 | 1.26 |
| undo | 12.8 | 11.3 | 1.14 | 157.8 | 160.6 | 0.98 |
| journal | 12.0 | 10.1 | 1.19 | 158.4 | 160.4 | 0.99 |
| journal-call | 11.9 | 10.4 | 1.14 | 159.0 | 161.2 | 0.99 |
| table | 0.5 | 0.6 | 0.96 | 0.3 | 0.3 | 0.95 |
| lowering-lookup | 30.9 | 30.3 | 1.02 | 127.5 | 120.1 | 1.06 |
| lowering-insert | 10.3 | 9.9 | 1.05 | 98.2 | 87.9 | 1.12 |
| lowering-contains | 4.5 | 5.6 | 0.81 | 96.5 | 102.0 | 0.95 |
| lowering-words | 2.4 | 2.5 | 0.97 | 36.6 | 46.8 | 0.78 |
| lowering-tree | 3.8 | 4.7 | 0.83 | 31.7 | 37.8 | 0.84 |
| lowering-vectors | 5.4 | 4.9 | 1.11 | 48.9 | 45.7 | 1.07 |
| lowering-library | 2.7 | 2.9 | 0.95 | 21.8 | 21.9 | 1.00 |

## Compilation at `-O3`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 22.7 | 21.5 | 1.05 | - | - | - |
| minimal | 42.2 | 47.9 | 0.88 | 161.3 | 321.5 | 0.50 |
| bench | 234.4 | 422.6 | 0.55 | 199.5 | 351.2 | 0.57 |
| journal | 83.0 | 106.9 | 0.78 | 171.4 | 328.2 | 0.52 |
| journal-call | 82.9 | 107.3 | 0.77 | 171.5 | 328.3 | 0.52 |
| table | 61.5 | 87.4 | 0.70 | 172.1 | 332.4 | 0.52 |
| lowering | 381.7 | 688.5 | 0.55 | 229.4 | 372.4 | 0.62 |


[CI run and complete artifacts](https://github.com/honkstar1/urustc/actions/runs/53202787784) · [Results](results.json)
