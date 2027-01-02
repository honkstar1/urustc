# WASI backend performance

Measured `2929052809dd249474aef091b7b8956edd5c3ac0` on AMD EPYC 9V45 96-Core Processor. [CI run and raw observations](https://github.com/honkstar1/urustc/actions/runs/53260633985)

### Portable public benchmarks on wasm32-wasip1

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.01× |
| Stanford/Bubblesort | 0.88× |
| Stanford/FloatMM | 2.01× |
| Stanford/Puzzle | 0.79× |
| Stanford/Treesort | 1.07× |

The badge gives the geometric mean of the per-program CPU speedups.
