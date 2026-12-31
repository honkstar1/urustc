# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.091090 | 0.204317 | 0.263281 | 0.001278 | 0.000505 | 0.001180 |
| variant_size.test | RUN | 0.162449 | 0.515031 | 0.511996 | 0.001315 | 0.001181 | 0.001141 |
| variant_alternative.test | RUN | 0.210703 | 1.726335 | 0.916363 | 0.001342 | 0.001363 | 0.001105 |
| variant_holds_alternative.test | RUN | 0.156975 | 0.385503 | 0.520880 | 0.001244 | 0.001303 | 0.001231 |
| variant_holds_alternative_cx.test | COMPILE | 0.100136 | 0.220998 | 0.288169 | — | — | — |
| variant_get_by_index.test | RUN | 0.247385 | 1.903889 | 1.140198 | 0.001421 | 0.001356 | 0.001321 |
| variant_get_by_index_cx.test | COMPILE | 0.103433 | 0.235949 | 0.302683 | — | — | — |
| variant_get_by_type.test | RUN | 0.260109 | 2.036199 | 1.225604 | 0.001466 | 0.001146 | 0.001220 |
| variant_get_by_type_cx.test | COMPILE | 0.090694 | 0.203421 | 0.260518 | — | — | — |
| variant_default_construct.test | RUN | 0.245534 | 1.506548 | 0.971046 | 0.001289 | 0.001473 | 0.001267 |
| variant_default_construct_cx.test | COMPILE | 0.101406 | 0.227397 | 0.298973 | — | — | — |
| variant_copy_construct.test | RUN | 0.382904 | 2.516642 | 1.802137 | 0.001243 | 0.001159 | 0.001176 |
| variant_copy_construct_cx.test | COMPILE | 0.114201 | 0.259528 | 0.339067 | — | — | — |
| variant_move_construct.test | RUN | 0.352341 | 2.147492 | 1.606700 | 0.001380 | 0.001079 | 0.001119 |
| variant_move_construct_cx.test | COMPILE | 0.089196 | 0.208380 | 0.251279 | — | — | — |
| variant_value_construct.test | RUN | 0.191808 | 0.528918 | 0.668518 | 0.001142 | 0.001201 | 0.001126 |
| variant_value_construct_cx.test | COMPILE | 0.104926 | 0.237083 | 0.313335 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.194824 | 0.533556 | 0.680237 | 0.001288 | 0.001085 | 0.001045 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.103874 | 0.240303 | 0.302579 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.194502 | 0.528334 | 0.662300 | 0.001292 | 0.001233 | 0.001158 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.105438 | 0.236427 | 0.302263 | — | — | — |
| variant_copy_assign.test | RUN | 0.257014 | 1.729261 | 1.085693 | 0.001210 | 0.001250 | 0.001130 |
| variant_copy_assign_cx.test | COMPILE | 0.090155 | 0.200705 | 0.255834 | — | — | — |
| variant_move_assign.test | RUN | 0.252745 | 1.704379 | 1.060156 | 0.001373 | 0.001338 | 0.001023 |
| variant_move_assign_cx.test | COMPILE | 0.089746 | 0.197165 | 0.253230 | — | — | — |
| variant_value_assign.test | RUN | 0.199103 | 0.600032 | 0.740804 | 0.001146 | 0.001207 | 0.001026 |
| variant_value_assign_cx.test | COMPILE | 0.092704 | 0.206955 | 0.255963 | — | — | — |
| variant_emplace_index.test | RUN | 0.220178 | 0.696645 | 0.804075 | 0.001364 | 0.001418 | 0.001074 |
| variant_emplace_index_cx.test | COMPILE | 0.089695 | 0.193342 | 0.247951 | — | — | — |
| variant_emplace_type.test | RUN | 0.200911 | 0.587788 | 0.722519 | 0.001294 | 0.001218 | 0.001104 |
| variant_emplace_type_cx.test | COMPILE | 0.090628 | 0.206337 | 0.261055 | — | — | — |
| variant_swap.test | RUN | 0.209602 | 0.729317 | 0.775919 | 0.001288 | 0.001259 | 0.001021 |
| variant_eq_ne.test | RUN | 0.165049 | 0.441360 | 0.535177 | 0.001187 | 0.001213 | 0.001107 |
| variant_eq_ne_cx.test | COMPILE | 0.090670 | 0.204590 | 0.250841 | — | — | — |
| variant_lt_gt.test | RUN | 0.193159 | 0.506906 | 0.575436 | 0.001359 | 0.001206 | 0.001122 |
| variant_lt_gt_cx.test | COMPILE | 0.090663 | 0.202910 | 0.243118 | — | — | — |
| variant_destroy.test | RUN | 0.177757 | 0.500014 | 0.606383 | 0.001340 | 0.001286 | 0.001084 |
| variant_visit.test | RUN | 1.058704 | 3.869189 | 10.326648 | 0.001393 | 0.001271 | 0.001143 |
| variant_convert_construct.test | RUN | 0.225229 | 0.652640 | 0.841679 | 0.001313 | 0.001306 | 0.001102 |
| variant_subset.test | RUN | 0.231429 | 0.730442 | 0.884374 | 0.001260 | 0.001252 | 0.001061 |
| variant_valueless.test | RUN | 0.167908 | 0.447983 | 0.587771 | 0.001595 | 0.001311 | 0.001120 |
| variant_copy_construct_throw.test | RUN | 0.131896 | 0.336141 | 0.409707 | 0.001299 | 0.001345 | 0.001117 |
| variant_move_construct_throw.test | RUN | 0.133591 | 0.339913 | 0.409391 | 0.001288 | 0.001356 | 0.001118 |
| variant_convert_construct_throw.test | RUN | 0.136707 | 0.367639 | 0.433194 | 0.001375 | 0.001375 | 0.001109 |
| variant_copy_assign_throw.test | RUN | 0.128130 | 0.322312 | 0.409438 | 0.001294 | 0.001204 | 0.001070 |
| variant_move_assign_throw.test | RUN | 0.130189 | 0.319376 | 0.408078 | 0.001360 | 0.001219 | 0.001130 |
| variant_get_by_index_nx.test | RUN | 0.288589 | 1.605896 | 1.099049 | 0.001286 | 0.001225 | 0.001122 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.101877 | 0.235295 | 0.293296 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.299809 | 1.804425 | 1.174641 | 0.000971 | 0.001151 | 0.001114 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.089789 | 0.206153 | 0.245593 | — | — | — |
| variant_subset_nx.test | RUN | 0.234626 | 0.679791 | 0.900568 | 0.001200 | 0.001170 | 0.001066 |
| variant_hash.test | RUN | 0.227302 | 0.791362 | 0.809620 | 0.001428 | 0.001233 | 0.001101 |
| variant_trivial.test | RUN | 1.384934 | 4.529842 | 6.001848 | 0.001326 | 0.001322 | 0.001146 |
| variant_special.test | RUN | 1.331897 | 4.832149 | 6.439803 | 0.001518 | 0.001417 | 0.001138 |
| variant_visit_derived.test | RUN | 0.160204 | 0.408955 | 0.610633 | 0.001280 | 0.001192 | 0.001100 |
| variant_many_types.test | RUN | 1.334514 | 6.128326 | 8.469364 | 0.001310 | 0.001244 | 0.001191 |
| variant_visit_r.test | RUN | 0.570428 | 1.928187 | 3.367443 | 0.001400 | 0.001086 | 0.001128 |
| variant_derived_construct.test | COMPILE | 0.092806 | 0.188643 | 0.261083 | — | — | — |
| variant_visit_by_index.test | RUN | 0.214149 | 0.512228 | 0.781056 | 0.001330 | 0.001203 | 0.001123 |
| variant_ostream_insert.test | RUN | 0.158461 | 0.449821 | 0.534057 | 0.001073 | 0.001369 | 0.001121 |
| is_output_streamable.test | RUN | 0.187931 | 0.913381 | 0.730953 | 0.001274 | 0.001240 | 0.001103 |
| variant_json_value_from.test | RUN | 0.286052 | 0.734219 | 0.926774 | 0.001406 | 0.001302 | 0.001145 |
| variant_json_value_to.test | RUN | 0.367881 | 1.009460 | 1.243683 | 0.001266 | 0.001304 | 0.001079 |
| variant_uses_double_storage.test | COMPILE | 0.098262 | 0.211685 | 0.302663 | — | — | — |
| variant_derived_construct2.test | RUN | 0.137429 | 0.359894 | 0.455205 | 0.001173 | 0.001205 | 0.001032 |
| variant_visit_cx.test | COMPILE | 0.089480 | 0.200097 | 0.241436 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.091774 | 0.200446 | 0.250345 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.091430 | 0.202298 | 0.248718 | — | — | — |
| variant_index_type_126.test | RUN | 0.832870 | 1.950291 | 3.766922 | 0.001267 | 0.001130 | 0.001138 |
| variant_index_type_127.test | RUN | 0.848520 | 1.956387 | 3.810792 | 0.001421 | 0.001337 | 0.001120 |
| variant_index_type_128.test | RUN | 0.866448 | 1.966681 | 3.818913 | 0.001267 | 0.001330 | 0.001122 |
| variant_index_type_129.test | RUN | 0.860818 | 2.004831 | 3.814934 | 0.001346 | 0.001280 | 0.001049 |
| variant_index_type_254.test | RUN | 3.025841 | 7.525132 | 12.278172 | 0.001440 | 0.001318 | 0.001376 |
| variant_index_type_255.test | RUN | 3.057796 | 7.847879 | 12.465192 | 0.001262 | 0.001351 | 0.001164 |
| variant_index_type_256.test | RUN | 3.099619 | 8.004358 | 12.463838 | 0.001286 | 0.001238 | 0.001116 |
| variant_index_type_257.test | RUN | 3.140317 | 7.870145 | 12.648391 | 0.001260 | 0.001281 | 0.001105 |
| variant_default_construct_cx_2.test | COMPILE | 0.085246 | 0.200069 | 0.266822 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.093021 | 0.210905 | 0.253921 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.089426 | 0.200050 | 0.252658 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.091584 | 0.215767 | 0.237038 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.088974 | 0.202403 | 0.254382 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.088233 | 0.202297 | 0.252379 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.087676 | 0.192176 | 0.226611 | — | — | — |
| variant_issue_55.test | RUN | 0.139559 | 0.346877 | 0.448815 | 0.000909 | 0.000892 | 0.000818 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.988× | 0.982×, 0.995× | 1.004× |
| clang | 0.990× | 0.992×, 0.989× | 0.984× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52910826791).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.000760s | 0.000788s | 0.000761s | byte equality observed |
| quick.test | 10 | 0.000762s | 0.000360s | 0.000779s | byte equality observed |
| variant_alternative.test | 10 | 0.000782s | 0.000797s | 0.000760s | byte equality observed |
| variant_convert_construct.test | 10 | 0.000798s | 0.000788s | 0.000787s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.000807s | 0.000811s | 0.000812s | byte equality observed |
| variant_copy_assign.test | 10 | 0.000807s | 0.000831s | 0.000795s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.000798s | 0.000795s | 0.000792s | byte equality observed |
| variant_copy_construct.test | 10 | 0.000817s | 0.000831s | 0.000784s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.000822s | 0.000823s | 0.000791s | byte equality observed |
| variant_default_construct.test | 10 | 0.000824s | 0.000777s | 0.000789s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.000779s | 0.000796s | 0.000800s | byte equality observed |
| variant_destroy.test | 10 | 0.000791s | 0.000797s | 0.000789s | byte equality observed |
| variant_emplace_index.test | 10 | 0.000805s | 0.000815s | 0.000775s | byte equality observed |
| variant_emplace_type.test | 10 | 0.000804s | 0.000834s | 0.000776s | byte equality observed |
| variant_eq_ne.test | 10 | 0.000777s | 0.000762s | 0.000821s | byte equality observed |
| variant_get_by_index.test | 10 | 0.000821s | 0.000826s | 0.000864s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.000784s | 0.000796s | 0.000811s | byte equality observed |
| variant_get_by_type.test | 10 | 0.000817s | 0.000816s | 0.000823s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.000782s | 0.000780s | 0.000815s | byte equality observed |
| variant_hash.test | 10 | 0.000787s | 0.000765s | 0.000787s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.000795s | 0.000776s | 0.000798s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.000806s | 0.000777s | 0.000784s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.000798s | 0.000803s | 0.000772s | byte equality observed |
| variant_index_type_126.test | 10 | 0.000768s | 0.000798s | 0.000781s | byte equality observed |
| variant_index_type_127.test | 10 | 0.000802s | 0.000771s | 0.000790s | byte equality observed |
| variant_index_type_128.test | 10 | 0.000779s | 0.000787s | 0.000766s | byte equality observed |
| variant_index_type_129.test | 10 | 0.000792s | 0.000802s | 0.000780s | byte equality observed |
| variant_index_type_254.test | 10 | 0.000794s | 0.000791s | 0.000785s | byte equality observed |
| variant_index_type_255.test | 10 | 0.000800s | 0.000779s | 0.000796s | byte equality observed |
| variant_index_type_256.test | 10 | 0.000790s | 0.000787s | 0.000779s | byte equality observed |
| variant_index_type_257.test | 10 | 0.000797s | 0.000780s | 0.000780s | byte equality observed |
| variant_issue_55.test | 10 | 0.000794s | 0.000798s | 0.000803s | byte equality observed |
| variant_json_value_from.test | 10 | 0.000820s | 0.000822s | 0.000808s | byte equality observed |
| variant_json_value_to.test | 10 | 0.000832s | 0.000791s | 0.000818s | byte equality observed |
| variant_lt_gt.test | 10 | 0.000794s | 0.000794s | 0.000781s | byte equality observed |
| variant_many_types.test | 10 | 0.000821s | 0.000817s | 0.000812s | byte equality observed |
| variant_move_assign.test | 10 | 0.000818s | 0.000816s | 0.000806s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.000800s | 0.000837s | 0.000790s | byte equality observed |
| variant_move_construct.test | 10 | 0.000796s | 0.000829s | 0.000803s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.000825s | 0.000839s | 0.000813s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.000814s | 0.000814s | 0.000815s | byte equality observed |
| variant_size.test | 10 | 0.000795s | 0.000773s | 0.000796s | byte equality observed |
| variant_special.test | 10 | 0.000827s | 0.000851s | 0.000835s | byte equality observed |
| variant_subset.test | 10 | 0.000826s | 0.000782s | 0.000829s | byte equality observed |
| variant_subset_nx.test | 10 | 0.000792s | 0.000773s | 0.000765s | byte equality observed |
| variant_swap.test | 10 | 0.000807s | 0.000788s | 0.000791s | byte equality observed |
| variant_trivial.test | 10 | 0.000826s | 0.000803s | 0.000789s | byte equality observed |
| variant_value_assign.test | 10 | 0.000821s | 0.000775s | 0.000773s | byte equality observed |
| variant_value_construct.test | 10 | 0.000808s | 0.000773s | 0.000792s | byte equality observed |
| variant_valueless.test | 10 | 0.000803s | 0.000828s | 0.000810s | byte equality observed |
| variant_visit.test | 10 | 0.000810s | 0.000804s | 0.000793s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.000792s | 0.000781s | 0.000780s | byte equality observed |
| variant_visit_derived.test | 10 | 0.000810s | 0.000802s | 0.000806s | byte equality observed |
| variant_visit_r.test | 10 | 0.000808s | 0.000801s | 0.000784s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52910826791).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
