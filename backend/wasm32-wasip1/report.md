# WASI backend performance

Measured `4a37bb15dc7ce8da8ae8d85e2afbed26c6f2bfdf` on INTEL(R) XEON(R) PLATINUM 8573C. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/52942221194)

### Portable public benchmarks on wasm32-wasip1

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 0.88× |
| Stanford/FloatMM | 1.70× |
| Stanford/Puzzle | 0.81× |
| Stanford/Treesort | 0.94× |

The badge gives the geometric mean of the per-program CPU speedups.
