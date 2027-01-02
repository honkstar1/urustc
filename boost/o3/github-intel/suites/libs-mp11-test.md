# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.029540 | 0.060161 | 0.088687 | — | — | — |
| complex_h.test | COMPILE | 0.116344 | 0.246581 | 0.372041 | — | — | — |
| mp_size.test | RUN | 0.139631 | 0.857960 | 0.494813 | 0.001227 | 0.001318 | 0.001149 |
| mp_size_2.test | RUN | 0.012808 | 0.030187 | 0.042481 | 0.000519 | 0.000517 | 0.001111 |
| mp_empty.test | RUN | 0.136840 | 0.533691 | 0.444687 | 0.001189 | 0.001445 | 0.001230 |
| mp_empty_2.test | RUN | 0.012821 | 0.030953 | 0.046052 | 0.000507 | 0.000489 | 0.001193 |
| mp_assign.test | RUN | 0.151867 | 1.138084 | 0.629331 | 0.001205 | 0.001471 | 0.001195 |
| mp_assign_2.test | RUN | 0.012012 | 0.030593 | 0.044467 | 0.000487 | 0.000560 | 0.001418 |
| mp_clear.test | RUN | 0.133863 | 0.489869 | 0.467242 | 0.001284 | 0.001478 | 0.001184 |
| mp_clear_2.test | RUN | 0.012595 | 0.031213 | 0.043517 | 0.000504 | 0.000539 | 0.001345 |
| mp_front.test | RUN | 0.135553 | 0.776436 | 0.514804 | 0.001127 | 0.001266 | 0.001327 |
| mp_front_2.test | RUN | 0.011969 | 0.030350 | 0.046001 | 0.000378 | 0.000535 | 0.001355 |
| mp_pop_front.test | RUN | 0.141633 | 0.821913 | 0.537955 | 0.001163 | 0.001337 | 0.001244 |
| mp_pop_front_2.test | RUN | 0.012449 | 0.030447 | 0.045793 | 0.000487 | 0.000489 | 0.001165 |
| mp_second.test | RUN | 0.135803 | 0.506895 | 0.503625 | 0.001087 | 0.001319 | 0.001163 |
| mp_second_2.test | RUN | 0.011827 | 0.030782 | 0.045601 | 0.000408 | 0.000551 | 0.001254 |
| mp_third.test | RUN | 0.129423 | 0.472043 | 0.459983 | 0.001201 | 0.001272 | 0.001363 |
| mp_third_2.test | RUN | 0.011760 | 0.028501 | 0.044622 | 0.000470 | 0.000425 | 0.001073 |
| mp_push_front.test | RUN | 0.174605 | 1.757646 | 0.867590 | 0.001317 | 0.001340 | 0.001170 |
| mp_push_front_2.test | RUN | 0.012721 | 0.029564 | 0.045021 | 0.000461 | 0.000525 | 0.001122 |
| mp_push_back.test | RUN | 0.173478 | 1.744346 | 0.862464 | 0.001109 | 0.001343 | 0.001198 |
| mp_push_back_2.test | RUN | 0.011824 | 0.030863 | 0.045860 | 0.000489 | 0.000519 | 0.001320 |
| mp_rename.test | RUN | 0.160402 | 1.589421 | 0.726819 | 0.001153 | 0.001252 | 0.001130 |
| mp_rename_2.test | RUN | 0.011196 | 0.030736 | 0.045852 | 0.000493 | 0.000532 | 0.001422 |
| mp_append.test | RUN | 0.173784 | 1.834741 | 0.824250 | 0.001029 | 0.001248 | 0.001318 |
| mp_append_2.test | RUN | 0.427822 | 4.090731 | 1.109019 | 0.001165 | 0.001191 | 0.001204 |
| mp_append_3.test | RUN | 0.012521 | 0.029867 | 0.044763 | 0.000492 | 0.000587 | 0.001353 |
| mp_append_sf.test | RUN | 0.131509 | 0.432439 | 0.435025 | 0.001338 | 0.001256 | 0.001417 |
| mp_replace_front.test | RUN | 0.160100 | 1.286649 | 0.642050 | 0.001082 | 0.001291 | 0.001279 |
| mp_replace_front_2.test | RUN | 0.012480 | 0.029967 | 0.046937 | 0.000529 | 0.000501 | 0.001490 |
| mp_replace_second.test | RUN | 0.153106 | 0.825636 | 0.604758 | 0.001265 | 0.001236 | 0.001356 |
| mp_replace_second_2.test | RUN | 0.011703 | 0.030686 | 0.046506 | 0.000545 | 0.000578 | 0.000987 |
| mp_replace_third.test | RUN | 0.151587 | 0.680639 | 0.557194 | 0.001426 | 0.001031 | 0.001350 |
| mp_replace_third_2.test | RUN | 0.013521 | 0.029784 | 0.042523 | 0.000444 | 0.000396 | 0.001269 |
| mp_apply_q.test | RUN | 0.166415 | 1.586228 | 0.730613 | 0.001261 | 0.001473 | 0.001234 |
| mp_apply_q_sf.test | RUN | 0.129306 | 0.448721 | 0.445852 | 0.001314 | 0.001179 | 0.001233 |
| mp_is_list.test | RUN | 0.134209 | 0.535084 | 0.473339 | 0.001246 | 0.001244 | 0.001110 |
| mp_list_c.test | RUN | 0.140930 | 0.645976 | 0.527462 | 0.001271 | 0.001245 | 0.001269 |
| mp_transform_front.test | RUN | 0.156258 | 1.291776 | 0.646554 | 0.001165 | 0.001262 | 0.001399 |
| mp_transform_front_2.test | RUN | 0.010925 | 0.030497 | 0.046158 | 0.000508 | 0.000500 | 0.001203 |
| mp_transform_second.test | RUN | 0.150143 | 1.114192 | 0.576136 | 0.001268 | 0.001287 | 0.001193 |
| mp_transform_second_2.test | RUN | 0.011257 | 0.030763 | 0.046238 | 0.000470 | 0.000579 | 0.001356 |
| mp_transform_third.test | RUN | 0.136058 | 0.847532 | 0.525867 | 0.001140 | 0.001058 | 0.001428 |
| mp_transform_third_2.test | RUN | 0.012949 | 0.030574 | 0.046721 | 0.000492 | 0.000430 | 0.001194 |
| mp_list_v.test | RUN | 0.012489 | 0.030741 | 0.046315 | 0.000487 | 0.000505 | 0.001213 |
| mp_rename_v.test | RUN | 0.012468 | 0.030184 | 0.045174 | 0.000480 | 0.000531 | 0.001175 |
| mp_is_value_list.test | RUN | 0.128512 | 0.327920 | 0.430068 | 0.001177 | 0.001352 | 0.001354 |
| mp_transform.test | RUN | 0.358802 | 2.756679 | 1.363672 | 0.001189 | 0.001206 | 0.001311 |
| mp_transform_2.test | RUN | 0.124567 | 0.293396 | 0.392166 | 0.001171 | 0.001390 | 0.001332 |
| mp_transform_q.test | RUN | 0.345882 | 2.616808 | 1.322058 | 0.001153 | 0.001390 | 0.001367 |
| mp_transform_q_2.test | RUN | 0.329533 | 0.828296 | 1.690689 | 0.001226 | 0.001398 | 0.001163 |
| mp_transform_sf.test | RUN | 0.139372 | 0.455207 | 0.464791 | 0.001159 | 0.001348 | 0.001365 |
| mp_transform_if.test | RUN | 0.176339 | 1.280512 | 0.724476 | 0.001190 | 0.001156 | 0.001192 |
| mp_transform_if_q.test | RUN | 0.174866 | 1.273577 | 0.717607 | 0.001218 | 0.001300 | 0.001094 |
| mp_filter.test | RUN | 0.151076 | 0.749827 | 0.542415 | 0.001278 | 0.001516 | 0.001378 |
| mp_fill.test | RUN | 0.147066 | 0.561905 | 0.511407 | 0.001268 | 0.001404 | 0.001308 |
| mp_fill_2.test | RUN | 0.022163 | 0.046197 | 0.072456 | 0.000445 | 0.000410 | 0.001281 |
| mp_count.test | RUN | 0.294780 | 1.384964 | 0.795847 | 0.001250 | 0.001314 | 0.001176 |
| mp_count_if.test | RUN | 0.312912 | 1.401900 | 0.877730 | 0.001128 | 0.001201 | 0.001342 |
| mp_count_if_q.test | RUN | 0.152889 | 0.921823 | 0.511580 | 0.001201 | 0.001293 | 0.001382 |
| mp_contains.test | RUN | 0.141730 | 0.556337 | 0.477215 | 0.001064 | 0.001236 | 0.001267 |
| mp_starts_with.test | RUN | 0.145534 | 0.553222 | 0.497962 | 0.001139 | 0.001194 | 0.001266 |
| mp_starts_with_sf.test | RUN | 0.140165 | 0.469452 | 0.463339 | 0.001335 | 0.001295 | 0.001232 |
| mp_repeat.test | RUN | 0.190470 | 2.326456 | 0.908431 | 0.001232 | 0.001272 | 0.001263 |
| mp_repeat_2.test | RUN | 0.021902 | 0.049539 | 0.073859 | 0.000518 | 0.000560 | 0.001221 |
| mp_repeat_3.test | RUN | 0.174472 | 0.291975 | 0.460850 | 0.001302 | 0.001308 | 0.001236 |
| mp_product.test | RUN | 0.165799 | 1.384683 | 0.682157 | 0.001210 | 0.001314 | 0.001163 |
| mp_drop.test | RUN | 0.171243 | 1.742795 | 0.775318 | 0.001238 | 0.001339 | 0.001228 |
| mp_drop_2.test | RUN | 0.022127 | 0.048217 | 0.071329 | 0.000430 | 0.000543 | 0.001214 |
| mp_iota.test | RUN | 0.172401 | 1.463877 | 0.677740 | 0.001220 | 0.001360 | 0.001155 |
| mp_iota_2.test | RUN | 0.186356 | 1.776432 | 0.781472 | 0.001273 | 0.001273 | 0.001381 |
| mp_at.test | RUN | 0.153866 | 0.757867 | 0.525064 | 0.001165 | 0.001232 | 0.001155 |
| mp_at_2.test | RUN | 0.022058 | 0.047729 | 0.074347 | 0.000523 | 0.000531 | 0.001316 |
| mp_at_sf.test | RUN | 0.141588 | 0.465529 | 0.464370 | 0.001282 | 0.001544 | 0.001195 |
| mp_take.test | RUN | 0.235419 | 2.298261 | 0.920527 | 0.001315 | 0.001204 | 0.001333 |
| mp_take_2.test | RUN | 0.022025 | 0.047966 | 0.073983 | 0.000470 | 0.000509 | 0.001164 |
| mp_slice.test | RUN | 0.312483 | 2.335293 | 1.178147 | 0.001306 | 0.001360 | 0.000990 |
| mp_slice_2.test | RUN | 0.022480 | 0.048889 | 0.072774 | 0.000533 | 0.000555 | 0.001196 |
| mp_replace.test | RUN | 0.178435 | 1.165073 | 0.743254 | 0.001174 | 0.001265 | 0.001308 |
| mp_replace_if.test | RUN | 0.172586 | 1.024974 | 0.692002 | 0.001211 | 0.001320 | 0.001314 |
| mp_replace_if_q.test | RUN | 0.167738 | 1.031650 | 0.696237 | 0.001185 | 0.001406 | 0.001350 |
| mp_copy_if.test | RUN | 0.175217 | 1.449353 | 0.656860 | 0.001249 | 0.001287 | 0.001299 |
| mp_copy_if_q.test | RUN | 0.173534 | 1.449391 | 0.658762 | 0.001169 | 0.001213 | 0.001422 |
| mp_remove.test | RUN | 0.167390 | 0.977894 | 0.681125 | 0.001199 | 0.001261 | 0.001326 |
| mp_remove_if.test | RUN | 0.177433 | 1.520408 | 0.701621 | 0.001264 | 0.001342 | 0.001223 |
| mp_remove_if_q.test | RUN | 0.176661 | 1.537879 | 0.706274 | 0.001315 | 0.001325 | 0.001270 |
| mp_partition.test | RUN | 0.174154 | 1.440207 | 0.749412 | 0.001228 | 0.001176 | 0.001264 |
| mp_partition_q.test | RUN | 0.179391 | 1.454113 | 0.760227 | 0.001281 | 0.001354 | 0.001446 |
| mp_sort.test | RUN | 0.165844 | 1.030549 | 0.654695 | 0.001199 | 0.001312 | 0.001419 |
| mp_sort_q.test | RUN | 0.166904 | 1.025037 | 0.653321 | 0.000897 | 0.001223 | 0.001118 |
| mp_find.test | RUN | 0.160873 | 1.100768 | 0.561640 | 0.001155 | 0.001296 | 0.001310 |
| mp_find_if.test | RUN | 0.154065 | 1.017234 | 0.544721 | 0.001322 | 0.001302 | 0.001186 |
| mp_find_if_q.test | RUN | 0.168533 | 1.134032 | 0.657765 | 0.001226 | 0.001283 | 0.001498 |
| mp_reverse.test | RUN | 0.358230 | 3.037705 | 1.295627 | 0.001202 | 0.001401 | 0.001233 |
| mp_fold.test | RUN | 0.620445 | 2.386392 | 3.339460 | 0.001377 | 0.001308 | 0.001193 |
| mp_fold_q.test | RUN | 0.158886 | 1.019673 | 0.630788 | 0.001259 | 0.001247 | 0.001296 |
| mp_fold_q_sf.test | RUN | 0.142716 | 0.472524 | 0.472829 | 0.001256 | 0.001220 | 0.001342 |
| mp_reverse_fold.test | RUN | 0.314370 | 2.269782 | 0.917610 | 0.001325 | 0.001260 | 0.001389 |
| mp_reverse_fold_q.test | RUN | 0.163376 | 1.229866 | 0.666926 | 0.001243 | 0.001430 | 0.001274 |
| mp_unique.test | RUN | 0.164070 | 1.121787 | 0.652753 | 0.001192 | 0.001266 | 0.001427 |
| mp_unique_if.test | RUN | 0.315923 | 2.349986 | 1.052846 | 0.001216 | 0.001229 | 0.001365 |
| mp_unique_if_q.test | RUN | 0.285476 | 2.328212 | 0.841464 | 0.001050 | 0.001503 | 0.001437 |
| mp_all_of.test | RUN | 0.446405 | 1.264904 | 1.082609 | 0.001309 | 0.001263 | 0.001116 |
| mp_all_of_q.test | RUN | 0.143489 | 0.546023 | 0.476412 | 0.001205 | 0.001333 | 0.001438 |
| mp_any_of.test | RUN | 0.443908 | 1.344446 | 1.077515 | 0.001191 | 0.001386 | 0.001237 |
| mp_any_of_q.test | RUN | 0.144313 | 0.543925 | 0.463297 | 0.001366 | 0.001350 | 0.001284 |
| mp_none_of.test | RUN | 0.435763 | 1.330062 | 1.069634 | 0.001139 | 0.001379 | 0.001349 |
| mp_none_of_q.test | RUN | 0.139353 | 0.545960 | 0.467006 | 0.001228 | 0.001437 | 0.001244 |
| mp_replace_at.test | RUN | 0.167892 | 1.106190 | 0.735850 | 0.001256 | 0.001412 | 0.001392 |
| mp_replace_at_c.test | RUN | 0.172490 | 1.121157 | 0.738966 | 0.001146 | 0.001346 | 0.001225 |
| mp_for_each.test | RUN | 0.171117 | 0.735683 | 0.748705 | 0.001253 | 0.001323 | 0.001381 |
| mp_insert.test | RUN | 0.297095 | 2.328820 | 1.086053 | 0.001276 | 0.001267 | 0.001262 |
| mp_insert_2.test | RUN | 0.022099 | 0.047627 | 0.069641 | 0.000503 | 0.000522 | 0.001354 |
| mp_erase.test | RUN | 0.328517 | 2.489611 | 1.228910 | 0.001255 | 0.001409 | 0.001542 |
| mp_erase_2.test | RUN | 0.022415 | 0.048265 | 0.074228 | 0.000511 | 0.000565 | 0.001304 |
| mp_with_index.test | RUN | 0.420092 | 4.923942 | 2.703369 | 0.001614 | 0.001848 | 0.001587 |
| mp_with_index_cx.test | RUN | 0.002637 | 0.015258 | 0.023290 | 0.000500 | 0.000575 | 0.001321 |
| mp_from_sequence.test | RUN | 0.174471 | 1.300659 | 0.704408 | 0.001218 | 0.001365 | 0.001216 |
| mp_from_sequence_2.test | RUN | 0.181327 | 1.517425 | 0.777891 | 0.001289 | 0.001245 | 0.001416 |
| mp_from_sequence_3.test | RUN | 0.154508 | 0.654368 | 0.550206 | 0.001288 | 0.001443 | 0.001369 |
| mp_min_element.test | RUN | 0.148278 | 0.596475 | 0.507115 | 0.001300 | 0.001262 | 0.001253 |
| mp_min_element_2.test | RUN | 0.022061 | 0.048800 | 0.074010 | 0.000498 | 0.000530 | 0.001292 |
| mp_min_element_q.test | RUN | 0.149596 | 0.600678 | 0.497859 | 0.001182 | 0.001278 | 0.001278 |
| mp_min_element_q_2.test | RUN | 0.022774 | 0.047834 | 0.074383 | 0.000471 | 0.000426 | 0.001242 |
| mp_max_element.test | RUN | 0.149391 | 0.604349 | 0.492793 | 0.001184 | 0.001252 | 0.001440 |
| mp_max_element_2.test | RUN | 0.022481 | 0.045982 | 0.074395 | 0.000492 | 0.000518 | 0.001100 |
| mp_max_element_q.test | RUN | 0.147894 | 0.599109 | 0.494377 | 0.001291 | 0.001364 | 0.001503 |
| mp_max_element_q_2.test | RUN | 0.021639 | 0.047151 | 0.070761 | 0.000451 | 0.000581 | 0.001222 |
| mp_nth_element.test | RUN | 0.167195 | 0.851202 | 0.619775 | 0.001400 | 0.001332 | 0.001268 |
| mp_nth_element_q.test | RUN | 0.162609 | 0.849412 | 0.616998 | 0.001246 | 0.001267 | 0.001254 |
| mp_back.test | RUN | 0.156858 | 0.699086 | 0.570088 | 0.001165 | 0.001315 | 0.001021 |
| mp_back_2.test | RUN | 0.023844 | 0.048063 | 0.075103 | 0.000530 | 0.000478 | 0.001197 |
| mp_pop_back.test | RUN | 0.499620 | 4.816783 | 1.254050 | 0.001299 | 0.001523 | 0.001289 |
| mp_pop_back_2.test | RUN | 0.022693 | 0.047810 | 0.071676 | 0.000515 | 0.000407 | 0.001174 |
| mp_flatten.test | RUN | 0.187426 | 1.668516 | 0.830737 | 0.001305 | 0.001470 | 0.001244 |
| mp_rotate_left.test | RUN | 0.187456 | 1.792966 | 0.812509 | 0.001136 | 0.001334 | 0.001194 |
| mp_rotate_right.test | RUN | 0.187847 | 1.784290 | 0.826016 | 0.001258 | 0.001226 | 0.001192 |
| mp_power_set.test | RUN | 0.185558 | 1.718258 | 0.826808 | 0.001290 | 0.001400 | 0.001214 |
| mp_partial_sum.test | RUN | 0.275382 | 2.324144 | 0.941624 | 0.001397 | 0.001396 | 0.001358 |
| mp_iterate.test | RUN | 0.166605 | 0.686033 | 0.643574 | 0.001164 | 0.001407 | 0.001239 |
| mp_pairwise_fold.test | RUN | 0.186926 | 1.608925 | 0.845885 | 0.001224 | 0.001331 | 0.001389 |
| mp_pairwise_fold_q.test | RUN | 0.147568 | 0.457602 | 0.472727 | 0.001269 | 0.001398 | 0.001268 |
| mp_sliding_fold.test | RUN | 0.413649 | 3.101097 | 1.577883 | 0.001206 | 0.001202 | 0.001138 |
| mp_sliding_fold_q.test | RUN | 0.409748 | 3.095429 | 1.567169 | 0.001222 | 0.001322 | 0.001259 |
| mp_intersperse.test | RUN | 0.172098 | 1.136561 | 0.725202 | 0.001233 | 0.001382 | 0.001337 |
| mp_split.test | RUN | 0.280710 | 2.177967 | 1.013762 | 0.001306 | 0.001487 | 0.001148 |
| mp_join.test | RUN | 0.197069 | 1.847173 | 0.905969 | 0.001329 | 0.001309 | 0.001434 |
| integral.test | RUN | 0.150341 | 0.811011 | 0.547315 | 0.001131 | 0.001273 | 0.001127 |
| mp_value.test | RUN | 0.009837 | 0.026228 | 0.037810 | 0.000482 | 0.000536 | 0.001301 |
| mp_identity.test | RUN | 0.146967 | 0.742197 | 0.520410 | 0.001181 | 0.001332 | 0.001194 |
| mp_inherit.test | RUN | 0.138634 | 0.524164 | 0.478467 | 0.001303 | 0.001224 | 0.001333 |
| mp_if.test | RUN | 0.143392 | 0.598658 | 0.483715 | 0.001185 | 0.001481 | 0.001250 |
| mp_if_sf.test | RUN | 0.133756 | 0.433117 | 0.437562 | 0.001142 | 0.001186 | 0.001073 |
| mp_eval_if.test | RUN | 0.145694 | 0.645512 | 0.499604 | 0.001358 | 0.001211 | 0.001219 |
| mp_eval_if_sf.test | RUN | 0.138286 | 0.453235 | 0.439464 | 0.001163 | 0.001128 | 0.001305 |
| mp_valid.test | RUN | 0.138922 | 0.454190 | 0.453331 | 0.001174 | 0.001257 | 0.001275 |
| mp_defer.test | RUN | 0.146513 | 0.775845 | 0.544507 | 0.001143 | 0.001360 | 0.001304 |
| mp_quote.test | RUN | 0.151411 | 0.791783 | 0.563909 | 0.001322 | 0.001419 | 0.001350 |
| mp_invoke_q.test | RUN | 0.161472 | 1.036947 | 0.623664 | 0.001245 | 0.001567 | 0.001371 |
| mp_invoke_q_sf.test | RUN | 0.136162 | 0.445895 | 0.443867 | 0.001438 | 0.001507 | 0.001397 |
| mp_quote_trait.test | RUN | 0.146590 | 0.879809 | 0.539467 | 0.001233 | 0.001230 | 0.001316 |
| mp_cond.test | RUN | 0.141713 | 0.524939 | 0.470160 | 0.001192 | 0.001314 | 0.001307 |
| mp_cond_sf.test | RUN | 0.133395 | 0.450928 | 0.439987 | 0.001396 | 0.001198 | 0.001223 |
| mp_not_fn.test | RUN | 0.133233 | 0.452859 | 0.446080 | 0.001221 | 0.001410 | 0.001429 |
| mp_eval_if_not.test | RUN | 0.138823 | 0.652518 | 0.497322 | 0.001442 | 0.001384 | 0.001304 |
| mp_eval_or.test | RUN | 0.141691 | 0.340169 | 0.458467 | 0.001212 | 0.001368 | 0.001279 |
| mp_compose.test | RUN | 0.152984 | 1.087372 | 0.597759 | 0.001393 | 0.001196 | 0.001234 |
| mp_valid_and_true.test | RUN | 0.136708 | 0.532342 | 0.461981 | 0.001298 | 0.001534 | 0.001351 |
| mp_compose_sf.test | COMPILE | 0.033290 | 0.061673 | 0.102162 | — | — | — |
| integer_sequence.test | RUN | 0.168108 | 1.062330 | 0.676565 | 0.001273 | 0.001350 | 0.001262 |
| tuple_for_each.test | RUN | 0.141228 | 0.382198 | 0.469421 | 0.001146 | 0.001363 | 0.001242 |
| tuple_for_each_cx.test | COMPILE | 0.025571 | 0.055702 | 0.082393 | — | — | — |
| tuple_apply.test | RUN | 0.143318 | 0.374249 | 0.494754 | 0.001377 | 0.001365 | 0.001172 |
| tuple_apply_cx.test | COMPILE | 0.037520 | 0.077008 | 0.114456 | — | — | — |
| construct_from_tuple.test | RUN | 0.144430 | 0.407526 | 0.487400 | 0.001298 | 0.001121 | 0.001346 |
| construct_from_tuple_cx.test | COMPILE | 0.038421 | 0.074569 | 0.113285 | — | — | — |
| tuple_transform.test | RUN | 0.223902 | 0.837900 | 0.946223 | 0.001223 | 0.001345 | 0.001186 |
| tuple_transform_2.test | RUN | 0.199571 | 0.606348 | 0.864308 | 0.001216 | 0.001238 | 0.001207 |
| tuple_transform_cx.test | COMPILE | 0.033375 | 0.075454 | 0.112249 | — | — | — |
| mp_set_contains.test | RUN | 0.142963 | 0.550166 | 0.483205 | 0.001244 | 0.001164 | 0.001348 |
| mp_set_push_back.test | RUN | 0.184035 | 1.718265 | 0.836394 | 0.001239 | 0.001518 | 0.001371 |
| mp_set_push_front.test | RUN | 0.271076 | 2.067654 | 0.963477 | 0.001392 | 0.001290 | 0.000835 |
| mp_is_set.test | RUN | 0.142730 | 0.543573 | 0.490725 | 0.001202 | 0.001485 | 0.001397 |
| mp_set_union.test | RUN | 0.182757 | 1.464612 | 0.791002 | 0.001298 | 0.001424 | 0.001174 |
| mp_set_union_sf.test | RUN | 0.138273 | 0.438339 | 0.451449 | 0.001344 | 0.001182 | 0.001005 |
| mp_set_difference.test | RUN | 0.167019 | 1.147793 | 0.676214 | 0.001265 | 0.001244 | 0.001462 |
| mp_set_difference_sf.test | RUN | 0.137847 | 0.437178 | 0.452445 | 0.001062 | 0.001419 | 0.001083 |
| mp_set_intersection.test | RUN | 0.164945 | 1.131391 | 0.652467 | 0.001212 | 0.001489 | 0.001401 |
| mp_set_intersection_sf.test | RUN | 0.137540 | 0.439807 | 0.442359 | 0.001323 | 0.001616 | 0.001088 |
| mp_all.test | RUN | 0.141581 | 0.546572 | 0.483861 | 0.001414 | 0.000962 | 0.001354 |
| mp_all_2.test | RUN | 0.461068 | 1.213502 | 1.098098 | 0.001222 | 0.001436 | 0.001514 |
| mp_and.test | RUN | 0.137111 | 0.536462 | 0.473730 | 0.001348 | 0.001492 | 0.001259 |
| mp_any.test | RUN | 0.144325 | 0.547120 | 0.493357 | 0.001306 | 0.001410 | 0.001403 |
| mp_any_2.test | RUN | 0.450752 | 1.205808 | 1.062998 | 0.001308 | 0.001350 | 0.001062 |
| mp_or.test | RUN | 0.149296 | 0.539954 | 0.462332 | 0.001194 | 0.001407 | 0.001227 |
| mp_same.test | RUN | 0.293582 | 0.923145 | 0.717174 | 0.001317 | 0.001353 | 0.001122 |
| mp_plus.test | RUN | 0.152182 | 0.648628 | 0.547061 | 0.001356 | 0.001133 | 0.001250 |
| mp_less.test | RUN | 0.146764 | 0.547237 | 0.474004 | 0.001254 | 0.001331 | 0.001421 |
| mp_min.test | RUN | 0.137181 | 0.497288 | 0.467243 | 0.001337 | 0.001394 | 0.001267 |
| mp_max.test | RUN | 0.140741 | 0.559307 | 0.483869 | 0.001340 | 0.001223 | 0.001164 |
| mp_similar.test | RUN | 0.140190 | 0.544497 | 0.479168 | 0.001157 | 0.001365 | 0.001202 |
| mp_map_find.test | RUN | 0.168877 | 1.007634 | 0.632407 | 0.001390 | 0.001400 | 0.001358 |
| mp_map_find_2.test | RUN | 0.153313 | 0.387445 | 0.538906 | 0.001267 | 0.001395 | 0.001181 |
| mp_map_find_3.test | RUN | 0.153236 | 0.387527 | 0.532680 | 0.001364 | 0.001250 | 0.001226 |
| mp_map_find_4.test | RUN | 0.145760 | 0.361857 | 0.489280 | 0.001179 | 0.001247 | 0.001223 |
| mp_map_contains.test | RUN | 0.150333 | 0.555022 | 0.482441 | 0.001455 | 0.001385 | 0.001425 |
| mp_map_insert.test | RUN | 0.194748 | 1.938927 | 0.895139 | 0.001310 | 0.001465 | 0.001159 |
| mp_map_replace.test | RUN | 0.286304 | 2.183942 | 1.040061 | 0.001404 | 0.001357 | 0.001340 |
| mp_map_erase.test | RUN | 0.190714 | 1.623321 | 0.863369 | 0.001204 | 0.001463 | 0.001182 |
| mp_map_update.test | RUN | 0.162411 | 1.056891 | 0.657623 | 0.001288 | 0.001380 | 0.001308 |
| mp_map_update_q.test | RUN | 0.166866 | 1.052711 | 0.658055 | 0.001556 | 0.001478 | 0.001335 |
| mp_map_keys.test | RUN | 0.161230 | 0.936878 | 0.640521 | 0.001306 | 0.001368 | 0.001121 |
| mp_is_map.test | RUN | 0.149532 | 0.566226 | 0.503788 | 0.001201 | 0.001358 | 0.001343 |
| mp_bind.test | RUN | 0.180342 | 1.712167 | 0.769151 | 0.001282 | 0.001438 | 0.001373 |
| mp_bind_q.test | RUN | 0.163639 | 1.056149 | 0.623057 | 0.001403 | 0.001269 | 0.001298 |
| mp_bind_front.test | RUN | 0.159292 | 1.144672 | 0.612280 | 0.001353 | 0.001390 | 0.001295 |
| mp_bind_back.test | RUN | 0.157434 | 1.145776 | 0.609507 | 0.001239 | 0.001411 | 0.001242 |
| mp_lambda.test | RUN | 0.412064 | 3.456303 | 1.627528 | 0.001244 | 0.001019 | 0.001121 |
| mpl.test | RUN | 0.335072 | 0.866047 | 1.291434 | 0.001387 | 0.001219 | 0.001305 |
| mpl_list.test | RUN | 0.178950 | 0.676819 | 0.589628 | 0.001263 | 0.001036 | 0.001121 |
| mpl_tuple.test | RUN | 0.179083 | 0.680548 | 0.585982 | 0.001110 | 0.001289 | 0.001121 |
| version.test | RUN | 0.091690 | 0.238109 | 0.300287 | 0.001236 | 0.000966 | 0.001393 |
| mp11_version.test | RUN | 0.114010 | 0.272899 | 0.350362 | 0.001019 | 0.001256 | 0.001124 |
| list_version.test | RUN | 0.091294 | 0.242180 | 0.306145 | 0.001165 | 0.001227 | 0.001222 |
| algorithm_version.test | RUN | 0.104025 | 0.259489 | 0.327019 | 0.001234 | 0.001148 | 0.001385 |
| integral_version.test | RUN | 0.093039 | 0.239817 | 0.293841 | 0.001250 | 0.001186 | 0.001113 |
| utility_version.test | RUN | 0.090509 | 0.239188 | 0.294287 | 0.001225 | 0.001261 | 0.001260 |
| function_version.test | RUN | 0.092578 | 0.247876 | 0.308328 | 0.001155 | 0.001195 | 0.001228 |
| map_version.test | RUN | 0.102699 | 0.259564 | 0.327947 | 0.001186 | 0.001310 | 0.001382 |
| set_version.test | RUN | 0.096912 | 0.247807 | 0.303765 | 0.001275 | 0.001174 | 0.001147 |
| bind_version.test | RUN | 0.102542 | 0.258569 | 0.323038 | 0.001198 | 0.001320 | 0.001140 |
| integer_sequence_version.test | RUN | 0.090381 | 0.236902 | 0.276336 | 0.001285 | 0.001214 | 0.001222 |
| tuple_version.test | RUN | 0.102679 | 0.258564 | 0.211908 | 0.000850 | 0.001191 | 0.001105 |
| mpl_version.test | RUN | 0.071347 | 0.191302 | 0.302737 | 0.000910 | 0.000932 | 0.000880 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.004× | 1.000×, 1.009× | 1.009× |
| clang | 1.097× | 1.099×, 1.096× | 1.007× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53260633985).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.000719s | 0.000748s | 0.000753s | byte equality observed |
| bind_version.test | 10 | 0.000727s | 0.000732s | 0.000734s | byte equality observed |
| construct_from_tuple.test | 10 | 0.000746s | 0.000730s | 0.000749s | byte equality observed |
| function_version.test | 10 | 0.000736s | 0.000749s | 0.000748s | byte equality observed |
| integer_sequence.test | 10 | 0.000736s | 0.000756s | 0.000746s | byte equality observed |
| integer_sequence_version.test | 10 | 0.000712s | 0.000721s | 0.000753s | byte equality observed |
| integral.test | 10 | 0.000717s | 0.000724s | 0.000752s | byte equality observed |
| integral_version.test | 10 | 0.000721s | 0.000736s | 0.000738s | byte equality observed |
| list_version.test | 10 | 0.000709s | 0.000722s | 0.000751s | byte equality observed |
| map_version.test | 10 | 0.000728s | 0.000718s | 0.000763s | byte equality observed |
| mp11_version.test | 10 | 0.000728s | 0.000724s | 0.000830s | byte equality observed |
| mp_all.test | 10 | 0.000727s | 0.000738s | 0.000786s | byte equality observed |
| mp_all_2.test | 10 | 0.000710s | 0.000738s | 0.000821s | byte equality observed |
| mp_all_of.test | 10 | 0.000739s | 0.000725s | 0.000829s | byte equality observed |
| mp_all_of_q.test | 10 | 0.000735s | 0.000727s | 0.000798s | byte equality observed |
| mp_and.test | 10 | 0.000713s | 0.000751s | 0.000807s | byte equality observed |
| mp_any.test | 10 | 0.000739s | 0.000739s | 0.000814s | byte equality observed |
| mp_any_2.test | 10 | 0.000737s | 0.000737s | 0.000821s | byte equality observed |
| mp_any_of.test | 10 | 0.000724s | 0.000748s | 0.000805s | byte equality observed |
| mp_any_of_q.test | 10 | 0.000715s | 0.000757s | 0.000806s | byte equality observed |
| mp_append.test | 10 | 0.000748s | 0.000748s | 0.000813s | byte equality observed |
| mp_append_2.test | 10 | 0.000750s | 0.000744s | 0.000822s | byte equality observed |
| mp_append_3.test | 10 | 0.000346s | 0.000352s | 0.000782s | byte equality observed |
| mp_append_sf.test | 10 | 0.000739s | 0.000728s | 0.000805s | byte equality observed |
| mp_apply_q.test | 10 | 0.000739s | 0.000757s | 0.000848s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.000738s | 0.000735s | 0.000828s | byte equality observed |
| mp_assign.test | 10 | 0.000744s | 0.000753s | 0.000814s | byte equality observed |
| mp_assign_2.test | 10 | 0.000352s | 0.000350s | 0.000772s | byte equality observed |
| mp_at.test | 10 | 0.000746s | 0.000744s | 0.000779s | byte equality observed |
| mp_at_2.test | 10 | 0.000345s | 0.000352s | 0.000812s | byte equality observed |
| mp_at_sf.test | 10 | 0.000740s | 0.000784s | 0.000805s | byte equality observed |
| mp_back.test | 10 | 0.000741s | 0.000814s | 0.000815s | byte equality observed |
| mp_back_2.test | 10 | 0.000357s | 0.000373s | 0.000791s | byte equality observed |
| mp_bind.test | 10 | 0.000768s | 0.000815s | 0.000788s | byte equality observed |
| mp_bind_back.test | 10 | 0.000806s | 0.000811s | 0.000842s | byte equality observed |
| mp_bind_front.test | 10 | 0.000825s | 0.000814s | 0.000778s | byte equality observed |
| mp_bind_q.test | 10 | 0.000810s | 0.000833s | 0.000829s | byte equality observed |
| mp_clear.test | 10 | 0.000816s | 0.000807s | 0.000813s | byte equality observed |
| mp_clear_2.test | 10 | 0.000373s | 0.000376s | 0.000768s | byte equality observed |
| mp_compose.test | 10 | 0.000782s | 0.000816s | 0.000807s | byte equality observed |
| mp_cond.test | 10 | 0.000802s | 0.000796s | 0.000800s | byte equality observed |
| mp_cond_sf.test | 10 | 0.000808s | 0.000789s | 0.000828s | byte equality observed |
| mp_contains.test | 10 | 0.000815s | 0.000806s | 0.000795s | byte equality observed |
| mp_copy_if.test | 10 | 0.000818s | 0.000803s | 0.000802s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.000822s | 0.000816s | 0.000825s | byte equality observed |
| mp_count.test | 10 | 0.000804s | 0.000806s | 0.000833s | byte equality observed |
| mp_count_if.test | 10 | 0.000817s | 0.000815s | 0.000815s | byte equality observed |
| mp_count_if_q.test | 10 | 0.000827s | 0.000850s | 0.000787s | byte equality observed |
| mp_defer.test | 10 | 0.000827s | 0.000818s | 0.000820s | byte equality observed |
| mp_drop.test | 10 | 0.000808s | 0.000799s | 0.000818s | byte equality observed |
| mp_drop_2.test | 10 | 0.000371s | 0.000370s | 0.000794s | byte equality observed |
| mp_empty.test | 10 | 0.000796s | 0.000800s | 0.000794s | byte equality observed |
| mp_empty_2.test | 10 | 0.000370s | 0.000370s | 0.000818s | byte equality observed |
| mp_erase.test | 10 | 0.000810s | 0.000800s | 0.000803s | byte equality observed |
| mp_erase_2.test | 10 | 0.000369s | 0.000367s | 0.000824s | byte equality observed |
| mp_eval_if.test | 10 | 0.000785s | 0.000796s | 0.000819s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.000788s | 0.000782s | 0.000794s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.000804s | 0.000819s | 0.000810s | byte equality observed |
| mp_eval_or.test | 10 | 0.000826s | 0.000842s | 0.000780s | byte equality observed |
| mp_fill.test | 10 | 0.000814s | 0.000812s | 0.000809s | byte equality observed |
| mp_fill_2.test | 10 | 0.000378s | 0.000379s | 0.000787s | byte equality observed |
| mp_filter.test | 10 | 0.000794s | 0.000811s | 0.000804s | byte equality observed |
| mp_find.test | 10 | 0.000811s | 0.000796s | 0.000794s | byte equality observed |
| mp_find_if.test | 10 | 0.000797s | 0.000819s | 0.000812s | byte equality observed |
| mp_find_if_q.test | 10 | 0.000804s | 0.000807s | 0.000827s | byte equality observed |
| mp_flatten.test | 10 | 0.000782s | 0.000797s | 0.000796s | byte equality observed |
| mp_fold.test | 10 | 0.000802s | 0.000813s | 0.000803s | byte equality observed |
| mp_fold_q.test | 10 | 0.000811s | 0.000802s | 0.000801s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.000831s | 0.000821s | 0.000820s | byte equality observed |
| mp_for_each.test | 10 | 0.000823s | 0.000818s | 0.000851s | byte equality observed |
| mp_from_sequence.test | 10 | 0.000785s | 0.000837s | 0.000823s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.000812s | 0.000842s | 0.000808s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.000799s | 0.000830s | 0.000812s | byte equality observed |
| mp_front.test | 10 | 0.000793s | 0.000811s | 0.000818s | byte equality observed |
| mp_front_2.test | 10 | 0.000372s | 0.000368s | 0.000821s | byte equality observed |
| mp_identity.test | 10 | 0.000798s | 0.000803s | 0.000779s | byte equality observed |
| mp_if.test | 10 | 0.000804s | 0.000814s | 0.000796s | byte equality observed |
| mp_if_sf.test | 10 | 0.000779s | 0.000823s | 0.000791s | byte equality observed |
| mp_inherit.test | 10 | 0.000798s | 0.000818s | 0.000798s | byte equality observed |
| mp_insert.test | 10 | 0.000832s | 0.000792s | 0.000818s | byte equality observed |
| mp_insert_2.test | 10 | 0.000365s | 0.000378s | 0.000795s | byte equality observed |
| mp_intersperse.test | 10 | 0.000813s | 0.000804s | 0.000815s | byte equality observed |
| mp_invoke_q.test | 10 | 0.000828s | 0.000827s | 0.000834s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.000833s | 0.000839s | 0.000797s | byte equality observed |
| mp_iota.test | 10 | 0.000821s | 0.000831s | 0.000797s | byte equality observed |
| mp_iota_2.test | 10 | 0.000811s | 0.000835s | 0.000789s | byte equality observed |
| mp_is_list.test | 10 | 0.000830s | 0.000817s | 0.000787s | byte equality observed |
| mp_is_map.test | 10 | 0.000827s | 0.000816s | 0.000816s | byte equality observed |
| mp_is_set.test | 10 | 0.000825s | 0.000806s | 0.000787s | byte equality observed |
| mp_is_value_list.test | 10 | 0.000813s | 0.000800s | 0.000790s | byte equality observed |
| mp_iterate.test | 10 | 0.000798s | 0.000820s | 0.000811s | byte equality observed |
| mp_join.test | 10 | 0.000805s | 0.000815s | 0.000845s | byte equality observed |
| mp_lambda.test | 10 | 0.000814s | 0.000799s | 0.000848s | byte equality observed |
| mp_less.test | 10 | 0.000811s | 0.000807s | 0.000849s | byte equality observed |
| mp_list_c.test | 10 | 0.000825s | 0.000804s | 0.000821s | byte equality observed |
| mp_list_v.test | 10 | 0.000368s | 0.000367s | 0.000803s | byte equality observed |
| mp_map_contains.test | 10 | 0.000791s | 0.000811s | 0.000785s | byte equality observed |
| mp_map_erase.test | 10 | 0.000804s | 0.000808s | 0.000790s | byte equality observed |
| mp_map_find.test | 10 | 0.000829s | 0.000811s | 0.000798s | byte equality observed |
| mp_map_find_2.test | 10 | 0.000828s | 0.000836s | 0.000821s | byte equality observed |
| mp_map_find_3.test | 10 | 0.000814s | 0.000792s | 0.000824s | byte equality observed |
| mp_map_find_4.test | 10 | 0.000800s | 0.000780s | 0.000820s | byte equality observed |
| mp_map_insert.test | 10 | 0.000829s | 0.000819s | 0.000823s | byte equality observed |
| mp_map_keys.test | 10 | 0.000827s | 0.000817s | 0.000794s | byte equality observed |
| mp_map_replace.test | 10 | 0.000832s | 0.000784s | 0.000823s | byte equality observed |
| mp_map_update.test | 10 | 0.000819s | 0.000810s | 0.000809s | byte equality observed |
| mp_map_update_q.test | 10 | 0.000819s | 0.000826s | 0.000817s | byte equality observed |
| mp_max.test | 10 | 0.000812s | 0.000813s | 0.000833s | byte equality observed |
| mp_max_element.test | 10 | 0.000806s | 0.000818s | 0.000826s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000379s | 0.000367s | 0.000821s | byte equality observed |
| mp_max_element_q.test | 10 | 0.000804s | 0.000809s | 0.000795s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000371s | 0.000380s | 0.000811s | byte equality observed |
| mp_min.test | 10 | 0.000804s | 0.000817s | 0.000817s | byte equality observed |
| mp_min_element.test | 10 | 0.000797s | 0.000841s | 0.000826s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000372s | 0.000366s | 0.000795s | byte equality observed |
| mp_min_element_q.test | 10 | 0.000794s | 0.000798s | 0.000822s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000374s | 0.000376s | 0.000837s | byte equality observed |
| mp_none_of.test | 10 | 0.000813s | 0.000820s | 0.000839s | byte equality observed |
| mp_none_of_q.test | 10 | 0.000808s | 0.000807s | 0.000817s | byte equality observed |
| mp_not_fn.test | 10 | 0.000815s | 0.000800s | 0.000830s | byte equality observed |
| mp_nth_element.test | 10 | 0.000809s | 0.000807s | 0.000841s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.000815s | 0.000813s | 0.000838s | byte equality observed |
| mp_or.test | 10 | 0.000817s | 0.000823s | 0.000795s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.000813s | 0.000840s | 0.000780s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.000803s | 0.000820s | 0.000816s | byte equality observed |
| mp_partial_sum.test | 10 | 0.000826s | 0.000835s | 0.000842s | byte equality observed |
| mp_partition.test | 10 | 0.000818s | 0.000836s | 0.000792s | byte equality observed |
| mp_partition_q.test | 10 | 0.000827s | 0.000815s | 0.000820s | byte equality observed |
| mp_plus.test | 10 | 0.000810s | 0.000837s | 0.000809s | byte equality observed |
| mp_pop_back.test | 10 | 0.000818s | 0.000806s | 0.000801s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000369s | 0.000372s | 0.000770s | byte equality observed |
| mp_pop_front.test | 10 | 0.000803s | 0.000793s | 0.000787s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000372s | 0.000365s | 0.000811s | byte equality observed |
| mp_power_set.test | 10 | 0.000799s | 0.000801s | 0.000792s | byte equality observed |
| mp_product.test | 10 | 0.000819s | 0.000792s | 0.000814s | byte equality observed |
| mp_push_back.test | 10 | 0.000806s | 0.000805s | 0.000839s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000366s | 0.000364s | 0.000817s | byte equality observed |
| mp_push_front.test | 10 | 0.000798s | 0.000801s | 0.000805s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000367s | 0.000363s | 0.000795s | byte equality observed |
| mp_quote.test | 10 | 0.000798s | 0.000815s | 0.000799s | byte equality observed |
| mp_quote_trait.test | 10 | 0.000799s | 0.000820s | 0.000843s | byte equality observed |
| mp_remove.test | 10 | 0.000817s | 0.000829s | 0.000823s | byte equality observed |
| mp_remove_if.test | 10 | 0.000826s | 0.000809s | 0.000814s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.000798s | 0.000825s | 0.000783s | byte equality observed |
| mp_rename.test | 10 | 0.000812s | 0.000801s | 0.000811s | byte equality observed |
| mp_rename_2.test | 10 | 0.000373s | 0.000370s | 0.000794s | byte equality observed |
| mp_rename_v.test | 10 | 0.000369s | 0.000371s | 0.000781s | byte equality observed |
| mp_repeat.test | 10 | 0.000805s | 0.000812s | 0.000780s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000371s | 0.000363s | 0.000773s | byte equality observed |
| mp_repeat_3.test | 10 | 0.000793s | 0.000798s | 0.000828s | byte equality observed |
| mp_replace.test | 10 | 0.000814s | 0.000780s | 0.000834s | byte equality observed |
| mp_replace_at.test | 10 | 0.000811s | 0.000800s | 0.000842s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.000813s | 0.000799s | 0.000826s | byte equality observed |
| mp_replace_front.test | 10 | 0.000799s | 0.000795s | 0.000787s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000368s | 0.000366s | 0.000766s | byte equality observed |
| mp_replace_if.test | 10 | 0.000782s | 0.000839s | 0.000790s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.000784s | 0.000832s | 0.000802s | byte equality observed |
| mp_replace_second.test | 10 | 0.000801s | 0.000794s | 0.000797s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000372s | 0.000372s | 0.000794s | byte equality observed |
| mp_replace_third.test | 10 | 0.000801s | 0.000806s | 0.000798s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000364s | 0.000368s | 0.000786s | byte equality observed |
| mp_reverse.test | 10 | 0.000808s | 0.000809s | 0.000776s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.000787s | 0.000795s | 0.000794s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.000797s | 0.000817s | 0.000804s | byte equality observed |
| mp_rotate_left.test | 10 | 0.000805s | 0.000836s | 0.000813s | byte equality observed |
| mp_rotate_right.test | 10 | 0.000812s | 0.000810s | 0.000809s | byte equality observed |
| mp_same.test | 10 | 0.000824s | 0.000810s | 0.000787s | byte equality observed |
| mp_second.test | 10 | 0.000797s | 0.000808s | 0.000783s | byte equality observed |
| mp_second_2.test | 10 | 0.000377s | 0.000373s | 0.000803s | byte equality observed |
| mp_set_contains.test | 10 | 0.000809s | 0.000797s | 0.000823s | byte equality observed |
| mp_set_difference.test | 10 | 0.000792s | 0.000810s | 0.000811s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.000818s | 0.000782s | 0.000799s | byte equality observed |
| mp_set_intersection.test | 10 | 0.000793s | 0.000793s | 0.000808s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.000826s | 0.000815s | 0.000836s | byte equality observed |
| mp_set_push_back.test | 10 | 0.000827s | 0.000806s | 0.000821s | byte equality observed |
| mp_set_push_front.test | 10 | 0.000825s | 0.000816s | 0.000795s | byte equality observed |
| mp_set_union.test | 10 | 0.000825s | 0.000851s | 0.000790s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.000806s | 0.000826s | 0.000822s | byte equality observed |
| mp_similar.test | 10 | 0.000817s | 0.000842s | 0.000814s | byte equality observed |
| mp_size.test | 10 | 0.000802s | 0.000832s | 0.000788s | byte equality observed |
| mp_size_2.test | 10 | 0.000366s | 0.000377s | 0.000792s | byte equality observed |
| mp_slice.test | 10 | 0.000812s | 0.000818s | 0.000775s | byte equality observed |
| mp_slice_2.test | 10 | 0.000375s | 0.000357s | 0.000771s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.000833s | 0.000785s | 0.000796s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.000815s | 0.000804s | 0.000832s | byte equality observed |
| mp_sort.test | 10 | 0.000825s | 0.000817s | 0.000785s | byte equality observed |
| mp_sort_q.test | 10 | 0.000827s | 0.000821s | 0.000796s | byte equality observed |
| mp_split.test | 10 | 0.000842s | 0.000813s | 0.000806s | byte equality observed |
| mp_starts_with.test | 10 | 0.000833s | 0.000812s | 0.000818s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.000814s | 0.000801s | 0.000821s | byte equality observed |
| mp_take.test | 10 | 0.000806s | 0.000826s | 0.000803s | byte equality observed |
| mp_take_2.test | 10 | 0.000367s | 0.000372s | 0.000809s | byte equality observed |
| mp_third.test | 10 | 0.000798s | 0.000816s | 0.000815s | byte equality observed |
| mp_third_2.test | 10 | 0.000372s | 0.000370s | 0.000817s | byte equality observed |
| mp_transform.test | 10 | 0.000808s | 0.000842s | 0.000772s | byte equality observed |
| mp_transform_2.test | 10 | 0.000771s | 0.000798s | 0.000819s | byte equality observed |
| mp_transform_front.test | 10 | 0.000802s | 0.000808s | 0.000803s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000374s | 0.000360s | 0.000803s | byte equality observed |
| mp_transform_if.test | 10 | 0.000809s | 0.000807s | 0.000810s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.000809s | 0.000802s | 0.000796s | byte equality observed |
| mp_transform_q.test | 10 | 0.000843s | 0.000812s | 0.000795s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.000825s | 0.000797s | 0.000790s | byte equality observed |
| mp_transform_second.test | 10 | 0.000796s | 0.000810s | 0.000794s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000380s | 0.000372s | 0.000780s | byte equality observed |
| mp_transform_sf.test | 10 | 0.000815s | 0.000792s | 0.000797s | byte equality observed |
| mp_transform_third.test | 10 | 0.000816s | 0.000826s | 0.000792s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000367s | 0.000363s | 0.000774s | byte equality observed |
| mp_unique.test | 10 | 0.000794s | 0.000804s | 0.000790s | byte equality observed |
| mp_unique_if.test | 10 | 0.000841s | 0.000835s | 0.000801s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.000818s | 0.000809s | 0.000806s | byte equality observed |
| mp_valid.test | 10 | 0.000796s | 0.000812s | 0.000807s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.000801s | 0.000808s | 0.000793s | byte equality observed |
| mp_value.test | 10 | 0.000369s | 0.000373s | 0.000794s | byte equality observed |
| mp_with_index.test | 10 | 0.001137s | 0.001065s | 0.001007s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000366s | 0.000373s | 0.000799s | byte equality observed |
| mpl.test | 10 | 0.000817s | 0.000834s | 0.000822s | byte equality observed |
| mpl_list.test | 10 | 0.000798s | 0.000796s | 0.000826s | byte equality observed |
| mpl_tuple.test | 10 | 0.000823s | 0.000793s | 0.000818s | byte equality observed |
| mpl_version.test | 10 | 0.000806s | 0.000805s | 0.000814s | byte equality observed |
| set_version.test | 10 | 0.000816s | 0.000795s | 0.000775s | byte equality observed |
| tuple_apply.test | 10 | 0.000812s | 0.000835s | 0.000796s | byte equality observed |
| tuple_for_each.test | 10 | 0.000805s | 0.000840s | 0.000800s | byte equality observed |
| tuple_transform.test | 10 | 0.000837s | 0.000815s | 0.000804s | byte equality observed |
| tuple_transform_2.test | 10 | 0.000813s | 0.000812s | 0.000800s | byte equality observed |
| tuple_version.test | 10 | 0.000814s | 0.000775s | 0.000846s | byte equality observed |
| utility_version.test | 10 | 0.000821s | 0.000811s | 0.000821s | byte equality observed |
| version.test | 10 | 0.000794s | 0.000791s | 0.000809s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53260633985).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
