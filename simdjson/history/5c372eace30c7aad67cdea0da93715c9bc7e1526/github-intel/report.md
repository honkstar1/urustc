# simdjson benchmarks

Compiler: `5c372eace30c7aad67cdea0da93715c9bc7e1526` · CPU: Intel(R) Xeon(R) 6975P-C

Unmodified simdjson v5.1.1 (`40a686ab89dc5ee58ec10d0514dd5c99abbc472b`), C++17 `-O3 -g0 -DNDEBUG`. Each backend is compiled separately; the SSE profile enables `-mpopcnt` for all three compilers. Compile times cover `src/simdjson.cpp` to an object; runtime covers repeated DOM parsing of hot input with a reused parser. One GCC-built driver per backend isolates library code generation. All three libraries produce identical canonical JSON for both inputs.

Ratios are reference time / cppgm time: **higher is better**. Medians of paired ABBA/BAAB block ratios; A/A calibration before and after each comparison.

| Backend | Measurement | vs GCC CPU | vs Clang CPU | vs GCC wall | vs Clang wall |
|---|---|---:|---:|---:|---:|
| scalar | Compile | 7.210× | 3.331× | 6.792× | 3.184× |
| scalar | twitter.json | 1.086× | 0.973× | 1.086× | 0.973× |
| scalar | citm_catalog.json | 1.118× | 1.098× | 1.118× | 1.098× |
| sse | Compile | 6.928× | 3.351× | 6.560× | 3.150× |
| sse | twitter.json | 1.034× | 1.008× | 1.034× | 1.008× |
| sse | citm_catalog.json | 1.015× | 1.048× | 1.015× | 1.048× |

Calibration variation above 2%: none. No observations are dropped.

## Toolchains

- cppgm: urc 0.19.0 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results and per-block ratios](results.json) · [Provenance and header hashes](metadata.json) · [Compile observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/honkstar1/urustc/actions/runs/53202787784)
