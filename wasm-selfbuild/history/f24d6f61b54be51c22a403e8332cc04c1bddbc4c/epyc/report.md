# WASI compiler self-build

cppgm and Clang each build `cppgm` for WASI. Both WASI compilers then rebuild `cppgm` from the same 547 sources in one pinned engine. Speedup is Clang time / cppgm time; higher is better.

| Measurement | cppgm | Clang | Speedup |
|---|---:|---:|---:|
| Build the WASI compiler, CPU | 244.1 s | 1689.5 s | 6.92× |
| Build the WASI compiler, elapsed | 129.8 s | 854.9 s | 6.59× |
| Rebuild with the WASI compiler, CPU | 416.2 s | 438.5 s | 1.053× |
| Rebuild with the WASI compiler, elapsed | 216.8 s | 227.7 s | 1.049× |

The build is one observation. The rebuild is the median of 3 paired ABBA blocks.

CPU: AMD EPYC 7763 64-Core Processor. [Raw CI observations](https://github.com/urustc/urustc/actions/runs/52977589836).
