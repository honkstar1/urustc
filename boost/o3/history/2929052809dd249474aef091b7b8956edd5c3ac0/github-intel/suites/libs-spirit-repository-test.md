# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.231332 | 3.661328 | 4.372892 | 0.001316 | 0.001288 | 0.001341 |
| qi_repo_confix.test | RUN | 1.298654 | 4.947833 | 4.789804 | 0.001313 | 0.001411 | 0.001314 |
| qi_repo_distinct.test | RUN | 0.923271 | 2.569646 | 2.966761 | 0.001445 | 0.001364 | 0.001232 |
| qi_repo_subrule.test | RUN | 2.937068 | 12.065277 | 14.056431 | 0.001405 | 0.000999 | 0.001465 |
| qi_repo_keywords.test | RUN | 2.747452 | 12.248321 | 13.354510 | 0.001090 | 0.001140 | 0.000972 |
| qi_repo_seek.test | RUN | 1.033501 | 4.038635 | 3.514794 | 0.001250 | 0.001558 | 0.001264 |
| karma_repo_confix.test | RUN | 0.959792 | 4.023256 | 3.534323 | 0.001368 | 0.001308 | 0.001223 |
| karma_repo_subrule.test | RUN | 1.607828 | 7.595298 | 6.307147 | 0.001089 | 0.001010 | 0.000984 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.988× | 0.986×, 0.991× | 1.008× |
| clang | 0.992× | 0.979×, 1.006× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53260633985).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.000856s | 0.000842s | 0.000829s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.000863s | 0.000842s | 0.000851s | byte equality observed |
| qi_repo_advance.test | 10 | 0.000804s | 0.000810s | 0.000851s | byte equality observed |
| qi_repo_confix.test | 10 | 0.000849s | 0.000864s | 0.000858s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.000785s | 0.000804s | 0.000818s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.000921s | 0.000899s | 0.000912s | byte equality observed |
| qi_repo_seek.test | 10 | 0.000847s | 0.000813s | 0.000808s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.000868s | 0.000873s | 0.000872s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53260633985).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
