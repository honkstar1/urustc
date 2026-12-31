# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.442853 | 1.194554 | 1.152588 | 0.002653 | 0.003038 | 0.002453 |
| constrained_ops.test | RUN | 0.488868 | 1.268009 | 1.336099 | 0.002962 | 0.002716 | 0.002355 |
| cpp-next_bug.test | RUN | 0.508449 | 1.323350 | 1.418070 | 0.002762 | 0.003165 | 0.002491 |
| deep_copy.test | RUN | 0.433541 | 1.153148 | 1.162059 | 0.002662 | 0.003093 | 0.002143 |
| display_expr.test | RUN | 0.524134 | 1.485833 | 1.346854 | 0.002733 | 0.003001 | 0.002423 |
| deduce_domain.test | RUN | 0.422627 | 0.997334 | 1.020675 | 0.002597 | 0.002864 | 0.002184 |
| env_var.test | RUN | 0.555454 | 2.486451 | 1.602238 | 0.003523 | 0.003211 | 0.003360 |
| examples.test | RUN | 0.535283 | 1.642945 | 1.527225 | 0.002962 | 0.002740 | 0.002646 |
| external_transforms.test | RUN | 0.531309 | 1.378341 | 1.379879 | 0.002951 | 0.002807 | 0.002277 |
| lambda.test | RUN | 0.527283 | 1.396163 | 1.382802 | 0.002781 | 0.003034 | 0.002528 |
| make_expr.test | RUN | 0.531393 | 2.254279 | 1.455345 | 0.003527 | 0.004226 | 0.003460 |
| matches.test | RUN | 0.479842 | 1.137154 | 1.194702 | 0.002783 | 0.003061 | 0.002752 |
| flatten.test | RUN | 0.844795 | 3.446970 | 3.010805 | 0.003266 | 0.003272 | 0.002817 |
| switch.test | RUN | 0.458928 | 1.159970 | 1.105980 | 0.002893 | 0.003168 | 0.002566 |
| toy_spirit.test | RUN | 0.512947 | 1.515703 | 1.422848 | 0.002850 | 0.003157 | 0.002660 |
| toy_spirit2.test | RUN | 0.551280 | 1.582827 | 1.594209 | 0.003042 | 0.003135 | 0.002373 |
| make.test | RUN | 0.450728 | 1.532031 | 1.111171 | 0.003368 | 0.003341 | 0.003188 |
| mem_ptr.test | RUN | 0.565127 | 2.506630 | 1.637919 | 0.003713 | 0.003701 | 0.003727 |
| mpl.test | RUN | 0.515343 | 1.233953 | 1.272713 | 0.002838 | 0.003143 | 0.002605 |
| noinvoke.test | RUN | 0.449695 | 1.031982 | 1.078424 | 0.002973 | 0.003004 | 0.002792 |
| pack_expansion.test | RUN | 0.524032 | 1.540582 | 1.419235 | 0.002324 | 0.003147 | 0.002740 |
| protect.test | RUN | 0.412860 | 1.029095 | 0.902381 | 0.002359 | 0.002396 | 0.002159 |
| bug2407.test | COMPILE | 0.297255 | 0.790887 | 0.656813 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.028× | 1.042×, 1.014× | 1.025× |
| clang | 1.013× | 1.005×, 1.021× | 1.019× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52977589836).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 10 | 0.001502s | 0.001598s | 0.001526s | byte equality observed |
| constrained_ops.test | 10 | 0.001472s | 0.001563s | 0.001504s | byte equality observed |
| cpp-next_bug.test | 10 | 0.001475s | 0.001579s | 0.001491s | byte equality observed |
| deduce_domain.test | 10 | 0.001497s | 0.001558s | 0.001477s | byte equality observed |
| deep_copy.test | 10 | 0.001496s | 0.001569s | 0.001502s | byte equality observed |
| display_expr.test | 10 | 0.001495s | 0.001571s | 0.001490s | byte equality observed |
| env_var.test | 10 | 0.001806s | 0.001899s | 0.001808s | byte equality observed |
| examples.test | 10 | 0.001537s | 0.001576s | 0.001501s | byte equality observed |
| external_transforms.test | 10 | 0.001501s | 0.001570s | 0.001502s | byte equality observed |
| flatten.test | 10 | 0.001565s | 0.001633s | 0.001571s | byte equality observed |
| lambda.test | 10 | 0.001483s | 0.001575s | 0.001491s | byte equality observed |
| make.test | 10 | 0.001657s | 0.001766s | 0.001674s | byte equality observed |
| make_expr.test | 10 | 0.001915s | 0.002002s | 0.001865s | byte equality observed |
| matches.test | 10 | 0.001509s | 0.001569s | 0.001482s | byte equality observed |
| mem_ptr.test | 9 | 0.001812s | 0.001893s | 0.001817s | byte equality observed |
| mpl.test | 10 | 0.001498s | 0.001565s | 0.001516s | byte equality observed |
| noinvoke.test | 10 | 0.001477s | 0.001568s | 0.001492s | byte equality observed |
| pack_expansion.test | 10 | 0.001559s | 0.001619s | 0.001565s | byte equality observed |
| protect.test | 10 | 0.001545s | 0.001609s | 0.001576s | byte equality observed |
| switch.test | 10 | 0.001488s | 0.001548s | 0.001502s | byte equality observed |
| toy_spirit.test | 10 | 0.001521s | 0.001573s | 0.001547s | byte equality observed |
| toy_spirit2.test | 10 | 0.001500s | 0.001551s | 0.001529s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52977589836).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
