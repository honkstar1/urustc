# x86-64 backend performance

Measured `4a37bb15dc7ce8da8ae8d85e2afbed26c6f2bfdf` on AMD EPYC 7763 64-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/52942221194)

### Portable public benchmarks on x86_64-linux-gnu

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 1.13× |
| Stanford/FloatMM | 1.11× |
| Stanford/Puzzle | 1.12× |
| Stanford/Treesort | 1.00× |

The badge gives the geometric mean of the per-program CPU speedups.
