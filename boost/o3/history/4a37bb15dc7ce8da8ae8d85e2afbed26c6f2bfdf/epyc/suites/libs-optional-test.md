# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.333360 | 2.007987 | 1.395305 | 0.002030 | 0.002221 | 0.002286 |
| optional_test_assign.test | RUN | 0.181561 | 0.437817 | 0.677250 | 0.002000 | 0.001913 | 0.002137 |
| optional_test_swap.test | RUN | 0.192105 | 0.538971 | 0.731849 | 0.001787 | 0.002081 | 0.001900 |
| optional_test_constexpr.test | COMPILE | 0.128057 | 0.298462 | 0.436018 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.189003 | 0.725506 | 0.678282 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.125396 | 0.289577 | 0.416869 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.212162 | 0.570844 | 0.834487 | 0.001974 | 0.002128 | 0.002000 |
| optional_test_constructors.test | RUN | 0.423156 | 2.063704 | 2.031199 | 0.002106 | 0.001654 | 0.002047 |
| optional_test_convert_from_T.test | RUN | 0.195126 | 0.444553 | 0.715592 | 0.001851 | 0.002014 | 0.001656 |
| optional_test_convert_assign.test | RUN | 0.192723 | 0.442647 | 0.686089 | 0.001712 | 0.001806 | 0.001795 |
| optional_test_empty_braces.test | RUN | 0.183740 | 0.430094 | 0.719841 | 0.001936 | 0.002079 | 0.002088 |
| optional_test_make_optional.test | RUN | 0.247122 | 0.667186 | 1.055705 | 0.002169 | 0.002004 | 0.002116 |
| optional_test_flat_map.test | RUN | 0.280563 | 0.759139 | 1.146853 | 0.002105 | 0.001766 | 0.002095 |
| optional_test_hash.test | RUN | 0.235805 | 0.628620 | 0.842901 | 0.001824 | 0.001811 | 0.002096 |
| optional_test_map.test | RUN | 0.273300 | 0.750948 | 1.201301 | 0.001675 | 0.001872 | 0.001798 |
| optional_test_tie.test | RUN | 0.205756 | 0.508490 | 0.718368 | 0.002047 | 0.001839 | 0.001714 |
| optional_test_ranges_find.test | RUN | 0.179582 | 0.422413 | 0.644787 | 0.001850 | 0.001780 | 0.001605 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.248169 | 1.228957 | 0.966472 | 0.002056 | 0.001345 | 0.002084 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.198177 | 0.524749 | 0.706839 | 0.002092 | 0.001846 | 0.001916 |
| optional_test_ref_assign_const_int.test | RUN | 0.198008 | 0.549535 | 0.673109 | 0.001791 | 0.001823 | 0.001985 |
| optional_test_ref_converting_ctor.test | RUN | 0.231276 | 0.767693 | 0.796243 | 0.001934 | 0.002094 | 0.001997 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.189929 | 0.512368 | 0.655342 | 0.001772 | 0.002007 | 0.002069 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.189297 | 0.477814 | 0.649217 | 0.001891 | 0.001578 | 0.001818 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.190141 | 0.451046 | 0.683637 | 0.001863 | 0.001726 | 0.001964 |
| optional_test_ref_portable_minimum.test | RUN | 0.742440 | 2.437285 | 2.419247 | 0.002028 | 0.001968 | 0.001873 |
| optional_test_ref_move.test | RUN | 0.208441 | 0.480889 | 0.663875 | 0.002023 | 0.001887 | 0.001971 |
| optional_test_ref_to_val.test | RUN | 0.249562 | 0.970192 | 1.032171 | 0.002098 | 0.001837 | 0.001794 |
| optional_test_inplace_factory.test | RUN | 0.249545 | 0.895252 | 0.849322 | 0.001724 | 0.001844 | 0.002051 |
| optional_test_io.test | RUN | 0.234421 | 0.976646 | 0.878494 | 0.001946 | 0.001820 | 0.002112 |
| optional_test_move.test | RUN | 0.210564 | 0.679594 | 0.741499 | 0.001851 | 0.002139 | 0.002024 |
| optional_test_noexcept_move.test | RUN | 0.139706 | 0.295975 | 0.400746 | 0.000843 | 0.000741 | 0.001994 |
| optional_test_cmp_none.test | RUN | 0.191824 | 0.473277 | 0.675960 | 0.002200 | 0.002077 | 0.002050 |
| optional_test_value_access.test | RUN | 0.231057 | 0.782713 | 0.865401 | 0.001984 | 0.002116 | 0.002109 |
| optional_test_emplace.test | RUN | 0.219835 | 0.782014 | 0.883419 | 0.002136 | 0.001884 | 0.001922 |
| optional_test_minimum_requirements.test | RUN | 0.213907 | 0.598987 | 0.800848 | 0.002134 | 0.002006 | 0.002140 |
| optional_test_msvc_bug_workaround.test | RUN | 0.178958 | 0.440962 | 0.649503 | 0.002110 | 0.001705 | 0.002154 |
| optional_test_member_T.test | RUN | 0.181069 | 0.423958 | 0.652440 | 0.001930 | 0.001839 | 0.002168 |
| optional_test_tc_base.test | RUN | 0.190596 | 0.440877 | 0.653751 | 0.001766 | 0.001928 | 0.001918 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.131220 | 0.306600 | 0.473706 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.134070 | 0.298537 | 0.411671 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.123082 | 0.275263 | 0.381156 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.164577 | 0.379356 | 0.633633 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.123395 | 0.284002 | 0.404081 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.124310 | 0.288672 | 0.421398 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.126011 | 0.278883 | 0.412332 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.122328 | 0.272308 | 0.403777 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.121825 | 0.282733 | 0.410721 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.124098 | 0.282973 | 0.394360 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.124372 | 0.283533 | 0.401385 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.204622 | 0.439727 | 0.674657 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.203170 | 0.436947 | 0.693522 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.121944 | 0.275818 | 0.401872 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.124868 | 0.282691 | 0.419551 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.122476 | 0.270376 | 0.375837 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.123400 | 0.274450 | 0.394560 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.124579 | 0.275033 | 0.394567 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.125342 | 0.281971 | 0.402305 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.124023 | 0.273712 | 0.400964 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.123004 | 0.274085 | 0.390240 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.121238 | 0.270435 | 0.390167 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.120947 | 0.279606 | 0.397543 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.168850 | 0.354039 | 0.592597 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.133620 | 0.303555 | 0.482574 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.127474 | 0.277193 | 0.426675 | — | — | — |
| optional_test_static_properties.test | RUN | 0.293581 | 0.632222 | 1.066465 | 0.002056 | 0.002109 | 0.002023 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.130998 | 0.301949 | 0.433798 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.135652 | 0.309136 | 0.458945 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.127621 | 0.297486 | 0.438819 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.146990 | 0.368082 | 0.570290 | 0.001853 | 0.001968 | 0.001876 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.154354 | 0.362021 | 0.557442 | 0.001634 | 0.001698 | 0.001696 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.150712 | 0.356713 | 0.528218 | 0.001840 | 0.001894 | 0.001849 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.148447 | 0.368583 | 0.548132 | 0.001981 | 0.001446 | 0.002092 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.128747 | 0.272495 | 0.357895 | 0.001521 | 0.001466 | 0.001451 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.062710 | 0.257317 | 0.384240 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.995× | 0.998×, 0.992× | 0.993× |
| clang | 1.003× | 1.004×, 1.003× | 1.003× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52942221194).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.001275s | 0.001257s | 0.001268s | byte equality observed |
| optional_test_assign.test | 10 | 0.001220s | 0.001211s | 0.001227s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.001223s | 0.001196s | 0.001187s | byte equality observed |
| optional_test_constructors.test | 10 | 0.001228s | 0.001192s | 0.001185s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.001211s | 0.001211s | 0.001188s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.001213s | 0.001188s | 0.001192s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.001208s | 0.001197s | 0.001214s | byte equality observed |
| optional_test_emplace.test | 10 | 0.001240s | 0.001255s | 0.001184s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.001215s | 0.001188s | 0.001209s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.001196s | 0.001196s | 0.001171s | byte equality observed |
| optional_test_hash.test | 10 | 0.001207s | 0.001214s | 0.001173s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.001241s | 0.001199s | 0.001204s | byte equality observed |
| optional_test_io.test | 10 | 0.001212s | 0.001259s | 0.001180s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.001202s | 0.001226s | 0.001226s | byte equality observed |
| optional_test_map.test | 10 | 0.001233s | 0.001205s | 0.001246s | byte equality observed |
| optional_test_member_T.test | 10 | 0.001229s | 0.001202s | 0.001177s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.001231s | 0.001260s | 0.001240s | byte equality observed |
| optional_test_move.test | 10 | 0.001226s | 0.001209s | 0.001143s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.001191s | 0.001209s | 0.001218s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000573s | 0.000569s | 0.001194s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.001194s | 0.001245s | 0.001148s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.001212s | 0.001205s | 0.001243s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.001178s | 0.001180s | 0.001183s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.001184s | 0.001207s | 0.001158s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.001202s | 0.001184s | 0.001173s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.001191s | 0.001186s | 0.001191s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.001205s | 0.001191s | 0.001198s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.001185s | 0.001226s | 0.001189s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.001208s | 0.001206s | 0.001214s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.001259s | 0.001241s | 0.001246s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.001219s | 0.001267s | 0.001262s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.001240s | 0.001183s | 0.001192s | byte equality observed |
| optional_test_swap.test | 10 | 0.001213s | 0.001232s | 0.001211s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.001216s | 0.001220s | 0.001187s | byte equality observed |
| optional_test_tie.test | 10 | 0.001205s | 0.001198s | 0.001168s | byte equality observed |
| optional_test_value_access.test | 9 | 0.001218s | 0.001190s | 0.001190s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.001171s | 0.001144s | 0.001212s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.001182s | 0.001180s | 0.001157s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.001162s | 0.001167s | 0.001195s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52942221194).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
