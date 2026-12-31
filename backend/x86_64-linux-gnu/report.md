# x86-64 backend performance

Measured `f24d6f61b54be51c22a403e8332cc04c1bddbc4c` on AMD EPYC 7763 64-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/52977589836)

### Portable public benchmarks on x86_64-linux-gnu

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.02× |
| Stanford/Bubblesort | 1.06× |
| Stanford/FloatMM | 1.10× |
| Stanford/Puzzle | 1.13× |
| Stanford/Treesort | 1.00× |

The badge gives the geometric mean of the per-program CPU speedups.
