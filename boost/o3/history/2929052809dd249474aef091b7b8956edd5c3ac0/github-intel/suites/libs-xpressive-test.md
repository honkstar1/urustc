# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 2.579834 | 17.253712 | 12.685991 | 0.008587 | 0.010488 | 0.008435 |
| regress_u.test | RUN | 2.710253 | 17.535613 | 12.816889 | 0.008524 | 0.010780 | 0.008752 |
| c_traits.test | RUN | 2.556264 | 16.745599 | 12.348307 | 0.007087 | 0.009173 | 0.007286 |
| c_traits_u.test | RUN | 2.535212 | 17.633695 | 12.766273 | 0.007518 | 0.009759 | 0.007053 |
| test1.test | RUN | 0.901634 | 4.198248 | 3.698102 | 0.002310 | 0.002234 | 0.002282 |
| test2.test | RUN | 1.210242 | 6.119623 | 5.420718 | 0.002133 | 0.002456 | 0.002285 |
| test3.test | RUN | 1.204903 | 6.183510 | 5.471806 | 0.002140 | 0.002399 | 0.002235 |
| test4.test | RUN | 1.040542 | 5.007804 | 4.442845 | 0.002252 | 0.002542 | 0.002263 |
| test5.test | RUN | 1.109802 | 5.439428 | 4.826888 | 0.002084 | 0.002618 | 0.002318 |
| test6.test | RUN | 0.988061 | 4.561879 | 4.058331 | 0.002090 | 0.002601 | 0.002234 |
| test7.test | RUN | 0.957813 | 4.646199 | 4.111554 | 0.001954 | 0.002349 | 0.002233 |
| test8.test | RUN | 0.946948 | 4.529969 | 3.892684 | 0.002078 | 0.002247 | 0.002276 |
| test9.test | RUN | 1.022651 | 4.904198 | 4.490477 | 0.001999 | 0.002437 | 0.002237 |
| test10.test | RUN | 1.000843 | 4.658937 | 4.179259 | 0.002080 | 0.002332 | 0.002251 |
| test11.test | RUN | 0.978535 | 4.439348 | 4.121149 | 0.001968 | 0.002406 | 0.002201 |
| test1u.test | RUN | 0.902381 | 4.222452 | 3.533350 | 0.002392 | 0.002452 | 0.002275 |
| test2u.test | RUN | 1.233790 | 6.285992 | 5.627064 | 0.002601 | 0.002474 | 0.002302 |
| test3u.test | RUN | 1.263019 | 6.479316 | 5.765875 | 0.001975 | 0.002477 | 0.002290 |
| test4u.test | RUN | 1.067811 | 4.981042 | 4.472793 | 0.001882 | 0.002452 | 0.002153 |
| test5u.test | RUN | 1.147785 | 5.518903 | 5.044589 | 0.002141 | 0.002514 | 0.002493 |
| test6u.test | RUN | 1.036949 | 4.644704 | 4.172363 | 0.002311 | 0.002292 | 0.002354 |
| test7u.test | RUN | 1.004241 | 4.865138 | 4.258843 | 0.002163 | 0.002399 | 0.002202 |
| test8u.test | RUN | 0.946106 | 4.484161 | 3.942165 | 0.002311 | 0.002384 | 0.002221 |
| test9u.test | RUN | 1.053520 | 4.867428 | 4.504271 | 0.002199 | 0.002404 | 0.002347 |
| test10u.test | RUN | 1.031303 | 4.632209 | 4.078919 | 0.002230 | 0.002385 | 0.002086 |
| test11u.test | RUN | 1.016797 | 4.577119 | 4.274846 | 0.002172 | 0.002296 | 0.002359 |
| misc1.test | RUN | 1.903049 | 11.882792 | 9.427884 | 0.003000 | 0.002867 | 0.002679 |
| misc2.test | RUN | 1.899852 | 11.225728 | 9.145802 | 0.002084 | 0.002586 | 0.002483 |
| test_format.test | RUN | 2.042984 | 13.928277 | 10.481393 | 0.002468 | 0.002345 | 0.002204 |
| test_cycles.test | RUN | 0.878623 | 4.051607 | 3.274665 | 0.002144 | 0.002288 | 0.002202 |
| test_non_char.test | RUN | 1.658476 | 9.558438 | 7.747814 | 0.002700 | 0.002356 | 0.002209 |
| test_static.test | RUN | 0.792192 | 3.740440 | 2.906684 | 0.002251 | 0.002301 | 0.002144 |
| test_actions.test | RUN | 1.940587 | 11.532670 | 9.542689 | 0.002627 | 0.002996 | 0.002595 |
| test_assert.test | RUN | 1.117902 | 4.852528 | 4.264813 | 0.002404 | 0.002443 | 0.002451 |
| test_assert_with_placeholder.test | RUN | 1.056488 | 4.346765 | 3.918850 | 0.001990 | 0.002556 | 0.002240 |
| test_symbols.test | RUN | 2.001813 | 11.191763 | 10.662177 | 0.002592 | 0.002742 | 0.002805 |
| test_dynamic.test | RUN | 1.347592 | 7.678710 | 6.143575 | 0.002212 | 0.002416 | 0.002236 |
| test_dynamic_grammar.test | RUN | 1.383354 | 8.101122 | 6.289913 | 0.002276 | 0.002478 | 0.002252 |
| test_skip.test | RUN | 1.576425 | 8.229250 | 7.385422 | 0.002006 | 0.002356 | 0.002290 |
| multiple_defs.test | LINK | 2.628398 | 14.901912 | 12.327934 | — | — | — |
| test_basic_regex.test | COMPILE | 0.524659 | 1.117706 | 1.521370 | — | — | — |
| test_match_results.test | COMPILE | 0.346801 | 0.766781 | 0.979790 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.350946 | 0.764671 | 0.992245 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.521433 | 1.263378 | 1.529531 | — | — | — |
| test_regex_constants.test | COMPILE | 0.026640 | 0.049580 | 0.053205 | — | — | — |
| test_regex_error.test | COMPILE | 0.186369 | 0.411034 | 0.538009 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.343112 | 0.760750 | 0.978962 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.459152 | 1.258461 | 1.509531 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.326624 | 0.768485 | 0.963328 | — | — | — |
| test_regex_traits.test | COMPILE | 0.196015 | 0.413927 | 0.528460 | — | — | — |
| test_sub_match.test | COMPILE | 0.147896 | 0.332783 | 0.396703 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.096× | 1.096×, 1.097× | 0.995× |
| clang | 0.977× | 0.977×, 0.977× | 1.008× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53260633985).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 3 | 0.004859s | 0.006498s | 0.004861s | byte equality observed |
| c_traits_u.test | 3 | 0.005089s | 0.006750s | 0.005149s | byte equality observed |
| misc1.test | 10 | 0.001504s | 0.001530s | 0.001488s | byte equality observed |
| misc2.test | 10 | 0.001428s | 0.001367s | 0.001383s | byte equality observed |
| regress.test | 3 | 0.005814s | 0.007203s | 0.005461s | byte equality observed |
| regress_u.test | 3 | 0.006088s | 0.007568s | 0.005709s | byte equality observed |
| test1.test | 10 | 0.001280s | 0.001263s | 0.001278s | byte equality observed |
| test10.test | 10 | 0.001281s | 0.001317s | 0.001283s | byte equality observed |
| test10u.test | 10 | 0.001280s | 0.001250s | 0.001266s | byte equality observed |
| test11.test | 10 | 0.001284s | 0.001287s | 0.001267s | byte equality observed |
| test11u.test | 10 | 0.001292s | 0.001266s | 0.001276s | byte equality observed |
| test1u.test | 10 | 0.001301s | 0.001293s | 0.001296s | byte equality observed |
| test2.test | 10 | 0.001339s | 0.001315s | 0.001318s | byte equality observed |
| test2u.test | 10 | 0.001321s | 0.001334s | 0.001303s | byte equality observed |
| test3.test | 10 | 0.001313s | 0.001340s | 0.001297s | byte equality observed |
| test3u.test | 10 | 0.001300s | 0.001317s | 0.001296s | byte equality observed |
| test4.test | 10 | 0.001292s | 0.001282s | 0.001267s | byte equality observed |
| test4u.test | 10 | 0.001287s | 0.001314s | 0.001272s | byte equality observed |
| test5.test | 10 | 0.001317s | 0.001329s | 0.001266s | byte equality observed |
| test5u.test | 10 | 0.001320s | 0.001337s | 0.001285s | byte equality observed |
| test6.test | 8 | 0.001290s | 0.001304s | 0.001258s | byte equality observed |
| test6u.test | 10 | 0.001296s | 0.001295s | 0.001266s | byte equality observed |
| test7.test | 10 | 0.001262s | 0.001283s | 0.001283s | byte equality observed |
| test7u.test | 10 | 0.001296s | 0.001337s | 0.001242s | byte equality observed |
| test8.test | 10 | 0.001261s | 0.001309s | 0.001254s | byte equality observed |
| test8u.test | 8 | 0.001274s | 0.001313s | 0.001253s | byte equality observed |
| test9.test | 10 | 0.001315s | 0.001282s | 0.001299s | byte equality observed |
| test9u.test | 10 | 0.001302s | 0.001301s | 0.001291s | byte equality observed |
| test_actions.test | 10 | 0.001515s | 0.001554s | 0.001487s | byte equality observed |
| test_assert.test | 10 | 0.001356s | 0.001336s | 0.001357s | byte equality observed |
| test_assert_with_placeholder.test | 10 | 0.001255s | 0.001281s | 0.001223s | byte equality observed |
| test_cycles.test | 10 | 0.001307s | 0.001310s | 0.001277s | byte equality observed |
| test_dynamic.test | 10 | 0.001282s | 0.001296s | 0.001225s | byte equality observed |
| test_dynamic_grammar.test | 10 | 0.001343s | 0.001354s | 0.001301s | byte equality observed |
| test_format.test | 10 | 0.001323s | 0.001355s | 0.001309s | byte equality observed |
| test_non_char.test | 10 | 0.001300s | 0.001331s | 0.001295s | byte equality observed |
| test_skip.test | 9 | 0.001279s | 0.001270s | 0.001247s | byte equality observed |
| test_static.test | 10 | 0.001248s | 0.001258s | 0.001221s | byte equality observed |
| test_symbols.test | 10 | 0.001479s | 0.001474s | 0.001461s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53260633985).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
