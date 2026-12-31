# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.194389 | 1.252082 | 0.625227 | 0.001756 | 0.001874 | 0.001583 |
| optional_test_assign.test | RUN | 0.104845 | 0.263956 | 0.277338 | 0.001504 | 0.001782 | 0.001511 |
| optional_test_swap.test | RUN | 0.110873 | 0.329652 | 0.318782 | 0.001447 | 0.001681 | 0.001329 |
| optional_test_constexpr.test | COMPILE | 0.076121 | 0.178209 | 0.180939 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.113831 | 0.430207 | 0.290017 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.073850 | 0.189404 | 0.180538 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.120330 | 0.358248 | 0.339579 | 0.001651 | 0.001805 | 0.001498 |
| optional_test_constructors.test | RUN | 0.249266 | 1.226196 | 0.882703 | 0.001517 | 0.001463 | 0.001556 |
| optional_test_convert_from_T.test | RUN | 0.111025 | 0.286917 | 0.298692 | 0.001630 | 0.001758 | 0.001510 |
| optional_test_convert_assign.test | RUN | 0.113965 | 0.276110 | 0.309550 | 0.001404 | 0.001488 | 0.001592 |
| optional_test_empty_braces.test | RUN | 0.106240 | 0.275637 | 0.295025 | 0.001681 | 0.001712 | 0.001502 |
| optional_test_make_optional.test | RUN | 0.146738 | 0.418051 | 0.448494 | 0.001753 | 0.001612 | 0.001550 |
| optional_test_flat_map.test | RUN | 0.156330 | 0.493864 | 0.538563 | 0.001326 | 0.001753 | 0.001406 |
| optional_test_hash.test | RUN | 0.130529 | 0.374284 | 0.406190 | 0.001473 | 0.001554 | 0.001383 |
| optional_test_map.test | RUN | 0.166136 | 0.477229 | 0.544078 | 0.001497 | 0.001659 | 0.001211 |
| optional_test_tie.test | RUN | 0.113758 | 0.299638 | 0.329973 | 0.001533 | 0.001647 | 0.001350 |
| optional_test_ranges_find.test | RUN | 0.104251 | 0.265723 | 0.284430 | 0.001367 | 0.001663 | 0.001625 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.139572 | 0.784697 | 0.415125 | 0.001377 | 0.001506 | 0.001534 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.113123 | 0.337042 | 0.306464 | 0.001545 | 0.001767 | 0.001379 |
| optional_test_ref_assign_const_int.test | RUN | 0.110128 | 0.352233 | 0.305272 | 0.001668 | 0.001518 | 0.001368 |
| optional_test_ref_converting_ctor.test | RUN | 0.134211 | 0.471408 | 0.341095 | 0.001546 | 0.001780 | 0.001656 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.119703 | 0.317546 | 0.314417 | 0.001436 | 0.001686 | 0.001545 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.110218 | 0.284729 | 0.314632 | 0.001562 | 0.001500 | 0.001271 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.109154 | 0.293936 | 0.285565 | 0.001622 | 0.001444 | 0.001533 |
| optional_test_ref_portable_minimum.test | RUN | 0.384074 | 1.511527 | 1.047534 | 0.001538 | 0.001632 | 0.001424 |
| optional_test_ref_move.test | RUN | 0.114336 | 0.304917 | 0.307506 | 0.001626 | 0.001686 | 0.001315 |
| optional_test_ref_to_val.test | RUN | 0.134444 | 0.607252 | 0.425733 | 0.001487 | 0.001532 | 0.001302 |
| optional_test_inplace_factory.test | RUN | 0.135875 | 0.555104 | 0.382371 | 0.001664 | 0.001696 | 0.001511 |
| optional_test_io.test | RUN | 0.128147 | 0.618185 | 0.415497 | 0.001581 | 0.001574 | 0.001296 |
| optional_test_move.test | RUN | 0.120037 | 0.415878 | 0.366158 | 0.001295 | 0.001857 | 0.001552 |
| optional_test_noexcept_move.test | RUN | 0.073516 | 0.180674 | 0.179652 | 0.000577 | 0.000807 | 0.001081 |
| optional_test_cmp_none.test | RUN | 0.107186 | 0.287080 | 0.308734 | 0.001652 | 0.001851 | 0.001561 |
| optional_test_value_access.test | RUN | 0.130470 | 0.487167 | 0.389025 | 0.001458 | 0.001454 | 0.001456 |
| optional_test_emplace.test | RUN | 0.129160 | 0.467788 | 0.391308 | 0.001757 | 0.001839 | 0.001354 |
| optional_test_minimum_requirements.test | RUN | 0.117857 | 0.384340 | 0.359275 | 0.001437 | 0.001526 | 0.001507 |
| optional_test_msvc_bug_workaround.test | RUN | 0.107787 | 0.275572 | 0.293094 | 0.001451 | 0.001803 | 0.001536 |
| optional_test_member_T.test | RUN | 0.106894 | 0.261347 | 0.276792 | 0.001714 | 0.001500 | 0.001357 |
| optional_test_tc_base.test | RUN | 0.109592 | 0.267240 | 0.278559 | 0.001406 | 0.001530 | 0.001146 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.080101 | 0.189688 | 0.196136 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.075787 | 0.185213 | 0.183853 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.067628 | 0.174383 | 0.167022 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.097212 | 0.233578 | 0.253785 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.075569 | 0.166080 | 0.169571 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.076774 | 0.169094 | 0.170549 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.075456 | 0.178142 | 0.177641 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.072980 | 0.165981 | 0.172569 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.073122 | 0.162205 | 0.165353 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.071516 | 0.163328 | 0.168771 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.070733 | 0.173130 | 0.169234 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.116544 | 0.264707 | 0.292690 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.113812 | 0.269433 | 0.296815 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.068852 | 0.166880 | 0.175782 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.070914 | 0.172659 | 0.184149 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.075926 | 0.167142 | 0.172145 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.076381 | 0.163639 | 0.176677 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.074450 | 0.162267 | 0.180855 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.073839 | 0.165635 | 0.179028 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.072106 | 0.166026 | 0.185833 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.072352 | 0.160768 | 0.179707 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.071056 | 0.162625 | 0.180740 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.071081 | 0.170343 | 0.185054 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.099105 | 0.218825 | 0.266469 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.080461 | 0.184333 | 0.227175 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.076039 | 0.168579 | 0.187324 | — | — | — |
| optional_test_static_properties.test | RUN | 0.175587 | 0.388254 | 0.456309 | 0.001792 | 0.001766 | 0.001540 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.079295 | 0.182857 | 0.199283 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.078868 | 0.183501 | 0.200867 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.076459 | 0.179444 | 0.192769 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.091215 | 0.225500 | 0.241079 | 0.001333 | 0.001794 | 0.001252 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.091562 | 0.229932 | 0.251370 | 0.001424 | 0.001306 | 0.001316 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.088884 | 0.223452 | 0.255604 | 0.001258 | 0.001469 | 0.001210 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.092740 | 0.237031 | 0.241312 | 0.001872 | 0.001850 | 0.001242 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.067652 | 0.160943 | 0.176233 | 0.001280 | 0.001320 | 0.001143 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.052070 | 0.142912 | 0.167921 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.047× | 1.063×, 1.031× | 1.005× |
| clang | 1.051× | 1.045×, 1.057× | 1.013× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52977589836).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.000905s | 0.000978s | 0.000952s | byte equality observed |
| optional_test_assign.test | 10 | 0.000840s | 0.000904s | 0.000885s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.000835s | 0.000916s | 0.000872s | byte equality observed |
| optional_test_constructors.test | 10 | 0.000865s | 0.000920s | 0.000914s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.000849s | 0.000891s | 0.000890s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.000841s | 0.000904s | 0.000894s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.000843s | 0.000912s | 0.000876s | byte equality observed |
| optional_test_emplace.test | 10 | 0.000864s | 0.000938s | 0.000912s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.000871s | 0.000905s | 0.000875s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.000850s | 0.000910s | 0.000883s | byte equality observed |
| optional_test_hash.test | 10 | 0.000840s | 0.000934s | 0.000874s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.000848s | 0.000905s | 0.000866s | byte equality observed |
| optional_test_io.test | 10 | 0.000870s | 0.000921s | 0.000903s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.000834s | 0.000898s | 0.000868s | byte equality observed |
| optional_test_map.test | 10 | 0.000846s | 0.000908s | 0.000882s | byte equality observed |
| optional_test_member_T.test | 10 | 0.000827s | 0.000907s | 0.000879s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.000889s | 0.000934s | 0.000886s | byte equality observed |
| optional_test_move.test | 10 | 0.000861s | 0.000901s | 0.000880s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.000854s | 0.000899s | 0.000867s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000407s | 0.000429s | 0.000833s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.000843s | 0.000879s | 0.000863s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.000845s | 0.000907s | 0.000855s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.000835s | 0.000873s | 0.000886s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.000850s | 0.000892s | 0.000860s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.000849s | 0.000895s | 0.000858s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.000844s | 0.000888s | 0.000869s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.000865s | 0.000905s | 0.000881s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.000863s | 0.000896s | 0.000865s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.000868s | 0.000889s | 0.000865s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.000905s | 0.000939s | 0.000906s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.000861s | 0.000913s | 0.000900s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.000848s | 0.000893s | 0.000883s | byte equality observed |
| optional_test_swap.test | 10 | 0.000866s | 0.000910s | 0.000883s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.000845s | 0.000910s | 0.000872s | byte equality observed |
| optional_test_tie.test | 10 | 0.000847s | 0.000921s | 0.000876s | byte equality observed |
| optional_test_value_access.test | 10 | 0.000888s | 0.000975s | 0.000885s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.000832s | 0.000880s | 0.000847s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.000852s | 0.000931s | 0.000879s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.000841s | 0.000897s | 0.000867s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52977589836).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
