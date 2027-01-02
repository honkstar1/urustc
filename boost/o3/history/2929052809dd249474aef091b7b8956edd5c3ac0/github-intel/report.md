# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 40.889s | 3.505× | 3.728× | 2.311s | 1.092× | 0.933× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 122.932s | 5.696× | 5.182× | 0.174s | 1.115× | 1.044× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 101.459s | 5.897× | 4.232× | 2.008s | 1.001× | 0.999× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 7.079s | 3.059× | 3.267× | 0.052s | 1.054× | 0.978× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 51.370s | 2.854× | 3.306× | 0.255s | 1.033× | 0.960× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 59.111s | 7.031× | 4.970× | 1.936s | 0.933× | 1.074× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 36.493s | 5.739× | 3.662× | 0.255s | 1.059× | 1.127× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 12.368s | 2.527× | 3.008× | 0.012s | 0.970× | 1.056× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 8.070s | 3.042× | 3.178× | 0.051s | 0.988× | 0.986× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 11.492s | 3.189× | 3.228× | 0.046s | 1.083× | 0.988× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 28.905s | 3.080× | 3.536× | 0.198s | 1.040× | 1.004× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 12.739s | 4.015× | 4.152× | 0.010s | 0.981× | 0.953× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 28.155s | 5.888× | 4.790× | 0.085s | 1.024× | 0.949× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 29.474s | 3.438× | 5.784× | 0.225s | 1.090× | 1.039× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 14.059s | 3.893× | 3.538× | 0.131s | 1.060× | 1.024× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 32.580s | 3.236× | 4.459× | 0.068s | 1.061× | 1.049× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 59.105s | 5.288× | 4.442× | 0.110s | 1.147× | 1.021× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.021× | 1.023×, 1.020× | 1.007× |
| clang | 1.030× | 1.026×, 1.035× | 0.999× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53260633985).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/honkstar1/urustc/actions/runs/53260633985)
