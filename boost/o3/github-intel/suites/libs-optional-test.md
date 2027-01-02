# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.218350 | 1.332129 | 0.767577 | 0.001404 | 0.001337 | 0.001246 |
| optional_test_assign.test | RUN | 0.108796 | 0.273874 | 0.347473 | 0.001211 | 0.001240 | 0.001218 |
| optional_test_swap.test | RUN | 0.119152 | 0.336479 | 0.378887 | 0.000850 | 0.001209 | 0.001148 |
| optional_test_constexpr.test | COMPILE | 0.080491 | 0.182806 | 0.220726 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.116369 | 0.448307 | 0.357898 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.074456 | 0.177934 | 0.214329 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.125649 | 0.359120 | 0.425610 | 0.001271 | 0.001361 | 0.001264 |
| optional_test_constructors.test | RUN | 0.266775 | 1.323695 | 1.099516 | 0.001178 | 0.001304 | 0.001255 |
| optional_test_convert_from_T.test | RUN | 0.113097 | 0.291978 | 0.367383 | 0.001302 | 0.001239 | 0.001226 |
| optional_test_convert_assign.test | RUN | 0.114929 | 0.278943 | 0.347439 | 0.001236 | 0.001200 | 0.001172 |
| optional_test_empty_braces.test | RUN | 0.106501 | 0.282192 | 0.358435 | 0.001385 | 0.001284 | 0.001281 |
| optional_test_make_optional.test | RUN | 0.160217 | 0.428932 | 0.553235 | 0.001416 | 0.001160 | 0.001238 |
| optional_test_flat_map.test | RUN | 0.168573 | 0.508697 | 0.631180 | 0.001113 | 0.001191 | 0.001173 |
| optional_test_hash.test | RUN | 0.138539 | 0.409965 | 0.449397 | 0.001330 | 0.001188 | 0.001110 |
| optional_test_map.test | RUN | 0.171534 | 0.493115 | 0.651066 | 0.001330 | 0.001216 | 0.001111 |
| optional_test_tie.test | RUN | 0.127117 | 0.316966 | 0.368695 | 0.001320 | 0.001217 | 0.001489 |
| optional_test_ranges_find.test | RUN | 0.107944 | 0.266827 | 0.324695 | 0.001300 | 0.001297 | 0.001399 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.150545 | 0.812385 | 0.493961 | 0.001015 | 0.001199 | 0.001248 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.116859 | 0.337720 | 0.373982 | 0.001111 | 0.001308 | 0.001326 |
| optional_test_ref_assign_const_int.test | RUN | 0.123606 | 0.352232 | 0.377131 | 0.001247 | 0.001345 | 0.001237 |
| optional_test_ref_converting_ctor.test | RUN | 0.139511 | 0.490457 | 0.412075 | 0.001080 | 0.001327 | 0.001185 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.115649 | 0.322660 | 0.370775 | 0.001061 | 0.001191 | 0.001219 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.111671 | 0.296215 | 0.348115 | 0.001355 | 0.001405 | 0.001262 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.108010 | 0.295504 | 0.341471 | 0.001487 | 0.001162 | 0.001230 |
| optional_test_ref_portable_minimum.test | RUN | 0.362200 | 1.636986 | 1.259810 | 0.001380 | 0.001411 | 0.001300 |
| optional_test_ref_move.test | RUN | 0.122478 | 0.314068 | 0.366236 | 0.001363 | 0.001240 | 0.001117 |
| optional_test_ref_to_val.test | RUN | 0.149243 | 0.639537 | 0.513895 | 0.001345 | 0.001254 | 0.001200 |
| optional_test_inplace_factory.test | RUN | 0.153315 | 0.589035 | 0.472524 | 0.001283 | 0.001188 | 0.001222 |
| optional_test_io.test | RUN | 0.146712 | 0.649777 | 0.478803 | 0.001344 | 0.001277 | 0.001222 |
| optional_test_move.test | RUN | 0.127164 | 0.431383 | 0.424497 | 0.001296 | 0.001268 | 0.001174 |
| optional_test_noexcept_move.test | RUN | 0.079586 | 0.181245 | 0.223242 | 0.000545 | 0.000534 | 0.001214 |
| optional_test_cmp_none.test | RUN | 0.113136 | 0.292523 | 0.352427 | 0.001345 | 0.001206 | 0.001213 |
| optional_test_value_access.test | RUN | 0.141679 | 0.518147 | 0.466868 | 0.001414 | 0.001513 | 0.001413 |
| optional_test_emplace.test | RUN | 0.135983 | 0.505197 | 0.483068 | 0.001322 | 0.001209 | 0.001389 |
| optional_test_minimum_requirements.test | RUN | 0.128898 | 0.404921 | 0.428575 | 0.001350 | 0.001274 | 0.001236 |
| optional_test_msvc_bug_workaround.test | RUN | 0.113154 | 0.275743 | 0.351910 | 0.001359 | 0.001220 | 0.001332 |
| optional_test_member_T.test | RUN | 0.108870 | 0.271428 | 0.336065 | 0.001295 | 0.001266 | 0.001230 |
| optional_test_tc_base.test | RUN | 0.111646 | 0.273273 | 0.348022 | 0.001147 | 0.001315 | 0.001043 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.083755 | 0.186324 | 0.231135 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.082228 | 0.182462 | 0.212102 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.072909 | 0.168470 | 0.196368 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.098350 | 0.233047 | 0.308877 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.071932 | 0.169146 | 0.201244 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.067055 | 0.169193 | 0.204074 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.070643 | 0.173167 | 0.202763 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.071490 | 0.164790 | 0.204174 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.070579 | 0.168625 | 0.202247 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.070811 | 0.163821 | 0.199348 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.071356 | 0.172429 | 0.196807 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.117988 | 0.264529 | 0.348198 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.116961 | 0.266338 | 0.351673 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.068212 | 0.164964 | 0.197925 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.071402 | 0.171941 | 0.202715 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.063942 | 0.163949 | 0.198548 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.072251 | 0.165061 | 0.200527 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.071845 | 0.166521 | 0.201012 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.068108 | 0.167075 | 0.202776 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.071775 | 0.168327 | 0.205541 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.069584 | 0.167159 | 0.203380 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.069874 | 0.167447 | 0.200223 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.069676 | 0.170684 | 0.206408 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.096255 | 0.220706 | 0.290093 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.075324 | 0.183366 | 0.240552 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.073773 | 0.167272 | 0.205370 | — | — | — |
| optional_test_static_properties.test | RUN | 0.167255 | 0.390583 | 0.516045 | 0.001313 | 0.001229 | 0.001295 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.076996 | 0.189996 | 0.220412 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.079205 | 0.189697 | 0.223238 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.070920 | 0.179497 | 0.206489 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.087663 | 0.233532 | 0.279754 | 0.001278 | 0.001282 | 0.001365 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.089785 | 0.235708 | 0.288601 | 0.001174 | 0.001166 | 0.001127 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.088405 | 0.227837 | 0.286486 | 0.001269 | 0.001043 | 0.001082 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.091627 | 0.242742 | 0.265797 | 0.000928 | 0.000944 | 0.000910 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.075632 | 0.167137 | 0.234854 | 0.000930 | 0.000861 | 0.000873 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.056091 | 0.160025 | 0.226639 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.007× | 1.015×, 1.000× | 1.022× |
| clang | 0.999× | 0.995×, 1.003× | 0.992× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53260633985).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.000857s | 0.000862s | 0.000888s | byte equality observed |
| optional_test_assign.test | 10 | 0.000813s | 0.000798s | 0.000814s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.000802s | 0.000819s | 0.000801s | byte equality observed |
| optional_test_constructors.test | 10 | 0.000802s | 0.000795s | 0.000785s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.000804s | 0.000803s | 0.000790s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.000811s | 0.000796s | 0.000799s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.000797s | 0.000806s | 0.000800s | byte equality observed |
| optional_test_emplace.test | 10 | 0.000822s | 0.000846s | 0.000830s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.000809s | 0.000815s | 0.000817s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.000820s | 0.000806s | 0.000825s | byte equality observed |
| optional_test_hash.test | 10 | 0.000834s | 0.000803s | 0.000827s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.000826s | 0.000811s | 0.000784s | byte equality observed |
| optional_test_io.test | 10 | 0.000830s | 0.000840s | 0.000826s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.000812s | 0.000817s | 0.000822s | byte equality observed |
| optional_test_map.test | 10 | 0.000791s | 0.000813s | 0.000790s | byte equality observed |
| optional_test_member_T.test | 10 | 0.000797s | 0.000796s | 0.000775s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.000809s | 0.000838s | 0.000836s | byte equality observed |
| optional_test_move.test | 10 | 0.000783s | 0.000819s | 0.000822s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.000791s | 0.000822s | 0.000819s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000370s | 0.000363s | 0.000811s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.000805s | 0.000775s | 0.000806s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.000817s | 0.000819s | 0.000798s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.000812s | 0.000784s | 0.000796s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.000835s | 0.000804s | 0.000804s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.000810s | 0.000778s | 0.000794s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.000799s | 0.000793s | 0.000792s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.000828s | 0.000774s | 0.000800s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.000806s | 0.000793s | 0.000826s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.000823s | 0.000780s | 0.000793s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.000839s | 0.000817s | 0.000828s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.000806s | 0.000823s | 0.000800s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.000801s | 0.000817s | 0.000798s | byte equality observed |
| optional_test_swap.test | 10 | 0.000816s | 0.000822s | 0.000826s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.000822s | 0.000834s | 0.000779s | byte equality observed |
| optional_test_tie.test | 10 | 0.000817s | 0.000799s | 0.000789s | byte equality observed |
| optional_test_value_access.test | 10 | 0.000847s | 0.000826s | 0.000837s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.000797s | 0.000786s | 0.000791s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.000785s | 0.000788s | 0.000800s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.000788s | 0.000818s | 0.000813s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53260633985).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
