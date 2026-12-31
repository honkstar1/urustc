# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.276723 | 0.639626 | 0.792169 | 0.001134 | 0.001331 | 0.001091 |
| any.test | RUN | 0.273897 | 0.600968 | 0.756682 | 0.001224 | 0.001202 | 0.001161 |
| clear.test | RUN | 0.200540 | 0.563699 | 0.624570 | 0.001275 | 0.001319 | 0.001182 |
| copy.test | RUN | 0.170599 | 0.416800 | 0.503376 | 0.001264 | 0.001453 | 0.001160 |
| count.test | RUN | 0.190122 | 0.460413 | 0.563288 | 0.001143 | 0.001408 | 0.001230 |
| count_if.test | RUN | 0.178198 | 0.415630 | 0.513760 | 0.001146 | 0.001348 | 0.001097 |
| erase.test | RUN | 0.256659 | 0.765858 | 0.849603 | 0.001355 | 0.001466 | 0.001047 |
| erase_key.test | RUN | 0.250554 | 0.763222 | 0.792951 | 0.001324 | 0.001320 | 0.001192 |
| filter.test | RUN | 0.224506 | 0.634066 | 0.730855 | 0.001275 | 0.001340 | 0.001215 |
| filter_if.test | RUN | 0.248530 | 0.747627 | 0.847820 | 0.001065 | 0.001309 | 0.001257 |
| find.test | RUN | 0.209911 | 0.507024 | 0.644761 | 0.001173 | 0.001366 | 0.001179 |
| find_if.test | RUN | 0.199265 | 0.472114 | 0.594278 | 0.001152 | 0.001131 | 0.001190 |
| fold.test | RUN | 0.225934 | 0.571481 | 0.726168 | 0.001225 | 0.001443 | 0.001247 |
| for_each.test | RUN | 0.199303 | 0.514614 | 0.624414 | 0.001304 | 0.001517 | 0.001115 |
| insert.test | RUN | 0.295255 | 0.959715 | 1.021556 | 0.001215 | 0.001071 | 0.001178 |
| insert_range.test | RUN | 0.298691 | 0.952275 | 1.041942 | 0.001163 | 0.001198 | 0.001078 |
| iter_fold.test | RUN | 0.336321 | 0.892618 | 1.220127 | 0.001165 | 0.001406 | 0.001144 |
| move.test | RUN | 0.174738 | 0.428769 | 0.537566 | 0.001328 | 0.001195 | 0.001106 |
| none.test | RUN | 0.271503 | 0.608357 | 0.776101 | 0.001237 | 0.001234 | 0.001131 |
| pop_back.test | RUN | 0.278870 | 0.831461 | 0.916449 | 0.001253 | 0.001344 | 0.001125 |
| pop_front.test | RUN | 0.226172 | 0.675491 | 0.750654 | 0.001548 | 0.001331 | 0.001132 |
| push_back.test | RUN | 0.293407 | 0.953617 | 1.003023 | 0.001357 | 0.001421 | 0.001185 |
| push_front.test | RUN | 0.261670 | 0.795660 | 0.854251 | 0.001337 | 0.001330 | 0.001191 |
| remove.test | RUN | 0.281030 | 0.910883 | 1.022117 | 0.001196 | 0.001469 | 0.001175 |
| remove_if.test | RUN | 0.253700 | 0.764435 | 0.860526 | 0.001252 | 0.001303 | 0.001100 |
| replace.test | RUN | 0.237316 | 0.753486 | 0.802935 | 0.001360 | 0.001525 | 0.001040 |
| replace_if.test | RUN | 0.239519 | 0.746663 | 0.788165 | 0.001403 | 0.001591 | 0.001166 |
| reverse_fold.test | RUN | 0.372783 | 1.018702 | 1.339019 | 0.001286 | 0.001362 | 0.001232 |
| reverse_iter_fold.test | RUN | 0.379611 | 1.046615 | 1.406570 | 0.000928 | 0.001274 | 0.001033 |
| reverse.test | RUN | 0.240565 | 0.755551 | 0.799596 | 0.001307 | 0.001448 | 0.001053 |
| segmented_for_each.test | RUN | 0.403606 | 1.409762 | 1.660346 | 0.001273 | 0.001351 | 0.001225 |
| segmented_find.test | RUN | 0.248658 | 0.747865 | 0.925229 | 0.001194 | 0.001210 | 0.001175 |
| segmented_find_if.test | RUN | 0.258643 | 0.748599 | 0.920158 | 0.001258 | 0.001219 | 0.001246 |
| segmented_fold.test | RUN | 0.317661 | 0.986819 | 1.154974 | 0.001414 | 0.001434 | 0.001262 |
| transform.test | RUN | 0.256238 | 0.801999 | 0.856133 | 0.001260 | 0.001278 | 0.001354 |
| join.test | RUN | 0.193475 | 0.476634 | 0.595533 | 0.001188 | 0.001290 | 0.001262 |
| zip.test | RUN | 0.327597 | 0.893951 | 1.120510 | 0.001294 | 0.001431 | 0.001267 |
| zip2.test | RUN | 0.312638 | 0.856319 | 1.069151 | 0.001339 | 0.001311 | 0.001150 |
| zip_ignore.test | RUN | 0.238120 | 0.612426 | 0.719857 | 0.001251 | 0.001265 | 0.000985 |
| flatten.test | RUN | 0.226759 | 0.662843 | 0.739487 | 0.001164 | 0.001260 | 0.001216 |
| ticket-5490.test | COMPILE | 0.119858 | 0.286495 | 0.337798 | — | — | — |
| as_deque.test | RUN | 0.228480 | 0.633724 | 0.776286 | 0.001223 | 0.001409 | 0.001214 |
| as_list.test | RUN | 0.259803 | 0.788481 | 0.829712 | 0.001236 | 0.001325 | 0.001143 |
| as_map.test | RUN | 0.256740 | 0.765163 | 0.845722 | 0.001089 | 0.001420 | 0.001014 |
| as_map_assoc.test | RUN | 0.245422 | 0.713909 | 0.794255 | 0.000979 | 0.001467 | 0.001195 |
| as_set.test | RUN | 0.291696 | 0.902706 | 0.982894 | 0.001140 | 0.001329 | 0.001107 |
| as_vector.test | RUN | 0.261494 | 0.815218 | 0.872771 | 0.001180 | 0.001419 | 0.001133 |
| boost_tuple.test | RUN | 0.262985 | 0.780073 | 0.848802 | 0.001059 | 0.001241 | 0.001130 |
| boost_tuple_iterator.test | RUN | 0.175974 | 0.450389 | 0.511739 | 0.001182 | 0.001261 | 0.001102 |
| cons.test | RUN | 0.328862 | 0.885740 | 1.010065 | 0.001105 | 0.001224 | 0.001136 |
| convert_boost_tuple.test | RUN | 0.206107 | 0.677027 | 0.670035 | 0.001280 | 0.001230 | 0.001273 |
| convert_deque.test | RUN | 0.206794 | 0.681297 | 0.668631 | 0.001277 | 0.001515 | 0.001107 |
| convert_list.test | RUN | 0.206745 | 0.685952 | 0.681934 | 0.001198 | 0.001238 | 0.001200 |
| convert_std_pair.test | RUN | 0.216090 | 0.688433 | 0.688558 | 0.001257 | 0.001317 | 0.001164 |
| convert_std_tuple.test | RUN | 0.207613 | 0.668606 | 0.659808 | 0.001150 | 0.001400 | 0.001088 |
| convert_vector.test | RUN | 0.205945 | 0.674006 | 0.666538 | 0.000952 | 0.001228 | 0.001142 |
| filter_view.test | RUN | 0.246405 | 0.701222 | 0.780132 | 0.001183 | 0.001192 | 0.001163 |
| hash.test | RUN | 0.244491 | 0.633558 | 0.744689 | 0.001474 | 0.001310 | 0.001174 |
| io.test | RUN | 0.275593 | 0.924667 | 0.927890 | 0.001024 | 0.001525 | 0.001255 |
| iterator_range.test | RUN | 0.236274 | 0.671487 | 0.746907 | 0.001185 | 0.001331 | 0.001074 |
| joint_view.test | RUN | 0.320172 | 1.140675 | 1.173459 | 0.001310 | 0.001347 | 0.001240 |
| list_comparison.test | RUN | 0.179168 | 0.464771 | 0.569894 | 0.001216 | 0.001191 | 0.001116 |
| list_construction.test | RUN | 0.178028 | 0.452768 | 0.523882 | 0.001154 | 0.001275 | 0.001123 |
| list_copy.test | RUN | 0.258743 | 0.837801 | 0.932488 | 0.001170 | 0.001104 | 0.001299 |
| list_iterator.test | RUN | 0.175665 | 0.446515 | 0.538551 | 0.001159 | 0.001270 | 0.001145 |
| list_hash.test | RUN | 0.242114 | 0.938271 | 0.754692 | 0.001354 | 0.001265 | 0.001091 |
| list_make.test | RUN | 0.188618 | 0.499508 | 0.574644 | 0.001191 | 0.001297 | 0.001138 |
| list_misc.test | RUN | 0.239389 | 0.595080 | 0.712295 | 0.001140 | 0.001308 | 0.001249 |
| list_mutate.test | RUN | 0.170372 | 0.389436 | 0.473743 | 0.001270 | 0.001212 | 0.001179 |
| list_nest.test | RUN | 0.326651 | 1.158925 | 1.299228 | 0.001038 | 0.001214 | 0.001065 |
| list_tie.test | RUN | 0.176291 | 0.445466 | 0.528701 | 0.001339 | 0.001454 | 0.001237 |
| list_value_at.test | RUN | 0.168880 | 0.422944 | 0.512998 | 0.001348 | 0.001256 | 0.001106 |
| deque_comparison.test | RUN | 0.177737 | 0.474716 | 0.536129 | 0.001172 | 0.001350 | 0.001082 |
| deque_construction.test | RUN | 0.180329 | 0.445123 | 0.548188 | 0.001259 | 0.001395 | 0.001138 |
| deque_copy.test | RUN | 0.260855 | 0.771692 | 0.875730 | 0.001150 | 0.001217 | 0.001226 |
| deque_iterator.test | RUN | 0.177705 | 0.468688 | 0.520228 | 0.001366 | 0.001205 | 0.001149 |
| deque_hash.test | RUN | 0.241718 | 0.894649 | 0.776440 | 0.001207 | 0.001362 | 0.001276 |
| deque_is_constructible.test | COMPILE | 0.095939 | 0.202912 | 0.244207 | — | — | — |
| deque_make.test | RUN | 0.182130 | 0.472993 | 0.559573 | 0.001377 | 0.001358 | 0.001104 |
| deque_misc.test | RUN | 0.233072 | 0.594418 | 0.688997 | 0.001214 | 0.001208 | 0.001156 |
| deque_move.test | RUN | 0.183844 | 0.492082 | 0.538024 | 0.001308 | 0.001184 | 0.001197 |
| deque_mutate.test | RUN | 0.161123 | 0.394390 | 0.475710 | 0.001054 | 0.001298 | 0.001089 |
| deque_nest.test | RUN | 0.486916 | 1.855894 | 2.093589 | 0.001242 | 0.001303 | 0.000991 |
| deque_tie.test | RUN | 0.168532 | 0.431253 | 0.503831 | 0.001191 | 0.001330 | 0.001076 |
| deque_value_at.test | RUN | 0.168715 | 0.406768 | 0.485513 | 0.001071 | 0.001252 | 0.001064 |
| front_extended_deque.test | RUN | 0.240877 | 0.590796 | 0.722370 | 0.001278 | 0.001496 | 0.001274 |
| back_extended_deque.test | RUN | 0.243171 | 0.598616 | 0.761166 | 0.001273 | 0.001377 | 0.001152 |
| make_list.test | RUN | 0.188205 | 0.503414 | 0.570841 | 0.001399 | 0.001363 | 0.001254 |
| make_vector.test | RUN | 0.191239 | 0.479870 | 0.550883 | 0.001183 | 0.001312 | 0.001179 |
| map.test | RUN | 0.265060 | 0.763248 | 0.822779 | 0.001150 | 0.001382 | 0.001148 |
| map_comparison.test | RUN | 0.185332 | 0.474731 | 0.547930 | 0.001362 | 0.001482 | 0.001219 |
| map_construction.test | RUN | 0.185128 | 0.457181 | 0.548625 | 0.001176 | 0.001429 | 0.001089 |
| map_copy.test | RUN | 0.222218 | 0.591575 | 0.669612 | 0.001149 | 0.001430 | 0.001233 |
| map_misc.test | RUN | 0.232006 | 0.591795 | 0.686639 | 0.001319 | 0.001329 | 0.001098 |
| map_move.test | RUN | 0.187036 | 0.505425 | 0.550919 | 0.001140 | 0.001453 | 0.001066 |
| map_mutate.test | RUN | 0.164868 | 0.391605 | 0.478302 | 0.001138 | 0.001177 | 0.001116 |
| map_tie.test | RUN | 0.167996 | 0.399655 | 0.477078 | 0.001151 | 0.001272 | 0.001104 |
| nil.test | RUN | 0.116798 | 0.277767 | 0.331937 | 0.001343 | 0.001421 | 0.001101 |
| nview.test | RUN | 0.233347 | 0.578973 | 0.710138 | 0.001138 | 0.001426 | 0.001299 |
| reverse_view.test | RUN | 0.316746 | 0.988400 | 1.039662 | 0.001305 | 0.001287 | 0.001210 |
| segmented_iterator_range.test | RUN | 0.354085 | 1.164279 | 1.275805 | 0.001348 | 0.001389 | 0.001146 |
| set.test | RUN | 0.225379 | 0.649153 | 0.725470 | 0.001327 | 0.001385 | 0.001143 |
| single_view.test | RUN | 0.209427 | 0.593417 | 0.661934 | 0.001273 | 0.001372 | 0.001096 |
| std_pair.test | RUN | 0.266456 | 0.766899 | 0.863181 | 0.001165 | 0.001377 | 0.001213 |
| boost_array.test | RUN | 0.214693 | 0.522644 | 0.623972 | 0.001289 | 0.001246 | 0.001117 |
| array.test | RUN | 0.208332 | 0.531724 | 0.614818 | 0.001239 | 0.001378 | 0.001138 |
| std_array.test | RUN | 0.220477 | 0.510453 | 0.637603 | 0.001143 | 0.001257 | 0.001141 |
| tuple_comparison.test | RUN | 0.189340 | 0.495582 | 0.581526 | 0.001144 | 0.001268 | 0.001225 |
| tuple_construction.test | RUN | 0.199852 | 0.495658 | 0.586821 | 0.001119 | 0.001249 | 0.001108 |
| tuple_conversion.test | RUN | 0.412805 | 1.554027 | 1.938492 | 0.001121 | 0.001421 | 0.001102 |
| tuple_copy.test | RUN | 0.287766 | 0.898328 | 1.023565 | 0.001246 | 0.001422 | 0.001001 |
| tuple_element.test | RUN | 0.180471 | 0.428446 | 0.544633 | 0.001142 | 0.001365 | 0.001176 |
| tuple_make.test | RUN | 0.201179 | 0.507689 | 0.609615 | 0.001177 | 0.001336 | 0.001150 |
| tuple_misc.test | RUN | 0.249432 | 0.618053 | 0.788182 | 0.001184 | 0.001176 | 0.001174 |
| tuple_mutate.test | RUN | 0.176034 | 0.419624 | 0.510922 | 0.001217 | 0.001295 | 0.001245 |
| tuple_nest.test | RUN | 0.681189 | 3.189562 | 3.676895 | 0.001348 | 0.001261 | 0.001231 |
| tuple_hash.test | RUN | 0.252834 | 0.942693 | 0.770677 | 0.001205 | 0.001328 | 0.001198 |
| tuple_tie.test | RUN | 0.186688 | 0.458228 | 0.570455 | 0.001306 | 0.001265 | 0.001126 |
| tuple_traits__maybe_variadic.test | RUN | 0.201487 | 0.563801 | 0.593312 | 0.001228 | 0.001264 | 0.001184 |
| tuple_traits__no_variadic.test | RUN | 0.223807 | 0.594335 | 0.650918 | 0.001258 | 0.001218 | 0.001251 |
| transform_view.test | RUN | 0.307861 | 0.969344 | 1.038461 | 0.001320 | 0.001259 | 0.001276 |
| identity_view.test | RUN | 0.290871 | 0.897500 | 0.969771 | 0.001196 | 0.001356 | 0.000885 |
| vector_comparison.test | RUN | 0.179701 | 0.464944 | 0.584918 | 0.001237 | 0.001183 | 0.001125 |
| vector_construction.test | RUN | 0.183434 | 0.441649 | 0.526649 | 0.001054 | 0.001368 | 0.001316 |
| vector_conversion.test | RUN | 0.494379 | 2.030308 | 2.532344 | 0.001338 | 0.001462 | 0.001330 |
| vector_copy.test | RUN | 0.274061 | 0.860717 | 1.001125 | 0.001124 | 0.001416 | 0.001111 |
| vector_iterator.test | RUN | 0.174084 | 0.473330 | 0.551369 | 0.001204 | 0.001100 | 0.001114 |
| vector_make.test | RUN | 0.184225 | 0.476670 | 0.571736 | 0.001131 | 0.001250 | 0.001348 |
| vector_misc.test | RUN | 0.234429 | 0.591583 | 0.698695 | 0.001102 | 0.001393 | 0.001340 |
| vector_move.test | RUN | 0.186435 | 0.500661 | 0.545329 | 0.001215 | 0.001361 | 0.001243 |
| vector_mutate.test | RUN | 0.161481 | 0.396931 | 0.538578 | 0.001368 | 0.001270 | 0.001104 |
| vector_n.test | RUN | 0.204147 | 0.496447 | 0.637505 | 0.001357 | 0.001400 | 0.001213 |
| vector_nest.test | RUN | 0.709754 | 3.407469 | 3.736079 | 0.001240 | 0.001410 | 0.001312 |
| vector_hash.test | RUN | 0.239865 | 0.902637 | 0.749203 | 0.001172 | 0.001208 | 0.001249 |
| vector_tie.test | RUN | 0.176060 | 0.443589 | 0.536290 | 0.001298 | 0.001479 | 0.001290 |
| vector_traits__maybe_variadic.test | RUN | 0.190604 | 0.491603 | 0.562845 | 0.001204 | 0.001288 | 0.001212 |
| vector_traits__no_variadic.test | RUN | 0.201691 | 0.552724 | 0.569244 | 0.001269 | 0.001214 | 0.001196 |
| vector_value_at.test | RUN | 0.167017 | 0.403077 | 0.514842 | 0.001212 | 0.001205 | 0.001086 |
| zip_view.test | RUN | 0.343512 | 0.988618 | 1.279171 | 0.001233 | 0.001117 | 0.001301 |
| zip_view2.test | RUN | 0.279188 | 0.768423 | 0.994870 | 0.001124 | 0.001209 | 0.001192 |
| zip_view_ignore.test | RUN | 0.265617 | 0.705163 | 0.853279 | 0.001103 | 0.001279 | 0.001114 |
| repetitive_view.test | RUN | 0.442265 | 1.276841 | 1.636036 | 0.001326 | 0.001341 | 0.001146 |
| deduce_sequence.test | RUN | 0.214653 | 0.544945 | 0.645195 | 0.001170 | 0.001280 | 0.001211 |
| adapt_adt_named.test | RUN | 0.259098 | 0.773745 | 0.874994 | 0.001162 | 0.001358 | 0.001211 |
| adapt_adt_named_empty.test | RUN | 0.228548 | 0.615690 | 0.701415 | 0.001215 | 0.001495 | 0.001300 |
| adapt_adt.test | RUN | 0.296038 | 1.020197 | 1.011508 | 0.001306 | 0.001300 | 0.001153 |
| adapt_adt_empty.test | RUN | 0.222457 | 0.619379 | 0.691579 | 0.001380 | 0.001475 | 0.001112 |
| adapt_assoc_adt_named.test | RUN | 0.285870 | 0.821869 | 0.911858 | 0.001284 | 0.001226 | 0.001182 |
| adapt_assoc_adt_named_empty.test | RUN | 0.228949 | 0.612473 | 0.688204 | 0.001137 | 0.001079 | 0.001189 |
| adapt_assoc_adt.test | RUN | 0.290619 | 0.832693 | 0.947365 | 0.001122 | 0.001282 | 0.001133 |
| adapt_assoc_adt_empty.test | RUN | 0.221731 | 0.612701 | 0.695106 | 0.001249 | 0.001227 | 0.001213 |
| adapt_assoc_struct_named.test | RUN | 0.286585 | 0.801335 | 0.873629 | 0.001257 | 0.001305 | 0.001057 |
| adapt_assoc_struct_named_empty.test | RUN | 0.220771 | 0.621411 | 0.685422 | 0.001181 | 0.001320 | 0.001142 |
| adapt_assoc_struct.test | RUN | 0.257921 | 0.743136 | 0.826184 | 0.001285 | 0.001380 | 0.001170 |
| adapt_assoc_struct_empty.test | RUN | 0.217948 | 0.611273 | 0.688726 | 0.001081 | 0.001378 | 0.001111 |
| adapt_assoc_tpl_adt.test | RUN | 0.304894 | 0.874579 | 0.998563 | 0.001195 | 0.001430 | 0.001152 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.228978 | 0.620242 | 0.682697 | 0.001408 | 0.001329 | 0.001094 |
| adapt_assoc_tpl_struct.test | RUN | 0.250062 | 0.728554 | 0.812975 | 0.001314 | 0.001374 | 0.001174 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.225400 | 0.617096 | 0.688718 | 0.001315 | 0.001464 | 0.001187 |
| adapt_struct_named.test | RUN | 0.253737 | 0.750462 | 0.818292 | 0.001199 | 0.001188 | 0.001192 |
| adapt_struct_named_empty.test | RUN | 0.222736 | 0.621992 | 0.684656 | 0.001140 | 0.001378 | 0.001343 |
| adapt_struct.test | RUN | 0.283444 | 0.854212 | 0.926120 | 0.001207 | 0.001371 | 0.001200 |
| adapt_struct_empty.test | RUN | 0.222185 | 0.608420 | 0.691466 | 0.001404 | 0.001456 | 0.001172 |
| adapt_tpl_adt.test | RUN | 0.296380 | 0.998266 | 0.977338 | 0.001282 | 0.001439 | 0.001217 |
| adapt_tpl_adt_empty.test | RUN | 0.227772 | 0.620478 | 0.689009 | 0.001435 | 0.001335 | 0.001180 |
| adapt_tpl_struct.test | RUN | 0.231440 | 0.682990 | 0.774252 | 0.001432 | 0.001270 | 0.001193 |
| adapt_tpl_struct_empty.test | RUN | 0.221584 | 0.623917 | 0.690670 | 0.001167 | 0.001490 | 0.001127 |
| adt_attribute_proxy.test | RUN | 0.247546 | 0.609573 | 0.729860 | 0.001307 | 0.001315 | 0.000844 |
| define_struct.test | RUN | 0.306721 | 0.859829 | 0.963455 | 0.001343 | 0.001225 | 0.001126 |
| define_struct_empty.test | RUN | 0.264395 | 0.705738 | 0.801091 | 0.001132 | 0.001133 | 0.001313 |
| define_struct_move.test | RUN | 0.168064 | 0.380188 | 0.463458 | 0.001227 | 0.001239 | 0.000943 |
| define_struct_inline.test | RUN | 0.324430 | 1.023615 | 1.106003 | 0.001380 | 0.001240 | 0.001198 |
| define_struct_inline_empty.test | RUN | 0.262639 | 0.720709 | 0.799190 | 0.001177 | 0.001243 | 0.001269 |
| define_struct_inline_move.test | RUN | 0.174055 | 0.386650 | 0.481507 | 0.001052 | 0.001362 | 0.001288 |
| define_assoc_struct.test | RUN | 0.298090 | 0.807840 | 0.933610 | 0.001167 | 0.001406 | 0.001249 |
| define_assoc_struct_empty.test | RUN | 0.261328 | 0.705122 | 0.803150 | 0.001371 | 0.001366 | 0.001195 |
| define_assoc_struct_move.test | RUN | 0.168933 | 0.390537 | 0.481407 | 0.001148 | 0.001370 | 0.001292 |
| define_tpl_struct.test | RUN | 0.295716 | 0.815186 | 0.928830 | 0.001252 | 0.001354 | 0.001115 |
| define_tpl_struct_empty.test | RUN | 0.265118 | 0.693145 | 0.792189 | 0.001128 | 0.001255 | 0.001090 |
| define_tpl_struct_move.test | RUN | 0.175466 | 0.402592 | 0.473517 | 0.001169 | 0.001376 | 0.001106 |
| define_tpl_struct_inline.test | RUN | 0.305078 | 0.950319 | 1.019684 | 0.001199 | 0.001356 | 0.001197 |
| define_tpl_struct_inline_empty.test | RUN | 0.267645 | 0.714723 | 0.798476 | 0.001161 | 0.001282 | 0.001137 |
| define_tpl_struct_inline_move.test | RUN | 0.170764 | 0.380881 | 0.477311 | 0.001193 | 0.001399 | 0.001140 |
| define_assoc_tpl_struct.test | RUN | 0.296692 | 0.806710 | 0.966709 | 0.001344 | 0.001356 | 0.001200 |
| define_assoc_tpl_struct_empty.test | RUN | 0.262607 | 0.700821 | 0.795668 | 0.001164 | 0.001340 | 0.001171 |
| define_assoc_tpl_struct_move.test | RUN | 0.169137 | 0.394963 | 0.481593 | 0.001167 | 0.001240 | 0.001255 |
| std_tuple.test | RUN | 0.179091 | 0.436871 | 0.531292 | 0.000799 | 0.001170 | 0.001238 |
| std_tuple_iterator.test | RUN | 0.177754 | 0.469908 | 0.533802 | 0.001288 | 0.001264 | 0.001132 |
| ref_vector.test | RUN | 0.197795 | 0.468702 | 0.569585 | 0.001324 | 0.001436 | 0.001174 |
| flatten_view.test | RUN | 0.209885 | 0.585277 | 0.684946 | 0.001121 | 0.001213 | 0.001050 |
| github-159.test | COMPILE | 0.097818 | 0.213006 | 0.255088 | — | — | — |
| github-176.test | RUN | 0.197755 | 0.518724 | 0.564820 | 0.001152 | 0.001388 | 0.001104 |
| size.test | COMPILE | 0.167912 | 0.367652 | 0.456676 | — | — | — |
| fused.test | RUN | 0.229784 | 0.553072 | 0.668383 | 0.001238 | 0.001187 | 0.001287 |
| fused_function_object.test | RUN | 0.173864 | 0.420824 | 0.509261 | 0.001381 | 0.001124 | 0.001210 |
| fused_procedure.test | RUN | 0.223788 | 0.537926 | 0.631317 | 0.001410 | 0.001176 | 0.001221 |
| unfused.test | RUN | 0.175915 | 0.429555 | 0.517909 | 0.001104 | 0.001286 | 0.001087 |
| unfused_typed.test | RUN | 0.183119 | 0.464947 | 0.543752 | 0.001288 | 0.001207 | 0.001169 |
| make_fused.test | RUN | 0.229516 | 0.550256 | 0.663338 | 0.001191 | 0.001177 | 0.001139 |
| make_fused_function_object.test | RUN | 0.174845 | 0.427617 | 0.510633 | 0.000920 | 0.001200 | 0.001100 |
| make_fused_procedure.test | RUN | 0.230866 | 0.530250 | 0.637859 | 0.001150 | 0.001245 | 0.001115 |
| make_unfused.test | RUN | 0.174777 | 0.428273 | 0.511254 | 0.001219 | 0.001233 | 0.001329 |
| invoke.test | RUN | 0.457485 | 1.565087 | 1.788539 | 0.001280 | 0.001216 | 0.001183 |
| invoke_function_object.test | RUN | 0.219632 | 0.559591 | 0.663069 | 0.001255 | 0.001272 | 0.001170 |
| invoke_procedure.test | RUN | 0.363466 | 1.157270 | 1.329696 | 0.001057 | 0.001119 | 0.001186 |
| swap.test | RUN | 0.270443 | 0.682734 | 0.849391 | 0.001158 | 0.001159 | 0.001258 |
| is_sequence.test | COMPILE | 0.043822 | 0.096089 | 0.105937 | — | — | — |
| is_view.test | COMPILE | 0.044140 | 0.097183 | 0.105342 | — | — | — |
| pair_deque.test | COMPILE | 0.097470 | 0.218480 | 0.272442 | — | — | — |
| pair_list.test | COMPILE | 0.094367 | 0.216911 | 0.267413 | — | — | — |
| pair_map.test | COMPILE | 0.098780 | 0.227628 | 0.255389 | — | — | — |
| pair_set.test | COMPILE | 0.102107 | 0.229690 | 0.260381 | — | — | — |
| pair_vector.test | COMPILE | 0.092826 | 0.223298 | 0.249273 | — | — | — |
| pair_nest.test | COMPILE | 0.040931 | 0.089444 | 0.099637 | — | — | — |
| index_sequence.test | COMPILE | 0.032931 | 0.062596 | 0.074466 | — | — | — |
| and.test | COMPILE | 0.026102 | 0.047724 | 0.051972 | — | — | — |
| tag_of.test | COMPILE | 0.043679 | 0.092447 | 0.096656 | — | — | — |
| unused.test | COMPILE | 0.024241 | 0.060601 | 0.064346 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.042243 | 0.084758 | 0.102710 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.028059 | 0.084086 | 0.085486 | — | — | — |
| quick.test | RUN | 0.129049 | 0.326752 | 0.340741 | 0.000382 | 0.000871 | 0.000808 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.003× | 1.001×, 1.005× | 0.994× |
| clang | 1.000× | 1.004×, 0.997× | 1.006× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52910826791).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.000784s | 0.000797s | 0.000811s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.000820s | 0.000803s | 0.000814s | byte equality observed |
| adapt_adt_named.test | 10 | 0.000811s | 0.000830s | 0.000787s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.000789s | 0.000809s | 0.000793s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.000810s | 0.000830s | 0.000798s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.000781s | 0.000788s | 0.000807s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.000801s | 0.000785s | 0.000808s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.000791s | 0.000805s | 0.000792s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.000799s | 0.000809s | 0.000793s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.000784s | 0.000827s | 0.000793s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.000833s | 0.000799s | 0.000806s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.000806s | 0.000807s | 0.000810s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.000809s | 0.000789s | 0.000813s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.000799s | 0.000821s | 0.000822s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.000814s | 0.000777s | 0.000796s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.000791s | 0.000817s | 0.000787s | byte equality observed |
| adapt_struct.test | 10 | 0.000792s | 0.000837s | 0.000811s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.000787s | 0.000818s | 0.000803s | byte equality observed |
| adapt_struct_named.test | 10 | 0.000816s | 0.000828s | 0.000787s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.000807s | 0.000817s | 0.000799s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.000806s | 0.000812s | 0.000810s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.000795s | 0.000820s | 0.000801s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.000799s | 0.000782s | 0.000790s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.000787s | 0.000819s | 0.000796s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.000788s | 0.000759s | 0.000775s | byte equality observed |
| all.test | 10 | 0.000783s | 0.000798s | 0.000777s | byte equality observed |
| any.test | 10 | 0.000776s | 0.000792s | 0.000773s | byte equality observed |
| array.test | 10 | 0.000804s | 0.000807s | 0.000782s | byte equality observed |
| as_deque.test | 10 | 0.000774s | 0.000810s | 0.000810s | byte equality observed |
| as_list.test | 10 | 0.000808s | 0.000858s | 0.000793s | byte equality observed |
| as_map.test | 10 | 0.000797s | 0.000841s | 0.000794s | byte equality observed |
| as_map_assoc.test | 10 | 0.000794s | 0.000832s | 0.000776s | byte equality observed |
| as_set.test | 10 | 0.000829s | 0.000816s | 0.000821s | byte equality observed |
| as_vector.test | 10 | 0.000834s | 0.000804s | 0.000843s | byte equality observed |
| back_extended_deque.test | 10 | 0.000799s | 0.000765s | 0.000809s | byte equality observed |
| boost_array.test | 10 | 0.000793s | 0.000762s | 0.000810s | byte equality observed |
| boost_tuple.test | 10 | 0.000779s | 0.000795s | 0.000783s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.000772s | 0.000785s | 0.000768s | byte equality observed |
| clear.test | 10 | 0.000781s | 0.000806s | 0.000797s | byte equality observed |
| cons.test | 10 | 0.000818s | 0.000799s | 0.000817s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.000774s | 0.000789s | 0.000763s | byte equality observed |
| convert_deque.test | 10 | 0.000809s | 0.000812s | 0.000790s | byte equality observed |
| convert_list.test | 10 | 0.000819s | 0.000812s | 0.000788s | byte equality observed |
| convert_std_pair.test | 10 | 0.000786s | 0.000803s | 0.000775s | byte equality observed |
| convert_std_tuple.test | 10 | 0.000797s | 0.000791s | 0.000808s | byte equality observed |
| convert_vector.test | 10 | 0.000802s | 0.000783s | 0.000807s | byte equality observed |
| copy.test | 10 | 0.000783s | 0.000804s | 0.000795s | byte equality observed |
| count.test | 10 | 0.000796s | 0.000766s | 0.000788s | byte equality observed |
| count_if.test | 10 | 0.000802s | 0.000785s | 0.000757s | byte equality observed |
| deduce_sequence.test | 10 | 0.000777s | 0.000788s | 0.000769s | byte equality observed |
| define_assoc_struct.test | 10 | 0.000805s | 0.000818s | 0.000793s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.000813s | 0.000812s | 0.000765s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.000820s | 0.000787s | 0.000790s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.000836s | 0.000830s | 0.000790s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.000810s | 0.000768s | 0.000811s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.000797s | 0.000823s | 0.000771s | byte equality observed |
| define_struct.test | 10 | 0.000815s | 0.000819s | 0.000804s | byte equality observed |
| define_struct_empty.test | 10 | 0.000815s | 0.000771s | 0.000833s | byte equality observed |
| define_struct_inline.test | 10 | 0.000787s | 0.000806s | 0.000826s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.000784s | 0.000802s | 0.000832s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.000776s | 0.000822s | 0.000804s | byte equality observed |
| define_struct_move.test | 10 | 0.000805s | 0.000796s | 0.000789s | byte equality observed |
| define_tpl_struct.test | 10 | 0.000811s | 0.000807s | 0.000806s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.000795s | 0.000794s | 0.000781s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.000820s | 0.000800s | 0.000782s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.000825s | 0.000776s | 0.000790s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.000798s | 0.000796s | 0.000763s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.000800s | 0.000781s | 0.000777s | byte equality observed |
| deque_comparison.test | 10 | 0.000770s | 0.000798s | 0.000771s | byte equality observed |
| deque_construction.test | 10 | 0.000784s | 0.000825s | 0.000782s | byte equality observed |
| deque_copy.test | 10 | 0.000803s | 0.000795s | 0.000779s | byte equality observed |
| deque_hash.test | 10 | 0.000813s | 0.000774s | 0.000804s | byte equality observed |
| deque_iterator.test | 10 | 0.000803s | 0.000772s | 0.000818s | byte equality observed |
| deque_make.test | 10 | 0.000834s | 0.000773s | 0.000789s | byte equality observed |
| deque_misc.test | 10 | 0.000766s | 0.000792s | 0.000808s | byte equality observed |
| deque_move.test | 10 | 0.000803s | 0.000799s | 0.000810s | byte equality observed |
| deque_mutate.test | 10 | 0.000773s | 0.000795s | 0.000786s | byte equality observed |
| deque_nest.test | 10 | 0.000793s | 0.000784s | 0.000796s | byte equality observed |
| deque_tie.test | 10 | 0.000771s | 0.000774s | 0.000782s | byte equality observed |
| deque_value_at.test | 10 | 0.000782s | 0.000817s | 0.000811s | byte equality observed |
| erase.test | 10 | 0.000797s | 0.000793s | 0.000834s | byte equality observed |
| erase_key.test | 10 | 0.000812s | 0.000844s | 0.000808s | byte equality observed |
| filter.test | 10 | 0.000786s | 0.000794s | 0.000799s | byte equality observed |
| filter_if.test | 10 | 0.000803s | 0.000819s | 0.000820s | byte equality observed |
| filter_view.test | 10 | 0.000791s | 0.000819s | 0.000829s | byte equality observed |
| find.test | 10 | 0.000803s | 0.000826s | 0.000826s | byte equality observed |
| find_if.test | 10 | 0.000793s | 0.000821s | 0.000794s | byte equality observed |
| flatten.test | 10 | 0.000805s | 0.000806s | 0.000798s | byte equality observed |
| flatten_view.test | 10 | 0.000783s | 0.000815s | 0.000815s | byte equality observed |
| fold.test | 10 | 0.000787s | 0.000798s | 0.000806s | byte equality observed |
| for_each.test | 10 | 0.000814s | 0.000816s | 0.000801s | byte equality observed |
| front_extended_deque.test | 10 | 0.000802s | 0.000794s | 0.000761s | byte equality observed |
| fused.test | 10 | 0.000775s | 0.000787s | 0.000809s | byte equality observed |
| fused_function_object.test | 10 | 0.000785s | 0.000740s | 0.000788s | byte equality observed |
| fused_procedure.test | 10 | 0.000773s | 0.000786s | 0.000788s | byte equality observed |
| github-176.test | 10 | 0.000790s | 0.000761s | 0.000774s | byte equality observed |
| hash.test | 10 | 0.000790s | 0.000800s | 0.000795s | byte equality observed |
| identity_view.test | 10 | 0.000806s | 0.000822s | 0.000797s | byte equality observed |
| insert.test | 10 | 0.000818s | 0.000791s | 0.000810s | byte equality observed |
| insert_range.test | 10 | 0.000829s | 0.000827s | 0.000785s | byte equality observed |
| invoke.test | 10 | 0.000816s | 0.000822s | 0.000776s | byte equality observed |
| invoke_function_object.test | 10 | 0.000777s | 0.000779s | 0.000774s | byte equality observed |
| invoke_procedure.test | 10 | 0.000775s | 0.000782s | 0.000828s | byte equality observed |
| io.test | 10 | 0.000866s | 0.000873s | 0.000869s | byte equality observed |
| iter_fold.test | 10 | 0.000771s | 0.000780s | 0.000812s | byte equality observed |
| iterator_range.test | 10 | 0.000808s | 0.000787s | 0.000788s | byte equality observed |
| join.test | 10 | 0.000794s | 0.000787s | 0.000767s | byte equality observed |
| joint_view.test | 10 | 0.000824s | 0.000822s | 0.000837s | byte equality observed |
| list_comparison.test | 10 | 0.000776s | 0.000782s | 0.000794s | byte equality observed |
| list_construction.test | 10 | 0.000798s | 0.000798s | 0.000780s | byte equality observed |
| list_copy.test | 10 | 0.000796s | 0.000805s | 0.000820s | byte equality observed |
| list_hash.test | 10 | 0.000792s | 0.000823s | 0.000809s | byte equality observed |
| list_iterator.test | 10 | 0.000795s | 0.000806s | 0.000820s | byte equality observed |
| list_make.test | 10 | 0.000813s | 0.000786s | 0.000807s | byte equality observed |
| list_misc.test | 10 | 0.000785s | 0.000811s | 0.000769s | byte equality observed |
| list_mutate.test | 10 | 0.000775s | 0.000817s | 0.000801s | byte equality observed |
| list_nest.test | 10 | 0.000773s | 0.000820s | 0.000817s | byte equality observed |
| list_tie.test | 10 | 0.000799s | 0.000812s | 0.000777s | byte equality observed |
| list_value_at.test | 10 | 0.000819s | 0.000790s | 0.000795s | byte equality observed |
| make_fused.test | 10 | 0.000809s | 0.000791s | 0.000770s | byte equality observed |
| make_fused_function_object.test | 10 | 0.000798s | 0.000782s | 0.000761s | byte equality observed |
| make_fused_procedure.test | 10 | 0.000779s | 0.000806s | 0.000755s | byte equality observed |
| make_list.test | 10 | 0.000786s | 0.000794s | 0.000767s | byte equality observed |
| make_unfused.test | 10 | 0.000761s | 0.000791s | 0.000794s | byte equality observed |
| make_vector.test | 10 | 0.000797s | 0.000795s | 0.000756s | byte equality observed |
| map.test | 10 | 0.000797s | 0.000782s | 0.000806s | byte equality observed |
| map_comparison.test | 10 | 0.000783s | 0.000812s | 0.000786s | byte equality observed |
| map_construction.test | 10 | 0.000790s | 0.000769s | 0.000774s | byte equality observed |
| map_copy.test | 10 | 0.000780s | 0.000786s | 0.000810s | byte equality observed |
| map_misc.test | 10 | 0.000793s | 0.000803s | 0.000802s | byte equality observed |
| map_move.test | 10 | 0.000807s | 0.000770s | 0.000798s | byte equality observed |
| map_mutate.test | 10 | 0.000780s | 0.000769s | 0.000792s | byte equality observed |
| map_tie.test | 10 | 0.000792s | 0.000792s | 0.000788s | byte equality observed |
| move.test | 10 | 0.000808s | 0.000808s | 0.000787s | byte equality observed |
| nil.test | 10 | 0.000802s | 0.000798s | 0.000813s | byte equality observed |
| none.test | 10 | 0.000773s | 0.000787s | 0.000794s | byte equality observed |
| nview.test | 10 | 0.000794s | 0.000791s | 0.000803s | byte equality observed |
| pop_back.test | 10 | 0.000786s | 0.000830s | 0.000806s | byte equality observed |
| pop_front.test | 10 | 0.000803s | 0.000850s | 0.000822s | byte equality observed |
| push_back.test | 10 | 0.000835s | 0.000858s | 0.000803s | byte equality observed |
| push_front.test | 10 | 0.000823s | 0.000821s | 0.000808s | byte equality observed |
| quick.test | 10 | 0.000364s | 0.000762s | 0.000764s | byte equality observed |
| ref_vector.test | 10 | 0.000775s | 0.000807s | 0.000820s | byte equality observed |
| remove.test | 10 | 0.000815s | 0.000833s | 0.000812s | byte equality observed |
| remove_if.test | 10 | 0.000808s | 0.000837s | 0.000811s | byte equality observed |
| repetitive_view.test | 10 | 0.000782s | 0.000761s | 0.000758s | byte equality observed |
| replace.test | 10 | 0.000794s | 0.000802s | 0.000812s | byte equality observed |
| replace_if.test | 10 | 0.000800s | 0.000827s | 0.000832s | byte equality observed |
| reverse.test | 10 | 0.000819s | 0.000813s | 0.000813s | byte equality observed |
| reverse_fold.test | 10 | 0.000789s | 0.000791s | 0.000803s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.000801s | 0.000791s | 0.000798s | byte equality observed |
| reverse_view.test | 10 | 0.000823s | 0.000803s | 0.000799s | byte equality observed |
| segmented_find.test | 10 | 0.000786s | 0.000774s | 0.000777s | byte equality observed |
| segmented_find_if.test | 10 | 0.000786s | 0.000797s | 0.000797s | byte equality observed |
| segmented_fold.test | 10 | 0.000831s | 0.000823s | 0.000792s | byte equality observed |
| segmented_for_each.test | 10 | 0.000838s | 0.000820s | 0.000803s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.000823s | 0.000824s | 0.000821s | byte equality observed |
| set.test | 10 | 0.000820s | 0.000821s | 0.000807s | byte equality observed |
| single_view.test | 10 | 0.000801s | 0.000819s | 0.000818s | byte equality observed |
| std_array.test | 10 | 0.000773s | 0.000803s | 0.000773s | byte equality observed |
| std_pair.test | 10 | 0.000804s | 0.000802s | 0.000791s | byte equality observed |
| std_tuple.test | 10 | 0.000783s | 0.000793s | 0.000791s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.000790s | 0.000760s | 0.000810s | byte equality observed |
| swap.test | 10 | 0.000816s | 0.000808s | 0.000794s | byte equality observed |
| transform.test | 10 | 0.000833s | 0.000829s | 0.000815s | byte equality observed |
| transform_view.test | 10 | 0.000859s | 0.000822s | 0.000809s | byte equality observed |
| tuple_comparison.test | 10 | 0.000828s | 0.000804s | 0.000830s | byte equality observed |
| tuple_construction.test | 10 | 0.000829s | 0.000814s | 0.000800s | byte equality observed |
| tuple_conversion.test | 10 | 0.000809s | 0.000809s | 0.000766s | byte equality observed |
| tuple_copy.test | 10 | 0.000805s | 0.000800s | 0.000801s | byte equality observed |
| tuple_element.test | 10 | 0.000802s | 0.000815s | 0.000793s | byte equality observed |
| tuple_hash.test | 10 | 0.000792s | 0.000810s | 0.000804s | byte equality observed |
| tuple_make.test | 10 | 0.000777s | 0.000768s | 0.000781s | byte equality observed |
| tuple_misc.test | 10 | 0.000788s | 0.000797s | 0.000803s | byte equality observed |
| tuple_mutate.test | 10 | 0.000773s | 0.000787s | 0.000766s | byte equality observed |
| tuple_nest.test | 10 | 0.000781s | 0.000806s | 0.000795s | byte equality observed |
| tuple_tie.test | 10 | 0.000798s | 0.000781s | 0.000804s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.000769s | 0.000794s | 0.000820s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.000814s | 0.000789s | 0.000774s | byte equality observed |
| unfused.test | 10 | 0.000802s | 0.000790s | 0.000799s | byte equality observed |
| unfused_typed.test | 10 | 0.000786s | 0.000764s | 0.000808s | byte equality observed |
| vector_comparison.test | 10 | 0.000782s | 0.000769s | 0.000791s | byte equality observed |
| vector_construction.test | 10 | 0.000774s | 0.000773s | 0.000809s | byte equality observed |
| vector_conversion.test | 10 | 0.000810s | 0.000783s | 0.000797s | byte equality observed |
| vector_copy.test | 10 | 0.000805s | 0.000790s | 0.000790s | byte equality observed |
| vector_hash.test | 10 | 0.000811s | 0.000795s | 0.000789s | byte equality observed |
| vector_iterator.test | 10 | 0.000835s | 0.000798s | 0.000785s | byte equality observed |
| vector_make.test | 10 | 0.000801s | 0.000818s | 0.000786s | byte equality observed |
| vector_misc.test | 10 | 0.000776s | 0.000814s | 0.000760s | byte equality observed |
| vector_move.test | 10 | 0.000796s | 0.000818s | 0.000781s | byte equality observed |
| vector_mutate.test | 10 | 0.000770s | 0.000795s | 0.000777s | byte equality observed |
| vector_n.test | 10 | 0.000784s | 0.000800s | 0.000814s | byte equality observed |
| vector_nest.test | 10 | 0.000798s | 0.000800s | 0.000802s | byte equality observed |
| vector_tie.test | 10 | 0.000779s | 0.000814s | 0.000770s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.000766s | 0.000819s | 0.000784s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.000784s | 0.000802s | 0.000781s | byte equality observed |
| vector_value_at.test | 10 | 0.000781s | 0.000762s | 0.000776s | byte equality observed |
| zip.test | 10 | 0.000784s | 0.000798s | 0.000792s | byte equality observed |
| zip2.test | 10 | 0.000806s | 0.000779s | 0.000802s | byte equality observed |
| zip_ignore.test | 10 | 0.000808s | 0.000771s | 0.000804s | byte equality observed |
| zip_view.test | 10 | 0.000787s | 0.000775s | 0.000807s | byte equality observed |
| zip_view2.test | 10 | 0.000773s | 0.000794s | 0.000790s | byte equality observed |
| zip_view_ignore.test | 10 | 0.000771s | 0.000793s | 0.000795s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52910826791).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
