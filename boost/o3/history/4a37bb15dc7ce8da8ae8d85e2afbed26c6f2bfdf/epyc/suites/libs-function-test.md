# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.395354 | 2.053834 | 1.978309 | 0.001873 | 0.002050 | 0.001750 |
| function_test_no_rtti.test | RUN | 0.389231 | 2.034706 | 1.965172 | 0.001842 | 0.002304 | 0.001996 |
| function_n_test.test | RUN | 0.365271 | 1.681496 | 1.650685 | 0.001812 | 0.001970 | 0.001938 |
| allocator_test.test | RUN | 0.285311 | 0.940004 | 1.157180 | 0.002022 | 0.002110 | 0.001944 |
| stateless_test.test | RUN | 0.226883 | 0.529709 | 0.743367 | 0.002036 | 0.002098 | 0.001952 |
| lambda_test.test | RUN | 0.465447 | 1.285295 | 1.630698 | 0.001887 | 0.002112 | 0.001903 |
| function_test_fail1.test | COMPILE_FAIL | 0.164445 | 0.362268 | 0.525701 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.176438 | 0.373495 | 0.557517 | — | — | — |
| function_30.test | COMPILE | 0.179422 | 0.390211 | 0.541035 | — | — | — |
| function_30_repeat.test | COMPILE | 0.175981 | 0.393236 | 0.571359 | — | — | — |
| function_arith_cxx98.test | RUN | 0.227349 | 0.641047 | 0.826241 | 0.001806 | 0.002268 | 0.001640 |
| function_arith_portable.test | RUN | 0.223478 | 0.600619 | 0.789126 | 0.001910 | 0.001954 | 0.001693 |
| sum_avg_cxx98.test | RUN | 0.213707 | 0.550296 | 0.726616 | 0.001800 | 0.001678 | 0.001961 |
| sum_avg_portable.test | RUN | 0.211990 | 0.482996 | 0.714320 | 0.001940 | 0.002160 | 0.002013 |
| mem_fun_cxx98.test | RUN | 0.244812 | 0.733866 | 0.939399 | 0.001852 | 0.001930 | 0.001757 |
| mem_fun_portable.test | RUN | 0.248993 | 0.675674 | 0.881519 | 0.001845 | 0.001525 | 0.001626 |
| std_bind_cxx98.test | RUN | 0.226144 | 0.611425 | 0.789232 | 0.001684 | 0.001707 | 0.001912 |
| std_bind_portable.test | RUN | 0.231351 | 0.571375 | 0.760847 | 0.001877 | 0.002277 | 0.001851 |
| function_ref_cxx98.test | RUN | 0.218814 | 0.528593 | 0.770029 | 0.001885 | 0.002082 | 0.001659 |
| function_ref_portable.test | RUN | 0.214928 | 0.493271 | 0.733911 | 0.001828 | 0.001760 | 0.001581 |
| contains_test.test | RUN | 0.275049 | 0.979733 | 1.100171 | 0.001812 | 0.002094 | 0.001619 |
| contains2_test.test | RUN | 0.234536 | 0.715578 | 0.891431 | 0.001756 | 0.002066 | 0.001712 |
| nothrow_swap.test | RUN | 0.234234 | 0.676020 | 0.842302 | 0.001844 | 0.002084 | 0.001912 |
| rvalues_test.test | RUN | 0.257719 | 0.806453 | 0.968485 | 0.001940 | 0.002083 | 0.001787 |
| function_typeof_test.test | COMPILE | 0.172482 | 0.378009 | 0.493007 | — | — | — |
| result_arg_types_test.test | RUN | 0.242758 | 0.590313 | 0.867639 | 0.001668 | 0.002148 | 0.001953 |
| result_arg_n_types_test.test | RUN | 0.262079 | 0.637475 | 1.050487 | 0.001984 | 0.002206 | 0.001964 |
| test_bad_function_call_shared.test | RUN | 0.214065 | 0.538242 | 0.793662 | 0.001812 | 0.002226 | 0.002224 |
| test_bad_function_call_static.test | RUN | 0.221202 | 0.526341 | 0.744129 | 0.001990 | 0.001949 | 0.002068 |
| mixed_cxxstd_shared.test | RUN | 0.236946 | 0.615846 | 0.853204 | 0.001969 | 0.002250 | 0.002319 |
| mixed_cxxstd_static.test | RUN | 0.227582 | 0.646285 | 0.867337 | 0.001743 | 0.002104 | 0.001938 |
| mixed_cxxstd_shared_0x.test | RUN | 0.229550 | 0.609166 | 0.804307 | 0.002210 | 0.002469 | 0.002322 |
| mixed_cxxstd_static_0x.test | RUN | 0.235728 | 0.622801 | 0.802898 | 0.001530 | 0.002286 | 0.002028 |
| mixed_cxxstd_shared_14.test | RUN | 0.236779 | 0.603435 | 0.869491 | 0.001950 | 0.002322 | 0.002357 |
| mixed_cxxstd_static_14.test | RUN | 0.223997 | 0.623977 | 0.834930 | 0.001957 | 0.002187 | 0.002033 |
| return_function_shared.test | RUN | 0.225185 | 0.616239 | 0.811145 | 0.001870 | 0.002392 | 0.001992 |
| return_function_static.test | RUN | 0.232292 | 0.621860 | 0.818979 | 0.001884 | 0.002112 | 0.001968 |
| return_function_shared_0x.test | RUN | 0.235885 | 0.624830 | 0.844588 | 0.002090 | 0.002381 | 0.002394 |
| return_function_static_0x.test | RUN | 0.224177 | 0.607828 | 0.844463 | 0.002044 | 0.002184 | 0.002147 |
| return_function_shared_14.test | RUN | 0.223499 | 0.622194 | 0.828818 | 0.002158 | 0.002076 | 0.002392 |
| return_function_static_14.test | RUN | 0.225446 | 0.625729 | 0.838596 | 0.001708 | 0.002164 | 0.002090 |
| quick.test | RUN | 0.220882 | 0.637751 | 0.796424 | 0.001815 | 0.002146 | 0.001998 |
| issue_42.test | COMPILE | 0.174547 | 0.416675 | 0.563300 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.306417 | 0.864841 | 1.215773 | 0.001770 | 0.002220 | 0.002072 |
| contains_test_no_rtti.test | RUN | 0.276263 | 0.942007 | 1.176026 | 0.001943 | 0.001998 | 0.001755 |
| contains2_test_no_rtti.test | RUN | 0.253672 | 0.729087 | 0.910278 | 0.001873 | 0.002126 | 0.001618 |
| contains3_test.test | RUN | 0.235103 | 0.589516 | 0.814067 | 0.001746 | 0.002055 | 0.001860 |
| contains3_test_no_rtti.test | RUN | 0.140710 | 0.444805 | 0.541348 | 0.001376 | 0.001616 | 0.001514 |
| issue_53.test | COMPILE | 0.119542 | 0.290963 | 0.398550 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.016× | 1.012×, 1.019× | 1.007× |
| clang | 0.990× | 0.997×, 0.983× | 0.989× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52942221194).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.001115s | 0.001111s | 0.001080s | byte equality observed |
| contains2_test.test | 10 | 0.001113s | 0.001113s | 0.001073s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.001107s | 0.001110s | 0.001075s | byte equality observed |
| contains3_test.test | 10 | 0.001102s | 0.001094s | 0.001068s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.001101s | 0.001105s | 0.001082s | byte equality observed |
| contains_test.test | 10 | 0.001115s | 0.001127s | 0.001164s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.001106s | 0.001128s | 0.001166s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.001166s | 0.001167s | 0.001205s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.001213s | 0.001269s | 0.001256s | byte equality observed |
| function_arith_portable.test | 10 | 0.001227s | 0.001254s | 0.001264s | byte equality observed |
| function_n_test.test | 10 | 0.001243s | 0.001211s | 0.001206s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.001138s | 0.001161s | 0.001221s | byte equality observed |
| function_ref_portable.test | 10 | 0.001155s | 0.001133s | 0.001144s | byte equality observed |
| function_test.test | 10 | 0.001251s | 0.001251s | 0.001226s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.001263s | 0.001318s | 0.001292s | byte equality observed |
| lambda_test.test | 10 | 0.001240s | 0.001248s | 0.001245s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.001189s | 0.001235s | 0.001213s | byte equality observed |
| mem_fun_portable.test | 10 | 0.001184s | 0.001230s | 0.001173s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.001296s | 0.001333s | 0.001277s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.001363s | 0.001325s | 0.001278s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.001295s | 0.001298s | 0.001315s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.001186s | 0.001262s | 0.001158s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.001216s | 0.001172s | 0.001214s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.001237s | 0.001255s | 0.001194s | byte equality observed |
| nothrow_swap.test | 10 | 0.001221s | 0.001192s | 0.001220s | byte equality observed |
| quick.test | 10 | 0.001219s | 0.001269s | 0.001216s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.001202s | 0.001238s | 0.001202s | byte equality observed |
| result_arg_types_test.test | 10 | 0.001233s | 0.001210s | 0.001223s | byte equality observed |
| return_function_shared.test | 10 | 0.001296s | 0.001327s | 0.001306s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.001278s | 0.001301s | 0.001263s | byte equality observed |
| return_function_shared_14.test | 10 | 0.001301s | 0.001319s | 0.001298s | byte equality observed |
| return_function_static.test | 10 | 0.001179s | 0.001234s | 0.001142s | byte equality observed |
| return_function_static_0x.test | 10 | 0.001178s | 0.001207s | 0.001166s | byte equality observed |
| return_function_static_14.test | 10 | 0.001176s | 0.001200s | 0.001179s | byte equality observed |
| rvalues_test.test | 10 | 0.001228s | 0.001177s | 0.001213s | byte equality observed |
| stateless_test.test | 10 | 0.001206s | 0.001200s | 0.001198s | byte equality observed |
| std_bind_cxx98.test | 9 | 0.001234s | 0.001161s | 0.001146s | byte equality observed |
| std_bind_portable.test | 9 | 0.001191s | 0.001223s | 0.001211s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.001179s | 0.001160s | 0.001173s | byte equality observed |
| sum_avg_portable.test | 10 | 0.001146s | 0.001161s | 0.001200s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.001320s | 0.001292s | 0.001336s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.001209s | 0.001225s | 0.001229s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52942221194).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
