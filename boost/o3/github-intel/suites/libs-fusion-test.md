# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.283285 | 0.641029 | 0.806805 | 0.001093 | 0.001186 | 0.001226 |
| any.test | RUN | 0.273877 | 0.605525 | 0.768485 | 0.001249 | 0.001316 | 0.001286 |
| clear.test | RUN | 0.200976 | 0.567873 | 0.641910 | 0.001134 | 0.001304 | 0.001179 |
| copy.test | RUN | 0.171373 | 0.416001 | 0.515517 | 0.001224 | 0.001442 | 0.001221 |
| count.test | RUN | 0.192578 | 0.471159 | 0.581220 | 0.001211 | 0.001045 | 0.001172 |
| count_if.test | RUN | 0.180173 | 0.429288 | 0.527034 | 0.001099 | 0.001169 | 0.001238 |
| erase.test | RUN | 0.257329 | 0.770430 | 0.877481 | 0.001114 | 0.001286 | 0.001223 |
| erase_key.test | RUN | 0.248720 | 0.765190 | 0.823001 | 0.001250 | 0.001245 | 0.001171 |
| filter.test | RUN | 0.223643 | 0.651719 | 0.750159 | 0.001382 | 0.001261 | 0.001296 |
| filter_if.test | RUN | 0.248357 | 0.764512 | 0.883489 | 0.001192 | 0.001390 | 0.001262 |
| find.test | RUN | 0.216993 | 0.514580 | 0.666789 | 0.001182 | 0.001172 | 0.001297 |
| find_if.test | RUN | 0.202304 | 0.476537 | 0.607225 | 0.001259 | 0.001370 | 0.001302 |
| fold.test | RUN | 0.226902 | 0.598881 | 0.745026 | 0.001379 | 0.001249 | 0.001183 |
| for_each.test | RUN | 0.199501 | 0.542722 | 0.643105 | 0.001309 | 0.001306 | 0.001284 |
| insert.test | RUN | 0.305601 | 0.944743 | 1.044543 | 0.001292 | 0.001415 | 0.001151 |
| insert_range.test | RUN | 0.299875 | 0.945433 | 1.066620 | 0.001468 | 0.001336 | 0.001077 |
| iter_fold.test | RUN | 0.347606 | 0.896833 | 1.264496 | 0.001344 | 0.001411 | 0.001257 |
| move.test | RUN | 0.175870 | 0.431469 | 0.544429 | 0.001314 | 0.001231 | 0.001293 |
| none.test | RUN | 0.279292 | 0.608381 | 0.806367 | 0.001272 | 0.001428 | 0.001177 |
| pop_back.test | RUN | 0.277613 | 0.833156 | 0.935652 | 0.001343 | 0.001256 | 0.001104 |
| pop_front.test | RUN | 0.232405 | 0.678348 | 0.750964 | 0.001252 | 0.001371 | 0.001132 |
| push_back.test | RUN | 0.290256 | 0.968263 | 1.024310 | 0.001110 | 0.001300 | 0.001304 |
| push_front.test | RUN | 0.258279 | 0.806238 | 0.878316 | 0.001358 | 0.001386 | 0.001356 |
| remove.test | RUN | 0.291897 | 0.899418 | 1.010715 | 0.001406 | 0.001248 | 0.001126 |
| remove_if.test | RUN | 0.253040 | 0.754504 | 0.865484 | 0.001271 | 0.001437 | 0.001047 |
| replace.test | RUN | 0.245725 | 0.733817 | 0.819143 | 0.001224 | 0.001413 | 0.001233 |
| replace_if.test | RUN | 0.239872 | 0.729690 | 0.813798 | 0.001030 | 0.001554 | 0.001273 |
| reverse_fold.test | RUN | 0.367241 | 1.015834 | 1.353004 | 0.001260 | 0.001393 | 0.001248 |
| reverse_iter_fold.test | RUN | 0.382439 | 1.053751 | 1.429263 | 0.001195 | 0.001325 | 0.001112 |
| reverse.test | RUN | 0.245231 | 0.759984 | 0.826478 | 0.001308 | 0.001321 | 0.001184 |
| segmented_for_each.test | RUN | 0.409357 | 1.430331 | 1.697054 | 0.001447 | 0.001287 | 0.001320 |
| segmented_find.test | RUN | 0.253497 | 0.743367 | 0.923371 | 0.001243 | 0.001168 | 0.001246 |
| segmented_find_if.test | RUN | 0.257255 | 0.752052 | 0.920979 | 0.001013 | 0.001223 | 0.001254 |
| segmented_fold.test | RUN | 0.320637 | 0.999488 | 1.236642 | 0.001360 | 0.001345 | 0.001230 |
| transform.test | RUN | 0.254077 | 0.795936 | 0.877685 | 0.001235 | 0.001357 | 0.001328 |
| join.test | RUN | 0.190957 | 0.484119 | 0.621180 | 0.001209 | 0.001334 | 0.001270 |
| zip.test | RUN | 0.323519 | 0.898901 | 1.152368 | 0.001231 | 0.001415 | 0.001195 |
| zip2.test | RUN | 0.319110 | 0.865161 | 1.100397 | 0.001138 | 0.001324 | 0.001266 |
| zip_ignore.test | RUN | 0.242519 | 0.586156 | 0.737324 | 0.001207 | 0.001352 | 0.001139 |
| flatten.test | RUN | 0.225809 | 0.669232 | 0.760047 | 0.001182 | 0.001334 | 0.001220 |
| ticket-5490.test | COMPILE | 0.120862 | 0.276785 | 0.350065 | — | — | — |
| as_deque.test | RUN | 0.226753 | 0.626076 | 0.810062 | 0.001191 | 0.001410 | 0.001147 |
| as_list.test | RUN | 0.260756 | 0.785124 | 0.875208 | 0.001405 | 0.001217 | 0.001271 |
| as_map.test | RUN | 0.264349 | 0.774398 | 0.868900 | 0.001299 | 0.001324 | 0.001167 |
| as_map_assoc.test | RUN | 0.252014 | 0.706400 | 0.821799 | 0.001221 | 0.001333 | 0.001261 |
| as_set.test | RUN | 0.295509 | 0.897310 | 1.000792 | 0.001485 | 0.001328 | 0.001214 |
| as_vector.test | RUN | 0.264789 | 0.798247 | 0.897380 | 0.001030 | 0.001291 | 0.001243 |
| boost_tuple.test | RUN | 0.265482 | 0.798073 | 0.887474 | 0.001228 | 0.001300 | 0.001127 |
| boost_tuple_iterator.test | RUN | 0.176377 | 0.452873 | 0.527488 | 0.001054 | 0.001396 | 0.001380 |
| cons.test | RUN | 0.334567 | 0.892799 | 1.046781 | 0.001234 | 0.001327 | 0.001131 |
| convert_boost_tuple.test | RUN | 0.212358 | 0.684173 | 0.688322 | 0.001348 | 0.001179 | 0.001171 |
| convert_deque.test | RUN | 0.211051 | 0.679327 | 0.684955 | 0.001129 | 0.001348 | 0.001068 |
| convert_list.test | RUN | 0.212563 | 0.692854 | 0.689039 | 0.001267 | 0.001194 | 0.000915 |
| convert_std_pair.test | RUN | 0.218788 | 0.694678 | 0.696849 | 0.001305 | 0.001318 | 0.001044 |
| convert_std_tuple.test | RUN | 0.208621 | 0.680042 | 0.685272 | 0.001334 | 0.001209 | 0.001102 |
| convert_vector.test | RUN | 0.210828 | 0.669427 | 0.676284 | 0.001268 | 0.001220 | 0.001261 |
| filter_view.test | RUN | 0.250462 | 0.713944 | 0.805086 | 0.001302 | 0.001266 | 0.001221 |
| hash.test | RUN | 0.242083 | 0.644551 | 0.780543 | 0.001347 | 0.001248 | 0.001148 |
| io.test | RUN | 0.279546 | 0.906862 | 0.941361 | 0.001363 | 0.001407 | 0.001557 |
| iterator_range.test | RUN | 0.239557 | 0.691519 | 0.768700 | 0.001157 | 0.001463 | 0.001273 |
| joint_view.test | RUN | 0.324147 | 1.150686 | 1.146095 | 0.001316 | 0.001422 | 0.001357 |
| list_comparison.test | RUN | 0.181000 | 0.479387 | 0.553048 | 0.001464 | 0.000896 | 0.001037 |
| list_construction.test | RUN | 0.181470 | 0.461027 | 0.534940 | 0.001253 | 0.001415 | 0.001145 |
| list_copy.test | RUN | 0.269849 | 0.837386 | 0.960534 | 0.001405 | 0.001190 | 0.001282 |
| list_iterator.test | RUN | 0.180907 | 0.448486 | 0.540401 | 0.001332 | 0.001200 | 0.001365 |
| list_hash.test | RUN | 0.242078 | 0.933999 | 0.783692 | 0.001211 | 0.001267 | 0.001208 |
| list_make.test | RUN | 0.192554 | 0.501848 | 0.591756 | 0.001310 | 0.001260 | 0.001201 |
| list_misc.test | RUN | 0.238325 | 0.579114 | 0.726463 | 0.001133 | 0.001160 | 0.001194 |
| list_mutate.test | RUN | 0.165549 | 0.399202 | 0.488706 | 0.001302 | 0.001334 | 0.001168 |
| list_nest.test | RUN | 0.334013 | 1.168629 | 1.364035 | 0.001174 | 0.001304 | 0.001200 |
| list_tie.test | RUN | 0.178914 | 0.454240 | 0.550759 | 0.001302 | 0.001363 | 0.001276 |
| list_value_at.test | RUN | 0.176705 | 0.416020 | 0.501019 | 0.001173 | 0.001267 | 0.001326 |
| deque_comparison.test | RUN | 0.182862 | 0.477136 | 0.555952 | 0.001107 | 0.001265 | 0.001309 |
| deque_construction.test | RUN | 0.184281 | 0.444778 | 0.585283 | 0.001300 | 0.001400 | 0.001181 |
| deque_copy.test | RUN | 0.257387 | 0.777946 | 0.893801 | 0.001240 | 0.001208 | 0.001098 |
| deque_iterator.test | RUN | 0.175960 | 0.475831 | 0.556944 | 0.001248 | 0.001157 | 0.001110 |
| deque_hash.test | RUN | 0.249919 | 0.913709 | 0.766037 | 0.001197 | 0.001266 | 0.001290 |
| deque_is_constructible.test | COMPILE | 0.095927 | 0.202970 | 0.247483 | — | — | — |
| deque_make.test | RUN | 0.185704 | 0.480558 | 0.577402 | 0.001559 | 0.001395 | 0.001182 |
| deque_misc.test | RUN | 0.235629 | 0.604481 | 0.702180 | 0.001179 | 0.001388 | 0.001051 |
| deque_move.test | RUN | 0.185816 | 0.487406 | 0.550299 | 0.001235 | 0.001414 | 0.001220 |
| deque_mutate.test | RUN | 0.167599 | 0.400487 | 0.479967 | 0.001122 | 0.001416 | 0.001110 |
| deque_nest.test | RUN | 0.504147 | 1.876065 | 2.148827 | 0.001450 | 0.001182 | 0.001341 |
| deque_tie.test | RUN | 0.173146 | 0.430399 | 0.509085 | 0.001344 | 0.001394 | 0.001254 |
| deque_value_at.test | RUN | 0.169237 | 0.409748 | 0.505223 | 0.001052 | 0.001248 | 0.001277 |
| front_extended_deque.test | RUN | 0.248366 | 0.601047 | 0.740748 | 0.001266 | 0.001439 | 0.001186 |
| back_extended_deque.test | RUN | 0.244781 | 0.607463 | 0.760931 | 0.001253 | 0.001215 | 0.001188 |
| make_list.test | RUN | 0.191764 | 0.508556 | 0.584017 | 0.001429 | 0.001307 | 0.001141 |
| make_vector.test | RUN | 0.187542 | 0.488129 | 0.565744 | 0.001260 | 0.001399 | 0.001303 |
| map.test | RUN | 0.271129 | 0.774716 | 0.835701 | 0.001444 | 0.001331 | 0.001132 |
| map_comparison.test | RUN | 0.185595 | 0.481418 | 0.585317 | 0.001322 | 0.001329 | 0.001176 |
| map_construction.test | RUN | 0.185618 | 0.469403 | 0.559484 | 0.001159 | 0.001231 | 0.001127 |
| map_copy.test | RUN | 0.226326 | 0.587872 | 0.698248 | 0.001178 | 0.001281 | 0.001131 |
| map_misc.test | RUN | 0.237010 | 0.602270 | 0.686660 | 0.001251 | 0.001318 | 0.001130 |
| map_move.test | RUN | 0.188602 | 0.504137 | 0.565960 | 0.001210 | 0.001297 | 0.001065 |
| map_mutate.test | RUN | 0.168923 | 0.407715 | 0.476626 | 0.001138 | 0.001182 | 0.001126 |
| map_tie.test | RUN | 0.177184 | 0.400778 | 0.492650 | 0.001211 | 0.001333 | 0.001196 |
| nil.test | RUN | 0.117788 | 0.286315 | 0.340027 | 0.001316 | 0.001235 | 0.001280 |
| nview.test | RUN | 0.236854 | 0.581825 | 0.713333 | 0.001143 | 0.001403 | 0.001256 |
| reverse_view.test | RUN | 0.315971 | 0.999554 | 1.063612 | 0.001346 | 0.001441 | 0.001183 |
| segmented_iterator_range.test | RUN | 0.361247 | 1.170486 | 1.341202 | 0.001491 | 0.001332 | 0.001276 |
| set.test | RUN | 0.232006 | 0.645701 | 0.745092 | 0.001290 | 0.001359 | 0.001211 |
| single_view.test | RUN | 0.219207 | 0.601130 | 0.681746 | 0.001239 | 0.001411 | 0.001157 |
| std_pair.test | RUN | 0.271337 | 0.771062 | 0.887685 | 0.001307 | 0.001424 | 0.001216 |
| boost_array.test | RUN | 0.216477 | 0.529490 | 0.651935 | 0.001248 | 0.001389 | 0.001141 |
| array.test | RUN | 0.218218 | 0.528123 | 0.639559 | 0.001268 | 0.001224 | 0.001278 |
| std_array.test | RUN | 0.220881 | 0.535008 | 0.628749 | 0.001263 | 0.001208 | 0.001112 |
| tuple_comparison.test | RUN | 0.194355 | 0.493583 | 0.586449 | 0.001399 | 0.001440 | 0.001270 |
| tuple_construction.test | RUN | 0.204077 | 0.487851 | 0.600146 | 0.001257 | 0.001356 | 0.001106 |
| tuple_conversion.test | RUN | 0.421183 | 1.550895 | 1.979523 | 0.001174 | 0.001253 | 0.001370 |
| tuple_copy.test | RUN | 0.288619 | 0.905168 | 1.033540 | 0.001219 | 0.001202 | 0.001174 |
| tuple_element.test | RUN | 0.181729 | 0.445246 | 0.556477 | 0.001326 | 0.001364 | 0.001354 |
| tuple_make.test | RUN | 0.204443 | 0.524492 | 0.613335 | 0.001206 | 0.001222 | 0.001049 |
| tuple_misc.test | RUN | 0.255299 | 0.633711 | 0.791685 | 0.001287 | 0.001260 | 0.001274 |
| tuple_mutate.test | RUN | 0.181348 | 0.415771 | 0.513250 | 0.001312 | 0.001362 | 0.001317 |
| tuple_nest.test | RUN | 0.704505 | 3.253353 | 3.710446 | 0.001426 | 0.001251 | 0.001285 |
| tuple_hash.test | RUN | 0.260094 | 0.936870 | 0.783489 | 0.001277 | 0.001292 | 0.001170 |
| tuple_tie.test | RUN | 0.191253 | 0.462318 | 0.562933 | 0.001099 | 0.001374 | 0.001205 |
| tuple_traits__maybe_variadic.test | RUN | 0.201435 | 0.566972 | 0.608348 | 0.001300 | 0.001351 | 0.001069 |
| tuple_traits__no_variadic.test | RUN | 0.227392 | 0.597479 | 0.643973 | 0.001287 | 0.001452 | 0.001321 |
| transform_view.test | RUN | 0.298672 | 0.996478 | 1.071675 | 0.001343 | 0.001438 | 0.001356 |
| identity_view.test | RUN | 0.296396 | 0.902709 | 0.996319 | 0.001186 | 0.001263 | 0.001278 |
| vector_comparison.test | RUN | 0.183310 | 0.475389 | 0.558091 | 0.001124 | 0.001244 | 0.001121 |
| vector_construction.test | RUN | 0.188640 | 0.450453 | 0.542806 | 0.001390 | 0.001417 | 0.001237 |
| vector_conversion.test | RUN | 0.498607 | 2.079002 | 2.618097 | 0.001304 | 0.001389 | 0.001290 |
| vector_copy.test | RUN | 0.279218 | 0.872040 | 1.025909 | 0.001091 | 0.001326 | 0.001104 |
| vector_iterator.test | RUN | 0.174653 | 0.476685 | 0.527251 | 0.001426 | 0.001280 | 0.001197 |
| vector_make.test | RUN | 0.190802 | 0.495084 | 0.574788 | 0.001158 | 0.001182 | 0.001387 |
| vector_misc.test | RUN | 0.239455 | 0.616796 | 0.717481 | 0.001286 | 0.001217 | 0.001208 |
| vector_move.test | RUN | 0.186540 | 0.494251 | 0.578145 | 0.001121 | 0.001138 | 0.001399 |
| vector_mutate.test | RUN | 0.169187 | 0.402375 | 0.491091 | 0.001081 | 0.001253 | 0.001143 |
| vector_n.test | RUN | 0.204438 | 0.501263 | 0.675109 | 0.001400 | 0.001541 | 0.001255 |
| vector_nest.test | RUN | 0.726196 | 3.345383 | 3.823147 | 0.001232 | 0.001069 | 0.001285 |
| vector_hash.test | RUN | 0.241904 | 0.924111 | 0.792798 | 0.001291 | 0.001297 | 0.001153 |
| vector_tie.test | RUN | 0.175207 | 0.437138 | 0.539601 | 0.001544 | 0.001403 | 0.001206 |
| vector_traits__maybe_variadic.test | RUN | 0.189909 | 0.519945 | 0.552448 | 0.001186 | 0.001360 | 0.001271 |
| vector_traits__no_variadic.test | RUN | 0.202512 | 0.553970 | 0.598941 | 0.001200 | 0.001133 | 0.001170 |
| vector_value_at.test | RUN | 0.168949 | 0.398337 | 0.509470 | 0.001111 | 0.001238 | 0.001177 |
| zip_view.test | RUN | 0.344319 | 0.987918 | 1.298197 | 0.001224 | 0.001195 | 0.000824 |
| zip_view2.test | RUN | 0.276600 | 0.787944 | 0.985333 | 0.001248 | 0.001239 | 0.001066 |
| zip_view_ignore.test | RUN | 0.267404 | 0.704478 | 0.902790 | 0.001143 | 0.001087 | 0.001130 |
| repetitive_view.test | RUN | 0.452937 | 1.311744 | 1.771667 | 0.001117 | 0.001293 | 0.001128 |
| deduce_sequence.test | RUN | 0.215962 | 0.546271 | 0.666001 | 0.001190 | 0.001213 | 0.001242 |
| adapt_adt_named.test | RUN | 0.267158 | 0.777777 | 0.842431 | 0.001280 | 0.001219 | 0.001262 |
| adapt_adt_named_empty.test | RUN | 0.230547 | 0.634445 | 0.705119 | 0.001480 | 0.001273 | 0.001193 |
| adapt_adt.test | RUN | 0.299493 | 1.016682 | 1.060018 | 0.001256 | 0.001288 | 0.001284 |
| adapt_adt_empty.test | RUN | 0.226686 | 0.626001 | 0.702448 | 0.001335 | 0.001314 | 0.001168 |
| adapt_assoc_adt_named.test | RUN | 0.288601 | 0.802721 | 0.926697 | 0.001290 | 0.001179 | 0.001093 |
| adapt_assoc_adt_named_empty.test | RUN | 0.226262 | 0.625033 | 0.707484 | 0.001342 | 0.001297 | 0.001164 |
| adapt_assoc_adt.test | RUN | 0.295943 | 0.834408 | 0.967179 | 0.001138 | 0.001254 | 0.001110 |
| adapt_assoc_adt_empty.test | RUN | 0.226062 | 0.637167 | 0.706974 | 0.001332 | 0.001377 | 0.001181 |
| adapt_assoc_struct_named.test | RUN | 0.282387 | 0.786442 | 0.897559 | 0.001314 | 0.001278 | 0.001148 |
| adapt_assoc_struct_named_empty.test | RUN | 0.224884 | 0.610576 | 0.700786 | 0.001320 | 0.001305 | 0.001190 |
| adapt_assoc_struct.test | RUN | 0.258532 | 0.747752 | 0.859082 | 0.001218 | 0.001242 | 0.001233 |
| adapt_assoc_struct_empty.test | RUN | 0.224661 | 0.618832 | 0.697931 | 0.001421 | 0.001421 | 0.001103 |
| adapt_assoc_tpl_adt.test | RUN | 0.309990 | 0.872625 | 0.991873 | 0.001141 | 0.001171 | 0.001232 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.230656 | 0.625608 | 0.701833 | 0.001256 | 0.001247 | 0.001230 |
| adapt_assoc_tpl_struct.test | RUN | 0.251357 | 0.729352 | 0.820200 | 0.001504 | 0.001220 | 0.000991 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.224827 | 0.629351 | 0.701282 | 0.001273 | 0.001540 | 0.000995 |
| adapt_struct_named.test | RUN | 0.261680 | 0.769250 | 0.827603 | 0.001106 | 0.001217 | 0.000922 |
| adapt_struct_named_empty.test | RUN | 0.229374 | 0.625743 | 0.697642 | 0.001186 | 0.001516 | 0.001121 |
| adapt_struct.test | RUN | 0.286594 | 0.869295 | 0.941821 | 0.001316 | 0.001339 | 0.001258 |
| adapt_struct_empty.test | RUN | 0.223757 | 0.628153 | 0.695716 | 0.001266 | 0.001265 | 0.001189 |
| adapt_tpl_adt.test | RUN | 0.301953 | 1.003079 | 0.984568 | 0.001422 | 0.001237 | 0.001031 |
| adapt_tpl_adt_empty.test | RUN | 0.231779 | 0.636035 | 0.707751 | 0.001230 | 0.001256 | 0.001235 |
| adapt_tpl_struct.test | RUN | 0.245249 | 0.693968 | 0.783952 | 0.001272 | 0.001029 | 0.001326 |
| adapt_tpl_struct_empty.test | RUN | 0.224392 | 0.642133 | 0.719704 | 0.001280 | 0.001300 | 0.001026 |
| adt_attribute_proxy.test | RUN | 0.254346 | 0.606189 | 0.737773 | 0.001147 | 0.001457 | 0.001158 |
| define_struct.test | RUN | 0.306894 | 0.864211 | 0.983974 | 0.001213 | 0.001399 | 0.001177 |
| define_struct_empty.test | RUN | 0.271712 | 0.696326 | 0.808078 | 0.001215 | 0.001240 | 0.001299 |
| define_struct_move.test | RUN | 0.172905 | 0.396062 | 0.480109 | 0.001356 | 0.001205 | 0.001093 |
| define_struct_inline.test | RUN | 0.321340 | 1.036326 | 1.133931 | 0.001171 | 0.001405 | 0.001275 |
| define_struct_inline_empty.test | RUN | 0.267845 | 0.720873 | 0.807873 | 0.001110 | 0.001396 | 0.001321 |
| define_struct_inline_move.test | RUN | 0.171155 | 0.384287 | 0.489664 | 0.001287 | 0.001336 | 0.001370 |
| define_assoc_struct.test | RUN | 0.296911 | 0.810684 | 0.952136 | 0.001358 | 0.001316 | 0.001220 |
| define_assoc_struct_empty.test | RUN | 0.261764 | 0.712764 | 0.819843 | 0.001242 | 0.001237 | 0.001194 |
| define_assoc_struct_move.test | RUN | 0.167052 | 0.385284 | 0.482643 | 0.001160 | 0.001057 | 0.001253 |
| define_tpl_struct.test | RUN | 0.294691 | 0.821366 | 0.933717 | 0.001317 | 0.001176 | 0.001110 |
| define_tpl_struct_empty.test | RUN | 0.267623 | 0.716080 | 0.827916 | 0.001204 | 0.001444 | 0.001296 |
| define_tpl_struct_move.test | RUN | 0.176409 | 0.389205 | 0.484989 | 0.001182 | 0.001237 | 0.001153 |
| define_tpl_struct_inline.test | RUN | 0.306129 | 0.958314 | 1.045867 | 0.001458 | 0.001381 | 0.001193 |
| define_tpl_struct_inline_empty.test | RUN | 0.264488 | 0.703395 | 0.819004 | 0.001145 | 0.001409 | 0.001333 |
| define_tpl_struct_inline_move.test | RUN | 0.176775 | 0.396262 | 0.494266 | 0.001181 | 0.001199 | 0.001313 |
| define_assoc_tpl_struct.test | RUN | 0.296895 | 0.829184 | 0.984765 | 0.001321 | 0.001275 | 0.001421 |
| define_assoc_tpl_struct_empty.test | RUN | 0.269088 | 0.709370 | 0.828406 | 0.001281 | 0.001292 | 0.000955 |
| define_assoc_tpl_struct_move.test | RUN | 0.175670 | 0.402396 | 0.498517 | 0.001229 | 0.001417 | 0.001188 |
| std_tuple.test | RUN | 0.181515 | 0.449462 | 0.543346 | 0.001302 | 0.001250 | 0.001050 |
| std_tuple_iterator.test | RUN | 0.179581 | 0.465935 | 0.546096 | 0.001276 | 0.001369 | 0.001193 |
| ref_vector.test | RUN | 0.204167 | 0.475655 | 0.583478 | 0.001223 | 0.001372 | 0.001343 |
| flatten_view.test | RUN | 0.216319 | 0.604597 | 0.703514 | 0.001320 | 0.001381 | 0.001168 |
| github-159.test | COMPILE | 0.096092 | 0.217157 | 0.261412 | — | — | — |
| github-176.test | RUN | 0.201567 | 0.525630 | 0.585044 | 0.001319 | 0.001186 | 0.001330 |
| size.test | COMPILE | 0.169454 | 0.375121 | 0.464205 | — | — | — |
| fused.test | RUN | 0.235693 | 0.555077 | 0.695408 | 0.001040 | 0.001218 | 0.001198 |
| fused_function_object.test | RUN | 0.173607 | 0.428073 | 0.516865 | 0.001222 | 0.001307 | 0.001309 |
| fused_procedure.test | RUN | 0.230882 | 0.529509 | 0.653975 | 0.001376 | 0.001232 | 0.001189 |
| unfused.test | RUN | 0.182961 | 0.444876 | 0.527969 | 0.001298 | 0.001284 | 0.001179 |
| unfused_typed.test | RUN | 0.189121 | 0.471469 | 0.560387 | 0.001367 | 0.001374 | 0.001233 |
| make_fused.test | RUN | 0.234868 | 0.547373 | 0.679159 | 0.001321 | 0.001217 | 0.001493 |
| make_fused_function_object.test | RUN | 0.179880 | 0.427027 | 0.528608 | 0.001235 | 0.001158 | 0.001209 |
| make_fused_procedure.test | RUN | 0.228707 | 0.540596 | 0.651712 | 0.001325 | 0.001220 | 0.001277 |
| make_unfused.test | RUN | 0.182143 | 0.425598 | 0.540343 | 0.001335 | 0.001246 | 0.001238 |
| invoke.test | RUN | 0.459759 | 1.582839 | 1.843209 | 0.001182 | 0.001242 | 0.001184 |
| invoke_function_object.test | RUN | 0.224643 | 0.547550 | 0.681334 | 0.001250 | 0.001469 | 0.001205 |
| invoke_procedure.test | RUN | 0.365892 | 1.159455 | 1.359464 | 0.001278 | 0.001260 | 0.001498 |
| swap.test | RUN | 0.273135 | 0.703293 | 0.851981 | 0.001216 | 0.001225 | 0.001333 |
| is_sequence.test | COMPILE | 0.045381 | 0.099582 | 0.106432 | — | — | — |
| is_view.test | COMPILE | 0.044927 | 0.097701 | 0.106932 | — | — | — |
| pair_deque.test | COMPILE | 0.098568 | 0.224281 | 0.256792 | — | — | — |
| pair_list.test | COMPILE | 0.096777 | 0.221901 | 0.256150 | — | — | — |
| pair_map.test | COMPILE | 0.098370 | 0.227164 | 0.264252 | — | — | — |
| pair_set.test | COMPILE | 0.102947 | 0.225187 | 0.265190 | — | — | — |
| pair_vector.test | COMPILE | 0.098796 | 0.223273 | 0.258154 | — | — | — |
| pair_nest.test | COMPILE | 0.040526 | 0.089585 | 0.102530 | — | — | — |
| index_sequence.test | COMPILE | 0.034467 | 0.058663 | 0.075653 | — | — | — |
| and.test | COMPILE | 0.025656 | 0.046472 | 0.055912 | — | — | — |
| tag_of.test | COMPILE | 0.044858 | 0.095888 | 0.098469 | — | — | — |
| unused.test | COMPILE | 0.024225 | 0.060090 | 0.063129 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.044344 | 0.094567 | 0.095706 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.031037 | 0.077895 | 0.074701 | — | — | — |
| quick.test | RUN | 0.130542 | 0.305961 | 0.336380 | 0.000365 | 0.000921 | 0.000868 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.006× | 1.002×, 1.009× | 0.998× |
| clang | 0.997× | 0.998×, 0.996× | 1.008× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53260633985).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.000836s | 0.000827s | 0.000820s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.000823s | 0.000812s | 0.000795s | byte equality observed |
| adapt_adt_named.test | 10 | 0.000818s | 0.000830s | 0.000822s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.000808s | 0.000829s | 0.000834s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.000847s | 0.000812s | 0.000843s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.000842s | 0.000818s | 0.000841s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.000842s | 0.000809s | 0.000798s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.000824s | 0.000802s | 0.000803s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.000837s | 0.000821s | 0.000851s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.000864s | 0.000841s | 0.000872s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.000872s | 0.000813s | 0.000841s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.000829s | 0.000800s | 0.000803s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.000821s | 0.000838s | 0.000812s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.000837s | 0.000844s | 0.000819s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.000836s | 0.000834s | 0.000863s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.000811s | 0.000850s | 0.000836s | byte equality observed |
| adapt_struct.test | 10 | 0.000818s | 0.000835s | 0.000810s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.000843s | 0.000838s | 0.000836s | byte equality observed |
| adapt_struct_named.test | 10 | 0.000824s | 0.000843s | 0.000854s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.000816s | 0.000830s | 0.000869s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.000823s | 0.000817s | 0.000845s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.000820s | 0.000807s | 0.000843s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.000806s | 0.000795s | 0.000827s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.000808s | 0.000829s | 0.000829s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.000780s | 0.000830s | 0.000814s | byte equality observed |
| all.test | 10 | 0.000795s | 0.000843s | 0.000816s | byte equality observed |
| any.test | 10 | 0.000788s | 0.000783s | 0.000794s | byte equality observed |
| array.test | 10 | 0.000797s | 0.000821s | 0.000809s | byte equality observed |
| as_deque.test | 10 | 0.000822s | 0.000789s | 0.000776s | byte equality observed |
| as_list.test | 10 | 0.000830s | 0.000834s | 0.000810s | byte equality observed |
| as_map.test | 10 | 0.000842s | 0.000801s | 0.000838s | byte equality observed |
| as_map_assoc.test | 10 | 0.000834s | 0.000827s | 0.000828s | byte equality observed |
| as_set.test | 10 | 0.000822s | 0.000850s | 0.000855s | byte equality observed |
| as_vector.test | 10 | 0.000858s | 0.000828s | 0.000826s | byte equality observed |
| back_extended_deque.test | 10 | 0.000827s | 0.000802s | 0.000792s | byte equality observed |
| boost_array.test | 10 | 0.000808s | 0.000783s | 0.000796s | byte equality observed |
| boost_tuple.test | 10 | 0.000810s | 0.000806s | 0.000788s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.000783s | 0.000804s | 0.000797s | byte equality observed |
| clear.test | 10 | 0.000826s | 0.000854s | 0.000811s | byte equality observed |
| cons.test | 10 | 0.000855s | 0.000842s | 0.000848s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.000807s | 0.000813s | 0.000858s | byte equality observed |
| convert_deque.test | 10 | 0.000811s | 0.000825s | 0.000843s | byte equality observed |
| convert_list.test | 10 | 0.000850s | 0.000842s | 0.000835s | byte equality observed |
| convert_std_pair.test | 10 | 0.000829s | 0.000783s | 0.000787s | byte equality observed |
| convert_std_tuple.test | 10 | 0.000806s | 0.000803s | 0.000805s | byte equality observed |
| convert_vector.test | 10 | 0.000809s | 0.000785s | 0.000804s | byte equality observed |
| copy.test | 10 | 0.000805s | 0.000769s | 0.000798s | byte equality observed |
| count.test | 10 | 0.000815s | 0.000811s | 0.000792s | byte equality observed |
| count_if.test | 10 | 0.000812s | 0.000801s | 0.000800s | byte equality observed |
| deduce_sequence.test | 10 | 0.000819s | 0.000825s | 0.000805s | byte equality observed |
| define_assoc_struct.test | 10 | 0.000816s | 0.000864s | 0.000810s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.000848s | 0.000849s | 0.000812s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.000810s | 0.000826s | 0.000806s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.000814s | 0.000823s | 0.000793s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.000812s | 0.000801s | 0.000805s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.000793s | 0.000811s | 0.000792s | byte equality observed |
| define_struct.test | 10 | 0.000823s | 0.000830s | 0.000809s | byte equality observed |
| define_struct_empty.test | 10 | 0.000825s | 0.000829s | 0.000821s | byte equality observed |
| define_struct_inline.test | 10 | 0.000841s | 0.000836s | 0.000814s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.000815s | 0.000852s | 0.000827s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.000804s | 0.000809s | 0.000784s | byte equality observed |
| define_struct_move.test | 10 | 0.000806s | 0.000842s | 0.000804s | byte equality observed |
| define_tpl_struct.test | 10 | 0.000806s | 0.000845s | 0.000822s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.000824s | 0.000860s | 0.000809s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.000834s | 0.000841s | 0.000829s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.000807s | 0.000814s | 0.000839s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.000795s | 0.000800s | 0.000841s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.000822s | 0.000800s | 0.000829s | byte equality observed |
| deque_comparison.test | 10 | 0.000817s | 0.000797s | 0.000781s | byte equality observed |
| deque_construction.test | 10 | 0.000818s | 0.000797s | 0.000811s | byte equality observed |
| deque_copy.test | 10 | 0.000833s | 0.000799s | 0.000813s | byte equality observed |
| deque_hash.test | 10 | 0.000821s | 0.000799s | 0.000824s | byte equality observed |
| deque_iterator.test | 10 | 0.000813s | 0.000819s | 0.000813s | byte equality observed |
| deque_make.test | 10 | 0.000826s | 0.000800s | 0.000798s | byte equality observed |
| deque_misc.test | 10 | 0.000823s | 0.000788s | 0.000806s | byte equality observed |
| deque_move.test | 10 | 0.000819s | 0.000803s | 0.000833s | byte equality observed |
| deque_mutate.test | 10 | 0.000809s | 0.000803s | 0.000807s | byte equality observed |
| deque_nest.test | 10 | 0.000807s | 0.000807s | 0.000827s | byte equality observed |
| deque_tie.test | 10 | 0.000812s | 0.000807s | 0.000828s | byte equality observed |
| deque_value_at.test | 10 | 0.000792s | 0.000795s | 0.000835s | byte equality observed |
| erase.test | 10 | 0.000804s | 0.000836s | 0.000798s | byte equality observed |
| erase_key.test | 10 | 0.000826s | 0.000825s | 0.000842s | byte equality observed |
| filter.test | 10 | 0.000835s | 0.000852s | 0.000855s | byte equality observed |
| filter_if.test | 10 | 0.000823s | 0.000871s | 0.000837s | byte equality observed |
| filter_view.test | 10 | 0.000830s | 0.000834s | 0.000843s | byte equality observed |
| find.test | 10 | 0.000820s | 0.000823s | 0.000851s | byte equality observed |
| find_if.test | 10 | 0.000824s | 0.000860s | 0.000828s | byte equality observed |
| flatten.test | 10 | 0.000804s | 0.000843s | 0.000823s | byte equality observed |
| flatten_view.test | 10 | 0.000819s | 0.000816s | 0.000834s | byte equality observed |
| fold.test | 10 | 0.000826s | 0.000822s | 0.000859s | byte equality observed |
| for_each.test | 10 | 0.000831s | 0.000834s | 0.000848s | byte equality observed |
| front_extended_deque.test | 10 | 0.000809s | 0.000814s | 0.000799s | byte equality observed |
| fused.test | 10 | 0.000823s | 0.000787s | 0.000834s | byte equality observed |
| fused_function_object.test | 10 | 0.000808s | 0.000792s | 0.000838s | byte equality observed |
| fused_procedure.test | 10 | 0.000812s | 0.000788s | 0.000819s | byte equality observed |
| github-176.test | 10 | 0.000796s | 0.000815s | 0.000808s | byte equality observed |
| hash.test | 10 | 0.000819s | 0.000805s | 0.000827s | byte equality observed |
| identity_view.test | 10 | 0.000838s | 0.000793s | 0.000822s | byte equality observed |
| insert.test | 10 | 0.000829s | 0.000808s | 0.000853s | byte equality observed |
| insert_range.test | 10 | 0.000832s | 0.000830s | 0.000840s | byte equality observed |
| invoke.test | 10 | 0.000808s | 0.000810s | 0.000821s | byte equality observed |
| invoke_function_object.test | 10 | 0.000793s | 0.000814s | 0.000792s | byte equality observed |
| invoke_procedure.test | 10 | 0.000803s | 0.000831s | 0.000785s | byte equality observed |
| io.test | 10 | 0.000909s | 0.000892s | 0.000885s | byte equality observed |
| iter_fold.test | 10 | 0.000794s | 0.000827s | 0.000816s | byte equality observed |
| iterator_range.test | 10 | 0.000823s | 0.000798s | 0.000819s | byte equality observed |
| join.test | 10 | 0.000786s | 0.000792s | 0.000790s | byte equality observed |
| joint_view.test | 10 | 0.000829s | 0.000819s | 0.000825s | byte equality observed |
| list_comparison.test | 10 | 0.000817s | 0.000803s | 0.000804s | byte equality observed |
| list_construction.test | 10 | 0.000812s | 0.000828s | 0.000816s | byte equality observed |
| list_copy.test | 10 | 0.000818s | 0.000785s | 0.000835s | byte equality observed |
| list_hash.test | 10 | 0.000839s | 0.000791s | 0.000817s | byte equality observed |
| list_iterator.test | 10 | 0.000825s | 0.000795s | 0.000832s | byte equality observed |
| list_make.test | 10 | 0.000820s | 0.000793s | 0.000839s | byte equality observed |
| list_misc.test | 10 | 0.000818s | 0.000827s | 0.000841s | byte equality observed |
| list_mutate.test | 10 | 0.000806s | 0.000840s | 0.000828s | byte equality observed |
| list_nest.test | 10 | 0.000803s | 0.000823s | 0.000824s | byte equality observed |
| list_tie.test | 10 | 0.000800s | 0.000812s | 0.000841s | byte equality observed |
| list_value_at.test | 10 | 0.000798s | 0.000837s | 0.000799s | byte equality observed |
| make_fused.test | 10 | 0.000825s | 0.000798s | 0.000801s | byte equality observed |
| make_fused_function_object.test | 10 | 0.000810s | 0.000810s | 0.000788s | byte equality observed |
| make_fused_procedure.test | 10 | 0.000808s | 0.000801s | 0.000797s | byte equality observed |
| make_list.test | 10 | 0.000834s | 0.000803s | 0.000834s | byte equality observed |
| make_unfused.test | 10 | 0.000800s | 0.000796s | 0.000797s | byte equality observed |
| make_vector.test | 10 | 0.000828s | 0.000824s | 0.000813s | byte equality observed |
| map.test | 10 | 0.000853s | 0.000826s | 0.000837s | byte equality observed |
| map_comparison.test | 10 | 0.000822s | 0.000790s | 0.000823s | byte equality observed |
| map_construction.test | 10 | 0.000799s | 0.000831s | 0.000806s | byte equality observed |
| map_copy.test | 10 | 0.000836s | 0.000816s | 0.000830s | byte equality observed |
| map_misc.test | 10 | 0.000811s | 0.000788s | 0.000816s | byte equality observed |
| map_move.test | 10 | 0.000802s | 0.000825s | 0.000821s | byte equality observed |
| map_mutate.test | 10 | 0.000818s | 0.000827s | 0.000793s | byte equality observed |
| map_tie.test | 10 | 0.000807s | 0.000796s | 0.000792s | byte equality observed |
| move.test | 10 | 0.000781s | 0.000803s | 0.000813s | byte equality observed |
| nil.test | 10 | 0.000781s | 0.000840s | 0.000804s | byte equality observed |
| none.test | 10 | 0.000795s | 0.000816s | 0.000821s | byte equality observed |
| nview.test | 10 | 0.000807s | 0.000803s | 0.000817s | byte equality observed |
| pop_back.test | 10 | 0.000838s | 0.000823s | 0.000840s | byte equality observed |
| pop_front.test | 10 | 0.000813s | 0.000856s | 0.000836s | byte equality observed |
| push_back.test | 10 | 0.000840s | 0.000856s | 0.000813s | byte equality observed |
| push_front.test | 10 | 0.000847s | 0.000821s | 0.000816s | byte equality observed |
| quick.test | 10 | 0.000372s | 0.000792s | 0.000775s | byte equality observed |
| ref_vector.test | 10 | 0.000802s | 0.000799s | 0.000802s | byte equality observed |
| remove.test | 10 | 0.000828s | 0.000812s | 0.000860s | byte equality observed |
| remove_if.test | 10 | 0.000841s | 0.000862s | 0.000818s | byte equality observed |
| repetitive_view.test | 10 | 0.000785s | 0.000831s | 0.000812s | byte equality observed |
| replace.test | 10 | 0.000839s | 0.000804s | 0.000827s | byte equality observed |
| replace_if.test | 10 | 0.000815s | 0.000828s | 0.000808s | byte equality observed |
| reverse.test | 10 | 0.000832s | 0.000837s | 0.000816s | byte equality observed |
| reverse_fold.test | 10 | 0.000815s | 0.000789s | 0.000815s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.000828s | 0.000824s | 0.000808s | byte equality observed |
| reverse_view.test | 10 | 0.000837s | 0.000846s | 0.000828s | byte equality observed |
| segmented_find.test | 10 | 0.000793s | 0.000809s | 0.000829s | byte equality observed |
| segmented_find_if.test | 10 | 0.000817s | 0.000830s | 0.000781s | byte equality observed |
| segmented_fold.test | 10 | 0.000854s | 0.000852s | 0.000798s | byte equality observed |
| segmented_for_each.test | 10 | 0.000864s | 0.000822s | 0.000843s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.000887s | 0.000839s | 0.000821s | byte equality observed |
| set.test | 10 | 0.000808s | 0.000865s | 0.000815s | byte equality observed |
| single_view.test | 10 | 0.000822s | 0.000822s | 0.000806s | byte equality observed |
| std_array.test | 10 | 0.000805s | 0.000819s | 0.000807s | byte equality observed |
| std_pair.test | 10 | 0.000821s | 0.000803s | 0.000827s | byte equality observed |
| std_tuple.test | 10 | 0.000799s | 0.000838s | 0.000803s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.000818s | 0.000820s | 0.000785s | byte equality observed |
| swap.test | 10 | 0.000819s | 0.000804s | 0.000804s | byte equality observed |
| transform.test | 10 | 0.000835s | 0.000795s | 0.000838s | byte equality observed |
| transform_view.test | 10 | 0.000837s | 0.000833s | 0.000833s | byte equality observed |
| tuple_comparison.test | 10 | 0.000818s | 0.000834s | 0.000835s | byte equality observed |
| tuple_construction.test | 10 | 0.000822s | 0.000801s | 0.000805s | byte equality observed |
| tuple_conversion.test | 10 | 0.000804s | 0.000812s | 0.000840s | byte equality observed |
| tuple_copy.test | 10 | 0.000838s | 0.000793s | 0.000845s | byte equality observed |
| tuple_element.test | 10 | 0.000817s | 0.000776s | 0.000834s | byte equality observed |
| tuple_hash.test | 10 | 0.000822s | 0.000795s | 0.000818s | byte equality observed |
| tuple_make.test | 10 | 0.000824s | 0.000811s | 0.000807s | byte equality observed |
| tuple_misc.test | 10 | 0.000839s | 0.000790s | 0.000806s | byte equality observed |
| tuple_mutate.test | 10 | 0.000817s | 0.000792s | 0.000796s | byte equality observed |
| tuple_nest.test | 10 | 0.000813s | 0.000804s | 0.000820s | byte equality observed |
| tuple_tie.test | 10 | 0.000797s | 0.000817s | 0.000786s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.000805s | 0.000831s | 0.000808s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.000810s | 0.000803s | 0.000804s | byte equality observed |
| unfused.test | 10 | 0.000808s | 0.000819s | 0.000829s | byte equality observed |
| unfused_typed.test | 10 | 0.000815s | 0.000828s | 0.000809s | byte equality observed |
| vector_comparison.test | 10 | 0.000818s | 0.000809s | 0.000796s | byte equality observed |
| vector_construction.test | 10 | 0.000802s | 0.000799s | 0.000819s | byte equality observed |
| vector_conversion.test | 10 | 0.000809s | 0.000774s | 0.000820s | byte equality observed |
| vector_copy.test | 10 | 0.000831s | 0.000807s | 0.000841s | byte equality observed |
| vector_hash.test | 10 | 0.000812s | 0.000785s | 0.000810s | byte equality observed |
| vector_iterator.test | 10 | 0.000804s | 0.000824s | 0.000810s | byte equality observed |
| vector_make.test | 10 | 0.000809s | 0.000813s | 0.000804s | byte equality observed |
| vector_misc.test | 10 | 0.000799s | 0.000802s | 0.000825s | byte equality observed |
| vector_move.test | 10 | 0.000786s | 0.000813s | 0.000828s | byte equality observed |
| vector_mutate.test | 10 | 0.000801s | 0.000827s | 0.000814s | byte equality observed |
| vector_n.test | 10 | 0.000819s | 0.000816s | 0.000825s | byte equality observed |
| vector_nest.test | 10 | 0.000812s | 0.000822s | 0.000805s | byte equality observed |
| vector_tie.test | 10 | 0.000821s | 0.000794s | 0.000802s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.000807s | 0.000811s | 0.000815s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.000828s | 0.000787s | 0.000821s | byte equality observed |
| vector_value_at.test | 10 | 0.000791s | 0.000774s | 0.000821s | byte equality observed |
| zip.test | 10 | 0.000802s | 0.000804s | 0.000809s | byte equality observed |
| zip2.test | 10 | 0.000790s | 0.000839s | 0.000826s | byte equality observed |
| zip_ignore.test | 10 | 0.000798s | 0.000812s | 0.000809s | byte equality observed |
| zip_view.test | 10 | 0.000813s | 0.000806s | 0.000803s | byte equality observed |
| zip_view2.test | 10 | 0.000801s | 0.000785s | 0.000794s | byte equality observed |
| zip_view_ignore.test | 10 | 0.000800s | 0.000792s | 0.000789s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53260633985).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
