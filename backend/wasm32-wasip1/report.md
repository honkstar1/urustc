# WASI backend performance

Measured `9233eccba31be30efe61d23000717567184e03f4` on AMD EPYC 7763 64-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/52910826791)

### Portable public benchmarks on wasm32-wasip1

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 0.83× |
| Stanford/FloatMM | 2.27× |
| Stanford/Puzzle | 0.87× |
| Stanford/Treesort | 1.08× |

The badge gives the geometric mean of the per-program CPU speedups.
