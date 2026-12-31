# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 2.573339 | 16.766361 | 12.323371 | 0.009576 | 0.010360 | 0.008065 |
| regress_u.test | RUN | 2.676066 | 17.414125 | 12.351212 | 0.009134 | 0.010706 | 0.008352 |
| c_traits.test | RUN | 2.566503 | 16.500839 | 12.010660 | 0.006328 | 0.009011 | 0.007013 |
| c_traits_u.test | RUN | 2.656665 | 17.154450 | 12.283526 | 0.007576 | 0.009686 | 0.007340 |
| test1.test | RUN | 0.812796 | 4.123752 | 3.576864 | 0.002123 | 0.002168 | 0.002024 |
| test2.test | RUN | 1.235880 | 5.922272 | 5.175329 | 0.002126 | 0.002403 | 0.002082 |
| test3.test | RUN | 1.241897 | 5.880830 | 5.336170 | 0.002070 | 0.002064 | 0.002182 |
| test4.test | RUN | 1.053632 | 4.809879 | 4.302466 | 0.001923 | 0.002077 | 0.002322 |
| test5.test | RUN | 1.137513 | 5.208116 | 4.680896 | 0.002294 | 0.002148 | 0.002267 |
| test6.test | RUN | 1.000871 | 4.360394 | 3.953387 | 0.002042 | 0.002103 | 0.002260 |
| test7.test | RUN | 0.958648 | 4.461788 | 3.971548 | 0.002313 | 0.002203 | 0.002025 |
| test8.test | RUN | 0.966060 | 4.332811 | 3.862402 | 0.001906 | 0.002208 | 0.002121 |
| test9.test | RUN | 1.044365 | 4.684369 | 4.297680 | 0.002179 | 0.002243 | 0.002133 |
| test10.test | RUN | 1.003735 | 4.437940 | 3.947165 | 0.002018 | 0.001955 | 0.001870 |
| test11.test | RUN | 0.983938 | 4.247321 | 3.920950 | 0.002132 | 0.001889 | 0.002079 |
| test1u.test | RUN | 0.902519 | 4.044610 | 3.441961 | 0.001991 | 0.002228 | 0.002064 |
| test2u.test | RUN | 1.263459 | 5.972428 | 5.275776 | 0.002294 | 0.002187 | 0.002129 |
| test3u.test | RUN | 1.274073 | 6.193324 | 5.378200 | 0.002074 | 0.002154 | 0.002278 |
| test4u.test | RUN | 1.075098 | 4.720029 | 4.267494 | 0.002104 | 0.002318 | 0.002292 |
| test5u.test | RUN | 1.161257 | 5.262926 | 4.824154 | 0.002162 | 0.002210 | 0.002319 |
| test6u.test | RUN | 1.050446 | 4.406913 | 3.979472 | 0.002149 | 0.002254 | 0.002044 |
| test7u.test | RUN | 1.014778 | 4.644915 | 4.035552 | 0.002420 | 0.002139 | 0.002216 |
| test8u.test | RUN | 0.953445 | 4.273322 | 3.812922 | 0.002122 | 0.002213 | 0.002063 |
| test9u.test | RUN | 1.063546 | 4.614665 | 4.384441 | 0.002173 | 0.002321 | 0.002067 |
| test10u.test | RUN | 1.036225 | 4.400792 | 3.911280 | 0.002232 | 0.002134 | 0.002107 |
| test11u.test | RUN | 1.026543 | 4.382793 | 4.036853 | 0.002350 | 0.002078 | 0.002069 |
| misc1.test | RUN | 1.902484 | 11.389571 | 9.232127 | 0.002973 | 0.002742 | 0.002651 |
| misc2.test | RUN | 1.892619 | 10.702325 | 9.040247 | 0.002454 | 0.002305 | 0.002217 |
| test_format.test | RUN | 2.025166 | 13.266024 | 10.215761 | 0.002375 | 0.002290 | 0.002428 |
| test_cycles.test | RUN | 0.874313 | 3.932509 | 3.223376 | 0.002282 | 0.002076 | 0.002059 |
| test_non_char.test | RUN | 1.640337 | 9.225882 | 7.526984 | 0.002605 | 0.002329 | 0.002224 |
| test_static.test | RUN | 0.788188 | 3.533923 | 2.929818 | 0.002337 | 0.002035 | 0.002016 |
| test_actions.test | RUN | 1.948932 | 11.031210 | 9.359192 | 0.002756 | 0.002553 | 0.002745 |
| test_assert.test | RUN | 1.128481 | 4.722478 | 4.244323 | 0.002337 | 0.002323 | 0.002217 |
| test_assert_with_placeholder.test | RUN | 1.062302 | 4.244855 | 3.795379 | 0.002112 | 0.002189 | 0.002170 |
| test_symbols.test | RUN | 2.051014 | 10.641605 | 10.471564 | 0.002950 | 0.002713 | 0.002731 |
| test_dynamic.test | RUN | 1.359970 | 7.321650 | 5.965608 | 0.002313 | 0.002174 | 0.002142 |
| test_dynamic_grammar.test | RUN | 1.387739 | 7.773489 | 6.422377 | 0.002516 | 0.002167 | 0.002432 |
| test_skip.test | RUN | 1.605376 | 7.785490 | 7.424506 | 0.002409 | 0.002026 | 0.002411 |
| multiple_defs.test | LINK | 2.688507 | 14.229332 | 12.398357 | — | — | — |
| test_basic_regex.test | COMPILE | 0.513051 | 1.110463 | 1.531217 | — | — | — |
| test_match_results.test | COMPILE | 0.335980 | 0.741685 | 1.050694 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.342819 | 0.749021 | 1.023619 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.515457 | 1.194108 | 1.564590 | — | — | — |
| test_regex_constants.test | COMPILE | 0.028362 | 0.047878 | 0.054415 | — | — | — |
| test_regex_error.test | COMPILE | 0.188595 | 0.396308 | 0.543098 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.340952 | 0.744906 | 0.990753 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.471271 | 1.204944 | 1.387940 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.339044 | 0.754627 | 1.000352 | — | — | — |
| test_regex_traits.test | COMPILE | 0.196039 | 0.400838 | 0.472471 | — | — | — |
| test_sub_match.test | COMPILE | 0.154677 | 0.324025 | 0.329111 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.095× | 1.098×, 1.093× | 1.006× |
| clang | 0.975× | 0.978×, 0.971× | 0.996× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52910826791).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 4 | 0.004839s | 0.006394s | 0.004869s | byte equality observed |
| c_traits_u.test | 3 | 0.005022s | 0.006774s | 0.004979s | byte equality observed |
| misc1.test | 10 | 0.001491s | 0.001529s | 0.001481s | byte equality observed |
| misc2.test | 10 | 0.001381s | 0.001369s | 0.001356s | byte equality observed |
| regress.test | 3 | 0.005739s | 0.007219s | 0.005390s | byte equality observed |
| regress_u.test | 3 | 0.005934s | 0.007553s | 0.005591s | byte equality observed |
| test1.test | 10 | 0.001288s | 0.001273s | 0.001283s | byte equality observed |
| test10.test | 10 | 0.001263s | 0.001319s | 0.001217s | byte equality observed |
| test10u.test | 10 | 0.001253s | 0.001237s | 0.001237s | byte equality observed |
| test11.test | 10 | 0.001253s | 0.001265s | 0.001220s | byte equality observed |
| test11u.test | 10 | 0.001262s | 0.001295s | 0.001233s | byte equality observed |
| test1u.test | 10 | 0.001257s | 0.001289s | 0.001246s | byte equality observed |
| test2.test | 10 | 0.001294s | 0.001324s | 0.001252s | byte equality observed |
| test2u.test | 10 | 0.001304s | 0.001310s | 0.001255s | byte equality observed |
| test3.test | 10 | 0.001314s | 0.001308s | 0.001241s | byte equality observed |
| test3u.test | 8 | 0.001323s | 0.001311s | 0.001278s | byte equality observed |
| test4.test | 10 | 0.001287s | 0.001275s | 0.001266s | byte equality observed |
| test4u.test | 10 | 0.001300s | 0.001279s | 0.001236s | byte equality observed |
| test5.test | 10 | 0.001294s | 0.001298s | 0.001255s | byte equality observed |
| test5u.test | 10 | 0.001293s | 0.001326s | 0.001275s | byte equality observed |
| test6.test | 10 | 0.001252s | 0.001271s | 0.001253s | byte equality observed |
| test6u.test | 10 | 0.001260s | 0.001303s | 0.001242s | byte equality observed |
| test7.test | 10 | 0.001291s | 0.001316s | 0.001265s | byte equality observed |
| test7u.test | 10 | 0.001280s | 0.001284s | 0.001220s | byte equality observed |
| test8.test | 10 | 0.001288s | 0.001275s | 0.001227s | byte equality observed |
| test8u.test | 10 | 0.001280s | 0.001281s | 0.001211s | byte equality observed |
| test9.test | 10 | 0.001258s | 0.001273s | 0.001243s | byte equality observed |
| test9u.test | 10 | 0.001269s | 0.001309s | 0.001253s | byte equality observed |
| test_actions.test | 10 | 0.001495s | 0.001560s | 0.001452s | byte equality observed |
| test_assert.test | 10 | 0.001336s | 0.001319s | 0.001311s | byte equality observed |
| test_assert_with_placeholder.test | 10 | 0.001270s | 0.001274s | 0.001226s | byte equality observed |
| test_cycles.test | 10 | 0.001295s | 0.001273s | 0.001271s | byte equality observed |
| test_dynamic.test | 10 | 0.001292s | 0.001250s | 0.001232s | byte equality observed |
| test_dynamic_grammar.test | 10 | 0.001337s | 0.001347s | 0.001291s | byte equality observed |
| test_format.test | 10 | 0.001322s | 0.001316s | 0.001289s | byte equality observed |
| test_non_char.test | 10 | 0.001281s | 0.001281s | 0.001278s | byte equality observed |
| test_skip.test | 10 | 0.001273s | 0.001264s | 0.001237s | byte equality observed |
| test_static.test | 10 | 0.001264s | 0.001219s | 0.001198s | byte equality observed |
| test_symbols.test | 10 | 0.001436s | 0.001448s | 0.001390s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52910826791).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
