# WASI backend performance

Measured `5c372eace30c7aad67cdea0da93715c9bc7e1526` on AMD EPYC 9V74 80-Core Processor. [CI run and raw observations](https://github.com/honkstar1/urustc/actions/runs/53202787784)

### Portable public benchmarks on wasm32-wasip1

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 0.79× |
| Stanford/FloatMM | 2.22× |
| Stanford/Puzzle | 0.84× |
| Stanford/Treesort | 1.12× |

The badge gives the geometric mean of the per-program CPU speedups.
