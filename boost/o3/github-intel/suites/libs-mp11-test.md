# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.029569 | 0.057659 | 0.089692 | — | — | — |
| complex_h.test | COMPILE | 0.115339 | 0.263254 | 0.355981 | — | — | — |
| mp_size.test | RUN | 0.143921 | 0.853105 | 0.458857 | 0.001303 | 0.001127 | 0.001193 |
| mp_size_2.test | RUN | 0.012535 | 0.029779 | 0.041211 | 0.000522 | 0.000486 | 0.001114 |
| mp_empty.test | RUN | 0.133246 | 0.520937 | 0.455016 | 0.001399 | 0.001322 | 0.001164 |
| mp_empty_2.test | RUN | 0.012070 | 0.030425 | 0.044768 | 0.000472 | 0.000516 | 0.001075 |
| mp_assign.test | RUN | 0.152244 | 1.125463 | 0.606848 | 0.000996 | 0.001350 | 0.001081 |
| mp_assign_2.test | RUN | 0.012466 | 0.030139 | 0.042373 | 0.000474 | 0.000597 | 0.001062 |
| mp_clear.test | RUN | 0.131921 | 0.477511 | 0.449040 | 0.001295 | 0.001180 | 0.001166 |
| mp_clear_2.test | RUN | 0.012447 | 0.029371 | 0.045018 | 0.000514 | 0.000459 | 0.001228 |
| mp_front.test | RUN | 0.144172 | 0.758293 | 0.518000 | 0.001240 | 0.001276 | 0.001304 |
| mp_front_2.test | RUN | 0.012460 | 0.029986 | 0.042116 | 0.000439 | 0.000502 | 0.001009 |
| mp_pop_front.test | RUN | 0.142966 | 0.799030 | 0.520758 | 0.001265 | 0.001302 | 0.001270 |
| mp_pop_front_2.test | RUN | 0.011781 | 0.029074 | 0.041326 | 0.000492 | 0.000588 | 0.001229 |
| mp_second.test | RUN | 0.131731 | 0.507469 | 0.472206 | 0.001346 | 0.001233 | 0.001045 |
| mp_second_2.test | RUN | 0.012738 | 0.030170 | 0.043709 | 0.000508 | 0.000489 | 0.001172 |
| mp_third.test | RUN | 0.133916 | 0.465179 | 0.459106 | 0.001169 | 0.001214 | 0.001209 |
| mp_third_2.test | RUN | 0.012437 | 0.030327 | 0.044099 | 0.000516 | 0.000525 | 0.001092 |
| mp_push_front.test | RUN | 0.181055 | 1.728266 | 0.831750 | 0.001285 | 0.001284 | 0.001131 |
| mp_push_front_2.test | RUN | 0.011976 | 0.030370 | 0.041297 | 0.000423 | 0.000496 | 0.001057 |
| mp_push_back.test | RUN | 0.181587 | 1.712761 | 0.835837 | 0.001342 | 0.001167 | 0.001073 |
| mp_push_back_2.test | RUN | 0.012589 | 0.030121 | 0.044716 | 0.000453 | 0.000442 | 0.001240 |
| mp_rename.test | RUN | 0.167078 | 1.572237 | 0.736720 | 0.001010 | 0.001238 | 0.001282 |
| mp_rename_2.test | RUN | 0.012652 | 0.030519 | 0.044944 | 0.000487 | 0.000565 | 0.001161 |
| mp_append.test | RUN | 0.177295 | 1.790719 | 0.785179 | 0.001202 | 0.001364 | 0.001127 |
| mp_append_2.test | RUN | 0.440148 | 3.998645 | 1.067642 | 0.001168 | 0.001196 | 0.001239 |
| mp_append_3.test | RUN | 0.012030 | 0.030017 | 0.041929 | 0.000513 | 0.000474 | 0.001241 |
| mp_append_sf.test | RUN | 0.128329 | 0.425007 | 0.432078 | 0.001157 | 0.001219 | 0.001192 |
| mp_replace_front.test | RUN | 0.156056 | 1.264546 | 0.645599 | 0.001288 | 0.001225 | 0.001264 |
| mp_replace_front_2.test | RUN | 0.012480 | 0.029309 | 0.046338 | 0.000458 | 0.000465 | 0.001100 |
| mp_replace_second.test | RUN | 0.148313 | 0.811632 | 0.580479 | 0.001148 | 0.001092 | 0.001229 |
| mp_replace_second_2.test | RUN | 0.012471 | 0.029236 | 0.044148 | 0.000486 | 0.000522 | 0.001156 |
| mp_replace_third.test | RUN | 0.148538 | 0.662678 | 0.535485 | 0.001224 | 0.001276 | 0.001330 |
| mp_replace_third_2.test | RUN | 0.012274 | 0.029919 | 0.045204 | 0.000486 | 0.000514 | 0.001187 |
| mp_apply_q.test | RUN | 0.167660 | 1.573488 | 0.717109 | 0.001327 | 0.001198 | 0.001085 |
| mp_apply_q_sf.test | RUN | 0.131321 | 0.441537 | 0.435957 | 0.001144 | 0.001318 | 0.001154 |
| mp_is_list.test | RUN | 0.139347 | 0.523636 | 0.455359 | 0.001174 | 0.001271 | 0.001184 |
| mp_list_c.test | RUN | 0.140766 | 0.633989 | 0.511093 | 0.001133 | 0.001261 | 0.001219 |
| mp_transform_front.test | RUN | 0.163541 | 1.254856 | 0.628207 | 0.001258 | 0.001281 | 0.001229 |
| mp_transform_front_2.test | RUN | 0.012274 | 0.029268 | 0.044431 | 0.000440 | 0.000489 | 0.001235 |
| mp_transform_second.test | RUN | 0.147492 | 1.073736 | 0.567240 | 0.001362 | 0.001177 | 0.001177 |
| mp_transform_second_2.test | RUN | 0.012505 | 0.029802 | 0.044629 | 0.000493 | 0.000489 | 0.001163 |
| mp_transform_third.test | RUN | 0.140333 | 0.814108 | 0.505758 | 0.001221 | 0.001348 | 0.001201 |
| mp_transform_third_2.test | RUN | 0.010924 | 0.029829 | 0.044871 | 0.000478 | 0.000503 | 0.001272 |
| mp_list_v.test | RUN | 0.012938 | 0.029501 | 0.044123 | 0.000357 | 0.000502 | 0.001217 |
| mp_rename_v.test | RUN | 0.012835 | 0.029413 | 0.044083 | 0.000470 | 0.000492 | 0.001142 |
| mp_is_value_list.test | RUN | 0.131956 | 0.316675 | 0.422888 | 0.001244 | 0.001222 | 0.001278 |
| mp_transform.test | RUN | 0.349512 | 2.677306 | 1.341937 | 0.001244 | 0.001370 | 0.001151 |
| mp_transform_2.test | RUN | 0.118828 | 0.281313 | 0.388388 | 0.001190 | 0.001348 | 0.001188 |
| mp_transform_q.test | RUN | 0.351200 | 2.555877 | 1.307599 | 0.001219 | 0.001286 | 0.001262 |
| mp_transform_q_2.test | RUN | 0.331447 | 0.803960 | 1.678146 | 0.001344 | 0.001248 | 0.001102 |
| mp_transform_sf.test | RUN | 0.147208 | 0.442132 | 0.465665 | 0.001116 | 0.001092 | 0.001434 |
| mp_transform_if.test | RUN | 0.173328 | 1.259817 | 0.695704 | 0.001170 | 0.001117 | 0.001224 |
| mp_transform_if_q.test | RUN | 0.175588 | 1.251740 | 0.712150 | 0.001140 | 0.001088 | 0.001113 |
| mp_filter.test | RUN | 0.155412 | 0.735931 | 0.522959 | 0.001164 | 0.001233 | 0.001211 |
| mp_fill.test | RUN | 0.146650 | 0.560467 | 0.491953 | 0.001259 | 0.001311 | 0.001229 |
| mp_fill_2.test | RUN | 0.021945 | 0.045206 | 0.071174 | 0.000502 | 0.000495 | 0.001137 |
| mp_count.test | RUN | 0.302062 | 1.347162 | 0.769642 | 0.001127 | 0.001387 | 0.001221 |
| mp_count_if.test | RUN | 0.310863 | 1.368414 | 0.844012 | 0.001171 | 0.001294 | 0.001154 |
| mp_count_if_q.test | RUN | 0.148777 | 0.896774 | 0.506626 | 0.001360 | 0.001126 | 0.001185 |
| mp_contains.test | RUN | 0.137673 | 0.536067 | 0.475857 | 0.001236 | 0.001175 | 0.001146 |
| mp_starts_with.test | RUN | 0.143248 | 0.530737 | 0.463989 | 0.001296 | 0.001087 | 0.001085 |
| mp_starts_with_sf.test | RUN | 0.139450 | 0.441947 | 0.451685 | 0.001219 | 0.001045 | 0.001305 |
| mp_repeat.test | RUN | 0.192628 | 2.257653 | 0.908436 | 0.001225 | 0.001278 | 0.001231 |
| mp_repeat_2.test | RUN | 0.021585 | 0.046702 | 0.072325 | 0.000468 | 0.000470 | 0.001147 |
| mp_repeat_3.test | RUN | 0.182641 | 0.289241 | 0.440475 | 0.001206 | 0.001137 | 0.001257 |
| mp_product.test | RUN | 0.157756 | 1.363946 | 0.668025 | 0.001206 | 0.001297 | 0.001130 |
| mp_drop.test | RUN | 0.176537 | 1.685672 | 0.730698 | 0.001323 | 0.001093 | 0.001242 |
| mp_drop_2.test | RUN | 0.021672 | 0.045452 | 0.072943 | 0.000505 | 0.000485 | 0.001113 |
| mp_iota.test | RUN | 0.172702 | 1.429277 | 0.650605 | 0.001333 | 0.001108 | 0.001157 |
| mp_iota_2.test | RUN | 0.183203 | 1.707231 | 0.754473 | 0.001153 | 0.001315 | 0.001189 |
| mp_at.test | RUN | 0.150026 | 0.735244 | 0.532629 | 0.001093 | 0.001187 | 0.001208 |
| mp_at_2.test | RUN | 0.021654 | 0.046340 | 0.073343 | 0.000432 | 0.000463 | 0.001141 |
| mp_at_sf.test | RUN | 0.142620 | 0.449954 | 0.437351 | 0.001238 | 0.001236 | 0.001271 |
| mp_take.test | RUN | 0.238901 | 2.236751 | 0.906468 | 0.001261 | 0.001378 | 0.001226 |
| mp_take_2.test | RUN | 0.021760 | 0.043636 | 0.068568 | 0.000527 | 0.000494 | 0.001082 |
| mp_slice.test | RUN | 0.307339 | 2.267306 | 1.174272 | 0.001305 | 0.001292 | 0.001136 |
| mp_slice_2.test | RUN | 0.022048 | 0.043099 | 0.071106 | 0.000484 | 0.000500 | 0.001234 |
| mp_replace.test | RUN | 0.173736 | 1.146528 | 0.723553 | 0.001171 | 0.001372 | 0.001287 |
| mp_replace_if.test | RUN | 0.167083 | 0.996481 | 0.677840 | 0.001334 | 0.001271 | 0.001196 |
| mp_replace_if_q.test | RUN | 0.165966 | 1.006240 | 0.675568 | 0.001151 | 0.001199 | 0.001368 |
| mp_copy_if.test | RUN | 0.172251 | 1.413214 | 0.638498 | 0.001293 | 0.001369 | 0.001361 |
| mp_copy_if_q.test | RUN | 0.170618 | 1.424255 | 0.647797 | 0.001176 | 0.001284 | 0.001148 |
| mp_remove.test | RUN | 0.167285 | 0.951015 | 0.656659 | 0.001240 | 0.001296 | 0.001216 |
| mp_remove_if.test | RUN | 0.174336 | 1.502756 | 0.697225 | 0.001235 | 0.001225 | 0.001207 |
| mp_remove_if_q.test | RUN | 0.178133 | 1.490793 | 0.677994 | 0.001138 | 0.001152 | 0.001159 |
| mp_partition.test | RUN | 0.172488 | 1.417146 | 0.740246 | 0.001202 | 0.001284 | 0.001266 |
| mp_partition_q.test | RUN | 0.173593 | 1.418478 | 0.743026 | 0.001178 | 0.001220 | 0.001110 |
| mp_sort.test | RUN | 0.163223 | 1.016376 | 0.639699 | 0.001158 | 0.001168 | 0.001221 |
| mp_sort_q.test | RUN | 0.166008 | 1.002609 | 0.638424 | 0.001325 | 0.001097 | 0.001203 |
| mp_find.test | RUN | 0.158670 | 1.073357 | 0.553281 | 0.001245 | 0.001216 | 0.001277 |
| mp_find_if.test | RUN | 0.159007 | 0.997675 | 0.512508 | 0.001202 | 0.001404 | 0.001136 |
| mp_find_if_q.test | RUN | 0.164543 | 1.119608 | 0.644491 | 0.001069 | 0.001302 | 0.001176 |
| mp_reverse.test | RUN | 0.352441 | 2.985431 | 1.284123 | 0.001158 | 0.001262 | 0.001129 |
| mp_fold.test | RUN | 0.618893 | 2.334397 | 3.251626 | 0.001179 | 0.001246 | 0.001283 |
| mp_fold_q.test | RUN | 0.159331 | 0.994862 | 0.609842 | 0.001016 | 0.001141 | 0.001334 |
| mp_fold_q_sf.test | RUN | 0.140951 | 0.453130 | 0.475532 | 0.001180 | 0.001171 | 0.001318 |
| mp_reverse_fold.test | RUN | 0.308560 | 2.218465 | 0.893576 | 0.001361 | 0.001238 | 0.001120 |
| mp_reverse_fold_q.test | RUN | 0.161225 | 1.221992 | 0.652176 | 0.001168 | 0.001284 | 0.001274 |
| mp_unique.test | RUN | 0.161540 | 1.098054 | 0.632332 | 0.001193 | 0.001143 | 0.001054 |
| mp_unique_if.test | RUN | 0.311235 | 2.308526 | 1.024175 | 0.000872 | 0.001292 | 0.001193 |
| mp_unique_if_q.test | RUN | 0.279410 | 2.261545 | 0.806735 | 0.001333 | 0.001319 | 0.001144 |
| mp_all_of.test | RUN | 0.437083 | 1.212705 | 1.050915 | 0.001246 | 0.001362 | 0.001207 |
| mp_all_of_q.test | RUN | 0.141240 | 0.528955 | 0.477171 | 0.001129 | 0.001276 | 0.001249 |
| mp_any_of.test | RUN | 0.440956 | 1.265212 | 1.022967 | 0.001195 | 0.001210 | 0.001186 |
| mp_any_of_q.test | RUN | 0.146336 | 0.536844 | 0.484417 | 0.001233 | 0.001395 | 0.001219 |
| mp_none_of.test | RUN | 0.445025 | 1.256112 | 1.016082 | 0.001229 | 0.001370 | 0.001233 |
| mp_none_of_q.test | RUN | 0.147278 | 0.533437 | 0.484559 | 0.001245 | 0.001247 | 0.001126 |
| mp_replace_at.test | RUN | 0.175675 | 1.084140 | 0.733884 | 0.001208 | 0.001363 | 0.001269 |
| mp_replace_at_c.test | RUN | 0.179268 | 1.095059 | 0.717769 | 0.001378 | 0.001215 | 0.001109 |
| mp_for_each.test | RUN | 0.170772 | 0.715135 | 0.718705 | 0.001191 | 0.001260 | 0.001198 |
| mp_insert.test | RUN | 0.290059 | 2.263767 | 1.069659 | 0.001281 | 0.001232 | 0.001414 |
| mp_insert_2.test | RUN | 0.022541 | 0.044742 | 0.070482 | 0.000454 | 0.000459 | 0.001212 |
| mp_erase.test | RUN | 0.325607 | 2.389310 | 1.237091 | 0.001335 | 0.001403 | 0.001310 |
| mp_erase_2.test | RUN | 0.022590 | 0.046146 | 0.071557 | 0.000506 | 0.000494 | 0.001397 |
| mp_with_index.test | RUN | 0.414156 | 4.801013 | 2.664538 | 0.001857 | 0.001535 | 0.001559 |
| mp_with_index_cx.test | RUN | 0.002674 | 0.014433 | 0.022262 | 0.000539 | 0.000549 | 0.001312 |
| mp_from_sequence.test | RUN | 0.171706 | 1.267281 | 0.694687 | 0.001233 | 0.001380 | 0.001163 |
| mp_from_sequence_2.test | RUN | 0.185478 | 1.493444 | 0.756468 | 0.001141 | 0.001256 | 0.001242 |
| mp_from_sequence_3.test | RUN | 0.152659 | 0.648880 | 0.532486 | 0.001370 | 0.001204 | 0.001221 |
| mp_min_element.test | RUN | 0.154055 | 0.592322 | 0.476421 | 0.001261 | 0.001122 | 0.001292 |
| mp_min_element_2.test | RUN | 0.023020 | 0.046123 | 0.071945 | 0.000509 | 0.000500 | 0.001130 |
| mp_min_element_q.test | RUN | 0.164337 | 0.558148 | 0.480125 | 0.001395 | 0.001122 | 0.001073 |
| mp_min_element_q_2.test | RUN | 0.021829 | 0.043555 | 0.072133 | 0.000758 | 0.000410 | 0.001122 |
| mp_max_element.test | RUN | 0.146584 | 0.577011 | 0.484160 | 0.001438 | 0.001226 | 0.001194 |
| mp_max_element_2.test | RUN | 0.022261 | 0.046861 | 0.069140 | 0.000465 | 0.000507 | 0.001170 |
| mp_max_element_q.test | RUN | 0.148387 | 0.584888 | 0.485882 | 0.001250 | 0.001262 | 0.001431 |
| mp_max_element_q_2.test | RUN | 0.022865 | 0.046819 | 0.072581 | 0.000503 | 0.000503 | 0.001075 |
| mp_nth_element.test | RUN | 0.163783 | 0.831689 | 0.616252 | 0.001237 | 0.001305 | 0.001132 |
| mp_nth_element_q.test | RUN | 0.165531 | 0.823177 | 0.611778 | 0.001226 | 0.001308 | 0.001227 |
| mp_back.test | RUN | 0.159486 | 0.675407 | 0.554766 | 0.001233 | 0.001304 | 0.001108 |
| mp_back_2.test | RUN | 0.022004 | 0.046453 | 0.071644 | 0.000468 | 0.000490 | 0.001135 |
| mp_pop_back.test | RUN | 0.490198 | 4.619585 | 1.224768 | 0.001127 | 0.001393 | 0.001083 |
| mp_pop_back_2.test | RUN | 0.022152 | 0.044847 | 0.070292 | 0.000578 | 0.000494 | 0.001290 |
| mp_flatten.test | RUN | 0.186781 | 1.627221 | 0.820326 | 0.001248 | 0.001284 | 0.001166 |
| mp_rotate_left.test | RUN | 0.186307 | 1.738754 | 0.807248 | 0.001312 | 0.001290 | 0.001182 |
| mp_rotate_right.test | RUN | 0.188467 | 1.752143 | 0.815551 | 0.001302 | 0.001408 | 0.001436 |
| mp_power_set.test | RUN | 0.184508 | 1.674035 | 0.813392 | 0.001348 | 0.001218 | 0.001334 |
| mp_partial_sum.test | RUN | 0.268524 | 2.230501 | 0.917863 | 0.001210 | 0.001238 | 0.001301 |
| mp_iterate.test | RUN | 0.166081 | 0.665921 | 0.639694 | 0.001169 | 0.001289 | 0.001117 |
| mp_pairwise_fold.test | RUN | 0.183808 | 1.538672 | 0.823392 | 0.001130 | 0.001239 | 0.001194 |
| mp_pairwise_fold_q.test | RUN | 0.145599 | 0.441257 | 0.465075 | 0.001396 | 0.001292 | 0.001165 |
| mp_sliding_fold.test | RUN | 0.409609 | 2.984580 | 1.528742 | 0.001354 | 0.001206 | 0.001144 |
| mp_sliding_fold_q.test | RUN | 0.398320 | 2.980279 | 1.525687 | 0.001455 | 0.001235 | 0.001195 |
| mp_intersperse.test | RUN | 0.174016 | 1.099193 | 0.715733 | 0.001264 | 0.001241 | 0.001218 |
| mp_split.test | RUN | 0.279026 | 2.125597 | 1.005957 | 0.001252 | 0.001402 | 0.001079 |
| mp_join.test | RUN | 0.197258 | 1.767925 | 0.896982 | 0.001264 | 0.001331 | 0.001333 |
| integral.test | RUN | 0.155021 | 0.790893 | 0.537948 | 0.001329 | 0.001260 | 0.001270 |
| mp_value.test | RUN | 0.010257 | 0.025150 | 0.036596 | 0.000555 | 0.000453 | 0.001142 |
| mp_identity.test | RUN | 0.144938 | 0.720098 | 0.508196 | 0.001179 | 0.001161 | 0.001143 |
| mp_inherit.test | RUN | 0.139114 | 0.511923 | 0.465796 | 0.001432 | 0.001276 | 0.001240 |
| mp_if.test | RUN | 0.141972 | 0.576279 | 0.473846 | 0.001234 | 0.001144 | 0.001356 |
| mp_if_sf.test | RUN | 0.134831 | 0.428073 | 0.430837 | 0.001204 | 0.001188 | 0.001233 |
| mp_eval_if.test | RUN | 0.145122 | 0.622223 | 0.490360 | 0.001147 | 0.001136 | 0.001226 |
| mp_eval_if_sf.test | RUN | 0.134279 | 0.438961 | 0.429221 | 0.001317 | 0.001259 | 0.001236 |
| mp_valid.test | RUN | 0.138082 | 0.438333 | 0.439702 | 0.001211 | 0.001258 | 0.001245 |
| mp_defer.test | RUN | 0.149684 | 0.744512 | 0.539433 | 0.001391 | 0.001183 | 0.001186 |
| mp_quote.test | RUN | 0.151527 | 0.762439 | 0.553815 | 0.001307 | 0.001306 | 0.001158 |
| mp_invoke_q.test | RUN | 0.162954 | 1.005683 | 0.607528 | 0.001213 | 0.001241 | 0.001472 |
| mp_invoke_q_sf.test | RUN | 0.134205 | 0.437530 | 0.435662 | 0.001297 | 0.001238 | 0.001092 |
| mp_quote_trait.test | RUN | 0.147867 | 0.839019 | 0.534975 | 0.001392 | 0.001344 | 0.001302 |
| mp_cond.test | RUN | 0.140052 | 0.501049 | 0.463562 | 0.001201 | 0.001267 | 0.001103 |
| mp_cond_sf.test | RUN | 0.139059 | 0.439878 | 0.437754 | 0.001348 | 0.001227 | 0.001334 |
| mp_not_fn.test | RUN | 0.135584 | 0.440695 | 0.428036 | 0.001301 | 0.001282 | 0.001070 |
| mp_eval_if_not.test | RUN | 0.141930 | 0.621016 | 0.486873 | 0.001216 | 0.001280 | 0.001198 |
| mp_eval_or.test | RUN | 0.136214 | 0.328700 | 0.449033 | 0.001173 | 0.001239 | 0.001119 |
| mp_compose.test | RUN | 0.151995 | 1.032059 | 0.580244 | 0.001252 | 0.001146 | 0.001108 |
| mp_valid_and_true.test | RUN | 0.135583 | 0.524941 | 0.448196 | 0.001103 | 0.001262 | 0.001294 |
| mp_compose_sf.test | COMPILE | 0.031431 | 0.059584 | 0.104713 | — | — | — |
| integer_sequence.test | RUN | 0.162954 | 1.020197 | 0.656956 | 0.001101 | 0.001190 | 0.001146 |
| tuple_for_each.test | RUN | 0.140285 | 0.366096 | 0.472177 | 0.001311 | 0.001234 | 0.001202 |
| tuple_for_each_cx.test | COMPILE | 0.025316 | 0.051761 | 0.079097 | — | — | — |
| tuple_apply.test | RUN | 0.142791 | 0.366904 | 0.476278 | 0.001358 | 0.001190 | 0.001259 |
| tuple_apply_cx.test | COMPILE | 0.037515 | 0.071631 | 0.112704 | — | — | — |
| construct_from_tuple.test | RUN | 0.145488 | 0.390279 | 0.468255 | 0.001304 | 0.001172 | 0.001379 |
| construct_from_tuple_cx.test | COMPILE | 0.038166 | 0.074646 | 0.108868 | — | — | — |
| tuple_transform.test | RUN | 0.225278 | 0.808764 | 0.906929 | 0.001460 | 0.001294 | 0.001075 |
| tuple_transform_2.test | RUN | 0.196414 | 0.576053 | 0.832156 | 0.001361 | 0.001246 | 0.001237 |
| tuple_transform_cx.test | COMPILE | 0.033609 | 0.072708 | 0.109260 | — | — | — |
| mp_set_contains.test | RUN | 0.141575 | 0.534068 | 0.466865 | 0.001185 | 0.001017 | 0.001143 |
| mp_set_push_back.test | RUN | 0.187505 | 1.659865 | 0.809026 | 0.001330 | 0.001191 | 0.001302 |
| mp_set_push_front.test | RUN | 0.262218 | 2.002644 | 0.945896 | 0.001244 | 0.001222 | 0.001188 |
| mp_is_set.test | RUN | 0.142059 | 0.533715 | 0.477454 | 0.001481 | 0.001220 | 0.001410 |
| mp_set_union.test | RUN | 0.179372 | 1.405078 | 0.782765 | 0.001184 | 0.001303 | 0.001327 |
| mp_set_union_sf.test | RUN | 0.139495 | 0.420673 | 0.437252 | 0.001255 | 0.001263 | 0.001176 |
| mp_set_difference.test | RUN | 0.161769 | 1.100878 | 0.659684 | 0.001220 | 0.001224 | 0.001260 |
| mp_set_difference_sf.test | RUN | 0.139464 | 0.420097 | 0.444064 | 0.001241 | 0.001314 | 0.001254 |
| mp_set_intersection.test | RUN | 0.161975 | 1.089062 | 0.638866 | 0.001227 | 0.001303 | 0.001382 |
| mp_set_intersection_sf.test | RUN | 0.137705 | 0.424880 | 0.438496 | 0.001275 | 0.001197 | 0.001128 |
| mp_all.test | RUN | 0.140594 | 0.527908 | 0.466475 | 0.001374 | 0.001218 | 0.001167 |
| mp_all_2.test | RUN | 0.454165 | 1.127447 | 1.066805 | 0.001528 | 0.001179 | 0.001306 |
| mp_and.test | RUN | 0.141947 | 0.521332 | 0.465909 | 0.001258 | 0.001307 | 0.001268 |
| mp_any.test | RUN | 0.136893 | 0.527294 | 0.482185 | 0.001367 | 0.001440 | 0.001401 |
| mp_any_2.test | RUN | 0.451224 | 1.135652 | 1.041987 | 0.001029 | 0.001330 | 0.001385 |
| mp_or.test | RUN | 0.138658 | 0.532199 | 0.479226 | 0.001150 | 0.001231 | 0.001309 |
| mp_same.test | RUN | 0.295171 | 0.876887 | 0.747145 | 0.001096 | 0.000980 | 0.001225 |
| mp_plus.test | RUN | 0.148358 | 0.628143 | 0.502698 | 0.001270 | 0.001325 | 0.001278 |
| mp_less.test | RUN | 0.141009 | 0.508917 | 0.454568 | 0.001160 | 0.001076 | 0.001287 |
| mp_min.test | RUN | 0.137635 | 0.479643 | 0.454066 | 0.001352 | 0.001214 | 0.001207 |
| mp_max.test | RUN | 0.141594 | 0.530633 | 0.473426 | 0.000922 | 0.001076 | 0.001154 |
| mp_similar.test | RUN | 0.138192 | 0.516189 | 0.468214 | 0.001155 | 0.001264 | 0.001253 |
| mp_map_find.test | RUN | 0.164217 | 0.968272 | 0.617332 | 0.001330 | 0.001300 | 0.001246 |
| mp_map_find_2.test | RUN | 0.154229 | 0.373365 | 0.526321 | 0.001245 | 0.001120 | 0.001322 |
| mp_map_find_3.test | RUN | 0.149957 | 0.369249 | 0.518826 | 0.001235 | 0.001128 | 0.001099 |
| mp_map_find_4.test | RUN | 0.142582 | 0.343155 | 0.482159 | 0.001211 | 0.001149 | 0.001062 |
| mp_map_contains.test | RUN | 0.149707 | 0.538257 | 0.479816 | 0.001340 | 0.001239 | 0.001297 |
| mp_map_insert.test | RUN | 0.191726 | 1.884120 | 0.881193 | 0.001100 | 0.001260 | 0.000986 |
| mp_map_replace.test | RUN | 0.280399 | 2.116379 | 1.022689 | 0.001151 | 0.001304 | 0.001209 |
| mp_map_erase.test | RUN | 0.188844 | 1.553769 | 0.844013 | 0.001358 | 0.001233 | 0.001070 |
| mp_map_update.test | RUN | 0.162396 | 1.014176 | 0.654115 | 0.001245 | 0.001338 | 0.001256 |
| mp_map_update_q.test | RUN | 0.163791 | 1.006410 | 0.641612 | 0.001286 | 0.001367 | 0.001182 |
| mp_map_keys.test | RUN | 0.159967 | 0.902691 | 0.627768 | 0.001274 | 0.001143 | 0.001026 |
| mp_is_map.test | RUN | 0.146326 | 0.542195 | 0.507851 | 0.001216 | 0.001140 | 0.001022 |
| mp_bind.test | RUN | 0.178855 | 1.657534 | 0.774705 | 0.001247 | 0.001246 | 0.001400 |
| mp_bind_q.test | RUN | 0.162864 | 1.013139 | 0.607922 | 0.001211 | 0.001084 | 0.001134 |
| mp_bind_front.test | RUN | 0.158311 | 1.108266 | 0.594401 | 0.001343 | 0.001226 | 0.001304 |
| mp_bind_back.test | RUN | 0.157169 | 1.105375 | 0.590692 | 0.001185 | 0.001236 | 0.001072 |
| mp_lambda.test | RUN | 0.406503 | 3.334862 | 1.615078 | 0.001264 | 0.000906 | 0.000957 |
| mpl.test | RUN | 0.330445 | 0.851401 | 1.285962 | 0.001205 | 0.001104 | 0.001206 |
| mpl_list.test | RUN | 0.177283 | 0.647082 | 0.575615 | 0.001319 | 0.001130 | 0.001246 |
| mpl_tuple.test | RUN | 0.179022 | 0.642904 | 0.570565 | 0.001188 | 0.001201 | 0.001226 |
| version.test | RUN | 0.090493 | 0.232150 | 0.297962 | 0.001182 | 0.001204 | 0.001375 |
| mp11_version.test | RUN | 0.110233 | 0.259406 | 0.356310 | 0.001238 | 0.001242 | 0.001218 |
| list_version.test | RUN | 0.091921 | 0.236171 | 0.301836 | 0.001105 | 0.000917 | 0.001254 |
| algorithm_version.test | RUN | 0.102511 | 0.250803 | 0.321248 | 0.001197 | 0.001369 | 0.001035 |
| integral_version.test | RUN | 0.093371 | 0.230053 | 0.289762 | 0.001261 | 0.001171 | 0.001138 |
| utility_version.test | RUN | 0.091416 | 0.232045 | 0.296719 | 0.001182 | 0.001059 | 0.001207 |
| function_version.test | RUN | 0.093606 | 0.237372 | 0.303421 | 0.001151 | 0.001326 | 0.001431 |
| map_version.test | RUN | 0.102762 | 0.246436 | 0.320371 | 0.001282 | 0.001090 | 0.001078 |
| set_version.test | RUN | 0.094214 | 0.235159 | 0.296600 | 0.001456 | 0.001225 | 0.001218 |
| bind_version.test | RUN | 0.103997 | 0.249996 | 0.318166 | 0.001317 | 0.001267 | 0.001321 |
| integer_sequence_version.test | RUN | 0.090895 | 0.229668 | 0.291037 | 0.001122 | 0.001166 | 0.001162 |
| tuple_version.test | RUN | 0.102112 | 0.248223 | 0.306413 | 0.000930 | 0.001093 | 0.000807 |
| mpl_version.test | RUN | 0.075162 | 0.171266 | 0.241809 | 0.000918 | 0.000946 | 0.001371 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.001× | 0.998×, 1.004× | 0.998× |
| clang | 1.088× | 1.087×, 1.089× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52910826791).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.000731s | 0.000699s | 0.000722s | byte equality observed |
| bind_version.test | 10 | 0.000731s | 0.000700s | 0.000727s | byte equality observed |
| construct_from_tuple.test | 10 | 0.000735s | 0.000704s | 0.000721s | byte equality observed |
| function_version.test | 10 | 0.000726s | 0.000708s | 0.000717s | byte equality observed |
| integer_sequence.test | 10 | 0.000726s | 0.000708s | 0.000715s | byte equality observed |
| integer_sequence_version.test | 10 | 0.000724s | 0.000694s | 0.000720s | byte equality observed |
| integral.test | 10 | 0.000723s | 0.000704s | 0.000721s | byte equality observed |
| integral_version.test | 10 | 0.000727s | 0.000714s | 0.000728s | byte equality observed |
| list_version.test | 10 | 0.000737s | 0.000709s | 0.000722s | byte equality observed |
| map_version.test | 10 | 0.000730s | 0.000713s | 0.000726s | byte equality observed |
| mp11_version.test | 10 | 0.000732s | 0.000732s | 0.000725s | byte equality observed |
| mp_all.test | 10 | 0.000729s | 0.000734s | 0.000768s | byte equality observed |
| mp_all_2.test | 10 | 0.000727s | 0.000721s | 0.000808s | byte equality observed |
| mp_all_of.test | 10 | 0.000727s | 0.000713s | 0.000793s | byte equality observed |
| mp_all_of_q.test | 10 | 0.000730s | 0.000717s | 0.000764s | byte equality observed |
| mp_and.test | 10 | 0.000730s | 0.000722s | 0.000775s | byte equality observed |
| mp_any.test | 10 | 0.000737s | 0.000714s | 0.000806s | byte equality observed |
| mp_any_2.test | 10 | 0.000722s | 0.000718s | 0.000811s | byte equality observed |
| mp_any_of.test | 10 | 0.000726s | 0.000732s | 0.000785s | byte equality observed |
| mp_any_of_q.test | 10 | 0.000735s | 0.000728s | 0.000798s | byte equality observed |
| mp_append.test | 10 | 0.000724s | 0.000729s | 0.000782s | byte equality observed |
| mp_append_2.test | 10 | 0.000743s | 0.000721s | 0.000794s | byte equality observed |
| mp_append_3.test | 10 | 0.000344s | 0.000339s | 0.000751s | byte equality observed |
| mp_append_sf.test | 10 | 0.000736s | 0.000718s | 0.000776s | byte equality observed |
| mp_apply_q.test | 10 | 0.000728s | 0.000709s | 0.000752s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.000718s | 0.000708s | 0.000790s | byte equality observed |
| mp_assign.test | 10 | 0.000722s | 0.000712s | 0.000783s | byte equality observed |
| mp_assign_2.test | 10 | 0.000354s | 0.000336s | 0.000752s | byte equality observed |
| mp_at.test | 10 | 0.000791s | 0.000729s | 0.000767s | byte equality observed |
| mp_at_2.test | 10 | 0.000363s | 0.000337s | 0.000798s | byte equality observed |
| mp_at_sf.test | 10 | 0.000780s | 0.000739s | 0.000785s | byte equality observed |
| mp_back.test | 10 | 0.000792s | 0.000759s | 0.000785s | byte equality observed |
| mp_back_2.test | 10 | 0.000363s | 0.000360s | 0.000792s | byte equality observed |
| mp_bind.test | 10 | 0.000792s | 0.000772s | 0.000801s | byte equality observed |
| mp_bind_back.test | 10 | 0.000814s | 0.000785s | 0.000830s | byte equality observed |
| mp_bind_front.test | 10 | 0.000801s | 0.000776s | 0.000789s | byte equality observed |
| mp_bind_q.test | 10 | 0.000788s | 0.000769s | 0.000766s | byte equality observed |
| mp_clear.test | 10 | 0.000785s | 0.000796s | 0.000772s | byte equality observed |
| mp_clear_2.test | 10 | 0.000364s | 0.000363s | 0.000778s | byte equality observed |
| mp_compose.test | 10 | 0.000782s | 0.000801s | 0.000776s | byte equality observed |
| mp_cond.test | 10 | 0.000772s | 0.000793s | 0.000770s | byte equality observed |
| mp_cond_sf.test | 10 | 0.000795s | 0.000800s | 0.000790s | byte equality observed |
| mp_contains.test | 10 | 0.000795s | 0.000787s | 0.000790s | byte equality observed |
| mp_copy_if.test | 10 | 0.000803s | 0.000791s | 0.000808s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.000807s | 0.000806s | 0.000789s | byte equality observed |
| mp_count.test | 10 | 0.000794s | 0.000784s | 0.000790s | byte equality observed |
| mp_count_if.test | 10 | 0.000776s | 0.000785s | 0.000804s | byte equality observed |
| mp_count_if_q.test | 7 | 0.000811s | 0.000824s | 0.000765s | byte equality observed |
| mp_defer.test | 10 | 0.000798s | 0.000811s | 0.000824s | byte equality observed |
| mp_drop.test | 10 | 0.000789s | 0.000823s | 0.000800s | byte equality observed |
| mp_drop_2.test | 10 | 0.000362s | 0.000360s | 0.000767s | byte equality observed |
| mp_empty.test | 10 | 0.000773s | 0.000791s | 0.000790s | byte equality observed |
| mp_empty_2.test | 10 | 0.000360s | 0.000369s | 0.000776s | byte equality observed |
| mp_erase.test | 10 | 0.000810s | 0.000792s | 0.000753s | byte equality observed |
| mp_erase_2.test | 10 | 0.000362s | 0.000357s | 0.000805s | byte equality observed |
| mp_eval_if.test | 10 | 0.000801s | 0.000819s | 0.000767s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.000791s | 0.000825s | 0.000772s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.000797s | 0.000810s | 0.000798s | byte equality observed |
| mp_eval_or.test | 10 | 0.000788s | 0.000778s | 0.000778s | byte equality observed |
| mp_fill.test | 10 | 0.000784s | 0.000795s | 0.000786s | byte equality observed |
| mp_fill_2.test | 10 | 0.000360s | 0.000358s | 0.000777s | byte equality observed |
| mp_filter.test | 10 | 0.000778s | 0.000821s | 0.000767s | byte equality observed |
| mp_find.test | 10 | 0.000808s | 0.000757s | 0.000796s | byte equality observed |
| mp_find_if.test | 10 | 0.000822s | 0.000808s | 0.000789s | byte equality observed |
| mp_find_if_q.test | 10 | 0.000780s | 0.000837s | 0.000776s | byte equality observed |
| mp_flatten.test | 10 | 0.000778s | 0.000807s | 0.000773s | byte equality observed |
| mp_fold.test | 10 | 0.000808s | 0.000802s | 0.000779s | byte equality observed |
| mp_fold_q.test | 10 | 0.000821s | 0.000804s | 0.000790s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.000779s | 0.000804s | 0.000791s | byte equality observed |
| mp_for_each.test | 10 | 0.000784s | 0.000780s | 0.000771s | byte equality observed |
| mp_from_sequence.test | 10 | 0.000791s | 0.000794s | 0.000820s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.000791s | 0.000778s | 0.000794s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.000800s | 0.000777s | 0.000772s | byte equality observed |
| mp_front.test | 10 | 0.000778s | 0.000797s | 0.000812s | byte equality observed |
| mp_front_2.test | 10 | 0.000371s | 0.000368s | 0.000756s | byte equality observed |
| mp_identity.test | 10 | 0.000780s | 0.000785s | 0.000768s | byte equality observed |
| mp_if.test | 10 | 0.000786s | 0.000782s | 0.000791s | byte equality observed |
| mp_if_sf.test | 10 | 0.000778s | 0.000766s | 0.000782s | byte equality observed |
| mp_inherit.test | 10 | 0.000784s | 0.000794s | 0.000777s | byte equality observed |
| mp_insert.test | 10 | 0.000786s | 0.000783s | 0.000781s | byte equality observed |
| mp_insert_2.test | 10 | 0.000363s | 0.000361s | 0.000778s | byte equality observed |
| mp_intersperse.test | 10 | 0.000773s | 0.000776s | 0.000814s | byte equality observed |
| mp_invoke_q.test | 10 | 0.000780s | 0.000799s | 0.000784s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.000789s | 0.000785s | 0.000779s | byte equality observed |
| mp_iota.test | 10 | 0.000801s | 0.000786s | 0.000781s | byte equality observed |
| mp_iota_2.test | 10 | 0.000766s | 0.000780s | 0.000782s | byte equality observed |
| mp_is_list.test | 10 | 0.000790s | 0.000809s | 0.000762s | byte equality observed |
| mp_is_map.test | 10 | 0.000776s | 0.000815s | 0.000777s | byte equality observed |
| mp_is_set.test | 10 | 0.000778s | 0.000802s | 0.000773s | byte equality observed |
| mp_is_value_list.test | 10 | 0.000778s | 0.000776s | 0.000809s | byte equality observed |
| mp_iterate.test | 10 | 0.000792s | 0.000802s | 0.000791s | byte equality observed |
| mp_join.test | 10 | 0.000787s | 0.000814s | 0.000804s | byte equality observed |
| mp_lambda.test | 10 | 0.000803s | 0.000787s | 0.000800s | byte equality observed |
| mp_less.test | 10 | 0.000804s | 0.000760s | 0.000799s | byte equality observed |
| mp_list_c.test | 10 | 0.000782s | 0.000805s | 0.000787s | byte equality observed |
| mp_list_v.test | 10 | 0.000362s | 0.000358s | 0.000769s | byte equality observed |
| mp_map_contains.test | 10 | 0.000780s | 0.000780s | 0.000792s | byte equality observed |
| mp_map_erase.test | 10 | 0.000779s | 0.000807s | 0.000780s | byte equality observed |
| mp_map_find.test | 10 | 0.000797s | 0.000798s | 0.000803s | byte equality observed |
| mp_map_find_2.test | 10 | 0.000818s | 0.000779s | 0.000770s | byte equality observed |
| mp_map_find_3.test | 10 | 0.000799s | 0.000827s | 0.000799s | byte equality observed |
| mp_map_find_4.test | 10 | 0.000806s | 0.000787s | 0.000781s | byte equality observed |
| mp_map_insert.test | 10 | 0.000788s | 0.000825s | 0.000774s | byte equality observed |
| mp_map_keys.test | 10 | 0.000771s | 0.000833s | 0.000788s | byte equality observed |
| mp_map_replace.test | 10 | 0.000794s | 0.000823s | 0.000787s | byte equality observed |
| mp_map_update.test | 10 | 0.000765s | 0.000795s | 0.000763s | byte equality observed |
| mp_map_update_q.test | 10 | 0.000796s | 0.000780s | 0.000786s | byte equality observed |
| mp_max.test | 10 | 0.000798s | 0.000787s | 0.000777s | byte equality observed |
| mp_max_element.test | 10 | 0.000771s | 0.000791s | 0.000780s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000364s | 0.000364s | 0.000750s | byte equality observed |
| mp_max_element_q.test | 10 | 0.000779s | 0.000785s | 0.000751s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000365s | 0.000362s | 0.000734s | byte equality observed |
| mp_min.test | 10 | 0.000775s | 0.000817s | 0.000763s | byte equality observed |
| mp_min_element.test | 10 | 0.000772s | 0.000812s | 0.000785s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000365s | 0.000366s | 0.000729s | byte equality observed |
| mp_min_element_q.test | 10 | 0.000780s | 0.000800s | 0.000777s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000361s | 0.000362s | 0.000736s | byte equality observed |
| mp_none_of.test | 10 | 0.000798s | 0.000796s | 0.000773s | byte equality observed |
| mp_none_of_q.test | 10 | 0.000774s | 0.000810s | 0.000783s | byte equality observed |
| mp_not_fn.test | 10 | 0.000790s | 0.000765s | 0.000794s | byte equality observed |
| mp_nth_element.test | 10 | 0.000804s | 0.000813s | 0.000787s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.000803s | 0.000799s | 0.000775s | byte equality observed |
| mp_or.test | 10 | 0.000791s | 0.000797s | 0.000765s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.000799s | 0.000793s | 0.000808s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.000787s | 0.000797s | 0.000774s | byte equality observed |
| mp_partial_sum.test | 10 | 0.000808s | 0.000830s | 0.000766s | byte equality observed |
| mp_partition.test | 10 | 0.000826s | 0.000818s | 0.000781s | byte equality observed |
| mp_partition_q.test | 10 | 0.000810s | 0.000796s | 0.000788s | byte equality observed |
| mp_plus.test | 10 | 0.000800s | 0.000807s | 0.000794s | byte equality observed |
| mp_pop_back.test | 10 | 0.000807s | 0.000795s | 0.000801s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000361s | 0.000363s | 0.000774s | byte equality observed |
| mp_pop_front.test | 10 | 0.000772s | 0.000781s | 0.000781s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000365s | 0.000360s | 0.000758s | byte equality observed |
| mp_power_set.test | 10 | 0.000777s | 0.000812s | 0.000751s | byte equality observed |
| mp_product.test | 10 | 0.000779s | 0.000808s | 0.000787s | byte equality observed |
| mp_push_back.test | 10 | 0.000779s | 0.000798s | 0.000772s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000364s | 0.000365s | 0.000756s | byte equality observed |
| mp_push_front.test | 10 | 0.000795s | 0.000777s | 0.000755s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000362s | 0.000358s | 0.000759s | byte equality observed |
| mp_quote.test | 10 | 0.000773s | 0.000802s | 0.000785s | byte equality observed |
| mp_quote_trait.test | 10 | 0.000787s | 0.000806s | 0.000760s | byte equality observed |
| mp_remove.test | 10 | 0.000800s | 0.000778s | 0.000791s | byte equality observed |
| mp_remove_if.test | 10 | 0.000797s | 0.000784s | 0.000800s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.000793s | 0.000815s | 0.000767s | byte equality observed |
| mp_rename.test | 10 | 0.000794s | 0.000812s | 0.000785s | byte equality observed |
| mp_rename_2.test | 10 | 0.000365s | 0.000364s | 0.000740s | byte equality observed |
| mp_rename_v.test | 10 | 0.000360s | 0.000353s | 0.000742s | byte equality observed |
| mp_repeat.test | 10 | 0.000774s | 0.000779s | 0.000782s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000364s | 0.000363s | 0.000782s | byte equality observed |
| mp_repeat_3.test | 10 | 0.000785s | 0.000769s | 0.000771s | byte equality observed |
| mp_replace.test | 10 | 0.000792s | 0.000793s | 0.000768s | byte equality observed |
| mp_replace_at.test | 10 | 0.000786s | 0.000803s | 0.000788s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.000777s | 0.000792s | 0.000785s | byte equality observed |
| mp_replace_front.test | 10 | 0.000775s | 0.000790s | 0.000785s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000368s | 0.000363s | 0.000786s | byte equality observed |
| mp_replace_if.test | 10 | 0.000782s | 0.000798s | 0.000762s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.000803s | 0.000772s | 0.000779s | byte equality observed |
| mp_replace_second.test | 10 | 0.000780s | 0.000789s | 0.000760s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000363s | 0.000361s | 0.000767s | byte equality observed |
| mp_replace_third.test | 10 | 0.000778s | 0.000783s | 0.000768s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000359s | 0.000358s | 0.000750s | byte equality observed |
| mp_reverse.test | 10 | 0.000811s | 0.000786s | 0.000788s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.000802s | 0.000817s | 0.000781s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.000762s | 0.000796s | 0.000798s | byte equality observed |
| mp_rotate_left.test | 10 | 0.000783s | 0.000812s | 0.000788s | byte equality observed |
| mp_rotate_right.test | 10 | 0.000776s | 0.000822s | 0.000770s | byte equality observed |
| mp_same.test | 10 | 0.000798s | 0.000814s | 0.000810s | byte equality observed |
| mp_second.test | 10 | 0.000786s | 0.000802s | 0.000781s | byte equality observed |
| mp_second_2.test | 10 | 0.000363s | 0.000360s | 0.000754s | byte equality observed |
| mp_set_contains.test | 10 | 0.000806s | 0.000787s | 0.000785s | byte equality observed |
| mp_set_difference.test | 10 | 0.000807s | 0.000777s | 0.000797s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.000780s | 0.000779s | 0.000779s | byte equality observed |
| mp_set_intersection.test | 10 | 0.000777s | 0.000822s | 0.000753s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.000805s | 0.000770s | 0.000802s | byte equality observed |
| mp_set_push_back.test | 10 | 0.000802s | 0.000791s | 0.000752s | byte equality observed |
| mp_set_push_front.test | 10 | 0.000814s | 0.000810s | 0.000790s | byte equality observed |
| mp_set_union.test | 10 | 0.000788s | 0.000818s | 0.000782s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.000773s | 0.000796s | 0.000800s | byte equality observed |
| mp_similar.test | 10 | 0.000784s | 0.000805s | 0.000810s | byte equality observed |
| mp_size.test | 10 | 0.000775s | 0.000789s | 0.000795s | byte equality observed |
| mp_size_2.test | 10 | 0.000364s | 0.000363s | 0.000805s | byte equality observed |
| mp_slice.test | 10 | 0.000808s | 0.000808s | 0.000770s | byte equality observed |
| mp_slice_2.test | 10 | 0.000357s | 0.000364s | 0.000743s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.000798s | 0.000816s | 0.000774s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.000803s | 0.000787s | 0.000763s | byte equality observed |
| mp_sort.test | 10 | 0.000789s | 0.000784s | 0.000768s | byte equality observed |
| mp_sort_q.test | 10 | 0.000798s | 0.000793s | 0.000772s | byte equality observed |
| mp_split.test | 10 | 0.000807s | 0.000782s | 0.000811s | byte equality observed |
| mp_starts_with.test | 10 | 0.000796s | 0.000797s | 0.000796s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.000813s | 0.000793s | 0.000773s | byte equality observed |
| mp_take.test | 10 | 0.000811s | 0.000796s | 0.000785s | byte equality observed |
| mp_take_2.test | 10 | 0.000362s | 0.000366s | 0.000785s | byte equality observed |
| mp_third.test | 10 | 0.000786s | 0.000789s | 0.000777s | byte equality observed |
| mp_third_2.test | 10 | 0.000357s | 0.000360s | 0.000805s | byte equality observed |
| mp_transform.test | 10 | 0.000792s | 0.000801s | 0.000753s | byte equality observed |
| mp_transform_2.test | 10 | 0.000751s | 0.000765s | 0.000763s | byte equality observed |
| mp_transform_front.test | 10 | 0.000778s | 0.000781s | 0.000767s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000361s | 0.000364s | 0.000760s | byte equality observed |
| mp_transform_if.test | 10 | 0.000787s | 0.000797s | 0.000775s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.000792s | 0.000796s | 0.000760s | byte equality observed |
| mp_transform_q.test | 10 | 0.000810s | 0.000803s | 0.000771s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.000806s | 0.000794s | 0.000786s | byte equality observed |
| mp_transform_second.test | 10 | 0.000784s | 0.000794s | 0.000783s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000364s | 0.000365s | 0.000741s | byte equality observed |
| mp_transform_sf.test | 10 | 0.000779s | 0.000798s | 0.000780s | byte equality observed |
| mp_transform_third.test | 10 | 0.000790s | 0.000782s | 0.000774s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000360s | 0.000354s | 0.000768s | byte equality observed |
| mp_unique.test | 10 | 0.000782s | 0.000799s | 0.000784s | byte equality observed |
| mp_unique_if.test | 10 | 0.000784s | 0.000819s | 0.000804s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.000801s | 0.000800s | 0.000788s | byte equality observed |
| mp_valid.test | 10 | 0.000802s | 0.000789s | 0.000777s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.000775s | 0.000765s | 0.000788s | byte equality observed |
| mp_value.test | 10 | 0.000363s | 0.000371s | 0.000777s | byte equality observed |
| mp_with_index.test | 10 | 0.001106s | 0.001046s | 0.000987s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000367s | 0.000360s | 0.000776s | byte equality observed |
| mpl.test | 10 | 0.000813s | 0.000797s | 0.000794s | byte equality observed |
| mpl_list.test | 10 | 0.000796s | 0.000810s | 0.000808s | byte equality observed |
| mpl_tuple.test | 10 | 0.000779s | 0.000809s | 0.000806s | byte equality observed |
| mpl_version.test | 10 | 0.000792s | 0.000821s | 0.000788s | byte equality observed |
| set_version.test | 10 | 0.000818s | 0.000796s | 0.000797s | byte equality observed |
| tuple_apply.test | 10 | 0.000784s | 0.000790s | 0.000778s | byte equality observed |
| tuple_for_each.test | 10 | 0.000793s | 0.000815s | 0.000796s | byte equality observed |
| tuple_transform.test | 10 | 0.000797s | 0.000801s | 0.000794s | byte equality observed |
| tuple_transform_2.test | 10 | 0.000772s | 0.000789s | 0.000756s | byte equality observed |
| tuple_version.test | 10 | 0.000780s | 0.000823s | 0.000763s | byte equality observed |
| utility_version.test | 10 | 0.000792s | 0.000818s | 0.000779s | byte equality observed |
| version.test | 10 | 0.000790s | 0.000788s | 0.000784s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52910826791).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
