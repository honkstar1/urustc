# x86-64 backend performance

Measured `2929052809dd249474aef091b7b8956edd5c3ac0` on AMD EPYC 7763 64-Core Processor. [CI run and raw observations](https://github.com/honkstar1/urustc/actions/runs/53260633985)

### Portable public benchmarks on x86_64-linux-gnu

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.04× |
| Stanford/Bubblesort | 1.12× |
| Stanford/FloatMM | 1.12× |
| Stanford/Puzzle | 1.11× |
| Stanford/Treesort | 1.00× |

The badge gives the geometric mean of the per-program CPU speedups.
