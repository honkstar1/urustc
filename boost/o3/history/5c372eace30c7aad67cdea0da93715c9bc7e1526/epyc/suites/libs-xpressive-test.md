# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 2.932768 | 18.569538 | 14.192991 | 0.011029 | 0.013611 | 0.009676 |
| regress_u.test | RUN | 3.025369 | 18.811304 | 14.179068 | 0.010794 | 0.013353 | 0.010342 |
| c_traits.test | RUN | 2.899906 | 17.938193 | 13.405286 | 0.008073 | 0.011627 | 0.008204 |
| c_traits_u.test | RUN | 3.011193 | 18.755460 | 14.303231 | 0.009025 | 0.012489 | 0.008899 |
| test1.test | RUN | 1.085834 | 4.698147 | 4.158156 | 0.002837 | 0.003300 | 0.003144 |
| test2.test | RUN | 1.437079 | 6.621779 | 6.238206 | 0.002841 | 0.003667 | 0.002997 |
| test3.test | RUN | 1.437474 | 6.804572 | 6.267741 | 0.003004 | 0.003448 | 0.003225 |
| test4.test | RUN | 1.251958 | 5.423111 | 5.162847 | 0.003287 | 0.003481 | 0.003458 |
| test5.test | RUN | 1.328955 | 5.956965 | 5.510100 | 0.003105 | 0.003271 | 0.003540 |
| test6.test | RUN | 1.190486 | 5.035367 | 4.672506 | 0.003310 | 0.003245 | 0.003373 |
| test7.test | RUN | 1.141084 | 5.216672 | 4.847711 | 0.002823 | 0.003458 | 0.003293 |
| test8.test | RUN | 1.124218 | 4.969660 | 4.744237 | 0.002861 | 0.003425 | 0.006201 |
| test9.test | RUN | 1.216556 | 5.328948 | 5.367223 | 0.003151 | 0.003511 | 0.003017 |
| test10.test | RUN | 1.198662 | 5.111760 | 4.986869 | 0.003108 | 0.003422 | 0.002847 |
| test11.test | RUN | 1.179704 | 4.915674 | 4.883176 | 0.003040 | 0.003533 | 0.003402 |
| test1u.test | RUN | 1.096774 | 4.641270 | 4.177258 | 0.003016 | 0.003424 | 0.003031 |
| test2u.test | RUN | 1.450917 | 6.968568 | 6.391701 | 0.003419 | 0.003551 | 0.003409 |
| test3u.test | RUN | 1.482467 | 7.103633 | 6.552444 | 0.003452 | 0.003633 | 0.003174 |
| test4u.test | RUN | 1.269815 | 5.522173 | 5.200141 | 0.003053 | 0.003492 | 0.003249 |
| test5u.test | RUN | 1.338618 | 6.165354 | 5.794307 | 0.003200 | 0.003360 | 0.003590 |
| test6u.test | RUN | 1.243274 | 5.173743 | 4.944376 | 0.003378 | 0.003550 | 0.003547 |
| test7u.test | RUN | 1.203393 | 5.333795 | 5.061801 | 0.003102 | 0.003501 | 0.003304 |
| test8u.test | RUN | 1.156664 | 4.984545 | 4.615624 | 0.002882 | 0.003513 | 0.003199 |
| test9u.test | RUN | 1.246188 | 5.321357 | 5.196584 | 0.003163 | 0.003281 | 0.003199 |
| test10u.test | RUN | 1.221578 | 5.022034 | 4.829432 | 0.003145 | 0.003408 | 0.003268 |
| test11u.test | RUN | 1.212117 | 5.059878 | 5.048214 | 0.003551 | 0.003460 | 0.003157 |
| misc1.test | RUN | 2.179553 | 12.580883 | 10.561056 | 0.004225 | 0.004321 | 0.004204 |
| misc2.test | RUN | 2.224966 | 11.887046 | 10.429082 | 0.003617 | 0.003863 | 0.003785 |
| test_format.test | RUN | 2.335478 | 14.512976 | 11.831533 | 0.003460 | 0.003660 | 0.003627 |
| test_cycles.test | RUN | 1.043085 | 4.394723 | 3.947729 | 0.003161 | 0.003289 | 0.003360 |
| test_non_char.test | RUN | 1.868190 | 10.133490 | 8.879611 | 0.003302 | 0.003493 | 0.003532 |
| test_static.test | RUN | 0.953816 | 4.139578 | 3.521031 | 0.003288 | 0.003731 | 0.003189 |
| test_actions.test | RUN | 2.271352 | 12.298812 | 11.101286 | 0.004198 | 0.004616 | 0.004324 |
| test_assert.test | RUN | 1.353388 | 5.206578 | 5.203714 | 0.003618 | 0.003316 | 0.003348 |
| test_assert_with_placeholder.test | RUN | 1.283501 | 4.864924 | 4.727332 | 0.003285 | 0.003178 | 0.003246 |
| test_symbols.test | RUN | 2.352366 | 12.154251 | 12.416997 | 0.004498 | 0.004862 | 0.004679 |
| test_dynamic.test | RUN | 1.571253 | 8.001431 | 7.148952 | 0.003408 | 0.003481 | 0.003050 |
| test_dynamic_grammar.test | RUN | 1.628535 | 8.715591 | 7.408116 | 0.003499 | 0.003489 | 0.003554 |
| test_skip.test | RUN | 1.842510 | 9.053945 | 8.508410 | 0.003309 | 0.003348 | 0.003236 |
| multiple_defs.test | LINK | 3.089055 | 16.225276 | 14.300161 | — | — | — |
| test_basic_regex.test | COMPILE | 0.637080 | 1.335672 | 1.900383 | — | — | — |
| test_match_results.test | COMPILE | 0.437406 | 0.903788 | 1.240474 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.445109 | 0.932251 | 1.357977 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.690679 | 1.538410 | 2.039980 | — | — | — |
| test_regex_constants.test | COMPILE | 0.039718 | 0.064906 | 0.073727 | — | — | — |
| test_regex_error.test | COMPILE | 0.249347 | 0.539751 | 0.717169 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.437223 | 0.917206 | 1.304176 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.655488 | 1.462875 | 1.814020 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.403316 | 0.928105 | 1.130448 | — | — | — |
| test_regex_traits.test | COMPILE | 0.257477 | 0.483909 | 0.703333 | — | — | — |
| test_sub_match.test | COMPILE | 0.219212 | 0.311376 | 0.458384 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.106× | 1.122×, 1.090× | 0.989× |
| clang | 0.994× | 0.984×, 1.005× | 0.989× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53202787784).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 3 | 0.007088s | 0.010468s | 0.006447s | byte equality observed |
| c_traits_u.test | 3 | 0.007427s | 0.010946s | 0.007032s | byte equality observed |
| misc1.test | 8 | 0.002811s | 0.002819s | 0.002778s | byte equality observed |
| misc2.test | 8 | 0.002478s | 0.002412s | 0.002446s | byte equality observed |
| regress.test | 3 | 0.008956s | 0.011755s | 0.007944s | byte equality observed |
| regress_u.test | 3 | 0.009124s | 0.012192s | 0.008506s | byte equality observed |
| test1.test | 9 | 0.002124s | 0.002252s | 0.002150s | byte equality observed |
| test10.test | 9 | 0.002131s | 0.002219s | 0.002092s | byte equality observed |
| test10u.test | 10 | 0.002108s | 0.002116s | 0.002052s | byte equality observed |
| test11.test | 10 | 0.002086s | 0.002125s | 0.002043s | byte equality observed |
| test11u.test | 10 | 0.002129s | 0.002112s | 0.002015s | byte equality observed |
| test1u.test | 10 | 0.002090s | 0.002142s | 0.002097s | byte equality observed |
| test2.test | 10 | 0.002194s | 0.002160s | 0.002157s | byte equality observed |
| test2u.test | 9 | 0.002151s | 0.002216s | 0.002104s | byte equality observed |
| test3.test | 10 | 0.002163s | 0.002201s | 0.002141s | byte equality observed |
| test3u.test | 8 | 0.002124s | 0.002268s | 0.002142s | byte equality observed |
| test4.test | 7 | 0.002114s | 0.002157s | 0.002102s | byte equality observed |
| test4u.test | 8 | 0.002132s | 0.002087s | 0.002105s | byte equality observed |
| test5.test | 9 | 0.002160s | 0.002191s | 0.002142s | byte equality observed |
| test5u.test | 10 | 0.002134s | 0.002120s | 0.002125s | byte equality observed |
| test6.test | 10 | 0.002144s | 0.002102s | 0.002072s | byte equality observed |
| test6u.test | 8 | 0.002129s | 0.002123s | 0.002109s | byte equality observed |
| test7.test | 9 | 0.002145s | 0.002099s | 0.002070s | byte equality observed |
| test7u.test | 9 | 0.002110s | 0.002192s | 0.002107s | byte equality observed |
| test8.test | 10 | 0.002098s | 0.002138s | 0.002052s | byte equality observed |
| test8u.test | 10 | 0.002122s | 0.002105s | 0.002113s | byte equality observed |
| test9.test | 10 | 0.002174s | 0.002019s | 0.002042s | byte equality observed |
| test9u.test | 10 | 0.002159s | 0.002136s | 0.002101s | byte equality observed |
| test_actions.test | 8 | 0.002769s | 0.002704s | 0.002675s | byte equality observed |
| test_assert.test | 9 | 0.002253s | 0.002187s | 0.002219s | byte equality observed |
| test_assert_with_placeholder.test | 10 | 0.002103s | 0.002116s | 0.002012s | byte equality observed |
| test_cycles.test | 9 | 0.002141s | 0.002108s | 0.002086s | byte equality observed |
| test_dynamic.test | 10 | 0.002156s | 0.002083s | 0.002065s | byte equality observed |
| test_dynamic_grammar.test | 9 | 0.002306s | 0.002276s | 0.002169s | byte equality observed |
| test_format.test | 9 | 0.002193s | 0.002204s | 0.002143s | byte equality observed |
| test_non_char.test | 9 | 0.002248s | 0.002168s | 0.002143s | byte equality observed |
| test_skip.test | 10 | 0.002094s | 0.002058s | 0.002053s | byte equality observed |
| test_static.test | 10 | 0.002073s | 0.002046s | 0.001994s | byte equality observed |
| test_symbols.test | 8 | 0.002551s | 0.002610s | 0.002609s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53202787784).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
