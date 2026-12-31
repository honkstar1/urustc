# Rust code generation against rustc

Measured compiler: urustc at `9233eccba`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Intel(R) Xeon(R) 6975P-C. Jobs: 1.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 1.20× |
| Generated code at `-O0` | 0.69× |
| Compiling at `-O3` | 1.33× |
| Generated code at `-O3` | 1.10× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `b694319b6` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.240× | 1.200× | -3.3% |
| Generated code at `-O0` | 0.693× | 0.687× | -0.8% |
| Compiling at `-O3` | 1.438× | 1.327× | -7.7% |
| Generated code at `-O3` | 0.941× | 1.101× | +17.0% |
| Standard library, CPU s | 30.0 | 31.7 | +5.7% |
| `-O3` run scan, M instr | 548.7 | 31.1 | -94.3% |

53 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

Each compiler builds the programs of [benchmarks/rust-codegen](https://github.com/urustc/urustc/tree/main/validation/suite/benchmarks/rust-codegen), which must print the same. Times are medians of alternating runs, and speeds are their geometric means. Compilation includes all seven builds and their links. Only the runtime mean omits `minimal` and `table`, which end within milliseconds. Cachegrind counted the instructions.

## Programs at `-O0`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.5 | 0.5 | 0.97 | 0.3 | 0.3 | 0.95 |
| control | 268.9 | 241.3 | 1.11 | 5,500.3 | 4,100.3 | 1.34 |
| scan | 453.3 | 97.8 | 4.64 | 3,090.7 | 2,099.5 | 1.47 |
| empty | 821.1 | 244.8 | 3.35 | 6,989.6 | 3,629.2 | 1.93 |
| rows | 143.8 | 48.0 | 2.99 | 1,389.3 | 859.6 | 1.62 |
| tree | 278.0 | 97.5 | 2.85 | 2,401.8 | 1,328.8 | 1.81 |
| lookup | 358.5 | 234.7 | 1.53 | 5,453.0 | 3,332.4 | 1.64 |
| active | 252.0 | 234.3 | 1.08 | 4,655.8 | 3,369.8 | 1.38 |
| snapshot | 67.7 | 50.4 | 1.34 | 2,428.9 | 2,324.5 | 1.04 |
| hash | 50.7 | 112.5 | 0.45 | 832.5 | 1,559.7 | 0.53 |
| undo | 29.4 | 16.6 | 1.77 | 1,121.6 | 256.2 | 4.38 |
| journal | 23.8 | 17.5 | 1.36 | 1,326.4 | 286.0 | 4.64 |
| journal-call | 23.9 | 17.4 | 1.37 | 1,327.2 | 286.8 | 4.63 |
| table | 0.6 | 0.6 | 1.05 | 0.6 | 0.5 | 1.33 |
| lowering-lookup | 79.7 | 118.1 | 0.67 | 820.6 | 969.2 | 0.85 |
| lowering-insert | 23.6 | 60.9 | 0.39 | 320.8 | 667.0 | 0.48 |
| lowering-contains | 40.8 | 33.9 | 1.20 | 301.2 | 474.8 | 0.63 |
| lowering-words | 29.5 | 11.9 | 2.48 | 268.4 | 169.2 | 1.59 |
| lowering-tree | 10.5 | 8.0 | 1.31 | 123.5 | 86.9 | 1.42 |
| lowering-vectors | 26.0 | 23.1 | 1.13 | 256.5 | 241.5 | 1.06 |
| lowering-library | 13.5 | 6.0 | 2.23 | 102.1 | 66.1 | 1.55 |

## Compilation at `-O0`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 22.9 | 22.4 | 1.02 | - | - | - |
| minimal | 41.5 | 46.8 | 0.89 | 162.7 | 321.9 | 0.51 |
| bench | 95.7 | 121.1 | 0.79 | 290.7 | 406.9 | 0.71 |
| journal | 58.2 | 67.2 | 0.87 | 196.1 | 338.8 | 0.58 |
| journal-call | 59.0 | 66.2 | 0.89 | 196.1 | 338.8 | 0.58 |
| table | 59.8 | 80.6 | 0.74 | 175.8 | 333.3 | 0.53 |
| lowering | 114.1 | 167.3 | 0.68 | 368.2 | 469.3 | 0.78 |

## Programs at `-O3`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.5 | 0.5 | 1.00 | 0.3 | 0.3 | 0.96 |
| control | 104.8 | 104.9 | 1.00 | 375.3 | 350.3 | 1.07 |
| scan | 1.8 | 13.9 | 0.13 | 31.1 | 196.3 | 0.16 |
| empty | 13.2 | 12.1 | 1.09 | 334.9 | 324.5 | 1.03 |
| rows | 20.5 | 21.7 | 0.94 | 444.0 | 444.0 | 1.00 |
| tree | 40.6 | 42.9 | 0.95 | 745.2 | 744.2 | 1.00 |
| lookup | 23.3 | 23.7 | 0.98 | 438.6 | 429.2 | 1.02 |
| active | 18.5 | 23.4 | 0.79 | 426.2 | 465.4 | 0.92 |
| snapshot | 44.9 | 44.7 | 1.00 | 2,246.2 | 2,244.5 | 1.00 |
| hash | 19.5 | 14.5 | 1.35 | 428.4 | 316.6 | 1.35 |
| undo | 12.9 | 11.2 | 1.16 | 158.0 | 160.6 | 0.98 |
| journal | 11.8 | 9.9 | 1.20 | 158.6 | 160.4 | 0.99 |
| journal-call | 11.8 | 10.3 | 1.14 | 159.2 | 161.2 | 0.99 |
| table | 0.5 | 0.5 | 0.96 | 0.3 | 0.3 | 0.95 |
| lowering-lookup | 31.6 | 30.1 | 1.05 | 133.7 | 120.1 | 1.11 |
| lowering-insert | 10.6 | 9.8 | 1.08 | 100.0 | 87.9 | 1.14 |
| lowering-contains | 4.5 | 5.6 | 0.81 | 96.5 | 102.0 | 0.95 |
| lowering-words | 2.4 | 2.6 | 0.95 | 36.6 | 46.8 | 0.78 |
| lowering-tree | 3.7 | 4.6 | 0.80 | 31.8 | 37.8 | 0.84 |
| lowering-vectors | 5.3 | 4.9 | 1.09 | 48.9 | 45.7 | 1.07 |
| lowering-library | 2.8 | 2.9 | 0.97 | 22.3 | 21.9 | 1.02 |

## Compilation at `-O3`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 23.0 | 20.7 | 1.12 | - | - | - |
| minimal | 41.9 | 46.8 | 0.90 | 162.0 | 321.5 | 0.50 |
| bench | 235.7 | 422.6 | 0.56 | 200.6 | 351.2 | 0.57 |
| journal | 83.0 | 107.7 | 0.77 | 172.2 | 328.2 | 0.52 |
| journal-call | 86.4 | 107.7 | 0.80 | 172.3 | 328.3 | 0.52 |
| table | 61.8 | 86.3 | 0.72 | 172.8 | 332.4 | 0.52 |
| lowering | 380.5 | 682.3 | 0.56 | 231.1 | 372.4 | 0.62 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52910826791) · [Results](results.json)
