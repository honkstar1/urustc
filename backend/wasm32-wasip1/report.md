# WASI backend performance

Measured `f24d6f61b54be51c22a403e8332cc04c1bddbc4c` on Intel(R) Xeon(R) 6975P-C. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/52977589836)

### Portable public benchmarks on wasm32-wasip1

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 0.88× |
| Stanford/FloatMM | 1.81× |
| Stanford/Puzzle | 0.86× |
| Stanford/Treesort | 0.97× |

The badge gives the geometric mean of the per-program CPU speedups.
