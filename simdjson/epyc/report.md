# simdjson benchmarks

Compiler: `9233eccba31be30efe61d23000717567184e03f4` · CPU: AMD EPYC 7763 64-Core Processor

Unmodified simdjson v5.1.1 (`40a686ab89dc5ee58ec10d0514dd5c99abbc472b`), C++17 `-O3 -g0 -DNDEBUG`. Each backend is compiled separately; the SSE profile enables `-mpopcnt` for all three compilers. Compile times cover `src/simdjson.cpp` to an object; runtime covers repeated DOM parsing of hot input with a reused parser. One GCC-built driver per backend isolates library code generation. All three libraries produce identical canonical JSON for both inputs.

Ratios are reference time / cppgm time: **higher is better**. Medians of paired ABBA/BAAB block ratios; A/A calibration before and after each comparison.

| Backend | Measurement | vs GCC CPU | vs Clang CPU | vs GCC wall | vs Clang wall |
|---|---|---:|---:|---:|---:|
| scalar | Compile | 7.627× | 4.194× | 7.349× | 4.037× |
| scalar | twitter.json | 1.136× | 1.035× | 1.136× | 1.035× |
| scalar | citm_catalog.json | 1.035× | 1.130× | 1.035× | 1.130× |
| sse | Compile | 7.743× | 4.128× | 7.635× | 4.056× |
| sse | twitter.json | 1.035× | 1.032× | 1.035× | 1.032× |
| sse | citm_catalog.json | 1.042× | 1.033× | 1.042× | 1.033× |

Calibration variation above 2%: scalar Compile gcc cpu A/A after: 1.023×; scalar Compile gcc wall A/A after: 1.023×; scalar Compile clang cpu A/A before: 0.980×; scalar Compile clang wall A/A before: 0.973×. No observations are dropped.

## Toolchains

- cppgm: urc 0.18.6 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results and per-block ratios](results.json) · [Provenance and header hashes](metadata.json) · [Compile observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52910826791)
