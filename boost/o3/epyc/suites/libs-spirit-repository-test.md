# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.962878 | 5.492650 | 7.635346 | 0.002001 | 0.001855 | 0.002340 |
| qi_repo_confix.test | RUN | 2.017884 | 7.074970 | 8.104016 | 0.002070 | 0.002294 | 0.002144 |
| qi_repo_distinct.test | RUN | 1.451238 | 3.852693 | 5.279954 | 0.002248 | 0.002100 | 0.002072 |
| qi_repo_subrule.test | RUN | 4.461304 | 18.159269 | 19.806960 | 0.001689 | 0.002326 | 0.002052 |
| qi_repo_keywords.test | RUN | 4.273692 | 15.852955 | 19.816662 | 0.001608 | 0.001641 | 0.001582 |
| qi_repo_seek.test | RUN | 1.705668 | 6.038981 | 6.250663 | 0.002258 | 0.002237 | 0.002138 |
| karma_repo_confix.test | RUN | 1.549037 | 5.972942 | 6.087513 | 0.002064 | 0.002216 | 0.001918 |
| karma_repo_subrule.test | RUN | 2.374453 | 10.771731 | 12.039039 | 0.001529 | 0.001655 | 0.001633 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.040× | 1.064×, 1.016× | 1.002× |
| clang | 1.010× | 1.003×, 1.017× | 1.000× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52942221194).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.001362s | 0.001418s | 0.001461s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.001409s | 0.001458s | 0.001466s | byte equality observed |
| qi_repo_advance.test | 10 | 0.001359s | 0.001377s | 0.001396s | byte equality observed |
| qi_repo_confix.test | 10 | 0.001615s | 0.001554s | 0.001668s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.001422s | 0.001425s | 0.001410s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.001589s | 0.001604s | 0.001595s | byte equality observed |
| qi_repo_seek.test | 10 | 0.001438s | 0.001437s | 0.001427s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.001502s | 0.001501s | 0.001529s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52942221194).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
