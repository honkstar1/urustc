# WASI compiler self-build

cppgm and Clang each build `cppgm` for WASI. Both WASI compilers then rebuild `cppgm` from the same 547 sources in one pinned engine. Speedup is Clang time / cppgm time; higher is better.

| Measurement | cppgm | Clang | Speedup |
|---|---:|---:|---:|
| Build the WASI compiler, CPU | 178.8 s | 1135.4 s | 6.35× |
| Build the WASI compiler, elapsed | 96.9 s | 576.7 s | 5.95× |
| Rebuild with the WASI compiler, CPU | 279.4 s | 294.9 s | 1.055× |
| Rebuild with the WASI compiler, elapsed | 148.0 s | 155.9 s | 1.053× |

The build is one observation. The rebuild is the median of 3 paired ABBA blocks.

CPU: AMD EPYC 9V74 80-Core Processor. [Raw CI observations](https://github.com/honkstar1/urustc/actions/runs/53260633985).
