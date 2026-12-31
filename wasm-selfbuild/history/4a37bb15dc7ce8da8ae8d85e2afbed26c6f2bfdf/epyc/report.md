# WASI compiler self-build

cppgm and Clang each build `cppgm` for WASI. Both WASI compilers then rebuild `cppgm` from the same 547 sources in one pinned engine. Speedup is Clang time / cppgm time; higher is better.

| Measurement | cppgm | Clang | Speedup |
|---|---:|---:|---:|
| Build the WASI compiler, CPU | 178.6 s | 1135.1 s | 6.36× |
| Build the WASI compiler, elapsed | 96.5 s | 576.6 s | 5.97× |
| Rebuild with the WASI compiler, CPU | 280.8 s | 295.1 s | 1.051× |
| Rebuild with the WASI compiler, elapsed | 148.7 s | 155.8 s | 1.048× |

The build is one observation. The rebuild is the median of 3 paired ABBA blocks.

CPU: AMD EPYC 9V74 80-Core Processor. [Raw CI observations](https://github.com/urustc/urustc/actions/runs/52942221194).
