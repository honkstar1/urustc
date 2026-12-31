# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.339770 | 0.866985 | 1.196182 | 0.002549 | 0.002568 | 0.002547 |
| mat_traits_array_test.test | RUN | 0.266842 | 0.874901 | 0.958698 | 0.001533 | 0.001451 | 0.001753 |
| mat_traits_std_array_test.test | RUN | 0.266253 | 0.691729 | 0.992691 | 0.001865 | 0.001764 | 0.001549 |
| vec_traits_array_test.test | RUN | 0.225143 | 0.673383 | 0.817338 | 0.001782 | 0.001844 | 0.001663 |
| vec_traits_gnuc_test.test | RUN | 0.415490 | 0.861050 | 1.649679 | 0.001851 | 0.001720 | 0.001968 |
| vec_traits_std_array_test.test | RUN | 0.229821 | 0.526508 | 0.829264 | 0.001834 | 0.001859 | 0.001879 |
| quat_traits_array_test.test | RUN | 0.225240 | 0.708608 | 0.778567 | 0.001861 | 0.001733 | 0.001765 |
| quat_traits_std_array_test.test | RUN | 0.225680 | 0.549379 | 0.767269 | 0.001670 | 0.001804 | 0.002114 |
| access_m_test.test | RUN | 0.357264 | 1.345452 | 1.777488 | 0.001845 | 0.002109 | 0.001651 |
| access_m_fail1.test | COMPILE_FAIL | 0.036828 | 0.058234 | 0.128220 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.035951 | 0.058475 | 0.132577 | — | — | — |
| access_q_test.test | RUN | 0.296269 | 0.647152 | 0.995160 | 0.001791 | 0.001713 | 0.002083 |
| access_q_fail.test | COMPILE_FAIL | 0.027093 | 0.049486 | 0.097203 | — | — | — |
| access_v_test.test | RUN | 0.297206 | 0.690313 | 1.041608 | 0.001704 | 0.001926 | 0.001715 |
| access_v_fail1.test | COMPILE_FAIL | 0.025180 | 0.043591 | 0.086501 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.023359 | 0.043152 | 0.086328 | — | — | — |
| assign_test.test | RUN | 0.453636 | 1.083030 | 1.866204 | 0.001822 | 0.002163 | 0.002067 |
| to_string_test.test | RUN | 0.554936 | 1.714657 | 9.995279 | 0.001768 | 0.001776 | 0.002022 |
| cmp_vv_test.test | RUN | 0.383853 | 0.882424 | 1.326446 | 0.001731 | 0.001948 | 0.001764 |
| cross_test.test | RUN | 0.369065 | 0.823451 | 1.323781 | 0.001825 | 0.001952 | 0.001601 |
| div_eq_vs_test.test | RUN | 0.346933 | 0.761643 | 1.202159 | 0.001911 | 0.001818 | 0.001918 |
| div_vs_test.test | RUN | 0.363068 | 0.931732 | 1.355570 | 0.001857 | 0.001743 | 0.001648 |
| dot_vv_test.test | RUN | 0.347996 | 0.815642 | 1.274626 | 0.001936 | 0.001858 | 0.001764 |
| eq_vv_test.test | RUN | 0.379817 | 0.915305 | 1.287848 | 0.001849 | 0.001758 | 0.002025 |
| mag_v_test.test | RUN | 0.346343 | 0.770577 | 1.238614 | 0.001958 | 0.001854 | 0.001748 |
| mag_sqr_v_test.test | RUN | 0.338249 | 0.756973 | 1.242902 | 0.001843 | 0.002073 | 0.001574 |
| minus_v_test.test | RUN | 0.354160 | 0.886724 | 1.202329 | 0.001804 | 0.002065 | 0.001920 |
| minus_eq_vv_test.test | RUN | 0.357859 | 0.858331 | 1.266105 | 0.001903 | 0.001884 | 0.001668 |
| minus_vv_test.test | RUN | 0.362755 | 0.917625 | 1.350682 | 0.001782 | 0.001912 | 0.002068 |
| mul_eq_vs_test.test | RUN | 0.345837 | 0.750806 | 1.260635 | 0.001748 | 0.001908 | 0.002005 |
| mul_vs_test.test | RUN | 0.368416 | 0.914294 | 1.324982 | 0.001751 | 0.002114 | 0.002018 |
| mul_sv_test.test | RUN | 0.373243 | 0.922422 | 1.259023 | 0.002037 | 0.002030 | 0.001848 |
| mul_vm_test.test | RUN | 0.493804 | 1.650051 | 2.002789 | 0.001774 | 0.001896 | 0.002226 |
| normalize_v_test.test | RUN | 0.370687 | 1.114389 | 1.249349 | 0.002102 | 0.001855 | 0.002068 |
| plus_eq_vv_test.test | RUN | 0.355041 | 0.864581 | 1.273827 | 0.001890 | 0.002002 | 0.002037 |
| plus_vv_test.test | RUN | 0.376031 | 0.918140 | 1.278007 | 0.001737 | 0.002104 | 0.001834 |
| scalar_cast_v_test.test | RUN | 0.333971 | 0.688950 | 1.117049 | 0.001770 | 0.001792 | 0.001675 |
| vec_index_test.test | RUN | 0.293927 | 0.694785 | 1.044612 | 0.001757 | 0.001800 | 0.001979 |
| vec_register_test.test | RUN | 0.197194 | 0.625827 | 0.762292 | 0.001953 | 0.001964 | 0.001834 |
| cmp_mm_test.test | RUN | 0.570470 | 2.009821 | 2.522873 | 0.002038 | 0.002122 | 0.002100 |
| determinant_test.test | RUN | 0.402756 | 1.023287 | 1.473957 | 0.002024 | 0.001906 | 0.001976 |
| div_eq_ms_test.test | RUN | 0.404721 | 0.964473 | 1.626041 | 0.001798 | 0.002036 | 0.001993 |
| div_ms_test.test | RUN | 0.474975 | 1.495513 | 1.959726 | 0.001994 | 0.001905 | 0.001764 |
| eq_mm_test.test | RUN | 0.552684 | 1.855183 | 2.404345 | 0.001958 | 0.001704 | 0.001758 |
| minus_m_test.test | RUN | 0.477381 | 1.495056 | 1.972691 | 0.001827 | 0.002024 | 0.001956 |
| minus_eq_mm_test.test | RUN | 0.454170 | 1.393631 | 1.770240 | 0.001922 | 0.001934 | 0.001645 |
| minus_mm_test.test | RUN | 0.481796 | 1.738284 | 2.082183 | 0.002036 | 0.002024 | 0.002200 |
| mul_eq_mm_test.test | RUN | 0.414401 | 1.287500 | 1.583271 | 0.002114 | 0.001798 | 0.002156 |
| mul_eq_ms_test.test | RUN | 0.411670 | 0.958905 | 1.677663 | 0.002030 | 0.002070 | 0.002076 |
| mul_mm_test.test | RUN | 0.620320 | 2.899166 | 2.649970 | 0.001851 | 0.001871 | 0.002090 |
| mul_ms_test.test | RUN | 0.480571 | 1.516693 | 1.979348 | 0.001963 | 0.001915 | 0.001896 |
| mul_sm_test.test | RUN | 0.466337 | 1.513697 | 1.968296 | 0.002008 | 0.001996 | 0.002016 |
| mul_mv_test.test | RUN | 0.497356 | 1.617289 | 2.094280 | 0.002044 | 0.001845 | 0.002004 |
| inverse_m_test.test | RUN | 0.660327 | 2.898675 | 2.756062 | 0.002110 | 0.002094 | 0.001998 |
| plus_eq_mm_test.test | RUN | 0.441231 | 1.386994 | 1.772772 | 0.002113 | 0.002114 | 0.001998 |
| plus_mm_test.test | RUN | 0.488044 | 1.716560 | 2.053024 | 0.002174 | 0.001950 | 0.001826 |
| scalar_cast_m_test.test | RUN | 0.372983 | 0.811749 | 1.308944 | 0.002066 | 0.001952 | 0.002008 |
| mat_index_test.test | RUN | 0.308436 | 0.739473 | 1.084543 | 0.002018 | 0.002100 | 0.002056 |
| cmp_qq_test.test | RUN | 0.328563 | 0.718731 | 1.084930 | 0.002062 | 0.002008 | 0.001874 |
| conjugate_test.test | RUN | 0.346407 | 0.702690 | 1.175995 | 0.001977 | 0.002152 | 0.002096 |
| normalize_q_test.test | RUN | 0.346151 | 0.808883 | 1.217141 | 0.001939 | 0.001910 | 0.001811 |
| div_eq_qs_test.test | RUN | 0.329914 | 0.696475 | 1.109219 | 0.001818 | 0.001903 | 0.001994 |
| div_qs_test.test | RUN | 0.326501 | 0.721784 | 1.159716 | 0.002052 | 0.001880 | 0.001688 |
| dot_qq_test.test | RUN | 0.339214 | 0.701712 | 1.189294 | 0.002055 | 0.002305 | 0.002028 |
| eq_qq_test.test | RUN | 0.339155 | 0.739369 | 1.181756 | 0.001895 | 0.001770 | 0.002036 |
| inverse_q_test.test | RUN | 0.416435 | 0.970566 | 1.495203 | 0.001870 | 0.002118 | 0.002032 |
| mag_q_test.test | RUN | 0.332693 | 0.738437 | 1.125631 | 0.002005 | 0.001897 | 0.001972 |
| mag_sqr_q_test.test | RUN | 0.340190 | 0.723332 | 1.119808 | 0.002224 | 0.002143 | 0.001974 |
| minus_q_test.test | RUN | 0.338950 | 0.729773 | 1.138082 | 0.001848 | 0.001970 | 0.001928 |
| minus_eq_qq_test.test | RUN | 0.333556 | 0.741136 | 1.182424 | 0.001838 | 0.001483 | 0.001950 |
| minus_qq_test.test | RUN | 0.321674 | 0.734746 | 1.153116 | 0.001918 | 0.001948 | 0.001990 |
| mul_eq_qs_test.test | RUN | 0.329472 | 0.689794 | 1.133956 | 0.002008 | 0.002117 | 0.002125 |
| mul_qs_test.test | RUN | 0.334514 | 0.721028 | 1.168331 | 0.001832 | 0.002060 | 0.002090 |
| mul_qv_test.test | RUN | 0.411515 | 1.004854 | 1.500876 | 0.002016 | 0.002018 | 0.002054 |
| mul_qq_test.test | RUN | 0.404189 | 1.014880 | 1.450147 | 0.001791 | 0.002090 | 0.002044 |
| mul_eq_qq_test.test | RUN | 0.401885 | 1.022292 | 1.438288 | 0.001938 | 0.002022 | 0.001995 |
| plus_eq_qq_test.test | RUN | 0.333017 | 0.712706 | 1.190282 | 0.002042 | 0.002074 | 0.001638 |
| plus_qq_test.test | RUN | 0.343356 | 0.744048 | 1.114253 | 0.001760 | 0.002099 | 0.002058 |
| scalar_cast_q_test.test | RUN | 0.340951 | 0.681549 | 1.149995 | 0.002028 | 0.001907 | 0.002014 |
| slerp_test.test | RUN | 0.352518 | 1.404305 | 1.337929 | 0.024294 | 0.020153 | 0.021128 |
| convert_to_test.test | RUN | 0.480730 | 1.287036 | 2.097395 | 0.002053 | 0.002070 | 0.002036 |
| rot_mat_test.test | RUN | 0.757452 | 5.674602 | 6.026763 | 0.067745 | 0.054434 | 0.048714 |
| rot_quat_test.test | RUN | 0.422305 | 1.196649 | 1.491535 | 0.002018 | 0.002068 | 0.001806 |
| rotx_mat_test.test | RUN | 0.447773 | 1.527791 | 1.963037 | 0.001982 | 0.001952 | 0.001898 |
| rotx_quat_test.test | RUN | 0.408046 | 1.006404 | 1.379307 | 0.001890 | 0.002057 | 0.002046 |
| roty_mat_test.test | RUN | 0.432666 | 1.565357 | 1.724083 | 0.002078 | 0.002090 | 0.001862 |
| roty_quat_test.test | RUN | 0.402871 | 0.996069 | 1.445394 | 0.002126 | 0.002085 | 0.001974 |
| rotz_mat_test.test | RUN | 0.452823 | 1.705381 | 2.056010 | 0.001963 | 0.001904 | 0.001776 |
| rotz_quat_test.test | RUN | 0.392625 | 1.000631 | 1.301286 | 0.001768 | 0.001947 | 0.002076 |
| zero_vec_test.test | RUN | 0.354656 | 0.875227 | 1.128452 | 0.002037 | 0.001697 | 0.001744 |
| zero_mat_test.test | RUN | 0.430974 | 1.431687 | 1.677007 | 0.001655 | 0.001786 | 0.002082 |
| zero_quat_test.test | RUN | 0.331600 | 0.714770 | 1.192346 | 0.001819 | 0.001890 | 0.001850 |
| identity_mat_test.test | RUN | 0.401441 | 1.090428 | 1.465982 | 0.001807 | 0.001829 | 0.001946 |
| identity_quat_test.test | RUN | 0.334689 | 0.699041 | 1.166993 | 0.002098 | 0.002108 | 0.001691 |
| col_test.test | RUN | 0.656375 | 2.237582 | 3.192390 | 0.002098 | 0.001779 | 0.002118 |
| col_mat_test.test | RUN | 0.426796 | 0.991579 | 1.581542 | 0.001884 | 0.001950 | 0.002076 |
| neg_col_test.test | RUN | 0.469517 | 1.386642 | 1.981670 | 0.001841 | 0.002077 | 0.001714 |
| neg_row_test.test | RUN | 0.501191 | 1.449056 | 1.968068 | 0.002240 | 0.001696 | 0.002106 |
| del_col_test.test | RUN | 0.504350 | 1.554511 | 1.986371 | 0.001960 | 0.002089 | 0.002314 |
| del_row_test.test | RUN | 0.499475 | 1.587682 | 2.009016 | 0.002082 | 0.002114 | 0.001986 |
| del_row_col_test.test | RUN | 0.716504 | 2.911989 | 3.788928 | 0.002084 | 0.002111 | 0.001718 |
| swap_cols_test.test | RUN | 0.831330 | 3.812685 | 4.636555 | 0.002054 | 0.001746 | 0.001965 |
| swap_rows_test.test | RUN | 0.870163 | 4.073077 | 4.589089 | 0.002046 | 0.002088 | 0.001918 |
| diag_test.test | RUN | 0.436019 | 1.052955 | 1.656489 | 0.001936 | 0.001998 | 0.002027 |
| diag_mat_test.test | RUN | 0.429706 | 1.049439 | 1.469048 | 0.001875 | 0.001838 | 0.002076 |
| row_test.test | RUN | 0.636398 | 2.182425 | 3.065355 | 0.001977 | 0.002124 | 0.002016 |
| row_mat_test.test | RUN | 0.424841 | 0.986207 | 1.466798 | 0.002127 | 0.001876 | 0.001763 |
| transpose_test.test | RUN | 0.504978 | 1.472366 | 2.027928 | 0.002218 | 0.002125 | 0.002064 |
| translation_test.test | RUN | 0.388827 | 0.936819 | 1.532014 | 0.001787 | 0.001854 | 0.001832 |
| translation_mat_test.test | RUN | 0.435756 | 0.980702 | 1.665091 | 0.002020 | 0.001720 | 0.001974 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.148674 | 0.296240 | 0.482233 | — | — | — |
| swizzle2_test2.test | RUN | 0.186873 | 0.411982 | 0.626505 | 0.001716 | 0.001889 | 0.001872 |
| swizzle2_test3.test | RUN | 0.184716 | 0.412984 | 0.628943 | 0.001976 | 0.001863 | 0.001984 |
| swizzle2_test4.test | RUN | 0.177199 | 0.401168 | 0.610744 | 0.001669 | 0.002064 | 0.001971 |
| swizzle2_test.test | RUN | 0.547238 | 1.169291 | 2.155724 | 0.001902 | 0.001874 | 0.002078 |
| swizzle3_test2.test | RUN | 0.207287 | 0.441613 | 0.711516 | 0.001946 | 0.001742 | 0.001664 |
| swizzle3_test3.test | RUN | 0.203401 | 0.448316 | 0.726247 | 0.001752 | 0.001865 | 0.001736 |
| swizzle3_test4.test | RUN | 0.205320 | 0.455545 | 0.712233 | 0.001709 | 0.001531 | 0.001741 |
| swizzle3_test.test | RUN | 0.558914 | 1.163085 | 2.105699 | 0.001897 | 0.002046 | 0.002040 |
| swizzle4_test2.test | RUN | 0.330344 | 0.650835 | 1.253570 | 0.001892 | 0.002118 | 0.001960 |
| swizzle4_test3.test | RUN | 0.339471 | 0.643747 | 1.269122 | 0.001820 | 0.001766 | 0.002080 |
| swizzle4_test4.test | RUN | 0.350978 | 0.675202 | 1.257339 | 0.001750 | 0.001756 | 0.001826 |
| swizzle4_test.test | RUN | 0.564670 | 1.303054 | 2.294131 | 0.001802 | 0.001844 | 0.001944 |
| deduce_scalar_test.test | COMPILE | 0.030113 | 0.059483 | 0.107396 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.218338 | 0.492530 | 0.721255 | 0.001864 | 0.002016 | 0.001651 |
| deduce_scalar_mv_test.test | RUN | 0.257662 | 0.563483 | 0.912076 | 0.001840 | 0.002076 | 0.001918 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.023868 | 0.038134 | 0.073668 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.027285 | 0.056419 | 0.081559 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.024439 | 0.052353 | 0.080757 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.024358 | 0.053162 | 0.082257 | — | — | — |
| interop_test.test | RUN | 0.250537 | 0.707658 | 1.387700 | 0.000631 | 0.000891 | 0.002018 |
| transform_test.test | RUN | 0.496722 | 1.057568 | 1.712171 | 0.001476 | 0.001554 | 0.001297 |
| projection_test.test | RUN | 0.350918 | 0.673560 | 1.191446 | 0.001409 | 0.001448 | 0.001393 |
| scalar_traits_test.test | COMPILE | 0.028857 | 0.056104 | 0.092908 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.918× | 0.912×, 0.924× | 0.991× |
| clang | 0.949× | 0.958×, 0.939× | 0.993× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52942221194).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.001182s | 0.001175s | 0.001210s | byte equality observed |
| access_q_test.test | 10 | 0.001216s | 0.001200s | 0.001181s | byte equality observed |
| access_v_test.test | 10 | 0.001186s | 0.001181s | 0.001217s | byte equality observed |
| assign_test.test | 10 | 0.001197s | 0.001169s | 0.001207s | byte equality observed |
| cmp_mm_test.test | 10 | 0.001200s | 0.001220s | 0.001252s | byte equality observed |
| cmp_qq_test.test | 10 | 0.001178s | 0.001213s | 0.001250s | byte equality observed |
| cmp_vv_test.test | 10 | 0.001237s | 0.001223s | 0.001184s | byte equality observed |
| col_mat_test.test | 10 | 0.001220s | 0.001228s | 0.001229s | byte equality observed |
| col_test.test | 10 | 0.001229s | 0.001223s | 0.001203s | byte equality observed |
| conjugate_test.test | 10 | 0.001207s | 0.001168s | 0.001166s | byte equality observed |
| convert_to_test.test | 10 | 0.001208s | 0.001187s | 0.001232s | byte equality observed |
| cross_test.test | 10 | 0.001216s | 0.001247s | 0.001194s | byte equality observed |
| deduce_scalar_mq_test.test | 9 | 0.001228s | 0.001163s | 0.001207s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.001258s | 0.001222s | 0.001248s | byte equality observed |
| del_col_test.test | 10 | 0.001184s | 0.001226s | 0.001200s | byte equality observed |
| del_row_col_test.test | 10 | 0.001231s | 0.001152s | 0.001185s | byte equality observed |
| del_row_test.test | 10 | 0.001161s | 0.001216s | 0.001197s | byte equality observed |
| determinant_test.test | 10 | 0.001220s | 0.001238s | 0.001201s | byte equality observed |
| diag_mat_test.test | 10 | 0.001177s | 0.001175s | 0.001201s | byte equality observed |
| diag_test.test | 10 | 0.001203s | 0.001213s | 0.001209s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.001203s | 0.001244s | 0.001167s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.001203s | 0.001170s | 0.001206s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.001236s | 0.001202s | 0.001189s | byte equality observed |
| div_ms_test.test | 10 | 0.001206s | 0.001264s | 0.001199s | byte equality observed |
| div_qs_test.test | 10 | 0.001229s | 0.001210s | 0.001210s | byte equality observed |
| div_vs_test.test | 10 | 0.001185s | 0.001193s | 0.001187s | byte equality observed |
| dot_qq_test.test | 10 | 0.001182s | 0.001201s | 0.001222s | byte equality observed |
| dot_vv_test.test | 10 | 0.001214s | 0.001251s | 0.001215s | byte equality observed |
| eq_mm_test.test | 8 | 0.001202s | 0.001197s | 0.001193s | byte equality observed |
| eq_qq_test.test | 10 | 0.001197s | 0.001203s | 0.001242s | byte equality observed |
| eq_vv_test.test | 10 | 0.001228s | 0.001187s | 0.001223s | byte equality observed |
| identity_mat_test.test | 10 | 0.001218s | 0.001172s | 0.001220s | byte equality observed |
| identity_quat_test.test | 10 | 0.001207s | 0.001178s | 0.001209s | byte equality observed |
| interop_test.test | 10 | 0.000574s | 0.000554s | 0.001152s | byte equality observed |
| inverse_m_test.test | 10 | 0.001280s | 0.001224s | 0.001243s | byte equality observed |
| inverse_q_test.test | 10 | 0.001165s | 0.001218s | 0.001195s | byte equality observed |
| mag_q_test.test | 10 | 0.001212s | 0.001160s | 0.001209s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.001210s | 0.001209s | 0.001203s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.001180s | 0.001239s | 0.001245s | byte equality observed |
| mag_v_test.test | 10 | 0.001202s | 0.001187s | 0.001205s | byte equality observed |
| mat_index_test.test | 10 | 0.001202s | 0.001181s | 0.001203s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.001216s | 0.001208s | 0.001254s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.001176s | 0.001165s | 0.001177s | byte equality observed |
| math_test.test | 10 | 0.001835s | 0.001751s | 0.001565s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.001182s | 0.001182s | 0.001158s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.001187s | 0.001237s | 0.001175s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.001225s | 0.001160s | 0.001208s | byte equality observed |
| minus_m_test.test | 10 | 0.001200s | 0.001216s | 0.001230s | byte equality observed |
| minus_mm_test.test | 10 | 0.001196s | 0.001161s | 0.001238s | byte equality observed |
| minus_q_test.test | 10 | 0.001202s | 0.001233s | 0.001211s | byte equality observed |
| minus_qq_test.test | 10 | 0.001212s | 0.001207s | 0.001169s | byte equality observed |
| minus_v_test.test | 10 | 0.001212s | 0.001200s | 0.001196s | byte equality observed |
| minus_vv_test.test | 9 | 0.001182s | 0.001202s | 0.001191s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.001204s | 0.001217s | 0.001211s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.001226s | 0.001211s | 0.001213s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.001207s | 0.001203s | 0.001230s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.001207s | 0.001209s | 0.001227s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.001228s | 0.001176s | 0.001193s | byte equality observed |
| mul_mm_test.test | 10 | 0.001227s | 0.001228s | 0.001168s | byte equality observed |
| mul_ms_test.test | 10 | 0.001242s | 0.001189s | 0.001198s | byte equality observed |
| mul_mv_test.test | 10 | 0.001208s | 0.001189s | 0.001199s | byte equality observed |
| mul_qq_test.test | 10 | 0.001209s | 0.001189s | 0.001204s | byte equality observed |
| mul_qs_test.test | 10 | 0.001203s | 0.001167s | 0.001193s | byte equality observed |
| mul_qv_test.test | 10 | 0.001226s | 0.001224s | 0.001269s | byte equality observed |
| mul_sm_test.test | 10 | 0.001195s | 0.001247s | 0.001191s | byte equality observed |
| mul_sv_test.test | 10 | 0.001195s | 0.001213s | 0.001218s | byte equality observed |
| mul_vm_test.test | 10 | 0.001223s | 0.001204s | 0.001221s | byte equality observed |
| mul_vs_test.test | 10 | 0.001193s | 0.001194s | 0.001212s | byte equality observed |
| neg_col_test.test | 10 | 0.001194s | 0.001245s | 0.001219s | byte equality observed |
| neg_row_test.test | 10 | 0.001225s | 0.001179s | 0.001197s | byte equality observed |
| normalize_q_test.test | 10 | 0.001193s | 0.001162s | 0.001176s | byte equality observed |
| normalize_v_test.test | 10 | 0.001202s | 0.001185s | 0.001220s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.001214s | 0.001211s | 0.001190s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.001226s | 0.001187s | 0.001212s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.001182s | 0.001194s | 0.001210s | byte equality observed |
| plus_mm_test.test | 10 | 0.001190s | 0.001202s | 0.001203s | byte equality observed |
| plus_qq_test.test | 10 | 0.001214s | 0.001177s | 0.001166s | byte equality observed |
| plus_vv_test.test | 10 | 0.001215s | 0.001226s | 0.001217s | byte equality observed |
| projection_test.test | 10 | 0.001225s | 0.001229s | 0.001217s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.001235s | 0.001214s | 0.001194s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.001177s | 0.001173s | 0.001233s | byte equality observed |
| rot_mat_test.test | 1 | 0.047270s | 0.031380s | 0.032894s | byte equality observed |
| rot_quat_test.test | 10 | 0.001100s | 0.001119s | 0.001095s | byte equality observed |
| rotx_mat_test.test | 10 | 0.001098s | 0.001174s | 0.001123s | byte equality observed |
| rotx_quat_test.test | 10 | 0.001133s | 0.001260s | 0.001293s | byte equality observed |
| roty_mat_test.test | 10 | 0.001215s | 0.001196s | 0.001238s | byte equality observed |
| roty_quat_test.test | 10 | 0.001252s | 0.001165s | 0.001215s | byte equality observed |
| rotz_mat_test.test | 10 | 0.001191s | 0.001213s | 0.001248s | byte equality observed |
| rotz_quat_test.test | 10 | 0.001233s | 0.001213s | 0.001251s | byte equality observed |
| row_mat_test.test | 10 | 0.001218s | 0.001189s | 0.001229s | byte equality observed |
| row_test.test | 10 | 0.001256s | 0.001184s | 0.001242s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.001207s | 0.001178s | 0.001169s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.001216s | 0.001204s | 0.001186s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.001145s | 0.001171s | 0.001166s | byte equality observed |
| slerp_test.test | 2 | 0.016521s | 0.013897s | 0.014571s | byte equality observed |
| swap_cols_test.test | 10 | 0.001096s | 0.001098s | 0.001121s | byte equality observed |
| swap_rows_test.test | 10 | 0.001147s | 0.001214s | 0.001132s | byte equality observed |
| swizzle2_test.test | 10 | 0.001223s | 0.001230s | 0.001194s | byte equality observed |
| swizzle2_test2.test | 10 | 0.001220s | 0.001179s | 0.001300s | byte equality observed |
| swizzle2_test3.test | 10 | 0.001175s | 0.001220s | 0.001282s | byte equality observed |
| swizzle2_test4.test | 9 | 0.001179s | 0.001196s | 0.001272s | byte equality observed |
| swizzle3_test.test | 10 | 0.001197s | 0.001201s | 0.001394s | byte equality observed |
| swizzle3_test2.test | 10 | 0.001207s | 0.001203s | 0.001405s | byte equality observed |
| swizzle3_test3.test | 10 | 0.001174s | 0.001197s | 0.001426s | byte equality observed |
| swizzle3_test4.test | 10 | 0.001199s | 0.001252s | 0.001409s | byte equality observed |
| swizzle4_test.test | 10 | 0.001204s | 0.001195s | 0.001400s | byte equality observed |
| swizzle4_test2.test | 10 | 0.001199s | 0.001176s | 0.001438s | byte equality observed |
| swizzle4_test3.test | 10 | 0.001217s | 0.001202s | 0.001465s | byte equality observed |
| swizzle4_test4.test | 10 | 0.001231s | 0.001237s | 0.001393s | byte equality observed |
| to_string_test.test | 10 | 0.001264s | 0.001221s | 0.001468s | byte equality observed |
| transform_test.test | 9 | 0.001204s | 0.001171s | 0.001444s | byte equality observed |
| translation_mat_test.test | 10 | 0.001232s | 0.001253s | 0.001410s | byte equality observed |
| translation_test.test | 10 | 0.001236s | 0.001207s | 0.001401s | byte equality observed |
| transpose_test.test | 10 | 0.001200s | 0.001233s | 0.001449s | byte equality observed |
| vec_index_test.test | 10 | 0.001211s | 0.001215s | 0.001384s | byte equality observed |
| vec_register_test.test | 10 | 0.001233s | 0.001202s | 0.001431s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.001226s | 0.001202s | 0.001438s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.001193s | 0.001216s | 0.001371s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.001214s | 0.001270s | 0.001409s | byte equality observed |
| zero_mat_test.test | 10 | 0.001300s | 0.001272s | 0.001440s | byte equality observed |
| zero_quat_test.test | 10 | 0.001269s | 0.001270s | 0.001389s | byte equality observed |
| zero_vec_test.test | 10 | 0.001277s | 0.001363s | 0.001416s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52942221194).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
