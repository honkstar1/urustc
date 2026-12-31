# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 40.878s | 3.460× | 3.599× | 2.293s | 1.105× | 0.932× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 124.780s | 5.558× | 5.049× | 0.179s | 1.097× | 0.974× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 101.579s | 5.803× | 4.206× | 1.950s | 1.031× | 1.034× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 7.040s | 3.050× | 3.202× | 0.051s | 1.072× | 0.957× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 50.688s | 2.871× | 3.277× | 0.247s | 1.077× | 0.956× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 59.858s | 6.849× | 4.784× | 1.927s | 0.899× | 1.147× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 36.365s | 5.589× | 3.598× | 0.254s | 0.997× | 1.075× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 12.141s | 2.527× | 3.029× | 0.012s | 0.991× | 1.098× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 8.109s | 2.953× | 3.118× | 0.050s | 0.966× | 1.000× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 11.346s | 3.135× | 3.230× | 0.045s | 1.031× | 1.002× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 28.681s | 3.008× | 3.500× | 0.196s | 0.975× | 0.984× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 12.782s | 3.917× | 3.986× | 0.010s | 1.012× | 0.947× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 29.750s | 5.266× | 4.415× | 0.088s | 0.930× | 0.900× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 29.492s | 3.287× | 5.636× | 0.231s | 0.974× | 0.920× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 14.074s | 3.750× | 3.437× | 0.132s | 0.985× | 0.948× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 32.793s | 3.108× | 4.259× | 0.070s | 0.954× | 0.862× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 59.515s | 5.052× | 4.294× | 0.112s | 1.046× | 0.964× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.027× | 1.025×, 1.028× | 1.005× |
| clang | 1.037× | 1.037×, 1.037× | 0.999× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52910826791).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/52910826791)
