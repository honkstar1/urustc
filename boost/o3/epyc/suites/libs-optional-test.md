# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.253783 | 1.528018 | 0.938685 | 0.001766 | 0.001896 | 0.001930 |
| optional_test_assign.test | RUN | 0.136258 | 0.329480 | 0.451315 | 0.001347 | 0.002014 | 0.001820 |
| optional_test_swap.test | RUN | 0.148248 | 0.418563 | 0.506134 | 0.001611 | 0.001830 | 0.001593 |
| optional_test_constexpr.test | COMPILE | 0.099198 | 0.225076 | 0.298519 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.148482 | 0.538252 | 0.443803 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.094713 | 0.231822 | 0.274032 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.155658 | 0.431960 | 0.525663 | 0.001920 | 0.001870 | 0.001917 |
| optional_test_constructors.test | RUN | 0.320290 | 1.547873 | 1.351568 | 0.001648 | 0.001804 | 0.001760 |
| optional_test_convert_from_T.test | RUN | 0.150929 | 0.359564 | 0.478738 | 0.001560 | 0.001717 | 0.001641 |
| optional_test_convert_assign.test | RUN | 0.147101 | 0.333359 | 0.459083 | 0.001699 | 0.001770 | 0.001657 |
| optional_test_empty_braces.test | RUN | 0.139415 | 0.346438 | 0.474875 | 0.001882 | 0.001960 | 0.002208 |
| optional_test_make_optional.test | RUN | 0.199256 | 0.527483 | 0.686378 | 0.001659 | 0.001916 | 0.001808 |
| optional_test_flat_map.test | RUN | 0.208505 | 0.624941 | 0.815872 | 0.001704 | 0.003319 | 0.001830 |
| optional_test_hash.test | RUN | 0.167186 | 0.481705 | 0.617347 | 0.001552 | 0.002166 | 0.001852 |
| optional_test_map.test | RUN | 0.210069 | 0.616112 | 0.772357 | 0.001600 | 0.001567 | 0.001351 |
| optional_test_tie.test | RUN | 0.157369 | 0.389595 | 0.467404 | 0.001852 | 0.002022 | 0.001637 |
| optional_test_ranges_find.test | RUN | 0.136587 | 0.338340 | 0.439700 | 0.001554 | 0.001640 | 0.001793 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.183648 | 0.923255 | 0.616371 | 0.001817 | 0.001658 | 0.001808 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.147171 | 0.399373 | 0.456653 | 0.001624 | 0.001670 | 0.002563 |
| optional_test_ref_assign_const_int.test | RUN | 0.149198 | 0.425129 | 0.465771 | 0.001587 | 0.001814 | 0.001552 |
| optional_test_ref_converting_ctor.test | RUN | 0.170903 | 0.586181 | 0.522398 | 0.001614 | 0.002003 | 0.001872 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.146424 | 0.384595 | 0.481327 | 0.001687 | 0.001634 | 0.001942 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.139941 | 0.362524 | 0.443576 | 0.001671 | 0.001666 | 0.001544 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.141848 | 0.359037 | 0.447816 | 0.001792 | 0.001822 | 0.001862 |
| optional_test_ref_portable_minimum.test | RUN | 0.430480 | 1.899755 | 1.596397 | 0.001659 | 0.001742 | 0.001605 |
| optional_test_ref_move.test | RUN | 0.155488 | 0.379540 | 0.501136 | 0.001862 | 0.001844 | 0.001800 |
| optional_test_ref_to_val.test | RUN | 0.175415 | 0.751413 | 0.653847 | 0.001728 | 0.001840 | 0.001864 |
| optional_test_inplace_factory.test | RUN | 0.185564 | 0.683439 | 0.597576 | 0.001782 | 0.001588 | 0.001614 |
| optional_test_io.test | RUN | 0.175707 | 0.741921 | 0.598148 | 0.001414 | 0.001674 | 0.001419 |
| optional_test_move.test | RUN | 0.160475 | 0.514447 | 0.492518 | 0.001516 | 0.001624 | 0.001856 |
| optional_test_noexcept_move.test | RUN | 0.103671 | 0.228382 | 0.304501 | 0.000759 | 0.000799 | 0.001279 |
| optional_test_cmp_none.test | RUN | 0.144272 | 0.372180 | 0.433842 | 0.001734 | 0.001889 | 0.001796 |
| optional_test_value_access.test | RUN | 0.162419 | 0.619712 | 0.603023 | 0.001772 | 0.001878 | 0.001576 |
| optional_test_emplace.test | RUN | 0.169794 | 0.609727 | 0.611734 | 0.001955 | 0.001794 | 0.001250 |
| optional_test_minimum_requirements.test | RUN | 0.160695 | 0.463689 | 0.506412 | 0.001637 | 0.001607 | 0.001485 |
| optional_test_msvc_bug_workaround.test | RUN | 0.145271 | 0.342076 | 0.429319 | 0.001814 | 0.001526 | 0.001606 |
| optional_test_member_T.test | RUN | 0.140678 | 0.332861 | 0.466962 | 0.001631 | 0.001670 | 0.001810 |
| optional_test_tc_base.test | RUN | 0.142153 | 0.338063 | 0.473521 | 0.001750 | 0.001786 | 0.001496 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.101727 | 0.235645 | 0.281541 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.097034 | 0.231748 | 0.319283 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.091761 | 0.210788 | 0.295978 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.125490 | 0.290044 | 0.414634 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.091696 | 0.213252 | 0.278919 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.091595 | 0.212141 | 0.281536 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.097335 | 0.213914 | 0.286679 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.094414 | 0.211236 | 0.265177 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.092257 | 0.212153 | 0.276429 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.090884 | 0.209191 | 0.278690 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.094818 | 0.207511 | 0.262427 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.151270 | 0.328084 | 0.450665 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.150942 | 0.328948 | 0.451586 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.091664 | 0.202702 | 0.271185 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.093752 | 0.217709 | 0.283982 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.092971 | 0.209357 | 0.276934 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.093546 | 0.208730 | 0.281710 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.092411 | 0.208157 | 0.260775 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.090776 | 0.213953 | 0.260620 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.092899 | 0.208976 | 0.274205 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.093078 | 0.206728 | 0.267311 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.090649 | 0.211492 | 0.261034 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.091765 | 0.216854 | 0.266108 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.123207 | 0.281882 | 0.379462 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.098118 | 0.235108 | 0.319907 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.093325 | 0.210086 | 0.265429 | — | — | — |
| optional_test_static_properties.test | RUN | 0.215105 | 0.483130 | 0.675118 | 0.001846 | 0.002006 | 0.001866 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.098653 | 0.236028 | 0.283973 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.100517 | 0.240016 | 0.301145 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.096041 | 0.229291 | 0.280872 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.118485 | 0.287542 | 0.346071 | 0.001620 | 0.001944 | 0.001685 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.112996 | 0.292171 | 0.386661 | 0.001764 | 0.001552 | 0.001492 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.115960 | 0.275898 | 0.390456 | 0.001644 | 0.001387 | 0.001496 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.113948 | 0.284220 | 0.349497 | 0.001917 | 0.001968 | 0.001348 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.078925 | 0.212118 | 0.281920 | 0.001414 | 0.001384 | 0.001344 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.064552 | 0.177894 | 0.272467 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.007×† | 0.934×, 1.081× | 1.056× |
| clang | 0.957× | 0.968×, 0.947× | 0.953× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53202787784).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.001150s | 0.001119s | 0.001128s | byte equality observed |
| optional_test_assign.test | 10 | 0.001092s | 0.000995s | 0.001019s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.001060s | 0.001026s | 0.001008s | byte equality observed |
| optional_test_constructors.test | 10 | 0.001097s | 0.001013s | 0.001044s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.001111s | 0.001061s | 0.001013s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.001103s | 0.001065s | 0.000995s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.001093s | 0.001061s | 0.001030s | byte equality observed |
| optional_test_emplace.test | 10 | 0.001047s | 0.001115s | 0.001016s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.001129s | 0.001078s | 0.000972s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.001101s | 0.001052s | 0.000991s | byte equality observed |
| optional_test_hash.test | 10 | 0.001055s | 0.001081s | 0.000989s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.001073s | 0.001060s | 0.001014s | byte equality observed |
| optional_test_io.test | 10 | 0.001092s | 0.001072s | 0.001049s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.001056s | 0.001064s | 0.001023s | byte equality observed |
| optional_test_map.test | 10 | 0.001056s | 0.001053s | 0.001048s | byte equality observed |
| optional_test_member_T.test | 10 | 0.001122s | 0.001053s | 0.001053s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.001144s | 0.001096s | 0.001043s | byte equality observed |
| optional_test_move.test | 10 | 0.001106s | 0.001093s | 0.001049s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.001098s | 0.001094s | 0.000990s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000503s | 0.000500s | 0.000980s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.001078s | 0.001083s | 0.001014s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.001082s | 0.000999s | 0.001050s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.001104s | 0.001078s | 0.001059s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 9 | 0.001105s | 0.000973s | 0.001033s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.001085s | 0.001050s | 0.001043s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.001099s | 0.001084s | 0.001046s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.001063s | 0.001068s | 0.001085s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.001110s | 0.001063s | 0.001053s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.001074s | 0.001077s | 0.001062s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.001090s | 0.001110s | 0.001101s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.001044s | 0.001100s | 0.001084s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.001100s | 0.001084s | 0.001064s | byte equality observed |
| optional_test_swap.test | 10 | 0.001085s | 0.001066s | 0.001043s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.001097s | 0.001093s | 0.000993s | byte equality observed |
| optional_test_tie.test | 10 | 0.001096s | 0.001074s | 0.001041s | byte equality observed |
| optional_test_value_access.test | 10 | 0.001125s | 0.001068s | 0.001086s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.001056s | 0.000997s | 0.001019s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.001129s | 0.001082s | 0.001020s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.001089s | 0.001046s | 0.001038s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53202787784).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
