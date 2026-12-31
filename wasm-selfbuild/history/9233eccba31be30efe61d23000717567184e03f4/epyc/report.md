# WASI compiler self-build

cppgm and Clang each build `cppgm` for WASI. Both WASI compilers then rebuild `cppgm` from the same 547 sources in one pinned engine. Speedup is Clang time / cppgm time; higher is better.

| Measurement | cppgm | Clang | Speedup |
|---|---:|---:|---:|
| Build the WASI compiler, CPU | 231.5 s | 1488.7 s | 6.43× |
| Build the WASI compiler, elapsed | 123.7 s | 754.2 s | 6.10× |
| Rebuild with the WASI compiler, CPU | 365.9 s | 385.3 s | 1.052× |
| Rebuild with the WASI compiler, elapsed | 191.4 s | 201.3 s | 1.051× |

The build is one observation. The rebuild is the median of 3 paired ABBA blocks.

CPU: AMD EPYC 9V74 80-Core Processor. [Raw CI observations](https://github.com/urustc/urustc/actions/runs/52910826791).
