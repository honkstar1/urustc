# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 52.621s | 3.151× | 3.551× | 2.581s | 1.144× | 0.956× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 154.783s | 4.952× | 5.053× | 0.259s | 1.039× | 1.020× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 109.916s | 5.759× | 4.504× | 2.068s | 1.107× | 0.978× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 8.915s | 2.739× | 3.345× | 0.072s | 0.981× | 1.042× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 65.402s | 2.606× | 3.358× | 0.350s | 1.012× | 1.033× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 67.722s | 7.025× | 5.227× | 2.175s | 0.905× | 1.063× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 45.114s | 5.274× | 3.632× | 0.354s | 1.053× | 1.075× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 16.069s | 2.359× | 2.986× | 0.017s | 1.007× | 1.064× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 10.129s | 2.926× | 3.266× | 0.068s | 1.072× | 1.018× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 14.521s | 2.958× | 3.205× | 0.071s | 1.025× | 1.023× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 37.413s | 2.771× | 3.511× | 0.274s | 0.968× | 0.918× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 15.309s | 3.832× | 4.051× | 0.014s | 1.059× | 0.967× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 34.190s | 5.754× | 4.604× | 0.138s | 0.963× | 0.937× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 37.168s | 3.374× | 6.277× | 0.301s | 1.105× | 1.078× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 17.473s | 3.591× | 3.591× | 0.156s | 1.021× | 0.966× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 40.715s | 3.055× | 4.454× | 0.095s | 1.061× | 0.977× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 69.852s | 4.854× | 4.344× | 0.155s | 1.137× | 1.028× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.021× | 1.011×, 1.031× | 1.004× |
| clang | 1.004× | 0.999×, 1.008× | 1.005× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53202787784).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/honkstar1/urustc/actions/runs/53202787784)
