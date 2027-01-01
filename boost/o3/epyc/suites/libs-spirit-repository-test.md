# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.458752 | 4.339120 | 5.427021 | 0.001715 | 0.001997 | 0.001728 |
| qi_repo_confix.test | RUN | 1.525950 | 5.539232 | 5.779250 | 0.001936 | 0.001948 | 0.001911 |
| qi_repo_distinct.test | RUN | 1.113759 | 2.992648 | 3.722083 | 0.001840 | 0.001901 | 0.001794 |
| qi_repo_subrule.test | RUN | 3.495093 | 14.602544 | 16.303449 | 0.001935 | 0.002093 | 0.001838 |
| qi_repo_keywords.test | RUN | 3.319522 | 14.000727 | 12.966656 | 0.001634 | 0.001585 | 0.001482 |
| qi_repo_seek.test | RUN | 1.234051 | 4.582861 | 4.220929 | 0.001673 | 0.001935 | 0.001706 |
| karma_repo_confix.test | RUN | 1.184930 | 4.594408 | 4.164994 | 0.001702 | 0.001830 | 0.001710 |
| karma_repo_subrule.test | RUN | 1.977005 | 8.017836 | 9.429236 | 0.001480 | 0.001452 | 0.001284 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.974×† | 0.964×, 0.984× | 1.092× |
| clang | 1.012× | 1.003×, 1.021× | 0.983× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53202787784).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.001174s | 0.001131s | 0.001146s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.001202s | 0.001186s | 0.001167s | byte equality observed |
| qi_repo_advance.test | 10 | 0.001159s | 0.001103s | 0.001173s | byte equality observed |
| qi_repo_confix.test | 10 | 0.001327s | 0.001297s | 0.001226s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.001164s | 0.001130s | 0.001146s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.001324s | 0.001273s | 0.001344s | byte equality observed |
| qi_repo_seek.test | 10 | 0.001168s | 0.001150s | 0.001136s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.001232s | 0.001236s | 0.001200s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53202787784).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
