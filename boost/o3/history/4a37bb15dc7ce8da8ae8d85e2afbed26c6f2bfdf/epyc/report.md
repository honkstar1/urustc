# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 67.375s | 3.294× | 4.002× | 3.267s | 1.085× | 0.941× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 202.213s | 4.912× | 5.510× | 0.278s | 1.070× | 1.071× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 137.666s | 6.018× | 4.878× | 2.527s | 0.988× | 1.029× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 11.684s | 2.922× | 3.718× | 0.078s | 1.122× | 1.037× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 85.365s | 2.757× | 3.662× | 0.386s | 1.100× | 1.028× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 86.498s | 6.743× | 5.421× | 3.178s | 0.869× | 1.177× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 59.206s | 5.176× | 4.072× | 0.388s | 1.038× | 1.111× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 20.869s | 2.400× | 3.401× | 0.018s | 1.083× | 1.164× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 13.634s | 2.824× | 3.606× | 0.078s | 0.970× | 1.030× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 18.970s | 2.911× | 3.553× | 0.083s | 0.992× | 1.036× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 48.953s | 2.834× | 4.094× | 0.320s | 0.954× | 0.937× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 19.796s | 3.699× | 4.295× | 0.015s | 1.055× | 1.027× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 44.759s | 5.126× | 4.951× | 0.162s | 0.978× | 0.998× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 51.308s | 3.324× | 6.795× | 0.335s | 1.088× | 1.138× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 22.811s | 3.753× | 4.206× | 0.180s | 1.052× | 1.061× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 54.066s | 3.018× | 4.999× | 0.106s | 1.065× | 1.059× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 91.618s | 4.770× | 4.763× | 0.191s | 1.111× | 1.022× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.029× | 1.028×, 1.030× | 1.002× |
| clang | 1.015× | 1.016×, 1.013× | 1.002× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52942221194).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/52942221194)
