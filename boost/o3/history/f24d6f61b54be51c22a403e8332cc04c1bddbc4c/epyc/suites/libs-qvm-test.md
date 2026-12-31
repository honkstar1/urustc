# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.206399 | 0.557500 | 0.507295 | 0.001904 | 0.002317 | 0.001952 |
| mat_traits_array_test.test | RUN | 0.161026 | 0.553100 | 0.400520 | 0.001465 | 0.001863 | 0.001401 |
| mat_traits_std_array_test.test | RUN | 0.162633 | 0.412845 | 0.404040 | 0.001357 | 0.001383 | 0.001404 |
| vec_traits_array_test.test | RUN | 0.136915 | 0.423031 | 0.349821 | 0.001432 | 0.001487 | 0.001248 |
| vec_traits_gnuc_test.test | RUN | 0.248329 | 0.495978 | 0.657044 | 0.001777 | 0.001647 | 0.001419 |
| vec_traits_std_array_test.test | RUN | 0.140216 | 0.312008 | 0.335088 | 0.001288 | 0.001607 | 0.001440 |
| quat_traits_array_test.test | RUN | 0.137757 | 0.435361 | 0.345707 | 0.001552 | 0.001398 | 0.001470 |
| quat_traits_std_array_test.test | RUN | 0.137044 | 0.313935 | 0.326944 | 0.001482 | 0.001706 | 0.001489 |
| access_m_test.test | RUN | 0.231553 | 0.771298 | 0.801028 | 0.001529 | 0.001789 | 0.001615 |
| access_m_fail1.test | COMPILE_FAIL | 0.021774 | 0.035298 | 0.056225 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.022196 | 0.034370 | 0.057300 | — | — | — |
| access_q_test.test | RUN | 0.190984 | 0.415819 | 0.474444 | 0.001780 | 0.001686 | 0.001632 |
| access_q_fail.test | COMPILE_FAIL | 0.017528 | 0.027250 | 0.049871 | — | — | — |
| access_v_test.test | RUN | 0.188308 | 0.410441 | 0.470755 | 0.001404 | 0.001455 | 0.001406 |
| access_v_fail1.test | COMPILE_FAIL | 0.015202 | 0.024410 | 0.045189 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.015595 | 0.026717 | 0.042488 | — | — | — |
| assign_test.test | RUN | 0.281987 | 0.695443 | 0.831553 | 0.001745 | 0.001772 | 0.001436 |
| to_string_test.test | RUN | 0.339709 | 1.168612 | 4.898176 | 0.001491 | 0.001355 | 0.001258 |
| cmp_vv_test.test | RUN | 0.236157 | 0.557174 | 0.561719 | 0.001443 | 0.001845 | 0.001393 |
| cross_test.test | RUN | 0.232974 | 0.528134 | 0.548258 | 0.001525 | 0.001980 | 0.001405 |
| div_eq_vs_test.test | RUN | 0.213196 | 0.484187 | 0.548327 | 0.001765 | 0.001740 | 0.001563 |
| div_vs_test.test | RUN | 0.229171 | 0.625854 | 0.606664 | 0.001405 | 0.001743 | 0.001425 |
| dot_vv_test.test | RUN | 0.212631 | 0.553953 | 0.557919 | 0.001482 | 0.001632 | 0.001475 |
| eq_vv_test.test | RUN | 0.232206 | 0.561042 | 0.626994 | 0.001415 | 0.001493 | 0.001360 |
| mag_v_test.test | RUN | 0.214180 | 0.461437 | 0.521914 | 0.001653 | 0.001784 | 0.001614 |
| mag_sqr_v_test.test | RUN | 0.215818 | 0.464800 | 0.542314 | 0.001441 | 0.001566 | 0.001261 |
| minus_v_test.test | RUN | 0.227447 | 0.550580 | 0.548940 | 0.001427 | 0.001720 | 0.001620 |
| minus_eq_vv_test.test | RUN | 0.224243 | 0.532141 | 0.563705 | 0.001452 | 0.001722 | 0.001385 |
| minus_vv_test.test | RUN | 0.227435 | 0.575297 | 0.599519 | 0.001493 | 0.001736 | 0.001391 |
| mul_eq_vs_test.test | RUN | 0.211978 | 0.458937 | 0.547664 | 0.001426 | 0.001748 | 0.001425 |
| mul_vs_test.test | RUN | 0.229292 | 0.572737 | 0.583796 | 0.001570 | 0.001783 | 0.001376 |
| mul_sv_test.test | RUN | 0.231454 | 0.569748 | 0.572571 | 0.001652 | 0.001818 | 0.001225 |
| mul_vm_test.test | RUN | 0.314597 | 0.984225 | 0.864648 | 0.001490 | 0.001476 | 0.001508 |
| normalize_v_test.test | RUN | 0.233101 | 0.682721 | 0.598596 | 0.001822 | 0.002020 | 0.001282 |
| plus_eq_vv_test.test | RUN | 0.230146 | 0.537553 | 0.550177 | 0.001217 | 0.001452 | 0.001173 |
| plus_vv_test.test | RUN | 0.239181 | 0.594403 | 0.583546 | 0.001425 | 0.001764 | 0.001548 |
| scalar_cast_v_test.test | RUN | 0.206547 | 0.423877 | 0.505143 | 0.001414 | 0.001727 | 0.001550 |
| vec_index_test.test | RUN | 0.184088 | 0.430788 | 0.473864 | 0.001492 | 0.001334 | 0.001414 |
| vec_register_test.test | RUN | 0.118181 | 0.387318 | 0.347062 | 0.001774 | 0.001490 | 0.001330 |
| cmp_mm_test.test | RUN | 0.347373 | 1.219123 | 1.163115 | 0.001792 | 0.001810 | 0.001554 |
| determinant_test.test | RUN | 0.255274 | 0.647827 | 0.636827 | 0.001782 | 0.001614 | 0.001590 |
| div_eq_ms_test.test | RUN | 0.259045 | 0.579391 | 0.724970 | 0.001522 | 0.001826 | 0.001602 |
| div_ms_test.test | RUN | 0.304082 | 0.912836 | 0.883361 | 0.001779 | 0.001489 | 0.001528 |
| eq_mm_test.test | RUN | 0.328248 | 1.185440 | 1.140838 | 0.002191 | 0.001750 | 0.001409 |
| minus_m_test.test | RUN | 0.292377 | 0.927524 | 0.867529 | 0.001761 | 0.001896 | 0.001525 |
| minus_eq_mm_test.test | RUN | 0.278190 | 0.907451 | 0.827795 | 0.001522 | 0.001897 | 0.001273 |
| minus_mm_test.test | RUN | 0.311139 | 1.136956 | 0.956720 | 0.001848 | 0.001703 | 0.001570 |
| mul_eq_mm_test.test | RUN | 0.265070 | 0.791162 | 0.676988 | 0.001713 | 0.001409 | 0.001556 |
| mul_eq_ms_test.test | RUN | 0.267261 | 0.602459 | 0.712209 | 0.001760 | 0.001604 | 0.001565 |
| mul_mm_test.test | RUN | 0.371409 | 1.708415 | 1.140304 | 0.001500 | 0.001821 | 0.001345 |
| mul_ms_test.test | RUN | 0.306508 | 0.946512 | 0.857859 | 0.001528 | 0.001764 | 0.001529 |
| mul_sm_test.test | RUN | 0.308557 | 0.930058 | 0.855544 | 0.001673 | 0.001552 | 0.001627 |
| mul_mv_test.test | RUN | 0.310798 | 1.011281 | 0.874556 | 0.001587 | 0.001839 | 0.001494 |
| inverse_m_test.test | RUN | 0.405111 | 1.851750 | 1.250687 | 0.001873 | 0.001668 | 0.001451 |
| plus_eq_mm_test.test | RUN | 0.278067 | 0.873294 | 0.734101 | 0.001513 | 0.001735 | 0.001616 |
| plus_mm_test.test | RUN | 0.304818 | 1.114626 | 0.907878 | 0.001544 | 0.001854 | 0.001530 |
| scalar_cast_m_test.test | RUN | 0.240485 | 0.516068 | 0.553379 | 0.001574 | 0.001715 | 0.001435 |
| mat_index_test.test | RUN | 0.189278 | 0.478469 | 0.496212 | 0.001516 | 0.001556 | 0.001622 |
| cmp_qq_test.test | RUN | 0.203085 | 0.444990 | 0.464640 | 0.001714 | 0.001765 | 0.001469 |
| conjugate_test.test | RUN | 0.202713 | 0.456420 | 0.489669 | 0.001580 | 0.001838 | 0.001273 |
| normalize_q_test.test | RUN | 0.206324 | 0.499256 | 0.504094 | 0.001565 | 0.001424 | 0.001436 |
| div_eq_qs_test.test | RUN | 0.202091 | 0.437721 | 0.476142 | 0.001563 | 0.001726 | 0.001345 |
| div_qs_test.test | RUN | 0.206598 | 0.446808 | 0.474995 | 0.001721 | 0.001728 | 0.001690 |
| dot_qq_test.test | RUN | 0.212408 | 0.439380 | 0.478374 | 0.001596 | 0.001929 | 0.001399 |
| eq_qq_test.test | RUN | 0.208814 | 0.458311 | 0.486457 | 0.001677 | 0.001532 | 0.001614 |
| inverse_q_test.test | RUN | 0.251150 | 0.598486 | 0.638097 | 0.001577 | 0.001547 | 0.001701 |
| mag_q_test.test | RUN | 0.208182 | 0.453469 | 0.489725 | 0.001804 | 0.001566 | 0.001565 |
| mag_sqr_q_test.test | RUN | 0.213177 | 0.461231 | 0.511073 | 0.001735 | 0.001774 | 0.001555 |
| minus_q_test.test | RUN | 0.209970 | 0.455531 | 0.510625 | 0.001811 | 0.001555 | 0.001545 |
| minus_eq_qq_test.test | RUN | 0.210807 | 0.437574 | 0.465915 | 0.001642 | 0.001688 | 0.001585 |
| minus_qq_test.test | RUN | 0.218859 | 0.446465 | 0.518208 | 0.001649 | 0.001325 | 0.001584 |
| mul_eq_qs_test.test | RUN | 0.215893 | 0.420462 | 0.494289 | 0.001678 | 0.001944 | 0.001437 |
| mul_qs_test.test | RUN | 0.218274 | 0.452074 | 0.478387 | 0.001637 | 0.001772 | 0.001612 |
| mul_qv_test.test | RUN | 0.253601 | 0.627398 | 0.615948 | 0.001471 | 0.001840 | 0.001592 |
| mul_qq_test.test | RUN | 0.239819 | 0.622237 | 0.654977 | 0.001663 | 0.001691 | 0.001616 |
| mul_eq_qq_test.test | RUN | 0.245329 | 0.638217 | 0.646708 | 0.001510 | 0.001888 | 0.001444 |
| plus_eq_qq_test.test | RUN | 0.216373 | 0.462822 | 0.502803 | 0.001750 | 0.001623 | 0.001352 |
| plus_qq_test.test | RUN | 0.218399 | 0.470068 | 0.499920 | 0.001644 | 0.001656 | 0.001668 |
| scalar_cast_q_test.test | RUN | 0.214193 | 0.439147 | 0.491482 | 0.001667 | 0.001886 | 0.001707 |
| slerp_test.test | RUN | 0.226612 | 0.936872 | 0.600965 | 0.014216 | 0.012456 | 0.012162 |
| convert_to_test.test | RUN | 0.308004 | 0.818109 | 0.894748 | 0.001768 | 0.002072 | 0.001626 |
| rot_mat_test.test | RUN | 0.458133 | 3.553168 | 2.847788 | 0.036342 | 0.032402 | 0.027007 |
| rot_quat_test.test | RUN | 0.247674 | 0.748580 | 0.663538 | 0.001762 | 0.001985 | 0.001540 |
| rotx_mat_test.test | RUN | 0.277118 | 0.965883 | 0.845705 | 0.001482 | 0.001693 | 0.001417 |
| rotx_quat_test.test | RUN | 0.246209 | 0.645732 | 0.607029 | 0.001419 | 0.001778 | 0.001394 |
| roty_mat_test.test | RUN | 0.262232 | 0.989572 | 0.792330 | 0.001490 | 0.001820 | 0.001536 |
| roty_quat_test.test | RUN | 0.240158 | 0.627083 | 0.598806 | 0.001575 | 0.001826 | 0.001604 |
| rotz_mat_test.test | RUN | 0.271059 | 1.094228 | 0.867277 | 0.001487 | 0.001737 | 0.001622 |
| rotz_quat_test.test | RUN | 0.237102 | 0.626892 | 0.576961 | 0.001431 | 0.001666 | 0.001468 |
| zero_vec_test.test | RUN | 0.208878 | 0.555656 | 0.502945 | 0.001638 | 0.001753 | 0.001764 |
| zero_mat_test.test | RUN | 0.243865 | 0.884352 | 0.738744 | 0.001636 | 0.001742 | 0.001335 |
| zero_quat_test.test | RUN | 0.189182 | 0.472679 | 0.480284 | 0.001402 | 0.001873 | 0.001328 |
| identity_mat_test.test | RUN | 0.226948 | 0.636023 | 0.611404 | 0.001598 | 0.001732 | 0.001632 |
| identity_quat_test.test | RUN | 0.193748 | 0.455402 | 0.483119 | 0.001799 | 0.001936 | 0.001344 |
| col_test.test | RUN | 0.347531 | 1.366117 | 1.410111 | 0.001416 | 0.001793 | 0.001466 |
| col_mat_test.test | RUN | 0.248036 | 0.640693 | 0.668270 | 0.001416 | 0.001735 | 0.001717 |
| neg_col_test.test | RUN | 0.275060 | 0.867577 | 0.887979 | 0.001544 | 0.001723 | 0.001235 |
| neg_row_test.test | RUN | 0.272350 | 0.889453 | 0.863467 | 0.001689 | 0.001568 | 0.001468 |
| del_col_test.test | RUN | 0.283372 | 0.939824 | 0.860897 | 0.001816 | 0.001753 | 0.001596 |
| del_row_test.test | RUN | 0.284763 | 0.937281 | 0.840679 | 0.001483 | 0.001846 | 0.001660 |
| del_row_col_test.test | RUN | 0.387988 | 1.719668 | 1.571988 | 0.001734 | 0.001852 | 0.001382 |
| swap_cols_test.test | RUN | 0.482032 | 2.323379 | 1.936070 | 0.001612 | 0.001832 | 0.001492 |
| swap_rows_test.test | RUN | 0.498525 | 2.393099 | 1.957147 | 0.001321 | 0.001732 | 0.001564 |
| diag_test.test | RUN | 0.251997 | 0.640770 | 0.744878 | 0.001348 | 0.001744 | 0.001503 |
| diag_mat_test.test | RUN | 0.263005 | 0.644330 | 0.640736 | 0.001434 | 0.001864 | 0.001590 |
| row_test.test | RUN | 0.348225 | 1.332951 | 1.348413 | 0.001322 | 0.001638 | 0.001659 |
| row_mat_test.test | RUN | 0.239940 | 0.601905 | 0.617182 | 0.001608 | 0.001504 | 0.001515 |
| transpose_test.test | RUN | 0.276075 | 0.944135 | 0.871624 | 0.001423 | 0.001856 | 0.001565 |
| translation_test.test | RUN | 0.220770 | 0.584722 | 0.635834 | 0.001492 | 0.001810 | 0.001419 |
| translation_mat_test.test | RUN | 0.242637 | 0.605644 | 0.704329 | 0.001404 | 0.001654 | 0.001326 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.086026 | 0.171868 | 0.175141 | — | — | — |
| swizzle2_test2.test | RUN | 0.102876 | 0.262428 | 0.273947 | 0.001270 | 0.001500 | 0.001097 |
| swizzle2_test3.test | RUN | 0.102780 | 0.267746 | 0.272467 | 0.001353 | 0.001784 | 0.001123 |
| swizzle2_test4.test | RUN | 0.104828 | 0.263032 | 0.274773 | 0.001594 | 0.001522 | 0.001200 |
| swizzle2_test.test | RUN | 0.325215 | 0.685139 | 0.828249 | 0.001679 | 0.001613 | 0.001558 |
| swizzle3_test2.test | RUN | 0.116256 | 0.268368 | 0.294418 | 0.001535 | 0.001656 | 0.001503 |
| swizzle3_test3.test | RUN | 0.116668 | 0.276428 | 0.295769 | 0.001507 | 0.001894 | 0.001324 |
| swizzle3_test4.test | RUN | 0.118663 | 0.271188 | 0.299212 | 0.001452 | 0.001738 | 0.001286 |
| swizzle3_test.test | RUN | 0.325864 | 0.702198 | 0.865525 | 0.001397 | 0.001575 | 0.001570 |
| swizzle4_test2.test | RUN | 0.201563 | 0.376554 | 0.471871 | 0.001703 | 0.001838 | 0.001539 |
| swizzle4_test3.test | RUN | 0.205730 | 0.390416 | 0.464519 | 0.001480 | 0.001597 | 0.001302 |
| swizzle4_test4.test | RUN | 0.202360 | 0.380845 | 0.497138 | 0.001495 | 0.001586 | 0.001597 |
| swizzle4_test.test | RUN | 0.328927 | 0.762545 | 0.892139 | 0.001456 | 0.001887 | 0.001545 |
| deduce_scalar_test.test | COMPILE | 0.016944 | 0.037490 | 0.073446 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.133831 | 0.302232 | 0.320339 | 0.001439 | 0.001557 | 0.001400 |
| deduce_scalar_mv_test.test | RUN | 0.156108 | 0.346065 | 0.371604 | 0.001404 | 0.001658 | 0.001449 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.014570 | 0.025556 | 0.040389 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.016268 | 0.035514 | 0.046211 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.015686 | 0.033418 | 0.046334 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.014194 | 0.033596 | 0.042790 | — | — | — |
| interop_test.test | RUN | 0.135275 | 0.379763 | 0.443739 | 0.000615 | 0.000689 | 0.001508 |
| transform_test.test | RUN | 0.300863 | 0.636084 | 0.698788 | 0.001222 | 0.001287 | 0.001045 |
| projection_test.test | RUN | 0.210289 | 0.488939 | 0.498493 | 0.001308 | 0.001425 | 0.001133 |
| scalar_traits_test.test | COMPILE | 0.017406 | 0.036040 | 0.044488 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.991×† | 1.020×, 0.962× | 1.054× |
| clang | 0.991× | 0.999×, 0.984× | 1.024× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52977589836).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.000865s | 0.000890s | 0.000909s | byte equality observed |
| access_q_test.test | 10 | 0.000848s | 0.000888s | 0.000879s | byte equality observed |
| access_v_test.test | 10 | 0.000854s | 0.000895s | 0.000891s | byte equality observed |
| assign_test.test | 10 | 0.000851s | 0.000907s | 0.000904s | byte equality observed |
| cmp_mm_test.test | 10 | 0.000864s | 0.000923s | 0.000896s | byte equality observed |
| cmp_qq_test.test | 10 | 0.000859s | 0.000890s | 0.000888s | byte equality observed |
| cmp_vv_test.test | 10 | 0.000858s | 0.000919s | 0.000872s | byte equality observed |
| col_mat_test.test | 10 | 0.000847s | 0.000895s | 0.000891s | byte equality observed |
| col_test.test | 10 | 0.000855s | 0.000910s | 0.000898s | byte equality observed |
| conjugate_test.test | 10 | 0.000861s | 0.000892s | 0.000903s | byte equality observed |
| convert_to_test.test | 10 | 0.000868s | 0.000894s | 0.000899s | byte equality observed |
| cross_test.test | 10 | 0.000837s | 0.000899s | 0.000886s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.000849s | 0.000900s | 0.000869s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.000897s | 0.000916s | 0.000873s | byte equality observed |
| del_col_test.test | 10 | 0.000865s | 0.000903s | 0.000899s | byte equality observed |
| del_row_col_test.test | 10 | 0.000869s | 0.000917s | 0.000898s | byte equality observed |
| del_row_test.test | 10 | 0.000861s | 0.000891s | 0.000885s | byte equality observed |
| determinant_test.test | 10 | 0.000866s | 0.000923s | 0.000920s | byte equality observed |
| diag_mat_test.test | 10 | 0.000847s | 0.000900s | 0.000895s | byte equality observed |
| diag_test.test | 10 | 0.000847s | 0.000893s | 0.000883s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.000871s | 0.000892s | 0.000893s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.000854s | 0.000919s | 0.000886s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.000865s | 0.000940s | 0.000875s | byte equality observed |
| div_ms_test.test | 10 | 0.000865s | 0.000910s | 0.000890s | byte equality observed |
| div_qs_test.test | 10 | 0.000854s | 0.000921s | 0.000879s | byte equality observed |
| div_vs_test.test | 10 | 0.000871s | 0.000907s | 0.000883s | byte equality observed |
| dot_qq_test.test | 10 | 0.000866s | 0.000901s | 0.000868s | byte equality observed |
| dot_vv_test.test | 10 | 0.000873s | 0.000918s | 0.000886s | byte equality observed |
| eq_mm_test.test | 10 | 0.000866s | 0.000923s | 0.000883s | byte equality observed |
| eq_qq_test.test | 10 | 0.000850s | 0.000903s | 0.000889s | byte equality observed |
| eq_vv_test.test | 10 | 0.000870s | 0.000912s | 0.000887s | byte equality observed |
| identity_mat_test.test | 10 | 0.000865s | 0.000938s | 0.000888s | byte equality observed |
| identity_quat_test.test | 10 | 0.000875s | 0.000933s | 0.000873s | byte equality observed |
| interop_test.test | 10 | 0.000407s | 0.000437s | 0.000851s | byte equality observed |
| inverse_m_test.test | 10 | 0.000915s | 0.000967s | 0.000906s | byte equality observed |
| inverse_q_test.test | 10 | 0.000844s | 0.000934s | 0.000885s | byte equality observed |
| mag_q_test.test | 10 | 0.000855s | 0.000926s | 0.000864s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.000860s | 0.000911s | 0.000875s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.000842s | 0.000893s | 0.000869s | byte equality observed |
| mag_v_test.test | 10 | 0.000871s | 0.000933s | 0.000898s | byte equality observed |
| mat_index_test.test | 10 | 0.000851s | 0.000920s | 0.000891s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.000867s | 0.000896s | 0.000864s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.000857s | 0.000904s | 0.000892s | byte equality observed |
| math_test.test | 10 | 0.001285s | 0.001309s | 0.001154s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.000868s | 0.000893s | 0.000873s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.000855s | 0.000882s | 0.000895s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.000875s | 0.000891s | 0.000893s | byte equality observed |
| minus_m_test.test | 10 | 0.000864s | 0.000891s | 0.000878s | byte equality observed |
| minus_mm_test.test | 10 | 0.000853s | 0.000896s | 0.000892s | byte equality observed |
| minus_q_test.test | 10 | 0.000869s | 0.000905s | 0.000863s | byte equality observed |
| minus_qq_test.test | 10 | 0.000857s | 0.000924s | 0.000858s | byte equality observed |
| minus_v_test.test | 10 | 0.000840s | 0.000902s | 0.000865s | byte equality observed |
| minus_vv_test.test | 10 | 0.000872s | 0.000900s | 0.000873s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.000872s | 0.000911s | 0.000895s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.000859s | 0.000921s | 0.000875s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.000867s | 0.000914s | 0.000868s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.000879s | 0.000905s | 0.000878s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.000853s | 0.000877s | 0.000859s | byte equality observed |
| mul_mm_test.test | 10 | 0.000860s | 0.000915s | 0.000879s | byte equality observed |
| mul_ms_test.test | 10 | 0.000846s | 0.000905s | 0.000918s | byte equality observed |
| mul_mv_test.test | 10 | 0.000880s | 0.000898s | 0.000891s | byte equality observed |
| mul_qq_test.test | 10 | 0.000874s | 0.000913s | 0.000892s | byte equality observed |
| mul_qs_test.test | 10 | 0.000840s | 0.000900s | 0.000900s | byte equality observed |
| mul_qv_test.test | 10 | 0.000873s | 0.000923s | 0.000891s | byte equality observed |
| mul_sm_test.test | 10 | 0.000859s | 0.000905s | 0.000874s | byte equality observed |
| mul_sv_test.test | 10 | 0.000843s | 0.000906s | 0.000898s | byte equality observed |
| mul_vm_test.test | 10 | 0.000879s | 0.000917s | 0.000880s | byte equality observed |
| mul_vs_test.test | 10 | 0.000847s | 0.000945s | 0.000879s | byte equality observed |
| neg_col_test.test | 10 | 0.000862s | 0.000910s | 0.000866s | byte equality observed |
| neg_row_test.test | 10 | 0.000867s | 0.000938s | 0.000877s | byte equality observed |
| normalize_q_test.test | 10 | 0.000862s | 0.000902s | 0.000865s | byte equality observed |
| normalize_v_test.test | 10 | 0.000872s | 0.000920s | 0.000872s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.000863s | 0.000928s | 0.000891s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.000853s | 0.000895s | 0.000864s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.000858s | 0.000915s | 0.000871s | byte equality observed |
| plus_mm_test.test | 10 | 0.000852s | 0.000899s | 0.000866s | byte equality observed |
| plus_qq_test.test | 10 | 0.000870s | 0.000912s | 0.000885s | byte equality observed |
| plus_vv_test.test | 10 | 0.000867s | 0.000895s | 0.000885s | byte equality observed |
| projection_test.test | 10 | 0.000855s | 0.000905s | 0.000879s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.000842s | 0.000907s | 0.000879s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.000853s | 0.000892s | 0.000858s | byte equality observed |
| rot_mat_test.test | 1 | 0.023905s | 0.020681s | 0.019333s | byte equality observed |
| rot_quat_test.test | 10 | 0.000825s | 0.000894s | 0.000841s | byte equality observed |
| rotx_mat_test.test | 10 | 0.000855s | 0.000926s | 0.000906s | byte equality observed |
| rotx_quat_test.test | 10 | 0.000848s | 0.000937s | 0.000896s | byte equality observed |
| roty_mat_test.test | 10 | 0.000873s | 0.000921s | 0.000893s | byte equality observed |
| roty_quat_test.test | 10 | 0.000870s | 0.000930s | 0.000885s | byte equality observed |
| rotz_mat_test.test | 10 | 0.000879s | 0.000921s | 0.000918s | byte equality observed |
| rotz_quat_test.test | 10 | 0.000839s | 0.000937s | 0.000891s | byte equality observed |
| row_mat_test.test | 10 | 0.000873s | 0.000913s | 0.000885s | byte equality observed |
| row_test.test | 10 | 0.000865s | 0.000923s | 0.000886s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.000873s | 0.000924s | 0.000897s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.000837s | 0.000908s | 0.000899s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.000826s | 0.000889s | 0.000853s | byte equality observed |
| slerp_test.test | 3 | 0.009488s | 0.008279s | 0.008833s | byte equality observed |
| swap_cols_test.test | 10 | 0.000829s | 0.000883s | 0.000836s | byte equality observed |
| swap_rows_test.test | 10 | 0.000841s | 0.000896s | 0.000893s | byte equality observed |
| swizzle2_test.test | 10 | 0.000834s | 0.000916s | 0.000892s | byte equality observed |
| swizzle2_test2.test | 10 | 0.000842s | 0.000899s | 0.000884s | byte equality observed |
| swizzle2_test3.test | 10 | 0.000837s | 0.000930s | 0.000891s | byte equality observed |
| swizzle2_test4.test | 10 | 0.000842s | 0.000890s | 0.000871s | byte equality observed |
| swizzle3_test.test | 10 | 0.000862s | 0.000917s | 0.000891s | byte equality observed |
| swizzle3_test2.test | 10 | 0.000863s | 0.000914s | 0.000912s | byte equality observed |
| swizzle3_test3.test | 10 | 0.000877s | 0.000908s | 0.000889s | byte equality observed |
| swizzle3_test4.test | 10 | 0.000871s | 0.000889s | 0.000886s | byte equality observed |
| swizzle4_test.test | 10 | 0.000867s | 0.000911s | 0.000870s | byte equality observed |
| swizzle4_test2.test | 10 | 0.000858s | 0.000906s | 0.000867s | byte equality observed |
| swizzle4_test3.test | 10 | 0.000857s | 0.000926s | 0.000867s | byte equality observed |
| swizzle4_test4.test | 10 | 0.000873s | 0.000904s | 0.000895s | byte equality observed |
| to_string_test.test | 10 | 0.000904s | 0.000940s | 0.000903s | byte equality observed |
| transform_test.test | 10 | 0.000895s | 0.000905s | 0.000895s | byte equality observed |
| translation_mat_test.test | 10 | 0.000878s | 0.000890s | 0.000899s | byte equality observed |
| translation_test.test | 10 | 0.000854s | 0.000924s | 0.000891s | byte equality observed |
| transpose_test.test | 10 | 0.000860s | 0.000895s | 0.000889s | byte equality observed |
| vec_index_test.test | 10 | 0.000866s | 0.000891s | 0.000870s | byte equality observed |
| vec_register_test.test | 10 | 0.000872s | 0.000913s | 0.000880s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.000871s | 0.000892s | 0.000881s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.000863s | 0.000900s | 0.000884s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.000860s | 0.000920s | 0.000873s | byte equality observed |
| zero_mat_test.test | 10 | 0.000873s | 0.000897s | 0.000877s | byte equality observed |
| zero_quat_test.test | 10 | 0.000867s | 0.000900s | 0.000888s | byte equality observed |
| zero_vec_test.test | 10 | 0.000878s | 0.000891s | 0.000873s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52977589836).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
