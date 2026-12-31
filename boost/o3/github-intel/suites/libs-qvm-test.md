# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.192505 | 0.560017 | 0.586844 | 0.001522 | 0.001590 | 0.001506 |
| mat_traits_array_test.test | RUN | 0.154930 | 0.559466 | 0.458796 | 0.001251 | 0.001204 | 0.001071 |
| mat_traits_std_array_test.test | RUN | 0.149967 | 0.419295 | 0.459625 | 0.001018 | 0.001036 | 0.001249 |
| vec_traits_array_test.test | RUN | 0.133210 | 0.422183 | 0.396170 | 0.001100 | 0.001214 | 0.000920 |
| vec_traits_gnuc_test.test | RUN | 0.243960 | 0.511366 | 0.741895 | 0.001408 | 0.001148 | 0.001233 |
| vec_traits_std_array_test.test | RUN | 0.133726 | 0.333300 | 0.387308 | 0.001276 | 0.001127 | 0.001109 |
| quat_traits_array_test.test | RUN | 0.130024 | 0.446427 | 0.382123 | 0.001210 | 0.001142 | 0.001159 |
| quat_traits_std_array_test.test | RUN | 0.130130 | 0.334299 | 0.383658 | 0.001096 | 0.001217 | 0.001154 |
| access_m_test.test | RUN | 0.213275 | 0.791169 | 0.864868 | 0.001546 | 0.001263 | 0.001094 |
| access_m_fail1.test | COMPILE_FAIL | 0.019790 | 0.033697 | 0.056377 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.019803 | 0.031708 | 0.058766 | — | — | — |
| access_q_test.test | RUN | 0.173055 | 0.400754 | 0.519155 | 0.001079 | 0.001334 | 0.001148 |
| access_q_fail.test | COMPILE_FAIL | 0.015998 | 0.027866 | 0.048752 | — | — | — |
| access_v_test.test | RUN | 0.171603 | 0.426090 | 0.522718 | 0.001206 | 0.001068 | 0.001193 |
| access_v_fail1.test | COMPILE_FAIL | 0.013369 | 0.024776 | 0.042888 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.014643 | 0.024797 | 0.045574 | — | — | — |
| assign_test.test | RUN | 0.264944 | 0.675434 | 0.930867 | 0.001603 | 0.001267 | 0.001337 |
| to_string_test.test | RUN | 0.338162 | 1.139533 | 5.560850 | 0.001500 | 0.001197 | 0.001238 |
| cmp_vv_test.test | RUN | 0.215585 | 0.542599 | 0.634803 | 0.001404 | 0.001026 | 0.001185 |
| cross_test.test | RUN | 0.210269 | 0.497156 | 0.621791 | 0.001188 | 0.001178 | 0.001228 |
| div_eq_vs_test.test | RUN | 0.204758 | 0.459147 | 0.611091 | 0.001399 | 0.001059 | 0.001188 |
| div_vs_test.test | RUN | 0.217882 | 0.576526 | 0.683855 | 0.001270 | 0.001373 | 0.001142 |
| dot_vv_test.test | RUN | 0.204887 | 0.510381 | 0.635223 | 0.001194 | 0.001317 | 0.001368 |
| eq_vv_test.test | RUN | 0.222843 | 0.579657 | 0.667145 | 0.001237 | 0.001286 | 0.001224 |
| mag_v_test.test | RUN | 0.202598 | 0.475294 | 0.599028 | 0.001517 | 0.001186 | 0.001342 |
| mag_sqr_v_test.test | RUN | 0.199018 | 0.466923 | 0.595046 | 0.001155 | 0.001234 | 0.001130 |
| minus_v_test.test | RUN | 0.207016 | 0.552176 | 0.626200 | 0.001222 | 0.001143 | 0.001189 |
| minus_eq_vv_test.test | RUN | 0.206620 | 0.531079 | 0.637748 | 0.001193 | 0.001351 | 0.001199 |
| minus_vv_test.test | RUN | 0.213833 | 0.577369 | 0.667762 | 0.001400 | 0.001228 | 0.001288 |
| mul_eq_vs_test.test | RUN | 0.199736 | 0.456939 | 0.599631 | 0.001256 | 0.001079 | 0.001369 |
| mul_vs_test.test | RUN | 0.213385 | 0.577317 | 0.669316 | 0.001098 | 0.001311 | 0.001184 |
| mul_sv_test.test | RUN | 0.215368 | 0.571710 | 0.659247 | 0.001188 | 0.001149 | 0.001196 |
| mul_vm_test.test | RUN | 0.293515 | 1.016657 | 1.021848 | 0.001156 | 0.001121 | 0.001290 |
| normalize_v_test.test | RUN | 0.215683 | 0.698306 | 0.641717 | 0.001287 | 0.001318 | 0.001177 |
| plus_eq_vv_test.test | RUN | 0.202372 | 0.533565 | 0.615197 | 0.001170 | 0.001144 | 0.001182 |
| plus_vv_test.test | RUN | 0.214096 | 0.570302 | 0.644933 | 0.001166 | 0.001250 | 0.001181 |
| scalar_cast_v_test.test | RUN | 0.191999 | 0.421929 | 0.563863 | 0.001198 | 0.001201 | 0.001280 |
| vec_index_test.test | RUN | 0.171092 | 0.431492 | 0.515289 | 0.001170 | 0.001189 | 0.001175 |
| vec_register_test.test | RUN | 0.114750 | 0.392296 | 0.368019 | 0.001323 | 0.001239 | 0.001145 |
| cmp_mm_test.test | RUN | 0.353128 | 1.270983 | 1.355098 | 0.001276 | 0.001251 | 0.001185 |
| determinant_test.test | RUN | 0.232654 | 0.641021 | 0.724124 | 0.001420 | 0.001255 | 0.001248 |
| div_eq_ms_test.test | RUN | 0.240504 | 0.586870 | 0.818344 | 0.001223 | 0.001130 | 0.001321 |
| div_ms_test.test | RUN | 0.281236 | 0.940118 | 1.008559 | 0.001144 | 0.001167 | 0.001269 |
| eq_mm_test.test | RUN | 0.327284 | 1.168402 | 1.292180 | 0.001214 | 0.001272 | 0.001220 |
| minus_m_test.test | RUN | 0.279788 | 0.929569 | 0.969278 | 0.001111 | 0.001241 | 0.001222 |
| minus_eq_mm_test.test | RUN | 0.266597 | 0.863044 | 0.901894 | 0.001233 | 0.001285 | 0.001171 |
| minus_mm_test.test | RUN | 0.292805 | 1.108696 | 1.051220 | 0.001244 | 0.001210 | 0.001341 |
| mul_eq_mm_test.test | RUN | 0.242857 | 0.806594 | 0.796604 | 0.001230 | 0.001284 | 0.001267 |
| mul_eq_ms_test.test | RUN | 0.237196 | 0.589852 | 0.821948 | 0.001226 | 0.001368 | 0.001249 |
| mul_mm_test.test | RUN | 0.375493 | 1.802537 | 1.325670 | 0.001285 | 0.001285 | 0.001162 |
| mul_ms_test.test | RUN | 0.289139 | 0.956994 | 1.024365 | 0.001392 | 0.001306 | 0.001108 |
| mul_sm_test.test | RUN | 0.283526 | 0.947366 | 1.021166 | 0.001292 | 0.001281 | 0.001241 |
| mul_mv_test.test | RUN | 0.292946 | 1.010085 | 1.035166 | 0.001157 | 0.001126 | 0.001162 |
| inverse_m_test.test | RUN | 0.403838 | 1.890004 | 1.459539 | 0.001302 | 0.001316 | 0.001288 |
| plus_eq_mm_test.test | RUN | 0.262318 | 0.871607 | 0.905835 | 0.001254 | 0.001270 | 0.001036 |
| plus_mm_test.test | RUN | 0.289554 | 1.106762 | 1.046608 | 0.001373 | 0.001242 | 0.001182 |
| scalar_cast_m_test.test | RUN | 0.221683 | 0.493077 | 0.664230 | 0.001185 | 0.001363 | 0.001239 |
| mat_index_test.test | RUN | 0.182341 | 0.473199 | 0.581971 | 0.001307 | 0.001294 | 0.001268 |
| cmp_qq_test.test | RUN | 0.194107 | 0.434095 | 0.559743 | 0.001299 | 0.001330 | 0.001160 |
| conjugate_test.test | RUN | 0.193921 | 0.450134 | 0.568327 | 0.001259 | 0.001189 | 0.001253 |
| normalize_q_test.test | RUN | 0.198672 | 0.498219 | 0.593928 | 0.001193 | 0.001248 | 0.001282 |
| div_eq_qs_test.test | RUN | 0.193609 | 0.425729 | 0.564639 | 0.001292 | 0.001127 | 0.001319 |
| div_qs_test.test | RUN | 0.197378 | 0.457726 | 0.577216 | 0.001229 | 0.001173 | 0.001151 |
| dot_qq_test.test | RUN | 0.194339 | 0.433640 | 0.578443 | 0.001218 | 0.001302 | 0.001158 |
| eq_qq_test.test | RUN | 0.196469 | 0.464328 | 0.579554 | 0.001233 | 0.001247 | 0.001204 |
| inverse_q_test.test | RUN | 0.238328 | 0.603517 | 0.728014 | 0.001182 | 0.001186 | 0.001264 |
| mag_q_test.test | RUN | 0.194117 | 0.434703 | 0.557842 | 0.001254 | 0.001198 | 0.001131 |
| mag_sqr_q_test.test | RUN | 0.193455 | 0.445634 | 0.555312 | 0.001371 | 0.001253 | 0.001163 |
| minus_q_test.test | RUN | 0.198114 | 0.452938 | 0.574388 | 0.001149 | 0.001373 | 0.001215 |
| minus_eq_qq_test.test | RUN | 0.195976 | 0.443814 | 0.564128 | 0.001354 | 0.001134 | 0.001252 |
| minus_qq_test.test | RUN | 0.193242 | 0.451273 | 0.570938 | 0.001234 | 0.001330 | 0.001132 |
| mul_eq_qs_test.test | RUN | 0.194633 | 0.424354 | 0.559104 | 0.001346 | 0.001306 | 0.001124 |
| mul_qs_test.test | RUN | 0.194607 | 0.449618 | 0.559849 | 0.001309 | 0.001138 | 0.001134 |
| mul_qv_test.test | RUN | 0.242405 | 0.613675 | 0.723693 | 0.001462 | 0.001226 | 0.001298 |
| mul_qq_test.test | RUN | 0.238498 | 0.621123 | 0.707929 | 0.001176 | 0.001191 | 0.001260 |
| mul_eq_qq_test.test | RUN | 0.230788 | 0.619964 | 0.713341 | 0.001292 | 0.001328 | 0.001092 |
| plus_eq_qq_test.test | RUN | 0.196022 | 0.439399 | 0.558468 | 0.001258 | 0.001190 | 0.001220 |
| plus_qq_test.test | RUN | 0.201563 | 0.451035 | 0.566576 | 0.001322 | 0.001401 | 0.001354 |
| scalar_cast_q_test.test | RUN | 0.191075 | 0.417376 | 0.561482 | 0.001361 | 0.001110 | 0.001324 |
| slerp_test.test | RUN | 0.215596 | 0.890370 | 0.675570 | 0.015213 | 0.012745 | 0.013309 |
| convert_to_test.test | RUN | 0.288887 | 0.796641 | 1.066998 | 0.001312 | 0.001135 | 0.001409 |
| rot_mat_test.test | RUN | 0.486331 | 3.729941 | 3.304152 | 0.031543 | 0.031867 | 0.034738 |
| rot_quat_test.test | RUN | 0.240133 | 0.740019 | 0.741443 | 0.001323 | 0.001256 | 0.001291 |
| rotx_mat_test.test | RUN | 0.259587 | 0.977676 | 0.963521 | 0.001232 | 0.001304 | 0.001224 |
| rotx_quat_test.test | RUN | 0.234749 | 0.615633 | 0.699312 | 0.001238 | 0.001244 | 0.001237 |
| roty_mat_test.test | RUN | 0.263351 | 0.967984 | 0.995448 | 0.001500 | 0.001465 | 0.001222 |
| roty_quat_test.test | RUN | 0.239482 | 0.617755 | 0.709573 | 0.001426 | 0.001242 | 0.001319 |
| rotz_mat_test.test | RUN | 0.268059 | 1.103748 | 0.964146 | 0.001262 | 0.001195 | 0.001260 |
| rotz_quat_test.test | RUN | 0.232524 | 0.631637 | 0.710443 | 0.001176 | 0.001299 | 0.001186 |
| zero_vec_test.test | RUN | 0.203101 | 0.532780 | 0.611144 | 0.001359 | 0.001148 | 0.001166 |
| zero_mat_test.test | RUN | 0.243723 | 0.885628 | 0.814171 | 0.001133 | 0.001085 | 0.001262 |
| zero_quat_test.test | RUN | 0.191459 | 0.446846 | 0.569410 | 0.001213 | 0.001355 | 0.001202 |
| identity_mat_test.test | RUN | 0.229205 | 0.650785 | 0.736348 | 0.001175 | 0.001194 | 0.001223 |
| identity_quat_test.test | RUN | 0.193891 | 0.430722 | 0.541335 | 0.001200 | 0.001272 | 0.001179 |
| col_test.test | RUN | 0.373388 | 1.410516 | 1.598922 | 0.001259 | 0.001189 | 0.001273 |
| col_mat_test.test | RUN | 0.247696 | 0.618519 | 0.753043 | 0.001192 | 0.001208 | 0.001152 |
| neg_col_test.test | RUN | 0.276328 | 0.864942 | 0.977592 | 0.001223 | 0.001257 | 0.001241 |
| neg_row_test.test | RUN | 0.285854 | 0.875295 | 0.966321 | 0.001316 | 0.001365 | 0.001189 |
| del_col_test.test | RUN | 0.288493 | 0.955532 | 1.009248 | 0.001455 | 0.001255 | 0.001213 |
| del_row_test.test | RUN | 0.286416 | 0.951098 | 1.000907 | 0.001234 | 0.001296 | 0.001250 |
| del_row_col_test.test | RUN | 0.409232 | 1.789620 | 1.876573 | 0.001278 | 0.001352 | 0.001208 |
| swap_cols_test.test | RUN | 0.505444 | 2.399562 | 2.305663 | 0.001268 | 0.001222 | 0.001386 |
| swap_rows_test.test | RUN | 0.535723 | 2.500685 | 2.271077 | 0.001212 | 0.001208 | 0.001072 |
| diag_test.test | RUN | 0.253015 | 0.634566 | 0.858869 | 0.001233 | 0.001262 | 0.001312 |
| diag_mat_test.test | RUN | 0.260158 | 0.635732 | 0.779926 | 0.001217 | 0.001331 | 0.001047 |
| row_test.test | RUN | 0.380074 | 1.387264 | 1.592414 | 0.001280 | 0.001261 | 0.001217 |
| row_mat_test.test | RUN | 0.251075 | 0.617473 | 0.758384 | 0.001288 | 0.001194 | 0.001278 |
| transpose_test.test | RUN | 0.288833 | 0.917333 | 1.019998 | 0.001194 | 0.001151 | 0.001262 |
| translation_test.test | RUN | 0.227825 | 0.594328 | 0.769396 | 0.001189 | 0.001202 | 0.001334 |
| translation_mat_test.test | RUN | 0.252075 | 0.596190 | 0.811069 | 0.001366 | 0.001154 | 0.001011 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.082832 | 0.164665 | 0.225094 | — | — | — |
| swizzle2_test2.test | RUN | 0.101524 | 0.252770 | 0.308289 | 0.001087 | 0.001253 | 0.001306 |
| swizzle2_test3.test | RUN | 0.101488 | 0.256174 | 0.308045 | 0.001289 | 0.001258 | 0.001400 |
| swizzle2_test4.test | RUN | 0.105389 | 0.252289 | 0.305607 | 0.001220 | 0.001250 | 0.001105 |
| swizzle2_test.test | RUN | 0.333387 | 0.691907 | 0.985368 | 0.001197 | 0.001141 | 0.001192 |
| swizzle3_test2.test | RUN | 0.116984 | 0.271962 | 0.342165 | 0.001052 | 0.001315 | 0.001282 |
| swizzle3_test3.test | RUN | 0.115691 | 0.273345 | 0.342798 | 0.001207 | 0.001254 | 0.001237 |
| swizzle3_test4.test | RUN | 0.116342 | 0.266728 | 0.347705 | 0.001123 | 0.001192 | 0.001136 |
| swizzle3_test.test | RUN | 0.324123 | 0.704888 | 0.974365 | 0.001179 | 0.001234 | 0.001306 |
| swizzle4_test2.test | RUN | 0.191731 | 0.375915 | 0.556595 | 0.001291 | 0.001327 | 0.001178 |
| swizzle4_test3.test | RUN | 0.192175 | 0.385437 | 0.544767 | 0.001255 | 0.001095 | 0.001091 |
| swizzle4_test4.test | RUN | 0.192414 | 0.393787 | 0.543768 | 0.001137 | 0.001166 | 0.001117 |
| swizzle4_test.test | RUN | 0.327338 | 0.775098 | 1.006185 | 0.001113 | 0.001191 | 0.001257 |
| deduce_scalar_test.test | COMPILE | 0.017051 | 0.036074 | 0.055088 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.123714 | 0.296955 | 0.364643 | 0.001241 | 0.001194 | 0.001183 |
| deduce_scalar_mv_test.test | RUN | 0.151489 | 0.345122 | 0.441934 | 0.001166 | 0.001131 | 0.001158 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.013358 | 0.023746 | 0.042123 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.014626 | 0.032718 | 0.048850 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.014559 | 0.030295 | 0.047247 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.016187 | 0.032654 | 0.044604 | — | — | — |
| interop_test.test | RUN | 0.153582 | 0.435038 | 0.526967 | 0.000513 | 0.000507 | 0.000843 |
| transform_test.test | RUN | 0.296109 | 0.602068 | 0.872951 | 0.000913 | 0.000904 | 0.000794 |
| projection_test.test | RUN | 0.175240 | 0.475780 | 0.590927 | 0.000912 | 0.000885 | 0.000885 |
| scalar_traits_test.test | COMPILE | 0.015574 | 0.033664 | 0.048728 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.986× | 0.983×, 0.989× | 1.001× |
| clang | 1.026× | 1.022×, 1.029× | 0.997× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52910826791).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.000794s | 0.000819s | 0.000781s | byte equality observed |
| access_q_test.test | 10 | 0.000796s | 0.000786s | 0.000778s | byte equality observed |
| access_v_test.test | 10 | 0.000779s | 0.000787s | 0.000750s | byte equality observed |
| assign_test.test | 10 | 0.000804s | 0.000791s | 0.000779s | byte equality observed |
| cmp_mm_test.test | 10 | 0.000805s | 0.000778s | 0.000807s | byte equality observed |
| cmp_qq_test.test | 10 | 0.000806s | 0.000798s | 0.000799s | byte equality observed |
| cmp_vv_test.test | 10 | 0.000791s | 0.000765s | 0.000797s | byte equality observed |
| col_mat_test.test | 10 | 0.000794s | 0.000789s | 0.000804s | byte equality observed |
| col_test.test | 10 | 0.000806s | 0.000754s | 0.000786s | byte equality observed |
| conjugate_test.test | 10 | 0.000789s | 0.000767s | 0.000781s | byte equality observed |
| convert_to_test.test | 10 | 0.000805s | 0.000778s | 0.000769s | byte equality observed |
| cross_test.test | 10 | 0.000808s | 0.000791s | 0.000776s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.000801s | 0.000795s | 0.000767s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.000806s | 0.000818s | 0.000798s | byte equality observed |
| del_col_test.test | 10 | 0.000815s | 0.000814s | 0.000808s | byte equality observed |
| del_row_col_test.test | 10 | 0.000797s | 0.000789s | 0.000777s | byte equality observed |
| del_row_test.test | 10 | 0.000810s | 0.000811s | 0.000788s | byte equality observed |
| determinant_test.test | 10 | 0.000813s | 0.000815s | 0.000787s | byte equality observed |
| diag_mat_test.test | 10 | 0.000791s | 0.000761s | 0.000777s | byte equality observed |
| diag_test.test | 10 | 0.000774s | 0.000798s | 0.000785s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.000777s | 0.000802s | 0.000759s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.000783s | 0.000769s | 0.000768s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.000791s | 0.000789s | 0.000784s | byte equality observed |
| div_ms_test.test | 10 | 0.000806s | 0.000811s | 0.000805s | byte equality observed |
| div_qs_test.test | 10 | 0.000776s | 0.000824s | 0.000790s | byte equality observed |
| div_vs_test.test | 10 | 0.000776s | 0.000808s | 0.000806s | byte equality observed |
| dot_qq_test.test | 10 | 0.000792s | 0.000799s | 0.000784s | byte equality observed |
| dot_vv_test.test | 10 | 0.000782s | 0.000775s | 0.000794s | byte equality observed |
| eq_mm_test.test | 10 | 0.000801s | 0.000781s | 0.000800s | byte equality observed |
| eq_qq_test.test | 10 | 0.000783s | 0.000799s | 0.000811s | byte equality observed |
| eq_vv_test.test | 10 | 0.000803s | 0.000784s | 0.000790s | byte equality observed |
| identity_mat_test.test | 10 | 0.000766s | 0.000776s | 0.000795s | byte equality observed |
| identity_quat_test.test | 10 | 0.000780s | 0.000786s | 0.000772s | byte equality observed |
| interop_test.test | 10 | 0.000365s | 0.000365s | 0.000767s | byte equality observed |
| inverse_m_test.test | 10 | 0.000818s | 0.000842s | 0.000818s | byte equality observed |
| inverse_q_test.test | 10 | 0.000759s | 0.000762s | 0.000792s | byte equality observed |
| mag_q_test.test | 10 | 0.000784s | 0.000790s | 0.000778s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.000794s | 0.000800s | 0.000796s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.000805s | 0.000800s | 0.000798s | byte equality observed |
| mag_v_test.test | 10 | 0.000810s | 0.000787s | 0.000818s | byte equality observed |
| mat_index_test.test | 10 | 0.000806s | 0.000793s | 0.000788s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.000812s | 0.000795s | 0.000803s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.000768s | 0.000787s | 0.000789s | byte equality observed |
| math_test.test | 10 | 0.001192s | 0.001125s | 0.001038s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.000785s | 0.000780s | 0.000772s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.000777s | 0.000751s | 0.000773s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.000779s | 0.000784s | 0.000815s | byte equality observed |
| minus_m_test.test | 10 | 0.000788s | 0.000790s | 0.000807s | byte equality observed |
| minus_mm_test.test | 10 | 0.000772s | 0.000768s | 0.000792s | byte equality observed |
| minus_q_test.test | 10 | 0.000793s | 0.000797s | 0.000815s | byte equality observed |
| minus_qq_test.test | 10 | 0.000795s | 0.000825s | 0.000765s | byte equality observed |
| minus_v_test.test | 10 | 0.000807s | 0.000793s | 0.000779s | byte equality observed |
| minus_vv_test.test | 10 | 0.000808s | 0.000811s | 0.000801s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.000780s | 0.000790s | 0.000816s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.000783s | 0.000775s | 0.000811s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.000798s | 0.000814s | 0.000840s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.000796s | 0.000780s | 0.000788s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.000797s | 0.000777s | 0.000772s | byte equality observed |
| mul_mm_test.test | 10 | 0.000807s | 0.000790s | 0.000793s | byte equality observed |
| mul_ms_test.test | 10 | 0.000807s | 0.000785s | 0.000772s | byte equality observed |
| mul_mv_test.test | 10 | 0.000784s | 0.000815s | 0.000808s | byte equality observed |
| mul_qq_test.test | 10 | 0.000784s | 0.000818s | 0.000815s | byte equality observed |
| mul_qs_test.test | 10 | 0.000801s | 0.000806s | 0.000813s | byte equality observed |
| mul_qv_test.test | 10 | 0.000801s | 0.000806s | 0.000811s | byte equality observed |
| mul_sm_test.test | 10 | 0.000807s | 0.000770s | 0.000820s | byte equality observed |
| mul_sv_test.test | 10 | 0.000774s | 0.000778s | 0.000812s | byte equality observed |
| mul_vm_test.test | 10 | 0.000797s | 0.000782s | 0.000795s | byte equality observed |
| mul_vs_test.test | 10 | 0.000807s | 0.000749s | 0.000775s | byte equality observed |
| neg_col_test.test | 10 | 0.000774s | 0.000775s | 0.000771s | byte equality observed |
| neg_row_test.test | 10 | 0.000786s | 0.000795s | 0.000781s | byte equality observed |
| normalize_q_test.test | 10 | 0.000785s | 0.000783s | 0.000788s | byte equality observed |
| normalize_v_test.test | 10 | 0.000798s | 0.000792s | 0.000798s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.000795s | 0.000760s | 0.000766s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.000803s | 0.000778s | 0.000811s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.000797s | 0.000794s | 0.000787s | byte equality observed |
| plus_mm_test.test | 10 | 0.000788s | 0.000802s | 0.000797s | byte equality observed |
| plus_qq_test.test | 10 | 0.000779s | 0.000806s | 0.000808s | byte equality observed |
| plus_vv_test.test | 10 | 0.000800s | 0.000771s | 0.000775s | byte equality observed |
| projection_test.test | 10 | 0.000807s | 0.000810s | 0.000785s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.000801s | 0.000837s | 0.000807s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.000766s | 0.000793s | 0.000760s | byte equality observed |
| rot_mat_test.test | 1 | 0.022080s | 0.021852s | 0.026145s | byte equality observed |
| rot_quat_test.test | 10 | 0.000737s | 0.000747s | 0.000753s | byte equality observed |
| rotx_mat_test.test | 10 | 0.000757s | 0.000761s | 0.000748s | byte equality observed |
| rotx_quat_test.test | 10 | 0.000785s | 0.000800s | 0.000778s | byte equality observed |
| roty_mat_test.test | 10 | 0.000798s | 0.000806s | 0.000805s | byte equality observed |
| roty_quat_test.test | 10 | 0.000788s | 0.000798s | 0.000829s | byte equality observed |
| rotz_mat_test.test | 10 | 0.000803s | 0.000776s | 0.000831s | byte equality observed |
| rotz_quat_test.test | 10 | 0.000824s | 0.000794s | 0.000809s | byte equality observed |
| row_mat_test.test | 10 | 0.000795s | 0.000812s | 0.000794s | byte equality observed |
| row_test.test | 10 | 0.000787s | 0.000811s | 0.000781s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.000791s | 0.000810s | 0.000827s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.000797s | 0.000774s | 0.000776s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.000777s | 0.000771s | 0.000768s | byte equality observed |
| slerp_test.test | 2 | 0.010797s | 0.009304s | 0.009680s | byte equality observed |
| swap_cols_test.test | 10 | 0.000733s | 0.000727s | 0.000741s | byte equality observed |
| swap_rows_test.test | 10 | 0.000733s | 0.000754s | 0.000755s | byte equality observed |
| swizzle2_test.test | 10 | 0.000767s | 0.000821s | 0.000828s | byte equality observed |
| swizzle2_test2.test | 10 | 0.000812s | 0.000783s | 0.000808s | byte equality observed |
| swizzle2_test3.test | 10 | 0.000804s | 0.000782s | 0.000811s | byte equality observed |
| swizzle2_test4.test | 10 | 0.000813s | 0.000774s | 0.000777s | byte equality observed |
| swizzle3_test.test | 10 | 0.000800s | 0.000779s | 0.000810s | byte equality observed |
| swizzle3_test2.test | 10 | 0.000791s | 0.000778s | 0.000811s | byte equality observed |
| swizzle3_test3.test | 10 | 0.000825s | 0.000795s | 0.000781s | byte equality observed |
| swizzle3_test4.test | 10 | 0.000815s | 0.000769s | 0.000829s | byte equality observed |
| swizzle4_test.test | 10 | 0.000794s | 0.000793s | 0.000807s | byte equality observed |
| swizzle4_test2.test | 10 | 0.000797s | 0.000803s | 0.000800s | byte equality observed |
| swizzle4_test3.test | 10 | 0.000791s | 0.000814s | 0.000802s | byte equality observed |
| swizzle4_test4.test | 10 | 0.000811s | 0.000790s | 0.000780s | byte equality observed |
| to_string_test.test | 10 | 0.000845s | 0.000815s | 0.000822s | byte equality observed |
| transform_test.test | 10 | 0.000816s | 0.000808s | 0.000827s | byte equality observed |
| translation_mat_test.test | 10 | 0.000782s | 0.000766s | 0.000800s | byte equality observed |
| translation_test.test | 10 | 0.000782s | 0.000806s | 0.000815s | byte equality observed |
| transpose_test.test | 10 | 0.000806s | 0.000796s | 0.000824s | byte equality observed |
| vec_index_test.test | 10 | 0.000803s | 0.000790s | 0.000813s | byte equality observed |
| vec_register_test.test | 10 | 0.000788s | 0.000783s | 0.000799s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.000799s | 0.000814s | 0.000797s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.000790s | 0.000801s | 0.000799s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.000792s | 0.000808s | 0.000797s | byte equality observed |
| zero_mat_test.test | 10 | 0.000797s | 0.000816s | 0.000804s | byte equality observed |
| zero_quat_test.test | 10 | 0.000775s | 0.000806s | 0.000828s | byte equality observed |
| zero_vec_test.test | 10 | 0.000800s | 0.000799s | 0.000752s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52910826791).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
