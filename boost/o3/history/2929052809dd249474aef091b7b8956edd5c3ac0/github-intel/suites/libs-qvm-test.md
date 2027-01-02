# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.194070 | 0.564807 | 0.599657 | 0.001762 | 0.001457 | 0.001516 |
| mat_traits_array_test.test | RUN | 0.155077 | 0.563135 | 0.470211 | 0.001284 | 0.001159 | 0.001020 |
| mat_traits_std_array_test.test | RUN | 0.155597 | 0.421753 | 0.465709 | 0.001218 | 0.001478 | 0.001160 |
| vec_traits_array_test.test | RUN | 0.129633 | 0.433685 | 0.393592 | 0.001064 | 0.001395 | 0.001101 |
| vec_traits_gnuc_test.test | RUN | 0.245675 | 0.520916 | 0.768371 | 0.001421 | 0.001294 | 0.001397 |
| vec_traits_std_array_test.test | RUN | 0.136216 | 0.341636 | 0.396243 | 0.001223 | 0.001171 | 0.001192 |
| quat_traits_array_test.test | RUN | 0.131570 | 0.451940 | 0.398491 | 0.001130 | 0.001255 | 0.001087 |
| quat_traits_std_array_test.test | RUN | 0.129124 | 0.331899 | 0.391383 | 0.001058 | 0.001433 | 0.001333 |
| access_m_test.test | RUN | 0.212540 | 0.808885 | 0.884108 | 0.001502 | 0.001217 | 0.001095 |
| access_m_fail1.test | COMPILE_FAIL | 0.019485 | 0.035638 | 0.059830 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.019834 | 0.035432 | 0.060812 | — | — | — |
| access_q_test.test | RUN | 0.176477 | 0.411607 | 0.525248 | 0.001201 | 0.001411 | 0.001251 |
| access_q_fail.test | COMPILE_FAIL | 0.015245 | 0.027026 | 0.050429 | — | — | — |
| access_v_test.test | RUN | 0.175268 | 0.434631 | 0.515893 | 0.001154 | 0.001151 | 0.001172 |
| access_v_fail1.test | COMPILE_FAIL | 0.013984 | 0.025233 | 0.044058 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.014324 | 0.025551 | 0.044817 | — | — | — |
| assign_test.test | RUN | 0.267732 | 0.698116 | 0.954715 | 0.001172 | 0.001378 | 0.001234 |
| to_string_test.test | RUN | 0.339462 | 1.201241 | 5.665948 | 0.001310 | 0.001343 | 0.001343 |
| cmp_vv_test.test | RUN | 0.217997 | 0.563111 | 0.639284 | 0.001299 | 0.001465 | 0.001155 |
| cross_test.test | RUN | 0.211444 | 0.511647 | 0.640263 | 0.001340 | 0.001425 | 0.001240 |
| div_eq_vs_test.test | RUN | 0.202898 | 0.477830 | 0.629540 | 0.001249 | 0.001171 | 0.001245 |
| div_vs_test.test | RUN | 0.212751 | 0.587474 | 0.660745 | 0.001139 | 0.001386 | 0.001218 |
| dot_vv_test.test | RUN | 0.201356 | 0.525852 | 0.620183 | 0.001198 | 0.001168 | 0.001326 |
| eq_vv_test.test | RUN | 0.225928 | 0.589147 | 0.694753 | 0.001288 | 0.001342 | 0.001313 |
| mag_v_test.test | RUN | 0.204328 | 0.497861 | 0.594894 | 0.001294 | 0.001220 | 0.001214 |
| mag_sqr_v_test.test | RUN | 0.201372 | 0.474569 | 0.568016 | 0.001200 | 0.001229 | 0.001171 |
| minus_v_test.test | RUN | 0.207607 | 0.564930 | 0.664507 | 0.001093 | 0.001281 | 0.001490 |
| minus_eq_vv_test.test | RUN | 0.210786 | 0.540100 | 0.641473 | 0.001291 | 0.001233 | 0.001237 |
| minus_vv_test.test | RUN | 0.215960 | 0.599750 | 0.653145 | 0.001154 | 0.001306 | 0.001241 |
| mul_eq_vs_test.test | RUN | 0.202427 | 0.466452 | 0.630581 | 0.001181 | 0.001206 | 0.001221 |
| mul_vs_test.test | RUN | 0.216616 | 0.590184 | 0.659175 | 0.001128 | 0.001303 | 0.001240 |
| mul_sv_test.test | RUN | 0.221793 | 0.589704 | 0.678357 | 0.001258 | 0.001243 | 0.001177 |
| mul_vm_test.test | RUN | 0.295781 | 1.055824 | 1.052584 | 0.001106 | 0.001197 | 0.001185 |
| normalize_v_test.test | RUN | 0.219166 | 0.714626 | 0.688866 | 0.001255 | 0.001392 | 0.001241 |
| plus_eq_vv_test.test | RUN | 0.206260 | 0.546049 | 0.596595 | 0.001148 | 0.001336 | 0.001330 |
| plus_vv_test.test | RUN | 0.219293 | 0.584810 | 0.659608 | 0.001309 | 0.001292 | 0.001216 |
| scalar_cast_v_test.test | RUN | 0.195234 | 0.437243 | 0.559451 | 0.001031 | 0.001375 | 0.001404 |
| vec_index_test.test | RUN | 0.173151 | 0.450944 | 0.531862 | 0.001299 | 0.001378 | 0.001191 |
| vec_register_test.test | RUN | 0.115750 | 0.401323 | 0.385095 | 0.001388 | 0.001398 | 0.001208 |
| cmp_mm_test.test | RUN | 0.354574 | 1.315033 | 1.367535 | 0.001242 | 0.001403 | 0.001330 |
| determinant_test.test | RUN | 0.233668 | 0.667874 | 0.727053 | 0.001357 | 0.001507 | 0.001259 |
| div_eq_ms_test.test | RUN | 0.241864 | 0.605718 | 0.840230 | 0.001257 | 0.001199 | 0.001294 |
| div_ms_test.test | RUN | 0.290266 | 0.977259 | 1.024308 | 0.001238 | 0.001188 | 0.001204 |
| eq_mm_test.test | RUN | 0.328199 | 1.199467 | 1.275842 | 0.001338 | 0.001492 | 0.001240 |
| minus_m_test.test | RUN | 0.284027 | 0.963421 | 0.970101 | 0.001316 | 0.001542 | 0.001268 |
| minus_eq_mm_test.test | RUN | 0.274019 | 0.897166 | 0.922746 | 0.001286 | 0.001414 | 0.001346 |
| minus_mm_test.test | RUN | 0.293990 | 1.138138 | 1.092879 | 0.001185 | 0.001493 | 0.001386 |
| mul_eq_mm_test.test | RUN | 0.246992 | 0.839236 | 0.817047 | 0.001425 | 0.001192 | 0.001144 |
| mul_eq_ms_test.test | RUN | 0.238697 | 0.603897 | 0.847632 | 0.001282 | 0.001479 | 0.001268 |
| mul_mm_test.test | RUN | 0.377487 | 1.878812 | 1.362582 | 0.001281 | 0.001575 | 0.001320 |
| mul_ms_test.test | RUN | 0.288012 | 0.983613 | 1.040874 | 0.001408 | 0.001530 | 0.001192 |
| mul_sm_test.test | RUN | 0.291486 | 0.981336 | 1.037288 | 0.001372 | 0.001267 | 0.001215 |
| mul_mv_test.test | RUN | 0.295356 | 1.063483 | 1.050315 | 0.001316 | 0.001327 | 0.001287 |
| inverse_m_test.test | RUN | 0.406819 | 1.954138 | 1.477547 | 0.001301 | 0.001450 | 0.001262 |
| plus_eq_mm_test.test | RUN | 0.265943 | 0.897538 | 0.915379 | 0.001222 | 0.001424 | 0.001230 |
| plus_mm_test.test | RUN | 0.296641 | 1.154228 | 1.082117 | 0.001039 | 0.001508 | 0.001254 |
| scalar_cast_m_test.test | RUN | 0.226415 | 0.501937 | 0.666299 | 0.001191 | 0.001461 | 0.001257 |
| mat_index_test.test | RUN | 0.186431 | 0.490557 | 0.585311 | 0.001374 | 0.001317 | 0.001290 |
| cmp_qq_test.test | RUN | 0.198960 | 0.451689 | 0.558612 | 0.001194 | 0.001283 | 0.001327 |
| conjugate_test.test | RUN | 0.197165 | 0.468269 | 0.579367 | 0.001286 | 0.001478 | 0.001128 |
| normalize_q_test.test | RUN | 0.198590 | 0.521875 | 0.598341 | 0.001135 | 0.001122 | 0.001319 |
| div_eq_qs_test.test | RUN | 0.198160 | 0.440323 | 0.570814 | 0.001197 | 0.001365 | 0.001315 |
| div_qs_test.test | RUN | 0.197416 | 0.469584 | 0.588886 | 0.001232 | 0.001497 | 0.001300 |
| dot_qq_test.test | RUN | 0.197855 | 0.455685 | 0.568444 | 0.001185 | 0.001563 | 0.001246 |
| eq_qq_test.test | RUN | 0.200869 | 0.476968 | 0.595144 | 0.001259 | 0.001337 | 0.001391 |
| inverse_q_test.test | RUN | 0.242841 | 0.632001 | 0.732207 | 0.001220 | 0.001280 | 0.001281 |
| mag_q_test.test | RUN | 0.195492 | 0.454453 | 0.576706 | 0.001278 | 0.001470 | 0.001251 |
| mag_sqr_q_test.test | RUN | 0.198307 | 0.452880 | 0.575732 | 0.001187 | 0.001487 | 0.001336 |
| minus_q_test.test | RUN | 0.194352 | 0.471246 | 0.569123 | 0.001501 | 0.001423 | 0.001355 |
| minus_eq_qq_test.test | RUN | 0.200355 | 0.468535 | 0.575561 | 0.001209 | 0.001393 | 0.001242 |
| minus_qq_test.test | RUN | 0.198628 | 0.465755 | 0.584306 | 0.001338 | 0.001247 | 0.001408 |
| mul_eq_qs_test.test | RUN | 0.193928 | 0.438554 | 0.565531 | 0.001305 | 0.001413 | 0.001242 |
| mul_qs_test.test | RUN | 0.198259 | 0.467476 | 0.583581 | 0.001244 | 0.001334 | 0.001388 |
| mul_qv_test.test | RUN | 0.242505 | 0.633443 | 0.746140 | 0.001265 | 0.001524 | 0.001213 |
| mul_qq_test.test | RUN | 0.235856 | 0.638242 | 0.723485 | 0.001290 | 0.001214 | 0.001260 |
| mul_eq_qq_test.test | RUN | 0.237194 | 0.639511 | 0.713102 | 0.001200 | 0.001307 | 0.001190 |
| plus_eq_qq_test.test | RUN | 0.198044 | 0.454311 | 0.569869 | 0.001310 | 0.001443 | 0.001223 |
| plus_qq_test.test | RUN | 0.194351 | 0.470330 | 0.587527 | 0.001182 | 0.001229 | 0.001345 |
| scalar_cast_q_test.test | RUN | 0.190750 | 0.431174 | 0.569974 | 0.001285 | 0.001348 | 0.001158 |
| slerp_test.test | RUN | 0.214090 | 0.909835 | 0.688939 | 0.014930 | 0.013040 | 0.013526 |
| convert_to_test.test | RUN | 0.292991 | 0.832244 | 1.101437 | 0.001312 | 0.001235 | 0.001402 |
| rot_mat_test.test | RUN | 0.477037 | 3.835777 | 3.395059 | 0.031744 | 0.032788 | 0.033731 |
| rot_quat_test.test | RUN | 0.243356 | 0.759221 | 0.742048 | 0.001359 | 0.001525 | 0.001314 |
| rotx_mat_test.test | RUN | 0.259777 | 0.988406 | 0.988522 | 0.001468 | 0.001300 | 0.001394 |
| rotx_quat_test.test | RUN | 0.235318 | 0.645097 | 0.697708 | 0.001186 | 0.001280 | 0.001339 |
| roty_mat_test.test | RUN | 0.259735 | 1.011825 | 0.983516 | 0.001265 | 0.001338 | 0.001437 |
| roty_quat_test.test | RUN | 0.233300 | 0.644181 | 0.704977 | 0.001456 | 0.001543 | 0.001421 |
| rotz_mat_test.test | RUN | 0.267896 | 1.113130 | 0.987793 | 0.001300 | 0.001298 | 0.001332 |
| rotz_quat_test.test | RUN | 0.233490 | 0.645748 | 0.714297 | 0.001304 | 0.001546 | 0.001466 |
| zero_vec_test.test | RUN | 0.203853 | 0.561377 | 0.614917 | 0.001244 | 0.001192 | 0.001321 |
| zero_mat_test.test | RUN | 0.249415 | 0.923642 | 0.838979 | 0.001312 | 0.001235 | 0.001197 |
| zero_quat_test.test | RUN | 0.193952 | 0.461362 | 0.569192 | 0.001265 | 0.001448 | 0.001546 |
| identity_mat_test.test | RUN | 0.232309 | 0.659729 | 0.742264 | 0.001324 | 0.001341 | 0.001020 |
| identity_quat_test.test | RUN | 0.197912 | 0.447384 | 0.564082 | 0.001205 | 0.001363 | 0.001364 |
| col_test.test | RUN | 0.379014 | 1.419290 | 1.662778 | 0.001324 | 0.001200 | 0.001224 |
| col_mat_test.test | RUN | 0.247712 | 0.635238 | 0.783146 | 0.001229 | 0.001322 | 0.001368 |
| neg_col_test.test | RUN | 0.278464 | 0.901879 | 0.995591 | 0.001307 | 0.001341 | 0.001418 |
| neg_row_test.test | RUN | 0.285267 | 0.910981 | 0.986820 | 0.001360 | 0.001283 | 0.001278 |
| del_col_test.test | RUN | 0.293211 | 1.006125 | 1.035935 | 0.001304 | 0.001317 | 0.001285 |
| del_row_test.test | RUN | 0.291324 | 0.967405 | 1.032419 | 0.001332 | 0.001427 | 0.001253 |
| del_row_col_test.test | RUN | 0.409904 | 1.849704 | 1.913591 | 0.001250 | 0.001270 | 0.001506 |
| swap_cols_test.test | RUN | 0.505763 | 2.488940 | 2.327651 | 0.001316 | 0.001486 | 0.001313 |
| swap_rows_test.test | RUN | 0.542244 | 2.600280 | 2.316215 | 0.001374 | 0.001264 | 0.001198 |
| diag_test.test | RUN | 0.255748 | 0.669113 | 0.868240 | 0.001356 | 0.001449 | 0.001170 |
| diag_mat_test.test | RUN | 0.259444 | 0.644847 | 0.806961 | 0.001239 | 0.001376 | 0.001256 |
| row_test.test | RUN | 0.385862 | 1.408287 | 1.656433 | 0.001304 | 0.001456 | 0.001268 |
| row_mat_test.test | RUN | 0.247865 | 0.618914 | 0.749276 | 0.001391 | 0.001317 | 0.001257 |
| transpose_test.test | RUN | 0.298587 | 0.973536 | 1.046280 | 0.001327 | 0.001364 | 0.001357 |
| translation_test.test | RUN | 0.232887 | 0.603247 | 0.785187 | 0.001279 | 0.001359 | 0.001277 |
| translation_mat_test.test | RUN | 0.253922 | 0.604308 | 0.850170 | 0.001411 | 0.001234 | 0.001336 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.084121 | 0.172135 | 0.227252 | — | — | — |
| swizzle2_test2.test | RUN | 0.104051 | 0.259860 | 0.322372 | 0.001190 | 0.001232 | 0.001226 |
| swizzle2_test3.test | RUN | 0.101928 | 0.256908 | 0.314818 | 0.001356 | 0.001341 | 0.001189 |
| swizzle2_test4.test | RUN | 0.104189 | 0.263375 | 0.315451 | 0.001276 | 0.001412 | 0.001320 |
| swizzle2_test.test | RUN | 0.329335 | 0.710863 | 1.002569 | 0.001310 | 0.001199 | 0.001176 |
| swizzle3_test2.test | RUN | 0.117313 | 0.277200 | 0.348216 | 0.001302 | 0.001402 | 0.001108 |
| swizzle3_test3.test | RUN | 0.116653 | 0.282044 | 0.346485 | 0.001064 | 0.001151 | 0.001212 |
| swizzle3_test4.test | RUN | 0.115769 | 0.279621 | 0.347290 | 0.001239 | 0.001276 | 0.001143 |
| swizzle3_test.test | RUN | 0.334722 | 0.738882 | 0.992515 | 0.001282 | 0.001190 | 0.001247 |
| swizzle4_test2.test | RUN | 0.193498 | 0.397688 | 0.557449 | 0.001306 | 0.001323 | 0.001188 |
| swizzle4_test3.test | RUN | 0.195492 | 0.400298 | 0.558463 | 0.001213 | 0.001310 | 0.001151 |
| swizzle4_test4.test | RUN | 0.193156 | 0.399990 | 0.547747 | 0.001162 | 0.001222 | 0.001158 |
| swizzle4_test.test | RUN | 0.322848 | 0.801296 | 1.026806 | 0.001266 | 0.001409 | 0.001366 |
| deduce_scalar_test.test | COMPILE | 0.017303 | 0.038610 | 0.057445 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.125555 | 0.314014 | 0.371839 | 0.001198 | 0.001332 | 0.001316 |
| deduce_scalar_mv_test.test | RUN | 0.150822 | 0.346484 | 0.454051 | 0.001284 | 0.001245 | 0.001263 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.013342 | 0.024672 | 0.042659 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.014704 | 0.034153 | 0.050165 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.015046 | 0.033479 | 0.048854 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.015497 | 0.033357 | 0.048974 | — | — | — |
| interop_test.test | RUN | 0.156309 | 0.447901 | 0.568673 | 0.000561 | 0.000665 | 0.000870 |
| transform_test.test | RUN | 0.265653 | 0.619266 | 0.886828 | 0.000988 | 0.000881 | 0.000937 |
| projection_test.test | RUN | 0.200455 | 0.508642 | 0.594795 | 0.000966 | 0.000907 | 0.000915 |
| scalar_traits_test.test | COMPILE | 0.015747 | 0.034589 | 0.049903 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.986× | 0.983×, 0.988× | 1.002× |
| clang | 1.022× | 1.025×, 1.020× | 1.000× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53260633985).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.000795s | 0.000802s | 0.000800s | byte equality observed |
| access_q_test.test | 10 | 0.000789s | 0.000793s | 0.000793s | byte equality observed |
| access_v_test.test | 10 | 0.000836s | 0.000787s | 0.000797s | byte equality observed |
| assign_test.test | 10 | 0.000825s | 0.000793s | 0.000827s | byte equality observed |
| cmp_mm_test.test | 10 | 0.000826s | 0.000798s | 0.000852s | byte equality observed |
| cmp_qq_test.test | 10 | 0.000825s | 0.000778s | 0.000800s | byte equality observed |
| cmp_vv_test.test | 10 | 0.000825s | 0.000785s | 0.000808s | byte equality observed |
| col_mat_test.test | 10 | 0.000813s | 0.000779s | 0.000822s | byte equality observed |
| col_test.test | 10 | 0.000811s | 0.000819s | 0.000824s | byte equality observed |
| conjugate_test.test | 10 | 0.000816s | 0.000840s | 0.000841s | byte equality observed |
| convert_to_test.test | 10 | 0.000835s | 0.000839s | 0.000825s | byte equality observed |
| cross_test.test | 10 | 0.000813s | 0.000788s | 0.000828s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.000826s | 0.000790s | 0.000793s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.000836s | 0.000789s | 0.000800s | byte equality observed |
| del_col_test.test | 10 | 0.000775s | 0.000807s | 0.000780s | byte equality observed |
| del_row_col_test.test | 10 | 0.000812s | 0.000819s | 0.000806s | byte equality observed |
| del_row_test.test | 10 | 0.000820s | 0.000824s | 0.000802s | byte equality observed |
| determinant_test.test | 10 | 0.000819s | 0.000825s | 0.000818s | byte equality observed |
| diag_mat_test.test | 10 | 0.000816s | 0.000808s | 0.000790s | byte equality observed |
| diag_test.test | 10 | 0.000823s | 0.000812s | 0.000808s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.000825s | 0.000832s | 0.000815s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.000825s | 0.000847s | 0.000812s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.000831s | 0.000835s | 0.000840s | byte equality observed |
| div_ms_test.test | 10 | 0.000832s | 0.000822s | 0.000809s | byte equality observed |
| div_qs_test.test | 10 | 0.000811s | 0.000824s | 0.000817s | byte equality observed |
| div_vs_test.test | 10 | 0.000810s | 0.000797s | 0.000800s | byte equality observed |
| dot_qq_test.test | 10 | 0.000809s | 0.000785s | 0.000836s | byte equality observed |
| dot_vv_test.test | 10 | 0.000802s | 0.000789s | 0.000804s | byte equality observed |
| eq_mm_test.test | 10 | 0.000791s | 0.000781s | 0.000839s | byte equality observed |
| eq_qq_test.test | 10 | 0.000817s | 0.000786s | 0.000851s | byte equality observed |
| eq_vv_test.test | 10 | 0.000808s | 0.000817s | 0.000806s | byte equality observed |
| identity_mat_test.test | 10 | 0.000810s | 0.000845s | 0.000810s | byte equality observed |
| identity_quat_test.test | 10 | 0.000794s | 0.000833s | 0.000802s | byte equality observed |
| interop_test.test | 10 | 0.000367s | 0.000366s | 0.000792s | byte equality observed |
| inverse_m_test.test | 10 | 0.000855s | 0.000819s | 0.000817s | byte equality observed |
| inverse_q_test.test | 10 | 0.000791s | 0.000816s | 0.000776s | byte equality observed |
| mag_q_test.test | 10 | 0.000804s | 0.000784s | 0.000819s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.000824s | 0.000786s | 0.000835s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.000822s | 0.000795s | 0.000801s | byte equality observed |
| mag_v_test.test | 10 | 0.000838s | 0.000824s | 0.000819s | byte equality observed |
| mat_index_test.test | 10 | 0.000829s | 0.000815s | 0.000798s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.000832s | 0.000794s | 0.000777s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.000798s | 0.000772s | 0.000802s | byte equality observed |
| math_test.test | 10 | 0.001215s | 0.001165s | 0.001051s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.000800s | 0.000803s | 0.000805s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.000824s | 0.000789s | 0.000809s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.000841s | 0.000795s | 0.000837s | byte equality observed |
| minus_m_test.test | 10 | 0.000824s | 0.000801s | 0.000815s | byte equality observed |
| minus_mm_test.test | 10 | 0.000833s | 0.000790s | 0.000810s | byte equality observed |
| minus_q_test.test | 10 | 0.000827s | 0.000803s | 0.000823s | byte equality observed |
| minus_qq_test.test | 10 | 0.000821s | 0.000803s | 0.000793s | byte equality observed |
| minus_v_test.test | 10 | 0.000807s | 0.000794s | 0.000800s | byte equality observed |
| minus_vv_test.test | 10 | 0.000830s | 0.000819s | 0.000819s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.000835s | 0.000833s | 0.000778s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.000804s | 0.000841s | 0.000798s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.000828s | 0.000829s | 0.000815s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.000844s | 0.000821s | 0.000804s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.000830s | 0.000797s | 0.000804s | byte equality observed |
| mul_mm_test.test | 10 | 0.000824s | 0.000822s | 0.000817s | byte equality observed |
| mul_ms_test.test | 10 | 0.000806s | 0.000806s | 0.000811s | byte equality observed |
| mul_mv_test.test | 10 | 0.000800s | 0.000832s | 0.000839s | byte equality observed |
| mul_qq_test.test | 10 | 0.000828s | 0.000833s | 0.000834s | byte equality observed |
| mul_qs_test.test | 10 | 0.000847s | 0.000819s | 0.000828s | byte equality observed |
| mul_qv_test.test | 10 | 0.000839s | 0.000822s | 0.000825s | byte equality observed |
| mul_sm_test.test | 10 | 0.000806s | 0.000819s | 0.000803s | byte equality observed |
| mul_sv_test.test | 10 | 0.000815s | 0.000821s | 0.000815s | byte equality observed |
| mul_vm_test.test | 10 | 0.000816s | 0.000834s | 0.000837s | byte equality observed |
| mul_vs_test.test | 10 | 0.000824s | 0.000814s | 0.000827s | byte equality observed |
| neg_col_test.test | 10 | 0.000790s | 0.000807s | 0.000815s | byte equality observed |
| neg_row_test.test | 10 | 0.000803s | 0.000802s | 0.000816s | byte equality observed |
| normalize_q_test.test | 10 | 0.000822s | 0.000810s | 0.000799s | byte equality observed |
| normalize_v_test.test | 10 | 0.000807s | 0.000815s | 0.000813s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.000806s | 0.000794s | 0.000832s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.000812s | 0.000788s | 0.000819s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.000824s | 0.000779s | 0.000826s | byte equality observed |
| plus_mm_test.test | 10 | 0.000807s | 0.000803s | 0.000847s | byte equality observed |
| plus_qq_test.test | 10 | 0.000816s | 0.000802s | 0.000811s | byte equality observed |
| plus_vv_test.test | 10 | 0.000799s | 0.000782s | 0.000824s | byte equality observed |
| projection_test.test | 10 | 0.000804s | 0.000805s | 0.000804s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.000804s | 0.000770s | 0.000828s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.000775s | 0.000778s | 0.000772s | byte equality observed |
| rot_mat_test.test | 1 | 0.022593s | 0.022035s | 0.026651s | byte equality observed |
| rot_quat_test.test | 10 | 0.000727s | 0.000734s | 0.000752s | byte equality observed |
| rotx_mat_test.test | 10 | 0.000760s | 0.000759s | 0.000761s | byte equality observed |
| rotx_quat_test.test | 10 | 0.000829s | 0.000824s | 0.000802s | byte equality observed |
| roty_mat_test.test | 10 | 0.000831s | 0.000853s | 0.000814s | byte equality observed |
| roty_quat_test.test | 10 | 0.000811s | 0.000814s | 0.000853s | byte equality observed |
| rotz_mat_test.test | 10 | 0.000825s | 0.000844s | 0.000864s | byte equality observed |
| rotz_quat_test.test | 10 | 0.000825s | 0.000850s | 0.000852s | byte equality observed |
| row_mat_test.test | 10 | 0.000799s | 0.000840s | 0.000842s | byte equality observed |
| row_test.test | 10 | 0.000801s | 0.000793s | 0.000828s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.000791s | 0.000807s | 0.000841s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.000792s | 0.000767s | 0.000818s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.000806s | 0.000781s | 0.000797s | byte equality observed |
| slerp_test.test | 2 | 0.010825s | 0.009413s | 0.009848s | byte equality observed |
| swap_cols_test.test | 10 | 0.000746s | 0.000725s | 0.000758s | byte equality observed |
| swap_rows_test.test | 10 | 0.000755s | 0.000744s | 0.000758s | byte equality observed |
| swizzle2_test.test | 10 | 0.000785s | 0.000777s | 0.000819s | byte equality observed |
| swizzle2_test2.test | 10 | 0.000800s | 0.000785s | 0.000830s | byte equality observed |
| swizzle2_test3.test | 10 | 0.000817s | 0.000799s | 0.000798s | byte equality observed |
| swizzle2_test4.test | 10 | 0.000841s | 0.000798s | 0.000818s | byte equality observed |
| swizzle3_test.test | 10 | 0.000812s | 0.000805s | 0.000802s | byte equality observed |
| swizzle3_test2.test | 10 | 0.000809s | 0.000816s | 0.000828s | byte equality observed |
| swizzle3_test3.test | 10 | 0.000802s | 0.000836s | 0.000817s | byte equality observed |
| swizzle3_test4.test | 10 | 0.000827s | 0.000832s | 0.000834s | byte equality observed |
| swizzle4_test.test | 10 | 0.000821s | 0.000789s | 0.000833s | byte equality observed |
| swizzle4_test2.test | 10 | 0.000814s | 0.000814s | 0.000819s | byte equality observed |
| swizzle4_test3.test | 10 | 0.000817s | 0.000792s | 0.000839s | byte equality observed |
| swizzle4_test4.test | 10 | 0.000816s | 0.000827s | 0.000836s | byte equality observed |
| to_string_test.test | 10 | 0.000849s | 0.000839s | 0.000848s | byte equality observed |
| transform_test.test | 10 | 0.000837s | 0.000832s | 0.000830s | byte equality observed |
| translation_mat_test.test | 10 | 0.000832s | 0.000799s | 0.000819s | byte equality observed |
| translation_test.test | 10 | 0.000827s | 0.000852s | 0.000838s | byte equality observed |
| transpose_test.test | 10 | 0.000834s | 0.000843s | 0.000798s | byte equality observed |
| vec_index_test.test | 10 | 0.000854s | 0.000818s | 0.000814s | byte equality observed |
| vec_register_test.test | 10 | 0.000834s | 0.000812s | 0.000788s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.000807s | 0.000816s | 0.000788s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.000806s | 0.000803s | 0.000822s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.000820s | 0.000805s | 0.000827s | byte equality observed |
| zero_mat_test.test | 10 | 0.000819s | 0.000801s | 0.000833s | byte equality observed |
| zero_quat_test.test | 10 | 0.000804s | 0.000793s | 0.000832s | byte equality observed |
| zero_vec_test.test | 10 | 0.000806s | 0.000806s | 0.000791s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53260633985).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
