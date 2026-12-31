# x86-64 backend performance

Measured `9233eccba31be30efe61d23000717567184e03f4` on AMD EPYC 9V74 80-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/52910826791)

### Portable public benchmarks on x86_64-linux-gnu

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.02× |
| Stanford/Bubblesort | 1.06× |
| Stanford/FloatMM | 1.05× |
| Stanford/Puzzle | 0.90× |
| Stanford/Treesort | 0.95× |

The badge gives the geometric mean of the per-program CPU speedups.
