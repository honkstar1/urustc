# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.302575 | 1.478373 | 1.395888 | 0.001679 | 0.001616 | 0.001560 |
| function_test_no_rtti.test | RUN | 0.299358 | 1.469635 | 1.371978 | 0.001702 | 0.001752 | 0.001518 |
| function_n_test.test | RUN | 0.271281 | 1.224142 | 1.180175 | 0.001715 | 0.001800 | 0.001614 |
| allocator_test.test | RUN | 0.216054 | 0.702835 | 0.805978 | 0.001787 | 0.001751 | 0.001751 |
| stateless_test.test | RUN | 0.175967 | 0.381071 | 0.524415 | 0.001856 | 0.001539 | 0.001866 |
| lambda_test.test | RUN | 0.364916 | 0.916693 | 1.120941 | 0.001882 | 0.001536 | 0.001766 |
| function_test_fail1.test | COMPILE_FAIL | 0.128542 | 0.252605 | 0.381399 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.130911 | 0.270725 | 0.373210 | — | — | — |
| function_30.test | COMPILE | 0.134830 | 0.269031 | 0.393756 | — | — | — |
| function_30_repeat.test | COMPILE | 0.139289 | 0.274786 | 0.386842 | — | — | — |
| function_arith_cxx98.test | RUN | 0.181090 | 0.456346 | 0.573773 | 0.001636 | 0.001484 | 0.001870 |
| function_arith_portable.test | RUN | 0.172023 | 0.428608 | 0.511108 | 0.001720 | 0.001752 | 0.001937 |
| sum_avg_cxx98.test | RUN | 0.169321 | 0.383525 | 0.491639 | 0.001712 | 0.001598 | 0.001831 |
| sum_avg_portable.test | RUN | 0.161325 | 0.351333 | 0.481875 | 0.001788 | 0.001790 | 0.001878 |
| mem_fun_cxx98.test | RUN | 0.192950 | 0.529940 | 0.591043 | 0.001860 | 0.001508 | 0.001790 |
| mem_fun_portable.test | RUN | 0.182095 | 0.475056 | 0.586553 | 0.001800 | 0.001666 | 0.001611 |
| std_bind_cxx98.test | RUN | 0.175217 | 0.440733 | 0.534069 | 0.001596 | 0.001520 | 0.001876 |
| std_bind_portable.test | RUN | 0.170886 | 0.410518 | 0.489026 | 0.001811 | 0.001498 | 0.001864 |
| function_ref_cxx98.test | RUN | 0.173729 | 0.373533 | 0.483778 | 0.001806 | 0.001504 | 0.001493 |
| function_ref_portable.test | RUN | 0.170297 | 0.344515 | 0.467092 | 0.001561 | 0.001375 | 0.001871 |
| contains_test.test | RUN | 0.206467 | 0.612297 | 0.762352 | 0.001630 | 0.001917 | 0.001974 |
| contains2_test.test | RUN | 0.180554 | 0.501033 | 0.586109 | 0.001834 | 0.001482 | 0.001683 |
| nothrow_swap.test | RUN | 0.178019 | 0.486132 | 0.549447 | 0.001690 | 0.001494 | 0.001871 |
| rvalues_test.test | RUN | 0.197601 | 0.592287 | 0.658131 | 0.001806 | 0.001747 | 0.001692 |
| function_typeof_test.test | COMPILE | 0.132159 | 0.286980 | 0.372660 | — | — | — |
| result_arg_types_test.test | RUN | 0.178245 | 0.412688 | 0.629175 | 0.001660 | 0.001648 | 0.001803 |
| result_arg_n_types_test.test | RUN | 0.198097 | 0.449302 | 0.697068 | 0.001755 | 0.001835 | 0.001881 |
| test_bad_function_call_shared.test | RUN | 0.162754 | 0.380674 | 0.528829 | 0.001460 | 0.001791 | 0.002167 |
| test_bad_function_call_static.test | RUN | 0.166525 | 0.358187 | 0.504909 | 0.001537 | 0.001691 | 0.001806 |
| mixed_cxxstd_shared.test | RUN | 0.179413 | 0.438759 | 0.559719 | 0.001960 | 0.002106 | 0.001957 |
| mixed_cxxstd_static.test | RUN | 0.176936 | 0.451128 | 0.594053 | 0.001780 | 0.001572 | 0.001974 |
| mixed_cxxstd_shared_0x.test | RUN | 0.174392 | 0.470665 | 0.603486 | 0.001782 | 0.001977 | 0.001958 |
| mixed_cxxstd_static_0x.test | RUN | 0.170868 | 0.442426 | 0.552057 | 0.001587 | 0.001740 | 0.001772 |
| mixed_cxxstd_shared_14.test | RUN | 0.180512 | 0.454935 | 0.597820 | 0.001993 | 0.002028 | 0.001893 |
| mixed_cxxstd_static_14.test | RUN | 0.175138 | 0.441903 | 0.594957 | 0.001608 | 0.001623 | 0.001439 |
| return_function_shared.test | RUN | 0.173475 | 0.449086 | 0.587865 | 0.001930 | 0.001837 | 0.002090 |
| return_function_static.test | RUN | 0.167355 | 0.445381 | 0.589556 | 0.001875 | 0.002024 | 0.001904 |
| return_function_shared_0x.test | RUN | 0.175827 | 0.457548 | 0.587744 | 0.001672 | 0.001878 | 0.002158 |
| return_function_static_0x.test | RUN | 0.167131 | 0.460591 | 0.537719 | 0.001757 | 0.001726 | 0.001643 |
| return_function_shared_14.test | RUN | 0.172826 | 0.443706 | 0.580996 | 0.001752 | 0.001987 | 0.002020 |
| return_function_static_14.test | RUN | 0.170874 | 0.444094 | 0.584648 | 0.001489 | 0.001808 | 0.001961 |
| quick.test | RUN | 0.177844 | 0.434198 | 0.571544 | 0.001792 | 0.001694 | 0.001909 |
| issue_42.test | COMPILE | 0.139160 | 0.295636 | 0.357241 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.224090 | 0.620675 | 0.858231 | 0.001757 | 0.001734 | 0.001525 |
| contains_test_no_rtti.test | RUN | 0.204625 | 0.689280 | 0.783189 | 0.001606 | 0.001644 | 0.001673 |
| contains2_test_no_rtti.test | RUN | 0.182634 | 0.503923 | 0.628304 | 0.001710 | 0.001385 | 0.001842 |
| contains3_test.test | RUN | 0.170797 | 0.415305 | 0.571413 | 0.001648 | 0.001752 | 0.001385 |
| contains3_test_no_rtti.test | RUN | 0.116420 | 0.326976 | 0.376244 | 0.001426 | 0.001246 | 0.001361 |
| issue_53.test | COMPILE | 0.101791 | 0.218947 | 0.274636 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.998× | 0.996×, 0.999× | 1.005× |
| clang | 0.994× | 1.006×, 0.982× | 1.028× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53202787784).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.000996s | 0.000990s | 0.000996s | byte equality observed |
| contains2_test.test | 10 | 0.000997s | 0.001014s | 0.001022s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.001008s | 0.001039s | 0.001034s | byte equality observed |
| contains3_test.test | 10 | 0.001024s | 0.001018s | 0.001008s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.000996s | 0.000993s | 0.000997s | byte equality observed |
| contains_test.test | 10 | 0.001014s | 0.000990s | 0.001006s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.001009s | 0.001008s | 0.000995s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.001007s | 0.001043s | 0.001066s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.001042s | 0.001028s | 0.001026s | byte equality observed |
| function_arith_portable.test | 10 | 0.001022s | 0.001023s | 0.001002s | byte equality observed |
| function_n_test.test | 10 | 0.001047s | 0.001003s | 0.000989s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.000981s | 0.000973s | 0.000971s | byte equality observed |
| function_ref_portable.test | 10 | 0.000996s | 0.000970s | 0.000966s | byte equality observed |
| function_test.test | 10 | 0.001068s | 0.001071s | 0.001060s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.001082s | 0.001090s | 0.001050s | byte equality observed |
| lambda_test.test | 10 | 0.001003s | 0.001024s | 0.000990s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.001002s | 0.001040s | 0.000995s | byte equality observed |
| mem_fun_portable.test | 10 | 0.001023s | 0.001026s | 0.001026s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.001095s | 0.001077s | 0.001107s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.001111s | 0.001075s | 0.001100s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.001119s | 0.001095s | 0.001088s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.001024s | 0.001021s | 0.000986s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.001021s | 0.001015s | 0.000993s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.001012s | 0.001007s | 0.000986s | byte equality observed |
| nothrow_swap.test | 10 | 0.001021s | 0.000980s | 0.001041s | byte equality observed |
| quick.test | 10 | 0.001019s | 0.001026s | 0.000995s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.001024s | 0.001011s | 0.001039s | byte equality observed |
| result_arg_types_test.test | 10 | 0.001003s | 0.001017s | 0.000967s | byte equality observed |
| return_function_shared.test | 10 | 0.001092s | 0.001115s | 0.001089s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.001115s | 0.001106s | 0.001124s | byte equality observed |
| return_function_shared_14.test | 10 | 0.001113s | 0.001109s | 0.001054s | byte equality observed |
| return_function_static.test | 10 | 0.001030s | 0.001068s | 0.001020s | byte equality observed |
| return_function_static_0x.test | 10 | 0.001024s | 0.001074s | 0.000991s | byte equality observed |
| return_function_static_14.test | 10 | 0.001022s | 0.001005s | 0.001007s | byte equality observed |
| rvalues_test.test | 10 | 0.001012s | 0.001047s | 0.001013s | byte equality observed |
| stateless_test.test | 10 | 0.001000s | 0.000999s | 0.000993s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.001001s | 0.001048s | 0.000987s | byte equality observed |
| std_bind_portable.test | 10 | 0.000997s | 0.001013s | 0.000988s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.001016s | 0.000987s | 0.000968s | byte equality observed |
| sum_avg_portable.test | 10 | 0.000990s | 0.001005s | 0.001005s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.001135s | 0.001112s | 0.001129s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.001029s | 0.001056s | 0.001051s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53202787784).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
