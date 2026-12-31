# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 2.386922 | 16.109333 | 10.487331 | 0.008785 | 0.011450 | 0.007620 |
| regress_u.test | RUN | 2.454926 | 16.733441 | 10.908734 | 0.008829 | 0.011444 | 0.007945 |
| c_traits.test | RUN | 2.328773 | 16.044752 | 10.336586 | 0.006683 | 0.009964 | 0.006772 |
| c_traits_u.test | RUN | 2.433789 | 16.736568 | 10.816859 | 0.007232 | 0.009873 | 0.007037 |
| test1.test | RUN | 0.887971 | 4.084094 | 3.151222 | 0.002567 | 0.003159 | 0.002691 |
| test2.test | RUN | 1.118067 | 5.998296 | 4.535349 | 0.002582 | 0.003331 | 0.002861 |
| test3.test | RUN | 1.116291 | 5.969451 | 4.567012 | 0.002590 | 0.003239 | 0.002898 |
| test4.test | RUN | 0.983875 | 4.756265 | 3.731009 | 0.002827 | 0.003438 | 0.002930 |
| test5.test | RUN | 1.052826 | 5.223916 | 4.121825 | 0.002696 | 0.003403 | 0.002821 |
| test6.test | RUN | 0.936176 | 4.341343 | 3.436492 | 0.002354 | 0.003367 | 0.002846 |
| test7.test | RUN | 0.916022 | 4.469670 | 3.435465 | 0.002594 | 0.003434 | 0.002635 |
| test8.test | RUN | 0.900869 | 4.244655 | 3.324642 | 0.002391 | 0.003160 | 0.002749 |
| test9.test | RUN | 0.990018 | 4.653357 | 3.785730 | 0.002846 | 0.003195 | 0.002718 |
| test10.test | RUN | 0.983930 | 4.359896 | 3.520225 | 0.002510 | 0.002771 | 0.002866 |
| test11.test | RUN | 0.959714 | 4.259463 | 3.448435 | 0.002549 | 0.003069 | 0.002780 |
| test1u.test | RUN | 0.874324 | 4.006205 | 2.954149 | 0.002841 | 0.003273 | 0.002859 |
| test2u.test | RUN | 1.189423 | 5.750673 | 4.633501 | 0.003148 | 0.003202 | 0.002876 |
| test3u.test | RUN | 1.188012 | 5.970285 | 4.777825 | 0.002797 | 0.003205 | 0.002977 |
| test4u.test | RUN | 1.044764 | 4.623529 | 3.760859 | 0.003207 | 0.003077 | 0.002710 |
| test5u.test | RUN | 1.109786 | 5.127285 | 4.267676 | 0.002974 | 0.003330 | 0.002997 |
| test6u.test | RUN | 0.999268 | 4.242926 | 3.421622 | 0.002945 | 0.003163 | 0.002808 |
| test7u.test | RUN | 0.954188 | 4.390919 | 3.522619 | 0.002830 | 0.003085 | 0.002608 |
| test8u.test | RUN | 0.896876 | 4.143552 | 3.218644 | 0.002870 | 0.003256 | 0.002755 |
| test9u.test | RUN | 1.003959 | 4.519782 | 3.659462 | 0.003060 | 0.003258 | 0.002766 |
| test10u.test | RUN | 0.963288 | 4.355869 | 3.315261 | 0.003055 | 0.003344 | 0.002750 |
| test11u.test | RUN | 0.975103 | 4.331851 | 3.453379 | 0.002920 | 0.003133 | 0.002587 |
| misc1.test | RUN | 1.767282 | 11.263615 | 7.786136 | 0.003920 | 0.004007 | 0.003554 |
| misc2.test | RUN | 1.775814 | 10.452207 | 7.505968 | 0.003323 | 0.003445 | 0.003067 |
| test_format.test | RUN | 1.866326 | 12.820308 | 8.666075 | 0.003037 | 0.003180 | 0.002809 |
| test_cycles.test | RUN | 0.856117 | 3.868971 | 2.809048 | 0.003091 | 0.003330 | 0.002673 |
| test_non_char.test | RUN | 1.518575 | 9.013149 | 6.481282 | 0.002615 | 0.003419 | 0.002819 |
| test_static.test | RUN | 0.749581 | 3.366296 | 2.461047 | 0.002955 | 0.002832 | 0.002638 |
| test_actions.test | RUN | 1.835663 | 10.680882 | 7.981527 | 0.003628 | 0.004194 | 0.003757 |
| test_assert.test | RUN | 1.044945 | 4.612133 | 3.633256 | 0.002790 | 0.003409 | 0.003093 |
| test_assert_with_placeholder.test | RUN | 1.006966 | 4.098838 | 3.202087 | 0.003012 | 0.002909 | 0.002908 |
| test_symbols.test | RUN | 1.967437 | 10.763402 | 8.886390 | 0.003629 | 0.004045 | 0.003543 |
| test_dynamic.test | RUN | 1.240349 | 7.090611 | 5.216586 | 0.002978 | 0.003160 | 0.002838 |
| test_dynamic_grammar.test | RUN | 1.321139 | 7.619470 | 5.360263 | 0.002885 | 0.003117 | 0.002963 |
| test_skip.test | RUN | 1.490698 | 7.868432 | 6.074279 | 0.003090 | 0.003291 | 0.002536 |
| multiple_defs.test | LINK | 2.385324 | 14.076338 | 10.131815 | — | — | — |
| test_basic_regex.test | COMPILE | 0.490363 | 1.084337 | 1.328171 | — | — | — |
| test_match_results.test | COMPILE | 0.342188 | 0.790027 | 0.851414 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.332839 | 0.779956 | 0.851806 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.512874 | 1.264128 | 1.275212 | — | — | — |
| test_regex_constants.test | COMPILE | 0.029769 | 0.056517 | 0.050419 | — | — | — |
| test_regex_error.test | COMPILE | 0.190899 | 0.422627 | 0.475021 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.335166 | 0.778920 | 0.810785 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.499773 | 1.250456 | 1.120785 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.320296 | 0.782663 | 0.727327 | — | — | — |
| test_regex_traits.test | COMPILE | 0.200944 | 0.416738 | 0.434045 | — | — | — |
| test_sub_match.test | COMPILE | 0.165752 | 0.340114 | 0.335752 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.185×† | 1.244×, 1.125× | 1.046× |
| clang | 0.975×† | 1.032×, 0.918× | 1.013× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52977589836).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 4 | 0.004745s | 0.008344s | 0.004770s | byte equality observed |
| c_traits_u.test | 3 | 0.004848s | 0.008664s | 0.004821s | byte equality observed |
| misc1.test | 10 | 0.002054s | 0.002500s | 0.002012s | byte equality observed |
| misc2.test | 10 | 0.001849s | 0.002192s | 0.001802s | byte equality observed |
| regress.test | 3 | 0.005959s | 0.009716s | 0.005650s | byte equality observed |
| regress_u.test | 3 | 0.005821s | 0.009668s | 0.005872s | byte equality observed |
| test1.test | 10 | 0.001683s | 0.001945s | 0.001620s | byte equality observed |
| test10.test | 10 | 0.001623s | 0.001923s | 0.001582s | byte equality observed |
| test10u.test | 10 | 0.001706s | 0.001878s | 0.001591s | byte equality observed |
| test11.test | 10 | 0.001680s | 0.001849s | 0.001548s | byte equality observed |
| test11u.test | 10 | 0.001682s | 0.001878s | 0.001610s | byte equality observed |
| test1u.test | 10 | 0.001713s | 0.001895s | 0.001580s | byte equality observed |
| test2.test | 10 | 0.001736s | 0.001959s | 0.001663s | byte equality observed |
| test2u.test | 10 | 0.001768s | 0.001983s | 0.001676s | byte equality observed |
| test3.test | 10 | 0.001778s | 0.001976s | 0.001630s | byte equality observed |
| test3u.test | 10 | 0.001753s | 0.001979s | 0.001665s | byte equality observed |
| test4.test | 10 | 0.001718s | 0.001872s | 0.001628s | byte equality observed |
| test4u.test | 8 | 0.001721s | 0.001892s | 0.001617s | byte equality observed |
| test5.test | 8 | 0.001747s | 0.001965s | 0.001686s | byte equality observed |
| test5u.test | 8 | 0.001742s | 0.001938s | 0.001685s | byte equality observed |
| test6.test | 9 | 0.001751s | 0.001881s | 0.001646s | byte equality observed |
| test6u.test | 10 | 0.001784s | 0.001886s | 0.001711s | byte equality observed |
| test7.test | 10 | 0.001774s | 0.001887s | 0.001693s | byte equality observed |
| test7u.test | 10 | 0.001791s | 0.001907s | 0.001684s | byte equality observed |
| test8.test | 10 | 0.001793s | 0.001856s | 0.001716s | byte equality observed |
| test8u.test | 10 | 0.001784s | 0.001870s | 0.001697s | byte equality observed |
| test9.test | 10 | 0.001761s | 0.001853s | 0.001698s | byte equality observed |
| test9u.test | 10 | 0.001785s | 0.001917s | 0.001711s | byte equality observed |
| test_actions.test | 9 | 0.002325s | 0.002455s | 0.002234s | byte equality observed |
| test_assert.test | 10 | 0.001871s | 0.001955s | 0.001817s | byte equality observed |
| test_assert_with_placeholder.test | 10 | 0.001768s | 0.001859s | 0.001693s | byte equality observed |
| test_cycles.test | 10 | 0.001790s | 0.001886s | 0.001717s | byte equality observed |
| test_dynamic.test | 10 | 0.001773s | 0.001857s | 0.001724s | byte equality observed |
| test_dynamic_grammar.test | 10 | 0.001880s | 0.001974s | 0.001842s | byte equality observed |
| test_format.test | 10 | 0.001854s | 0.001936s | 0.001804s | byte equality observed |
| test_non_char.test | 10 | 0.001890s | 0.001931s | 0.001790s | byte equality observed |
| test_skip.test | 10 | 0.001790s | 0.001885s | 0.001686s | byte equality observed |
| test_static.test | 10 | 0.001698s | 0.001751s | 0.001649s | byte equality observed |
| test_symbols.test | 9 | 0.002248s | 0.002270s | 0.002057s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52977589836).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
