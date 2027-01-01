# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.264300 | 0.666294 | 0.764500 | 0.002524 | 0.002050 | 0.001932 |
| mat_traits_array_test.test | RUN | 0.197362 | 0.670426 | 0.625142 | 0.001487 | 0.001625 | 0.001259 |
| mat_traits_std_array_test.test | RUN | 0.197944 | 0.514547 | 0.631760 | 0.001626 | 0.001695 | 0.001750 |
| vec_traits_array_test.test | RUN | 0.184680 | 0.509821 | 0.561226 | 0.001497 | 0.001786 | 0.001591 |
| vec_traits_gnuc_test.test | RUN | 0.320055 | 0.629967 | 1.061833 | 0.001616 | 0.001852 | 0.001652 |
| vec_traits_std_array_test.test | RUN | 0.182157 | 0.396970 | 0.517484 | 0.001538 | 0.001754 | 0.001571 |
| quat_traits_array_test.test | RUN | 0.176724 | 0.544023 | 0.544946 | 0.001526 | 0.001592 | 0.001565 |
| quat_traits_std_array_test.test | RUN | 0.175509 | 0.407244 | 0.514320 | 0.001419 | 0.001878 | 0.001678 |
| access_m_test.test | RUN | 0.274879 | 0.970477 | 1.187089 | 0.001594 | 0.001786 | 0.001436 |
| access_m_fail1.test | COMPILE_FAIL | 0.026396 | 0.042180 | 0.085149 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.026151 | 0.042737 | 0.084741 | — | — | — |
| access_q_test.test | RUN | 0.227405 | 0.498635 | 0.719100 | 0.001699 | 0.001786 | 0.001817 |
| access_q_fail.test | COMPILE_FAIL | 0.020538 | 0.036312 | 0.059504 | — | — | — |
| access_v_test.test | RUN | 0.233394 | 0.522046 | 0.678761 | 0.001591 | 0.001630 | 0.001529 |
| access_v_fail1.test | COMPILE_FAIL | 0.018547 | 0.032600 | 0.062402 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.019628 | 0.031948 | 0.061445 | — | — | — |
| assign_test.test | RUN | 0.340132 | 0.805326 | 1.266230 | 0.001746 | 0.001857 | 0.001536 |
| to_string_test.test | RUN | 0.422649 | 1.316601 | 6.896336 | 0.001543 | 0.001890 | 0.001748 |
| cmp_vv_test.test | RUN | 0.281054 | 0.676283 | 0.861717 | 0.001672 | 0.002226 | 0.001717 |
| cross_test.test | RUN | 0.282947 | 0.588197 | 0.864601 | 0.001320 | 0.001968 | 0.001564 |
| div_eq_vs_test.test | RUN | 0.263528 | 0.568561 | 0.829060 | 0.001638 | 0.001770 | 0.001646 |
| div_vs_test.test | RUN | 0.278811 | 0.664841 | 0.849068 | 0.001686 | 0.001987 | 0.001764 |
| dot_vv_test.test | RUN | 0.265057 | 0.607882 | 0.822569 | 0.001577 | 0.001741 | 0.001583 |
| eq_vv_test.test | RUN | 0.279316 | 0.693894 | 0.899402 | 0.001595 | 0.001514 | 0.001529 |
| mag_v_test.test | RUN | 0.269103 | 0.568622 | 0.737968 | 0.001707 | 0.001843 | 0.001706 |
| mag_sqr_v_test.test | RUN | 0.264302 | 0.570902 | 0.801934 | 0.001758 | 0.001916 | 0.001528 |
| minus_v_test.test | RUN | 0.274313 | 0.655427 | 0.809067 | 0.001623 | 0.001927 | 0.001742 |
| minus_eq_vv_test.test | RUN | 0.276980 | 0.626358 | 0.852511 | 0.001720 | 0.001873 | 0.001558 |
| minus_vv_test.test | RUN | 0.289568 | 0.699897 | 0.899239 | 0.001614 | 0.001780 | 0.001623 |
| mul_eq_vs_test.test | RUN | 0.264248 | 0.575038 | 0.782674 | 0.001582 | 0.001820 | 0.001623 |
| mul_vs_test.test | RUN | 0.279958 | 0.676664 | 0.896840 | 0.001665 | 0.001766 | 0.001584 |
| mul_sv_test.test | RUN | 0.293588 | 0.702140 | 0.902257 | 0.001642 | 0.001842 | 0.001770 |
| mul_vm_test.test | RUN | 0.389512 | 1.228735 | 1.348234 | 0.001664 | 0.001774 | 0.001828 |
| normalize_v_test.test | RUN | 0.287546 | 0.837060 | 0.834615 | 0.001719 | 0.001584 | 0.001783 |
| plus_eq_vv_test.test | RUN | 0.281388 | 0.658981 | 0.852573 | 0.001632 | 0.001680 | 0.001779 |
| plus_vv_test.test | RUN | 0.281426 | 0.708376 | 0.837961 | 0.001643 | 0.001916 | 0.001519 |
| scalar_cast_v_test.test | RUN | 0.260204 | 0.523243 | 0.740982 | 0.001581 | 0.002018 | 0.001506 |
| vec_index_test.test | RUN | 0.223140 | 0.527160 | 0.667098 | 0.001550 | 0.001669 | 0.001645 |
| vec_register_test.test | RUN | 0.152327 | 0.476459 | 0.497967 | 0.001852 | 0.001610 | 0.001856 |
| cmp_mm_test.test | RUN | 0.440378 | 1.498801 | 1.716404 | 0.001832 | 0.001884 | 0.001846 |
| determinant_test.test | RUN | 0.299946 | 0.784818 | 0.946670 | 0.001806 | 0.001651 | 0.001835 |
| div_eq_ms_test.test | RUN | 0.314074 | 0.716683 | 1.108459 | 0.001754 | 0.001788 | 0.001822 |
| div_ms_test.test | RUN | 0.362446 | 1.111220 | 1.273972 | 0.001670 | 0.001737 | 0.001822 |
| eq_mm_test.test | RUN | 0.415500 | 1.382783 | 1.571679 | 0.001808 | 0.001869 | 0.001384 |
| minus_m_test.test | RUN | 0.362470 | 1.118460 | 1.254822 | 0.001600 | 0.001794 | 0.001535 |
| minus_eq_mm_test.test | RUN | 0.341781 | 1.020715 | 1.173312 | 0.001628 | 0.001812 | 0.001692 |
| minus_mm_test.test | RUN | 0.380926 | 1.317264 | 1.331316 | 0.001773 | 0.002074 | 0.001717 |
| mul_eq_mm_test.test | RUN | 0.323227 | 0.967314 | 1.064150 | 0.001932 | 0.001836 | 0.001436 |
| mul_eq_ms_test.test | RUN | 0.317091 | 0.715072 | 1.049426 | 0.001813 | 0.002148 | 0.001766 |
| mul_mm_test.test | RUN | 0.479469 | 2.126217 | 1.736444 | 0.001645 | 0.001635 | 0.001594 |
| mul_ms_test.test | RUN | 0.372968 | 1.162158 | 1.352743 | 0.001717 | 0.001812 | 0.001826 |
| mul_sm_test.test | RUN | 0.379783 | 1.130545 | 1.328666 | 0.001819 | 0.001790 | 0.001717 |
| mul_mv_test.test | RUN | 0.373592 | 1.219090 | 1.322688 | 0.001888 | 0.001466 | 0.001641 |
| inverse_m_test.test | RUN | 0.494370 | 2.123731 | 1.870946 | 0.001955 | 0.001565 | 0.001730 |
| plus_eq_mm_test.test | RUN | 0.345354 | 1.016423 | 1.151153 | 0.001676 | 0.001804 | 0.001742 |
| plus_mm_test.test | RUN | 0.380485 | 1.283103 | 1.371760 | 0.001664 | 0.001586 | 0.001652 |
| scalar_cast_m_test.test | RUN | 0.304283 | 0.585071 | 0.840052 | 0.001906 | 0.001798 | 0.001770 |
| mat_index_test.test | RUN | 0.234305 | 0.558417 | 0.741591 | 0.001604 | 0.001841 | 0.001637 |
| cmp_qq_test.test | RUN | 0.251437 | 0.514458 | 0.718158 | 0.001754 | 0.001844 | 0.001892 |
| conjugate_test.test | RUN | 0.257132 | 0.532790 | 0.742560 | 0.001582 | 0.001489 | 0.001882 |
| normalize_q_test.test | RUN | 0.262029 | 0.586476 | 0.768266 | 0.001846 | 0.001660 | 0.001490 |
| div_eq_qs_test.test | RUN | 0.255304 | 0.515038 | 0.733991 | 0.001600 | 0.001570 | 0.001851 |
| div_qs_test.test | RUN | 0.257405 | 0.550181 | 0.753629 | 0.001842 | 0.001948 | 0.001912 |
| dot_qq_test.test | RUN | 0.247357 | 0.527363 | 0.751496 | 0.001498 | 0.001774 | 0.001791 |
| eq_qq_test.test | RUN | 0.259000 | 0.560863 | 0.755736 | 0.001818 | 0.002008 | 0.001858 |
| inverse_q_test.test | RUN | 0.305292 | 0.723625 | 0.950236 | 0.001836 | 0.001984 | 0.001724 |
| mag_q_test.test | RUN | 0.257681 | 0.551121 | 0.741073 | 0.001844 | 0.001696 | 0.001754 |
| mag_sqr_q_test.test | RUN | 0.266631 | 0.535028 | 0.745508 | 0.001714 | 0.001846 | 0.001790 |
| minus_q_test.test | RUN | 0.250858 | 0.538742 | 0.734862 | 0.001874 | 0.001926 | 0.001861 |
| minus_eq_qq_test.test | RUN | 0.266298 | 0.534706 | 0.736770 | 0.001784 | 0.001697 | 0.001648 |
| minus_qq_test.test | RUN | 0.261276 | 0.557361 | 0.726329 | 0.001765 | 0.001724 | 0.001859 |
| mul_eq_qs_test.test | RUN | 0.261221 | 0.527228 | 0.765880 | 0.001860 | 0.001944 | 0.001786 |
| mul_qs_test.test | RUN | 0.259364 | 0.550430 | 0.744074 | 0.001597 | 0.001792 | 0.001860 |
| mul_qv_test.test | RUN | 0.315574 | 0.748459 | 0.977903 | 0.001813 | 0.001828 | 0.001646 |
| mul_qq_test.test | RUN | 0.305261 | 0.755679 | 0.961302 | 0.001813 | 0.001926 | 0.001864 |
| mul_eq_qq_test.test | RUN | 0.303360 | 0.748346 | 0.939901 | 0.001854 | 0.001609 | 0.001700 |
| plus_eq_qq_test.test | RUN | 0.262529 | 0.530108 | 0.763460 | 0.001796 | 0.001884 | 0.001684 |
| plus_qq_test.test | RUN | 0.255702 | 0.535134 | 0.761033 | 0.001564 | 0.002052 | 0.001603 |
| scalar_cast_q_test.test | RUN | 0.261658 | 0.493766 | 0.748416 | 0.001812 | 0.001741 | 0.001848 |
| slerp_test.test | RUN | 0.281382 | 1.040962 | 0.911417 | 0.017715 | 0.014831 | 0.015520 |
| convert_to_test.test | RUN | 0.373735 | 0.966235 | 1.361837 | 0.001791 | 0.001488 | 0.001744 |
| rot_mat_test.test | RUN | 0.573301 | 4.243543 | 4.006033 | 0.051677 | 0.038936 | 0.035352 |
| rot_quat_test.test | RUN | 0.323747 | 0.868134 | 0.998277 | 0.001721 | 0.001853 | 0.001668 |
| rotx_mat_test.test | RUN | 0.341459 | 1.158000 | 1.252777 | 0.001911 | 0.001876 | 0.001605 |
| rotx_quat_test.test | RUN | 0.304596 | 0.735865 | 0.923147 | 0.001917 | 0.002006 | 0.001768 |
| roty_mat_test.test | RUN | 0.349263 | 1.175458 | 1.167863 | 0.001845 | 0.001795 | 0.001678 |
| roty_quat_test.test | RUN | 0.311095 | 0.764854 | 0.940174 | 0.001963 | 0.001976 | 0.001758 |
| rotz_mat_test.test | RUN | 0.351265 | 1.301369 | 1.332688 | 0.001812 | 0.001536 | 0.001711 |
| rotz_quat_test.test | RUN | 0.304998 | 0.754306 | 0.841042 | 0.001619 | 0.002725 | 0.001470 |
| zero_vec_test.test | RUN | 0.276330 | 0.650640 | 0.766826 | 0.001882 | 0.001724 | 0.001614 |
| zero_mat_test.test | RUN | 0.327399 | 1.078083 | 1.063469 | 0.001738 | 0.001707 | 0.001650 |
| zero_quat_test.test | RUN | 0.257734 | 0.564169 | 0.726767 | 0.001732 | 0.001608 | 0.001666 |
| identity_mat_test.test | RUN | 0.309508 | 0.836128 | 0.970060 | 0.001841 | 0.001846 | 0.001658 |
| identity_quat_test.test | RUN | 0.259909 | 0.521761 | 0.728457 | 0.001759 | 0.001927 | 0.001572 |
| col_test.test | RUN | 0.479317 | 1.673755 | 2.081546 | 0.001907 | 0.001963 | 0.001824 |
| col_mat_test.test | RUN | 0.326318 | 0.749160 | 0.973185 | 0.001794 | 0.001809 | 0.001610 |
| neg_col_test.test | RUN | 0.354075 | 1.067168 | 1.278737 | 0.001537 | 0.001912 | 0.001825 |
| neg_row_test.test | RUN | 0.366699 | 1.081268 | 1.311141 | 0.001758 | 0.001949 | 0.001960 |
| del_col_test.test | RUN | 0.372312 | 1.169201 | 1.326431 | 0.001696 | 0.001891 | 0.001690 |
| del_row_test.test | RUN | 0.365398 | 1.169052 | 1.301846 | 0.001674 | 0.001805 | 0.001676 |
| del_row_col_test.test | RUN | 0.512487 | 2.181455 | 2.455123 | 0.001860 | 0.001811 | 0.001799 |
| swap_cols_test.test | RUN | 0.626338 | 2.869533 | 2.966853 | 0.001956 | 0.001818 | 0.001724 |
| swap_rows_test.test | RUN | 0.645817 | 3.039792 | 2.958384 | 0.001872 | 0.001746 | 0.001616 |
| diag_test.test | RUN | 0.333103 | 0.778457 | 1.166341 | 0.001788 | 0.001822 | 0.001560 |
| diag_mat_test.test | RUN | 0.328979 | 0.785825 | 0.966301 | 0.001854 | 0.001497 | 0.001576 |
| row_test.test | RUN | 0.477564 | 1.626881 | 2.028118 | 0.001673 | 0.001798 | 0.001753 |
| row_mat_test.test | RUN | 0.315690 | 0.742072 | 0.956539 | 0.001692 | 0.001653 | 0.001642 |
| transpose_test.test | RUN | 0.364161 | 1.133697 | 1.303962 | 0.001632 | 0.001536 | 0.001492 |
| translation_test.test | RUN | 0.300896 | 0.717220 | 0.965039 | 0.001616 | 0.001522 | 0.001725 |
| translation_mat_test.test | RUN | 0.331484 | 0.731837 | 1.080860 | 0.001586 | 0.001712 | 0.001673 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.113748 | 0.217729 | 0.283486 | — | — | — |
| swizzle2_test2.test | RUN | 0.141275 | 0.313228 | 0.415536 | 0.001848 | 0.001484 | 0.001521 |
| swizzle2_test3.test | RUN | 0.138971 | 0.316149 | 0.384225 | 0.001542 | 0.001298 | 0.001617 |
| swizzle2_test4.test | RUN | 0.142692 | 0.300566 | 0.394696 | 0.001569 | 0.001671 | 0.001575 |
| swizzle2_test.test | RUN | 0.405029 | 0.857586 | 1.380649 | 0.001906 | 0.001594 | 0.001825 |
| swizzle3_test2.test | RUN | 0.160425 | 0.326374 | 0.482531 | 0.001826 | 0.001688 | 0.001305 |
| swizzle3_test3.test | RUN | 0.160242 | 0.325485 | 0.454734 | 0.001643 | 0.001528 | 0.001443 |
| swizzle3_test4.test | RUN | 0.160604 | 0.341994 | 0.464661 | 0.001620 | 0.001715 | 0.001476 |
| swizzle3_test.test | RUN | 0.424504 | 0.889252 | 1.378141 | 0.001586 | 0.001718 | 0.001668 |
| swizzle4_test2.test | RUN | 0.261712 | 0.484856 | 0.805283 | 0.001614 | 0.001860 | 0.001794 |
| swizzle4_test3.test | RUN | 0.259240 | 0.451498 | 0.784461 | 0.001554 | 0.001662 | 0.001724 |
| swizzle4_test4.test | RUN | 0.253523 | 0.485526 | 0.764841 | 0.001548 | 0.001579 | 0.001694 |
| swizzle4_test.test | RUN | 0.428443 | 0.965290 | 1.395807 | 0.001905 | 0.001511 | 0.001794 |
| deduce_scalar_test.test | COMPILE | 0.023034 | 0.047882 | 0.078035 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.174998 | 0.366673 | 0.473337 | 0.001603 | 0.001524 | 0.001399 |
| deduce_scalar_mv_test.test | RUN | 0.200028 | 0.426850 | 0.614103 | 0.001592 | 0.001762 | 0.001768 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.019003 | 0.030235 | 0.049343 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.020703 | 0.043058 | 0.057155 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.019194 | 0.040694 | 0.056762 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.020418 | 0.038248 | 0.056850 | — | — | — |
| interop_test.test | RUN | 0.205700 | 0.515720 | 0.890339 | 0.000798 | 0.000865 | 0.001371 |
| transform_test.test | RUN | 0.347706 | 0.680769 | 1.213010 | 0.001422 | 0.001062 | 0.001278 |
| projection_test.test | RUN | 0.272764 | 0.557674 | 0.648439 | 0.001344 | 0.001378 | 0.001341 |
| scalar_traits_test.test | COMPILE | 0.020935 | 0.039440 | 0.067848 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.959×† | 0.941×, 0.977× | 1.099× |
| clang | 0.909×† | 0.944×, 0.874× | 0.992× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53202787784).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.001045s | 0.001096s | 0.001110s | byte equality observed |
| access_q_test.test | 10 | 0.001095s | 0.001032s | 0.001138s | byte equality observed |
| access_v_test.test | 10 | 0.001109s | 0.001056s | 0.001111s | byte equality observed |
| assign_test.test | 10 | 0.001174s | 0.001085s | 0.001125s | byte equality observed |
| cmp_mm_test.test | 10 | 0.001093s | 0.001034s | 0.001073s | byte equality observed |
| cmp_qq_test.test | 10 | 0.001042s | 0.001052s | 0.001095s | byte equality observed |
| cmp_vv_test.test | 10 | 0.001139s | 0.001017s | 0.001106s | byte equality observed |
| col_mat_test.test | 10 | 0.001145s | 0.001065s | 0.001092s | byte equality observed |
| col_test.test | 10 | 0.001131s | 0.001094s | 0.001117s | byte equality observed |
| conjugate_test.test | 10 | 0.001153s | 0.001017s | 0.001133s | byte equality observed |
| convert_to_test.test | 10 | 0.001149s | 0.001091s | 0.001154s | byte equality observed |
| cross_test.test | 10 | 0.001132s | 0.001059s | 0.001089s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.001157s | 0.001031s | 0.001116s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.001118s | 0.001071s | 0.001114s | byte equality observed |
| del_col_test.test | 10 | 0.001080s | 0.001067s | 0.001124s | byte equality observed |
| del_row_col_test.test | 10 | 0.001117s | 0.001117s | 0.001127s | byte equality observed |
| del_row_test.test | 10 | 0.001088s | 0.001021s | 0.001126s | byte equality observed |
| determinant_test.test | 10 | 0.001100s | 0.001063s | 0.001132s | byte equality observed |
| diag_mat_test.test | 10 | 0.001123s | 0.001057s | 0.001118s | byte equality observed |
| diag_test.test | 10 | 0.001047s | 0.001028s | 0.001152s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.001111s | 0.001047s | 0.001161s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.001082s | 0.001047s | 0.001112s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.001078s | 0.001091s | 0.001124s | byte equality observed |
| div_ms_test.test | 10 | 0.001049s | 0.001071s | 0.001137s | byte equality observed |
| div_qs_test.test | 10 | 0.001064s | 0.001079s | 0.001119s | byte equality observed |
| div_vs_test.test | 10 | 0.001030s | 0.001056s | 0.001110s | byte equality observed |
| dot_qq_test.test | 10 | 0.001127s | 0.001060s | 0.001133s | byte equality observed |
| dot_vv_test.test | 10 | 0.001157s | 0.001052s | 0.001176s | byte equality observed |
| eq_mm_test.test | 10 | 0.001112s | 0.001112s | 0.001100s | byte equality observed |
| eq_qq_test.test | 10 | 0.001104s | 0.001080s | 0.001109s | byte equality observed |
| eq_vv_test.test | 10 | 0.001096s | 0.001103s | 0.001117s | byte equality observed |
| identity_mat_test.test | 10 | 0.001105s | 0.001094s | 0.001120s | byte equality observed |
| identity_quat_test.test | 10 | 0.001107s | 0.001073s | 0.001135s | byte equality observed |
| interop_test.test | 10 | 0.000501s | 0.000495s | 0.001123s | byte equality observed |
| inverse_m_test.test | 10 | 0.001172s | 0.001083s | 0.001162s | byte equality observed |
| inverse_q_test.test | 10 | 0.001080s | 0.001064s | 0.001135s | byte equality observed |
| mag_q_test.test | 10 | 0.001064s | 0.001046s | 0.001110s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.001139s | 0.001040s | 0.001123s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.001073s | 0.001111s | 0.001123s | byte equality observed |
| mag_v_test.test | 10 | 0.001082s | 0.001087s | 0.001159s | byte equality observed |
| mat_index_test.test | 10 | 0.001135s | 0.001116s | 0.001128s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.001099s | 0.001128s | 0.001120s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.001124s | 0.001122s | 0.001168s | byte equality observed |
| math_test.test | 10 | 0.001684s | 0.001671s | 0.001473s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.001077s | 0.001113s | 0.001158s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.001048s | 0.001134s | 0.001112s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.001038s | 0.001136s | 0.001119s | byte equality observed |
| minus_m_test.test | 10 | 0.001067s | 0.001154s | 0.001115s | byte equality observed |
| minus_mm_test.test | 10 | 0.001066s | 0.001117s | 0.001093s | byte equality observed |
| minus_q_test.test | 10 | 0.001058s | 0.001127s | 0.001114s | byte equality observed |
| minus_qq_test.test | 10 | 0.001080s | 0.001102s | 0.001125s | byte equality observed |
| minus_v_test.test | 10 | 0.001033s | 0.001075s | 0.001123s | byte equality observed |
| minus_vv_test.test | 10 | 0.001096s | 0.001120s | 0.001114s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.001087s | 0.001096s | 0.001131s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.001140s | 0.001142s | 0.001128s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.001135s | 0.001092s | 0.001141s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.001138s | 0.001067s | 0.001120s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.001114s | 0.001061s | 0.001140s | byte equality observed |
| mul_mm_test.test | 10 | 0.001137s | 0.001062s | 0.001121s | byte equality observed |
| mul_ms_test.test | 10 | 0.001134s | 0.001103s | 0.001103s | byte equality observed |
| mul_mv_test.test | 10 | 0.001138s | 0.001071s | 0.001045s | byte equality observed |
| mul_qq_test.test | 10 | 0.001139s | 0.001146s | 0.001120s | byte equality observed |
| mul_qs_test.test | 10 | 0.001119s | 0.001123s | 0.001132s | byte equality observed |
| mul_qv_test.test | 10 | 0.001143s | 0.001128s | 0.001033s | byte equality observed |
| mul_sm_test.test | 10 | 0.001083s | 0.001112s | 0.001078s | byte equality observed |
| mul_sv_test.test | 10 | 0.001131s | 0.001121s | 0.001161s | byte equality observed |
| mul_vm_test.test | 10 | 0.001125s | 0.001121s | 0.001047s | byte equality observed |
| mul_vs_test.test | 10 | 0.001106s | 0.001128s | 0.001112s | byte equality observed |
| neg_col_test.test | 10 | 0.001094s | 0.001119s | 0.001181s | byte equality observed |
| neg_row_test.test | 10 | 0.001087s | 0.001147s | 0.001172s | byte equality observed |
| normalize_q_test.test | 10 | 0.001132s | 0.001128s | 0.001169s | byte equality observed |
| normalize_v_test.test | 10 | 0.001088s | 0.001116s | 0.001068s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.001139s | 0.001146s | 0.001074s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.001105s | 0.001120s | 0.001057s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.001116s | 0.001053s | 0.001157s | byte equality observed |
| plus_mm_test.test | 10 | 0.001128s | 0.001114s | 0.001142s | byte equality observed |
| plus_qq_test.test | 10 | 0.001122s | 0.001074s | 0.001145s | byte equality observed |
| plus_vv_test.test | 10 | 0.001127s | 0.001142s | 0.001126s | byte equality observed |
| projection_test.test | 9 | 0.001116s | 0.001076s | 0.001121s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.001100s | 0.001072s | 0.001134s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.001112s | 0.001100s | 0.001109s | byte equality observed |
| rot_mat_test.test | 1 | 0.041821s | 0.035095s | 0.032911s | byte equality observed |
| rot_quat_test.test | 10 | 0.001102s | 0.001121s | 0.001123s | byte equality observed |
| rotx_mat_test.test | 10 | 0.001132s | 0.001119s | 0.001139s | byte equality observed |
| rotx_quat_test.test | 10 | 0.001108s | 0.001145s | 0.001103s | byte equality observed |
| roty_mat_test.test | 10 | 0.001113s | 0.001110s | 0.001133s | byte equality observed |
| roty_quat_test.test | 10 | 0.001155s | 0.001151s | 0.001096s | byte equality observed |
| rotz_mat_test.test | 10 | 0.001124s | 0.001132s | 0.001155s | byte equality observed |
| rotz_quat_test.test | 10 | 0.001145s | 0.001138s | 0.001066s | byte equality observed |
| row_mat_test.test | 10 | 0.001131s | 0.001113s | 0.001032s | byte equality observed |
| row_test.test | 10 | 0.001130s | 0.001133s | 0.001063s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.001099s | 0.001098s | 0.001115s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.001116s | 0.001106s | 0.001064s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.001120s | 0.001069s | 0.001047s | byte equality observed |
| slerp_test.test | 2 | 0.016110s | 0.012877s | 0.013643s | byte equality observed |
| swap_cols_test.test | 10 | 0.001111s | 0.001134s | 0.001127s | byte equality observed |
| swap_rows_test.test | 10 | 0.001118s | 0.001117s | 0.001135s | byte equality observed |
| swizzle2_test.test | 10 | 0.001109s | 0.001113s | 0.001125s | byte equality observed |
| swizzle2_test2.test | 10 | 0.001124s | 0.001086s | 0.001116s | byte equality observed |
| swizzle2_test3.test | 10 | 0.001133s | 0.001091s | 0.001043s | byte equality observed |
| swizzle2_test4.test | 10 | 0.001091s | 0.001126s | 0.001112s | byte equality observed |
| swizzle3_test.test | 10 | 0.001067s | 0.001111s | 0.001112s | byte equality observed |
| swizzle3_test2.test | 10 | 0.001123s | 0.001083s | 0.001121s | byte equality observed |
| swizzle3_test3.test | 10 | 0.001108s | 0.001114s | 0.001131s | byte equality observed |
| swizzle3_test4.test | 10 | 0.001069s | 0.001105s | 0.001118s | byte equality observed |
| swizzle4_test.test | 10 | 0.001159s | 0.001094s | 0.001114s | byte equality observed |
| swizzle4_test2.test | 10 | 0.001117s | 0.001108s | 0.001096s | byte equality observed |
| swizzle4_test3.test | 10 | 0.001125s | 0.001097s | 0.001150s | byte equality observed |
| swizzle4_test4.test | 10 | 0.001140s | 0.001117s | 0.001072s | byte equality observed |
| to_string_test.test | 10 | 0.001144s | 0.001144s | 0.001128s | byte equality observed |
| transform_test.test | 10 | 0.001126s | 0.001138s | 0.001122s | byte equality observed |
| translation_mat_test.test | 10 | 0.001131s | 0.001125s | 0.001091s | byte equality observed |
| translation_test.test | 10 | 0.001128s | 0.001107s | 0.001137s | byte equality observed |
| transpose_test.test | 10 | 0.001126s | 0.001129s | 0.001096s | byte equality observed |
| vec_index_test.test | 10 | 0.001132s | 0.001128s | 0.001107s | byte equality observed |
| vec_register_test.test | 10 | 0.001125s | 0.001142s | 0.001128s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.001075s | 0.001132s | 0.001045s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.001058s | 0.001134s | 0.001138s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.001095s | 0.001119s | 0.001115s | byte equality observed |
| zero_mat_test.test | 10 | 0.001117s | 0.001102s | 0.001116s | byte equality observed |
| zero_quat_test.test | 10 | 0.001122s | 0.001030s | 0.001112s | byte equality observed |
| zero_vec_test.test | 10 | 0.001141s | 0.001144s | 0.001120s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53202787784).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
