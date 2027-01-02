# simdjson benchmarks

Compiler: `2929052809dd249474aef091b7b8956edd5c3ac0` · CPU: Intel(R) Xeon(R) 6975P-C

Unmodified simdjson v5.1.1 (`40a686ab89dc5ee58ec10d0514dd5c99abbc472b`), C++17 `-O3 -g0 -DNDEBUG`. Each backend is compiled separately; the SSE profile enables `-mpopcnt` for all three compilers. Compile times cover `src/simdjson.cpp` to an object; runtime covers repeated DOM parsing of hot input with a reused parser. One GCC-built driver per backend isolates library code generation. All three libraries produce identical canonical JSON for both inputs.

Ratios are reference time / cppgm time: **higher is better**. Medians of paired ABBA/BAAB block ratios; A/A calibration before and after each comparison.

| Backend | Measurement | vs GCC CPU | vs Clang CPU | vs GCC wall | vs Clang wall |
|---|---|---:|---:|---:|---:|
| scalar | Compile | 7.276× | 3.333× | 6.763× | 3.184× |
| scalar | twitter.json | 1.082× | 0.973× | 1.082× | 0.973× |
| scalar | citm_catalog.json | 1.114× | 1.097× | 1.114× | 1.097× |
| sse | Compile | 6.929× | 3.364× | 6.623× | 3.212× |
| sse | twitter.json | 1.042× | 1.014× | 1.042× | 1.014× |
| sse | citm_catalog.json | 1.020× | 1.062× | 1.020× | 1.062× |

Calibration variation above 2%: none. No observations are dropped.

## Toolchains

- cppgm: urc 0.19.1 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results and per-block ratios](results.json) · [Provenance and header hashes](metadata.json) · [Compile observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/honkstar1/urustc/actions/runs/53260633985)
