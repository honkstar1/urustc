# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 3.782226 | 23.704190 | 20.408320 | 0.016233 | 0.019291 | 0.013651 |
| regress_u.test | RUN | 3.972605 | 24.217292 | 20.580507 | 0.013672 | 0.018294 | 0.013398 |
| c_traits.test | RUN | 3.647982 | 23.198867 | 19.720959 | 0.010611 | 0.015715 | 0.011114 |
| c_traits_u.test | RUN | 3.808402 | 23.999871 | 19.775850 | 0.011451 | 0.017511 | 0.012907 |
| test1.test | RUN | 1.435846 | 6.168409 | 6.260024 | 0.003546 | 0.003869 | 0.003957 |
| test2.test | RUN | 1.936516 | 8.610912 | 8.909064 | 0.003671 | 0.003915 | 0.004095 |
| test3.test | RUN | 1.932750 | 8.671595 | 9.238232 | 0.003549 | 0.004058 | 0.003601 |
| test4.test | RUN | 1.659170 | 7.160547 | 7.584307 | 0.003981 | 0.003863 | 0.003928 |
| test5.test | RUN | 1.781162 | 7.734539 | 8.101385 | 0.003562 | 0.003757 | 0.004256 |
| test6.test | RUN | 1.557442 | 6.579769 | 6.994269 | 0.003458 | 0.003628 | 0.004048 |
| test7.test | RUN | 1.505940 | 6.703239 | 6.920621 | 0.003520 | 0.003785 | 0.003773 |
| test8.test | RUN | 1.501939 | 6.551138 | 6.789834 | 0.003671 | 0.003873 | 0.003975 |
| test9.test | RUN | 1.619552 | 6.964341 | 7.628113 | 0.003694 | 0.004216 | 0.004115 |
| test10.test | RUN | 1.597152 | 6.736982 | 7.161208 | 0.003471 | 0.004082 | 0.004173 |
| test11.test | RUN | 1.579736 | 6.458473 | 7.141355 | 0.003894 | 0.003592 | 0.003357 |
| test1u.test | RUN | 1.443994 | 6.037478 | 6.258814 | 0.004238 | 0.003830 | 0.003862 |
| test2u.test | RUN | 1.951066 | 9.042620 | 9.456262 | 0.004046 | 0.004042 | 0.004059 |
| test3u.test | RUN | 1.957423 | 9.171212 | 9.583172 | 0.003548 | 0.003668 | 0.004029 |
| test4u.test | RUN | 1.647646 | 7.121532 | 7.648103 | 0.004030 | 0.004172 | 0.003541 |
| test5u.test | RUN | 1.806620 | 7.912194 | 8.553261 | 0.003418 | 0.004058 | 0.003984 |
| test6u.test | RUN | 1.630310 | 6.609738 | 7.231639 | 0.003805 | 0.004100 | 0.003841 |
| test7u.test | RUN | 1.568511 | 6.910006 | 7.248201 | 0.003724 | 0.004176 | 0.004166 |
| test8u.test | RUN | 1.524422 | 6.445883 | 6.833160 | 0.003634 | 0.004105 | 0.003931 |
| test9u.test | RUN | 1.643561 | 6.947430 | 7.531822 | 0.003755 | 0.003769 | 0.004174 |
| test10u.test | RUN | 1.622053 | 6.669712 | 6.987551 | 0.003872 | 0.003921 | 0.003949 |
| test11u.test | RUN | 1.625871 | 6.583408 | 7.234723 | 0.003964 | 0.003741 | 0.004166 |
| misc1.test | RUN | 2.854959 | 16.067460 | 15.191735 | 0.004517 | 0.004891 | 0.005325 |
| misc2.test | RUN | 2.835431 | 15.186396 | 14.685519 | 0.004350 | 0.004714 | 0.004648 |
| test_format.test | RUN | 2.999173 | 18.615754 | 16.434598 | 0.004109 | 0.003787 | 0.003799 |
| test_cycles.test | RUN | 1.382357 | 5.912235 | 5.811885 | 0.003731 | 0.004002 | 0.004048 |
| test_non_char.test | RUN | 2.450621 | 12.982901 | 12.692108 | 0.004358 | 0.004330 | 0.004038 |
| test_static.test | RUN | 1.278379 | 5.324204 | 5.076092 | 0.003990 | 0.003718 | 0.003292 |
| test_actions.test | RUN | 2.953022 | 15.697362 | 15.389776 | 0.005447 | 0.005321 | 0.005657 |
| test_assert.test | RUN | 1.762989 | 6.865326 | 7.578373 | 0.004552 | 0.003954 | 0.004268 |
| test_assert_with_placeholder.test | RUN | 1.663079 | 6.257975 | 6.622562 | 0.003966 | 0.003432 | 0.003594 |
| test_symbols.test | RUN | 3.134852 | 15.201115 | 17.351907 | 0.005573 | 0.004896 | 0.005907 |
| test_dynamic.test | RUN | 2.014281 | 10.416835 | 9.844861 | 0.004208 | 0.003464 | 0.003970 |
| test_dynamic_grammar.test | RUN | 2.123717 | 11.013333 | 10.574107 | 0.003808 | 0.004290 | 0.004147 |
| test_skip.test | RUN | 2.470394 | 11.371215 | 12.214394 | 0.003878 | 0.003848 | 0.004022 |
| multiple_defs.test | LINK | 4.033395 | 20.683770 | 20.121199 | — | — | — |
| test_basic_regex.test | COMPILE | 0.860528 | 1.820600 | 2.962266 | — | — | — |
| test_match_results.test | COMPILE | 0.588747 | 1.283547 | 1.893355 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.588056 | 1.284415 | 2.001835 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.872917 | 1.976034 | 2.907241 | — | — | — |
| test_regex_constants.test | COMPILE | 0.046544 | 0.085056 | 0.099638 | — | — | — |
| test_regex_error.test | COMPILE | 0.344208 | 0.666603 | 1.023194 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.569699 | 1.214704 | 1.888437 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.880432 | 1.895837 | 2.766913 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.558716 | 1.214977 | 1.566526 | — | — | — |
| test_regex_traits.test | COMPILE | 0.344001 | 0.622639 | 1.041667 | — | — | — |
| test_sub_match.test | COMPILE | 0.267961 | 0.451581 | 0.852087 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.116× | 1.104×, 1.129× | 1.002× |
| clang | 0.937× | 0.956×, 0.919× | 0.989× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52942221194).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 2 | 0.009949s | 0.014854s | 0.009391s | byte equality observed |
| c_traits_u.test | 2 | 0.010833s | 0.014977s | 0.009800s | byte equality observed |
| misc1.test | 7 | 0.003380s | 0.003452s | 0.003347s | byte equality observed |
| misc2.test | 7 | 0.003035s | 0.002952s | 0.002987s | byte equality observed |
| regress.test | 2 | 0.013803s | 0.017259s | 0.011319s | byte equality observed |
| regress_u.test | 2 | 0.014012s | 0.017822s | 0.012143s | byte equality observed |
| test1.test | 7 | 0.002638s | 0.002612s | 0.002575s | byte equality observed |
| test10.test | 8 | 0.002617s | 0.002508s | 0.002567s | byte equality observed |
| test10u.test | 8 | 0.002628s | 0.002630s | 0.002540s | byte equality observed |
| test11.test | 8 | 0.002593s | 0.002664s | 0.002596s | byte equality observed |
| test11u.test | 8 | 0.002584s | 0.002707s | 0.002563s | byte equality observed |
| test1u.test | 8 | 0.002600s | 0.002684s | 0.002619s | byte equality observed |
| test2.test | 8 | 0.002720s | 0.002748s | 0.002563s | byte equality observed |
| test2u.test | 8 | 0.002711s | 0.002761s | 0.002615s | byte equality observed |
| test3.test | 8 | 0.002708s | 0.002791s | 0.002621s | byte equality observed |
| test3u.test | 8 | 0.002726s | 0.002765s | 0.002626s | byte equality observed |
| test4.test | 8 | 0.002654s | 0.002670s | 0.002549s | byte equality observed |
| test4u.test | 8 | 0.002583s | 0.002671s | 0.002627s | byte equality observed |
| test5.test | 7 | 0.002653s | 0.002720s | 0.002611s | byte equality observed |
| test5u.test | 8 | 0.002655s | 0.002725s | 0.002628s | byte equality observed |
| test6.test | 8 | 0.002663s | 0.002676s | 0.002570s | byte equality observed |
| test6u.test | 9 | 0.002661s | 0.002664s | 0.002617s | byte equality observed |
| test7.test | 8 | 0.002630s | 0.002605s | 0.002575s | byte equality observed |
| test7u.test | 9 | 0.002639s | 0.002690s | 0.002581s | byte equality observed |
| test8.test | 8 | 0.002583s | 0.002672s | 0.002550s | byte equality observed |
| test8u.test | 7 | 0.002648s | 0.002693s | 0.002564s | byte equality observed |
| test9.test | 8 | 0.002607s | 0.002677s | 0.002540s | byte equality observed |
| test9u.test | 8 | 0.002619s | 0.002687s | 0.002573s | byte equality observed |
| test_actions.test | 7 | 0.003460s | 0.003407s | 0.003384s | byte equality observed |
| test_assert.test | 7 | 0.002821s | 0.002877s | 0.002751s | byte equality observed |
| test_assert_with_placeholder.test | 8 | 0.002598s | 0.002627s | 0.002536s | byte equality observed |
| test_cycles.test | 8 | 0.002667s | 0.002654s | 0.002664s | byte equality observed |
| test_dynamic.test | 9 | 0.002632s | 0.002609s | 0.002624s | byte equality observed |
| test_dynamic_grammar.test | 8 | 0.002776s | 0.002839s | 0.002746s | byte equality observed |
| test_format.test | 8 | 0.002723s | 0.002772s | 0.002602s | byte equality observed |
| test_non_char.test | 8 | 0.002747s | 0.002763s | 0.002623s | byte equality observed |
| test_skip.test | 7 | 0.002548s | 0.002511s | 0.002526s | byte equality observed |
| test_static.test | 6 | 0.002570s | 0.002463s | 0.002563s | byte equality observed |
| test_symbols.test | 7 | 0.003162s | 0.003005s | 0.003062s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52942221194).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
