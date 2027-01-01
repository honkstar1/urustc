# WASI compiler self-build

cppgm and Clang each build `cppgm` for WASI. Both WASI compilers then rebuild `cppgm` from the same 547 sources in one pinned engine. Speedup is Clang time / cppgm time; higher is better.

| Measurement | cppgm | Clang | Speedup |
|---|---:|---:|---:|
| Build the WASI compiler, CPU | 256.1 s | 1719.8 s | 6.71× |
| Build the WASI compiler, elapsed | 135.9 s | 869.9 s | 6.40× |
| Rebuild with the WASI compiler, CPU | 428.3 s | 449.3 s | 1.051× |
| Rebuild with the WASI compiler, elapsed | 222.5 s | 233.4 s | 1.049× |

The build is one observation. The rebuild is the median of 3 paired ABBA blocks.

CPU: AMD EPYC 7763 64-Core Processor. [Raw CI observations](https://github.com/honkstar1/urustc/actions/runs/53202787784).
