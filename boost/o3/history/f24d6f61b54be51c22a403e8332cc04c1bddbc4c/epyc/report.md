# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 41.479s | 3.210× | 3.500× | 2.089s | 1.064× | 0.963× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 121.246s | 5.426× | 4.822× | 0.232s | 1.114× | 1.060× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 84.289s | 6.396× | 4.627× | 1.552s | 1.004× | 1.003× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 6.658s | 2.999× | 3.135× | 0.062s | 1.090× | 1.069× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 48.897s | 2.841× | 3.154× | 0.310s | 1.101× | 1.025× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 51.793s | 7.617× | 5.060× | 1.625s | 0.884× | 1.043× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 34.132s | 5.631× | 3.448× | 0.315s | 1.094× | 1.086× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 12.153s | 2.547× | 2.583× | 0.015s | 1.098× | 1.080× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 7.872s | 3.016× | 2.757× | 0.062s | 1.073× | 0.937× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 11.564s | 3.034× | 2.697× | 0.065s | 1.060× | 0.910× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 29.647s | 2.902× | 2.943× | 0.238s | 1.045× | 0.909× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 11.780s | 4.276× | 3.847× | 0.013s | 1.071× | 0.902× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 26.581s | 6.507× | 4.188× | 0.116s | 1.080× | 0.962× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 27.404s | 3.703× | 5.005× | 0.276s | 1.136× | 0.964× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 13.781s | 3.798× | 2.950× | 0.529s | 1.030× | 0.984× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 32.121s | 3.167× | 3.666× | 0.090s | 1.052× | 0.847× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 55.896s | 5.278× | 3.919× | 0.134s | 1.182× | 0.973× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.032× | 1.044×, 1.019× | 1.002× |
| clang | 0.997× | 0.995×, 0.998× | 1.010× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52977589836).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/52977589836)
