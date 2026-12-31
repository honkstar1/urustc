# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.223513 | 3.579885 | 4.289495 | 0.001467 | 0.001398 | 0.001165 |
| qi_repo_confix.test | RUN | 1.292280 | 4.726686 | 4.624554 | 0.001181 | 0.001377 | 0.001218 |
| qi_repo_distinct.test | RUN | 0.923749 | 2.505167 | 2.913565 | 0.001261 | 0.001272 | 0.001252 |
| qi_repo_subrule.test | RUN | 2.943213 | 12.863707 | 13.200216 | 0.001303 | 0.001419 | 0.001293 |
| qi_repo_keywords.test | RUN | 2.832764 | 10.893522 | 12.681001 | 0.001063 | 0.001035 | 0.000956 |
| qi_repo_seek.test | RUN | 1.025779 | 3.921581 | 3.410603 | 0.001279 | 0.001247 | 0.001296 |
| karma_repo_confix.test | RUN | 0.946151 | 3.867691 | 3.433211 | 0.001348 | 0.001393 | 0.001246 |
| karma_repo_subrule.test | RUN | 1.594650 | 7.711094 | 6.398212 | 0.001014 | 0.000898 | 0.000969 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.998× | 0.996×, 1.000× | 1.008× |
| clang | 0.994× | 0.987×, 1.002× | 1.008× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52910826791).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.000825s | 0.000853s | 0.000800s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.000829s | 0.000841s | 0.000830s | byte equality observed |
| qi_repo_advance.test | 10 | 0.000805s | 0.000791s | 0.000789s | byte equality observed |
| qi_repo_confix.test | 10 | 0.000835s | 0.000840s | 0.000816s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.000797s | 0.000776s | 0.000829s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.000893s | 0.000892s | 0.000879s | byte equality observed |
| qi_repo_seek.test | 10 | 0.000797s | 0.000823s | 0.000783s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.000857s | 0.000855s | 0.000862s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52910826791).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
