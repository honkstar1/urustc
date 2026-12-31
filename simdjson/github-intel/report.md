# simdjson benchmarks

Compiler: `4a37bb15dc7ce8da8ae8d85e2afbed26c6f2bfdf` · CPU: Intel(R) Xeon(R) 6975P-C

Unmodified simdjson v5.1.1 (`40a686ab89dc5ee58ec10d0514dd5c99abbc472b`), C++17 `-O3 -g0 -DNDEBUG`. Each backend is compiled separately; the SSE profile enables `-mpopcnt` for all three compilers. Compile times cover `src/simdjson.cpp` to an object; runtime covers repeated DOM parsing of hot input with a reused parser. One GCC-built driver per backend isolates library code generation. All three libraries produce identical canonical JSON for both inputs.

Ratios are reference time / cppgm time: **higher is better**. Medians of paired ABBA/BAAB block ratios; A/A calibration before and after each comparison.

| Backend | Measurement | vs GCC CPU | vs Clang CPU | vs GCC wall | vs Clang wall |
|---|---|---:|---:|---:|---:|
| scalar | Compile | 7.062× | 3.273× | 6.874× | 3.184× |
| scalar | twitter.json | 1.085× | 0.970× | 1.085× | 0.970× |
| scalar | citm_catalog.json | 1.134× | 1.111× | 1.134× | 1.111× |
| sse | Compile | 6.937× | 3.300× | 6.715× | 3.272× |
| sse | twitter.json | 1.036× | 1.004× | 1.036× | 1.004× |
| sse | citm_catalog.json | 1.019× | 1.048× | 1.019× | 1.048× |

Calibration variation above 2%: none. No observations are dropped.

## Toolchains

- cppgm: urc 0.18.7 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results and per-block ratios](results.json) · [Provenance and header hashes](metadata.json) · [Compile observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52942221194)
