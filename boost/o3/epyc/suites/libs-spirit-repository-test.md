# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.154652 | 3.499656 | 3.602842 | 0.001784 | 0.001816 | 0.001488 |
| qi_repo_confix.test | RUN | 1.185880 | 4.587020 | 4.006699 | 0.001564 | 0.001918 | 0.001876 |
| qi_repo_distinct.test | RUN | 0.869225 | 2.462724 | 2.443742 | 0.002210 | 0.001773 | 0.001555 |
| qi_repo_subrule.test | RUN | 2.730591 | 13.010239 | 11.661543 | 0.001806 | 0.002063 | 0.001644 |
| qi_repo_keywords.test | RUN | 2.592294 | 12.375709 | 10.355245 | 0.001525 | 0.001462 | 0.001247 |
| qi_repo_seek.test | RUN | 0.962162 | 3.873441 | 3.272915 | 0.001438 | 0.001894 | 0.001449 |
| karma_repo_confix.test | RUN | 0.848612 | 3.821975 | 3.265889 | 0.001709 | 0.001881 | 0.001572 |
| karma_repo_subrule.test | RUN | 1.436243 | 6.741207 | 6.706433 | 0.001354 | 0.001529 | 0.001241 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.034×† | 1.069×, 1.000× | 1.028× |
| clang | 1.015×† | 1.023×, 1.007× | 1.074× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52977589836).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.000881s | 0.000967s | 0.000928s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.000934s | 0.000959s | 0.000935s | byte equality observed |
| qi_repo_advance.test | 10 | 0.000902s | 0.000920s | 0.000881s | byte equality observed |
| qi_repo_confix.test | 10 | 0.000978s | 0.001042s | 0.000994s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.000873s | 0.000907s | 0.000868s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.001001s | 0.001022s | 0.001019s | byte equality observed |
| qi_repo_seek.test | 10 | 0.000874s | 0.000916s | 0.000890s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.000940s | 0.000978s | 0.000980s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52977589836).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
