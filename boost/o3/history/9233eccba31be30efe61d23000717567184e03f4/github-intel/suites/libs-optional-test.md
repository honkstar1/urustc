# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.213929 | 1.316981 | 0.762242 | 0.001378 | 0.001295 | 0.001430 |
| optional_test_assign.test | RUN | 0.107682 | 0.270449 | 0.336738 | 0.001233 | 0.001205 | 0.001304 |
| optional_test_swap.test | RUN | 0.116310 | 0.340637 | 0.379560 | 0.001043 | 0.001164 | 0.001218 |
| optional_test_constexpr.test | COMPILE | 0.077528 | 0.182081 | 0.214057 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.115312 | 0.446915 | 0.354150 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.076088 | 0.178247 | 0.209444 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.124446 | 0.351894 | 0.408445 | 0.001242 | 0.001245 | 0.001260 |
| optional_test_constructors.test | RUN | 0.260705 | 1.309307 | 1.100907 | 0.001224 | 0.001259 | 0.001311 |
| optional_test_convert_from_T.test | RUN | 0.114050 | 0.286858 | 0.365210 | 0.001416 | 0.001327 | 0.001296 |
| optional_test_convert_assign.test | RUN | 0.112662 | 0.279401 | 0.336127 | 0.001246 | 0.001266 | 0.001359 |
| optional_test_empty_braces.test | RUN | 0.111545 | 0.270142 | 0.355653 | 0.001369 | 0.001161 | 0.001353 |
| optional_test_make_optional.test | RUN | 0.156475 | 0.425258 | 0.545558 | 0.001427 | 0.001157 | 0.001179 |
| optional_test_flat_map.test | RUN | 0.166973 | 0.505254 | 0.625203 | 0.001170 | 0.001209 | 0.001298 |
| optional_test_hash.test | RUN | 0.134637 | 0.400161 | 0.462161 | 0.001299 | 0.001240 | 0.001221 |
| optional_test_map.test | RUN | 0.173010 | 0.481336 | 0.642592 | 0.001342 | 0.001272 | 0.001072 |
| optional_test_tie.test | RUN | 0.122057 | 0.301416 | 0.374306 | 0.001274 | 0.001137 | 0.001260 |
| optional_test_ranges_find.test | RUN | 0.106520 | 0.261316 | 0.327980 | 0.001258 | 0.001065 | 0.001073 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.150304 | 0.795253 | 0.494091 | 0.001272 | 0.001206 | 0.001163 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.114973 | 0.328511 | 0.364207 | 0.001356 | 0.001224 | 0.001236 |
| optional_test_ref_assign_const_int.test | RUN | 0.118910 | 0.339924 | 0.373887 | 0.001448 | 0.001166 | 0.001167 |
| optional_test_ref_converting_ctor.test | RUN | 0.137604 | 0.479885 | 0.406314 | 0.001238 | 0.001255 | 0.001118 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.113737 | 0.313992 | 0.357933 | 0.001106 | 0.001018 | 0.001290 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.111731 | 0.290746 | 0.347985 | 0.001304 | 0.000998 | 0.001213 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.107945 | 0.282011 | 0.347234 | 0.001485 | 0.001109 | 0.001181 |
| optional_test_ref_portable_minimum.test | RUN | 0.479179 | 1.573782 | 1.241205 | 0.001198 | 0.001196 | 0.001375 |
| optional_test_ref_move.test | RUN | 0.119752 | 0.300408 | 0.356139 | 0.001161 | 0.001338 | 0.001322 |
| optional_test_ref_to_val.test | RUN | 0.143591 | 0.620401 | 0.503044 | 0.001246 | 0.001246 | 0.001286 |
| optional_test_inplace_factory.test | RUN | 0.146638 | 0.562216 | 0.463853 | 0.001340 | 0.001254 | 0.001272 |
| optional_test_io.test | RUN | 0.140148 | 0.631836 | 0.484992 | 0.001216 | 0.001216 | 0.001211 |
| optional_test_move.test | RUN | 0.131257 | 0.421800 | 0.412430 | 0.001326 | 0.001103 | 0.001274 |
| optional_test_noexcept_move.test | RUN | 0.075682 | 0.180943 | 0.213727 | 0.000494 | 0.000486 | 0.001135 |
| optional_test_cmp_none.test | RUN | 0.113632 | 0.285365 | 0.342674 | 0.001210 | 0.001291 | 0.001217 |
| optional_test_value_access.test | RUN | 0.138715 | 0.501406 | 0.471622 | 0.001347 | 0.001418 | 0.001259 |
| optional_test_emplace.test | RUN | 0.139146 | 0.479478 | 0.477385 | 0.001192 | 0.001257 | 0.001326 |
| optional_test_minimum_requirements.test | RUN | 0.124312 | 0.382796 | 0.411765 | 0.001177 | 0.001130 | 0.001292 |
| optional_test_msvc_bug_workaround.test | RUN | 0.110494 | 0.267773 | 0.342718 | 0.001190 | 0.001136 | 0.001236 |
| optional_test_member_T.test | RUN | 0.103098 | 0.259179 | 0.333643 | 0.001201 | 0.001207 | 0.001145 |
| optional_test_tc_base.test | RUN | 0.110544 | 0.267231 | 0.336494 | 0.001208 | 0.001171 | 0.001248 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.083103 | 0.184728 | 0.220586 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.076919 | 0.181963 | 0.210072 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.071015 | 0.163480 | 0.194653 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.098363 | 0.225077 | 0.304381 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.070010 | 0.163462 | 0.198595 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.071164 | 0.167363 | 0.199435 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.073058 | 0.162555 | 0.199668 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.070988 | 0.162077 | 0.200886 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.069813 | 0.160376 | 0.190942 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.070688 | 0.165312 | 0.196087 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.071208 | 0.167162 | 0.195235 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.117285 | 0.262399 | 0.338947 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.116326 | 0.264028 | 0.332187 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.069042 | 0.161882 | 0.197344 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.072192 | 0.168199 | 0.199763 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.070226 | 0.161814 | 0.194789 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.071363 | 0.160259 | 0.196627 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.071045 | 0.165346 | 0.206206 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.071394 | 0.166039 | 0.201727 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.071579 | 0.160947 | 0.200725 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.069848 | 0.159802 | 0.199288 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.070521 | 0.167400 | 0.197378 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.070260 | 0.166603 | 0.197470 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.097462 | 0.222187 | 0.291309 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.076680 | 0.184665 | 0.244974 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.071873 | 0.166958 | 0.204733 | — | — | — |
| optional_test_static_properties.test | RUN | 0.168308 | 0.378427 | 0.504511 | 0.001402 | 0.001110 | 0.001270 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.075260 | 0.183073 | 0.215321 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.075669 | 0.183779 | 0.218140 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.073361 | 0.173136 | 0.206451 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.088589 | 0.229315 | 0.279562 | 0.001227 | 0.001263 | 0.001208 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.087797 | 0.227577 | 0.283760 | 0.000927 | 0.001258 | 0.001137 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.086820 | 0.228573 | 0.282469 | 0.001029 | 0.001150 | 0.000974 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.088787 | 0.233801 | 0.277417 | 0.000907 | 0.001229 | 0.000889 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.075481 | 0.163616 | 0.215704 | 0.000877 | 0.000889 | 0.000924 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.054584 | 0.131665 | 0.205498 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.994× | 0.996×, 0.992× | 1.003× |
| clang | 1.012× | 1.012×, 1.013× | 0.995× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52910826791).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.000829s | 0.000836s | 0.000865s | byte equality observed |
| optional_test_assign.test | 10 | 0.000794s | 0.000785s | 0.000787s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.000768s | 0.000770s | 0.000780s | byte equality observed |
| optional_test_constructors.test | 10 | 0.000804s | 0.000788s | 0.000774s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.000798s | 0.000776s | 0.000810s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.000805s | 0.000799s | 0.000773s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.000802s | 0.000790s | 0.000809s | byte equality observed |
| optional_test_emplace.test | 10 | 0.000813s | 0.000815s | 0.000801s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.000779s | 0.000803s | 0.000795s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.000782s | 0.000811s | 0.000817s | byte equality observed |
| optional_test_hash.test | 10 | 0.000796s | 0.000803s | 0.000817s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.000819s | 0.000790s | 0.000781s | byte equality observed |
| optional_test_io.test | 10 | 0.000820s | 0.000808s | 0.000792s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.000808s | 0.000805s | 0.000779s | byte equality observed |
| optional_test_map.test | 10 | 0.000796s | 0.000784s | 0.000752s | byte equality observed |
| optional_test_member_T.test | 10 | 0.000786s | 0.000783s | 0.000773s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.000805s | 0.000816s | 0.000809s | byte equality observed |
| optional_test_move.test | 10 | 0.000798s | 0.000798s | 0.000824s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.000778s | 0.000797s | 0.000822s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000360s | 0.000362s | 0.000777s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.000777s | 0.000786s | 0.000770s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.000774s | 0.000798s | 0.000813s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.000794s | 0.000811s | 0.000797s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.000802s | 0.000791s | 0.000775s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.000783s | 0.000776s | 0.000771s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.000773s | 0.000776s | 0.000763s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.000801s | 0.000821s | 0.000800s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.000800s | 0.000770s | 0.000795s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.000790s | 0.000779s | 0.000816s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.000821s | 0.000806s | 0.000801s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.000806s | 0.000780s | 0.000786s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.000774s | 0.000763s | 0.000758s | byte equality observed |
| optional_test_swap.test | 10 | 0.000787s | 0.000775s | 0.000781s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.000814s | 0.000793s | 0.000770s | byte equality observed |
| optional_test_tie.test | 10 | 0.000789s | 0.000816s | 0.000780s | byte equality observed |
| optional_test_value_access.test | 10 | 0.000820s | 0.000829s | 0.000782s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.000768s | 0.000785s | 0.000793s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.000775s | 0.000774s | 0.000766s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.000779s | 0.000774s | 0.000769s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52910826791).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
