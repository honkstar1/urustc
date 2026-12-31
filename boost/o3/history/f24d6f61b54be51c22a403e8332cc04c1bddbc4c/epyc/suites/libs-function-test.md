# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.219546 | 1.201864 | 1.002071 | 0.001346 | 0.001327 | 0.001652 |
| function_test_no_rtti.test | RUN | 0.219882 | 1.183375 | 1.028358 | 0.001353 | 0.001779 | 0.001412 |
| function_n_test.test | RUN | 0.204760 | 0.985422 | 0.856517 | 0.001443 | 0.001713 | 0.001438 |
| allocator_test.test | RUN | 0.161668 | 0.545255 | 0.583183 | 0.001623 | 0.001639 | 0.001594 |
| stateless_test.test | RUN | 0.122476 | 0.309485 | 0.360909 | 0.001641 | 0.001366 | 0.001716 |
| lambda_test.test | RUN | 0.256508 | 0.741726 | 0.781869 | 0.001542 | 0.001786 | 0.001296 |
| function_test_fail1.test | COMPILE_FAIL | 0.091094 | 0.208184 | 0.248586 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.093569 | 0.202893 | 0.244292 | — | — | — |
| function_30.test | COMPILE | 0.096262 | 0.208499 | 0.258145 | — | — | — |
| function_30_repeat.test | COMPILE | 0.094637 | 0.226285 | 0.257790 | — | — | — |
| function_arith_cxx98.test | RUN | 0.128126 | 0.375783 | 0.400988 | 0.001701 | 0.001402 | 0.001687 |
| function_arith_portable.test | RUN | 0.124029 | 0.355084 | 0.383224 | 0.001383 | 0.001727 | 0.001667 |
| sum_avg_cxx98.test | RUN | 0.120881 | 0.316336 | 0.365952 | 0.001111 | 0.001668 | 0.001653 |
| sum_avg_portable.test | RUN | 0.121110 | 0.282880 | 0.316914 | 0.001531 | 0.001671 | 0.001653 |
| mem_fun_cxx98.test | RUN | 0.135544 | 0.434675 | 0.443216 | 0.001600 | 0.001588 | 0.001580 |
| mem_fun_portable.test | RUN | 0.138933 | 0.395382 | 0.405250 | 0.001280 | 0.001472 | 0.001599 |
| std_bind_cxx98.test | RUN | 0.124426 | 0.371790 | 0.399927 | 0.001377 | 0.001656 | 0.001655 |
| std_bind_portable.test | RUN | 0.125688 | 0.344257 | 0.378057 | 0.001569 | 0.001664 | 0.001713 |
| function_ref_cxx98.test | RUN | 0.121397 | 0.308802 | 0.354489 | 0.001468 | 0.001400 | 0.001692 |
| function_ref_portable.test | RUN | 0.117235 | 0.277979 | 0.323575 | 0.001605 | 0.001622 | 0.001555 |
| contains_test.test | RUN | 0.146351 | 0.587038 | 0.544805 | 0.001493 | 0.001638 | 0.001598 |
| contains2_test.test | RUN | 0.140609 | 0.432536 | 0.428199 | 0.001654 | 0.001446 | 0.001476 |
| nothrow_swap.test | RUN | 0.132965 | 0.395609 | 0.415246 | 0.001587 | 0.001482 | 0.001543 |
| rvalues_test.test | RUN | 0.148671 | 0.472184 | 0.474124 | 0.001529 | 0.001461 | 0.001662 |
| function_typeof_test.test | COMPILE | 0.098340 | 0.203648 | 0.240836 | — | — | — |
| result_arg_types_test.test | RUN | 0.136994 | 0.321866 | 0.432333 | 0.001350 | 0.001570 | 0.001615 |
| result_arg_n_types_test.test | RUN | 0.144039 | 0.339343 | 0.517646 | 0.001551 | 0.001825 | 0.001632 |
| test_bad_function_call_shared.test | RUN | 0.124540 | 0.289152 | 0.373164 | 0.001470 | 0.001782 | 0.001911 |
| test_bad_function_call_static.test | RUN | 0.125246 | 0.312652 | 0.364825 | 0.001402 | 0.001686 | 0.001540 |
| mixed_cxxstd_shared.test | RUN | 0.138954 | 0.374949 | 0.397021 | 0.001440 | 0.001720 | 0.001700 |
| mixed_cxxstd_static.test | RUN | 0.133534 | 0.375951 | 0.383921 | 0.001488 | 0.001483 | 0.001566 |
| mixed_cxxstd_shared_0x.test | RUN | 0.134306 | 0.380926 | 0.397667 | 0.001549 | 0.001928 | 0.001762 |
| mixed_cxxstd_static_0x.test | RUN | 0.125022 | 0.354732 | 0.391549 | 0.001508 | 0.001796 | 0.001380 |
| mixed_cxxstd_shared_14.test | RUN | 0.133839 | 0.359201 | 0.382713 | 0.001890 | 0.001815 | 0.001641 |
| mixed_cxxstd_static_14.test | RUN | 0.134003 | 0.363390 | 0.384257 | 0.001518 | 0.001634 | 0.001618 |
| return_function_shared.test | RUN | 0.139312 | 0.373963 | 0.377968 | 0.001782 | 0.001910 | 0.001920 |
| return_function_static.test | RUN | 0.138222 | 0.373913 | 0.375621 | 0.001496 | 0.001706 | 0.001412 |
| return_function_shared_0x.test | RUN | 0.137504 | 0.392142 | 0.390292 | 0.001614 | 0.001550 | 0.001443 |
| return_function_static_0x.test | RUN | 0.134706 | 0.378947 | 0.399107 | 0.001628 | 0.001680 | 0.001668 |
| return_function_shared_14.test | RUN | 0.136257 | 0.381111 | 0.397316 | 0.001462 | 0.001613 | 0.001879 |
| return_function_static_14.test | RUN | 0.127688 | 0.370529 | 0.395218 | 0.001383 | 0.001807 | 0.001711 |
| quick.test | RUN | 0.131724 | 0.372673 | 0.384467 | 0.001567 | 0.001735 | 0.001700 |
| issue_42.test | COMPILE | 0.104560 | 0.241712 | 0.263300 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.170290 | 0.503407 | 0.576849 | 0.001215 | 0.001559 | 0.001455 |
| contains_test_no_rtti.test | RUN | 0.150579 | 0.563427 | 0.538529 | 0.001236 | 0.001560 | 0.001410 |
| contains2_test_no_rtti.test | RUN | 0.136206 | 0.409712 | 0.430010 | 0.001550 | 0.001378 | 0.001408 |
| contains3_test.test | RUN | 0.139533 | 0.329467 | 0.384555 | 0.001280 | 0.001630 | 0.001337 |
| contains3_test_no_rtti.test | RUN | 0.103624 | 0.259440 | 0.247447 | 0.001243 | 0.001233 | 0.001204 |
| issue_53.test | COMPILE | 0.093089 | 0.181142 | 0.189905 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.074×† | 1.162×, 0.986× | 1.002× |
| clang | 1.001×† | 0.974×, 1.028× | 1.041× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52977589836).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.000881s | 0.000904s | 0.000841s | byte equality observed |
| contains2_test.test | 10 | 0.000889s | 0.000910s | 0.000876s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.000882s | 0.000886s | 0.000900s | byte equality observed |
| contains3_test.test | 10 | 0.000887s | 0.000895s | 0.000854s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.000874s | 0.000898s | 0.000883s | byte equality observed |
| contains_test.test | 10 | 0.000880s | 0.000935s | 0.000880s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.000872s | 0.000937s | 0.000879s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.000875s | 0.000938s | 0.000886s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.000884s | 0.000938s | 0.000893s | byte equality observed |
| function_arith_portable.test | 10 | 0.000897s | 0.000923s | 0.000880s | byte equality observed |
| function_n_test.test | 10 | 0.000878s | 0.000918s | 0.000852s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.000852s | 0.000901s | 0.000834s | byte equality observed |
| function_ref_portable.test | 10 | 0.000844s | 0.000910s | 0.000831s | byte equality observed |
| function_test.test | 10 | 0.000893s | 0.000958s | 0.000907s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.000907s | 0.000960s | 0.000906s | byte equality observed |
| lambda_test.test | 10 | 0.000888s | 0.000911s | 0.000870s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.000865s | 0.000922s | 0.000865s | byte equality observed |
| mem_fun_portable.test | 10 | 0.000868s | 0.000914s | 0.000851s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.000936s | 0.001033s | 0.000961s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.000937s | 0.000991s | 0.000935s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.000940s | 0.000970s | 0.000934s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.000850s | 0.000893s | 0.000879s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.000869s | 0.000880s | 0.000859s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.000862s | 0.000885s | 0.000845s | byte equality observed |
| nothrow_swap.test | 10 | 0.000860s | 0.000912s | 0.000850s | byte equality observed |
| quick.test | 10 | 0.000865s | 0.000910s | 0.000842s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.000858s | 0.000900s | 0.000870s | byte equality observed |
| result_arg_types_test.test | 10 | 0.000847s | 0.000896s | 0.000838s | byte equality observed |
| return_function_shared.test | 10 | 0.000927s | 0.000997s | 0.000951s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.000938s | 0.000999s | 0.000919s | byte equality observed |
| return_function_shared_14.test | 10 | 0.000927s | 0.000993s | 0.000937s | byte equality observed |
| return_function_static.test | 10 | 0.000851s | 0.000904s | 0.000858s | byte equality observed |
| return_function_static_0x.test | 10 | 0.000860s | 0.000897s | 0.000877s | byte equality observed |
| return_function_static_14.test | 10 | 0.000858s | 0.000922s | 0.000859s | byte equality observed |
| rvalues_test.test | 10 | 0.000864s | 0.000928s | 0.000869s | byte equality observed |
| stateless_test.test | 10 | 0.000839s | 0.000918s | 0.000848s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.000849s | 0.000874s | 0.000834s | byte equality observed |
| std_bind_portable.test | 10 | 0.000844s | 0.000892s | 0.000844s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.000846s | 0.000872s | 0.000826s | byte equality observed |
| sum_avg_portable.test | 10 | 0.000833s | 0.000881s | 0.000837s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.000959s | 0.001019s | 0.000961s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.000889s | 0.000938s | 0.000858s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52977589836).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
