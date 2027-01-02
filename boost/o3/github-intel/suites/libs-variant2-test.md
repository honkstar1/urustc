# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.093829 | 0.221587 | 0.289315 | 0.001191 | 0.000628 | 0.001325 |
| variant_size.test | RUN | 0.165511 | 0.539845 | 0.549394 | 0.001285 | 0.001506 | 0.001397 |
| variant_alternative.test | RUN | 0.210722 | 1.782074 | 0.974724 | 0.001350 | 0.001482 | 0.001259 |
| variant_holds_alternative.test | RUN | 0.152296 | 0.406205 | 0.548146 | 0.001203 | 0.001474 | 0.001315 |
| variant_holds_alternative_cx.test | COMPILE | 0.094376 | 0.231294 | 0.309902 | — | — | — |
| variant_get_by_index.test | RUN | 0.246024 | 1.942592 | 1.198077 | 0.001412 | 0.001489 | 0.001419 |
| variant_get_by_index_cx.test | COMPILE | 0.101539 | 0.238213 | 0.324862 | — | — | — |
| variant_get_by_type.test | RUN | 0.259614 | 2.119387 | 1.278129 | 0.001349 | 0.001480 | 0.001361 |
| variant_get_by_type_cx.test | COMPILE | 0.089071 | 0.213726 | 0.261158 | — | — | — |
| variant_default_construct.test | RUN | 0.240900 | 1.551277 | 1.051306 | 0.001320 | 0.001430 | 0.001408 |
| variant_default_construct_cx.test | COMPILE | 0.099381 | 0.223717 | 0.298100 | — | — | — |
| variant_copy_construct.test | RUN | 0.381463 | 2.542848 | 1.860955 | 0.001363 | 0.001294 | 0.001444 |
| variant_copy_construct_cx.test | COMPILE | 0.113028 | 0.261119 | 0.374781 | — | — | — |
| variant_move_construct.test | RUN | 0.351655 | 2.222153 | 1.729615 | 0.001233 | 0.001334 | 0.001345 |
| variant_move_construct_cx.test | COMPILE | 0.088894 | 0.212866 | 0.266926 | — | — | — |
| variant_value_construct.test | RUN | 0.192389 | 0.547202 | 0.716629 | 0.001123 | 0.001288 | 0.001292 |
| variant_value_construct_cx.test | COMPILE | 0.103684 | 0.246848 | 0.322288 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.194780 | 0.555113 | 0.717785 | 0.001253 | 0.001298 | 0.001209 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.102256 | 0.247879 | 0.327655 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.192246 | 0.544695 | 0.692088 | 0.001281 | 0.001324 | 0.001325 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.103849 | 0.241735 | 0.326211 | — | — | — |
| variant_copy_assign.test | RUN | 0.254762 | 1.791827 | 1.129092 | 0.001237 | 0.001188 | 0.001434 |
| variant_copy_assign_cx.test | COMPILE | 0.089945 | 0.209893 | 0.266285 | — | — | — |
| variant_move_assign.test | RUN | 0.255433 | 1.771508 | 1.109848 | 0.001224 | 0.001354 | 0.001324 |
| variant_move_assign_cx.test | COMPILE | 0.088299 | 0.210761 | 0.264350 | — | — | — |
| variant_value_assign.test | RUN | 0.198757 | 0.613119 | 0.772705 | 0.001284 | 0.001462 | 0.001212 |
| variant_value_assign_cx.test | COMPILE | 0.089957 | 0.207958 | 0.273028 | — | — | — |
| variant_emplace_index.test | RUN | 0.219425 | 0.725518 | 0.851159 | 0.001247 | 0.001313 | 0.001388 |
| variant_emplace_index_cx.test | COMPILE | 0.089616 | 0.207420 | 0.265857 | — | — | — |
| variant_emplace_type.test | RUN | 0.201616 | 0.607885 | 0.763252 | 0.001223 | 0.001290 | 0.001256 |
| variant_emplace_type_cx.test | COMPILE | 0.091438 | 0.215757 | 0.270463 | — | — | — |
| variant_swap.test | RUN | 0.210362 | 0.762273 | 0.821241 | 0.001177 | 0.001214 | 0.001476 |
| variant_eq_ne.test | RUN | 0.167029 | 0.456521 | 0.574364 | 0.001234 | 0.001174 | 0.001430 |
| variant_eq_ne_cx.test | COMPILE | 0.092038 | 0.201721 | 0.271010 | — | — | — |
| variant_lt_gt.test | RUN | 0.184173 | 0.514194 | 0.614653 | 0.001416 | 0.001334 | 0.001280 |
| variant_lt_gt_cx.test | COMPILE | 0.093275 | 0.210029 | 0.268428 | — | — | — |
| variant_destroy.test | RUN | 0.177111 | 0.514172 | 0.629023 | 0.001249 | 0.001299 | 0.001331 |
| variant_visit.test | RUN | 1.040191 | 4.024260 | 10.889986 | 0.001213 | 0.001282 | 0.001170 |
| variant_convert_construct.test | RUN | 0.226135 | 0.675073 | 0.871782 | 0.001332 | 0.001490 | 0.001456 |
| variant_subset.test | RUN | 0.223363 | 0.751718 | 0.940389 | 0.001342 | 0.001244 | 0.001364 |
| variant_valueless.test | RUN | 0.166174 | 0.465658 | 0.639835 | 0.001423 | 0.001552 | 0.001157 |
| variant_copy_construct_throw.test | RUN | 0.127626 | 0.354345 | 0.432254 | 0.001318 | 0.001362 | 0.001308 |
| variant_move_construct_throw.test | RUN | 0.131360 | 0.344653 | 0.437591 | 0.001342 | 0.001390 | 0.001103 |
| variant_convert_construct_throw.test | RUN | 0.136477 | 0.382166 | 0.467865 | 0.001204 | 0.001511 | 0.001334 |
| variant_copy_assign_throw.test | RUN | 0.126386 | 0.336599 | 0.431414 | 0.001203 | 0.001360 | 0.001469 |
| variant_move_assign_throw.test | RUN | 0.124425 | 0.342737 | 0.420396 | 0.001191 | 0.001500 | 0.001297 |
| variant_get_by_index_nx.test | RUN | 0.284123 | 1.655800 | 1.121791 | 0.001187 | 0.001238 | 0.001324 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.098855 | 0.241427 | 0.304676 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.297543 | 1.853399 | 1.234004 | 0.001266 | 0.001506 | 0.001301 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.088700 | 0.208245 | 0.269168 | — | — | — |
| variant_subset_nx.test | RUN | 0.234260 | 0.712667 | 0.949192 | 0.001210 | 0.001198 | 0.001437 |
| variant_hash.test | RUN | 0.228373 | 0.834819 | 0.838705 | 0.001341 | 0.001389 | 0.001429 |
| variant_trivial.test | RUN | 1.373629 | 4.729748 | 6.194514 | 0.001161 | 0.001340 | 0.001375 |
| variant_special.test | RUN | 1.340167 | 5.097706 | 6.606972 | 0.001284 | 0.001451 | 0.001307 |
| variant_visit_derived.test | RUN | 0.160416 | 0.432260 | 0.648809 | 0.001384 | 0.001323 | 0.001318 |
| variant_many_types.test | RUN | 1.314574 | 6.275340 | 9.209288 | 0.001223 | 0.001226 | 0.001208 |
| variant_visit_r.test | RUN | 0.567226 | 2.000872 | 3.628711 | 0.001269 | 0.001342 | 0.001369 |
| variant_derived_construct.test | COMPILE | 0.093429 | 0.214876 | 0.277118 | — | — | — |
| variant_visit_by_index.test | RUN | 0.209664 | 0.557615 | 0.831125 | 0.001114 | 0.001190 | 0.001384 |
| variant_ostream_insert.test | RUN | 0.151799 | 0.451845 | 0.510230 | 0.001383 | 0.001360 | 0.001394 |
| is_output_streamable.test | RUN | 0.186719 | 0.948286 | 0.760781 | 0.001160 | 0.001270 | 0.001443 |
| variant_json_value_from.test | RUN | 0.284500 | 0.754117 | 0.971052 | 0.001293 | 0.001379 | 0.001257 |
| variant_json_value_to.test | RUN | 0.361880 | 1.041575 | 1.335234 | 0.001279 | 0.001365 | 0.001342 |
| variant_uses_double_storage.test | COMPILE | 0.097285 | 0.220906 | 0.333624 | — | — | — |
| variant_derived_construct2.test | RUN | 0.133469 | 0.366695 | 0.453938 | 0.001184 | 0.001359 | 0.001310 |
| variant_visit_cx.test | COMPILE | 0.089355 | 0.205892 | 0.279184 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.087038 | 0.205587 | 0.265034 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.088813 | 0.205417 | 0.257005 | — | — | — |
| variant_index_type_126.test | RUN | 0.822860 | 2.007592 | 3.864056 | 0.001204 | 0.001297 | 0.001299 |
| variant_index_type_127.test | RUN | 0.829865 | 2.006235 | 3.897884 | 0.001227 | 0.001362 | 0.001349 |
| variant_index_type_128.test | RUN | 0.847566 | 2.056959 | 4.022224 | 0.001248 | 0.001324 | 0.001204 |
| variant_index_type_129.test | RUN | 0.848832 | 2.064549 | 3.960588 | 0.001190 | 0.001349 | 0.001109 |
| variant_index_type_254.test | RUN | 3.021874 | 7.848433 | 12.494889 | 0.001215 | 0.001300 | 0.001279 |
| variant_index_type_255.test | RUN | 3.069373 | 8.056673 | 12.748064 | 0.001370 | 0.001394 | 0.001206 |
| variant_index_type_256.test | RUN | 3.102943 | 8.289792 | 12.752685 | 0.001165 | 0.001284 | 0.001216 |
| variant_index_type_257.test | RUN | 3.126976 | 8.117007 | 13.003411 | 0.001127 | 0.001183 | 0.001192 |
| variant_default_construct_cx_2.test | COMPILE | 0.091320 | 0.219456 | 0.287947 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.093988 | 0.220693 | 0.250538 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.091004 | 0.219308 | 0.246740 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.086548 | 0.203071 | 0.262327 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.090813 | 0.201104 | 0.261141 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.089197 | 0.137499 | 0.194551 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.087671 | 0.190519 | 0.219741 | — | — | — |
| variant_issue_55.test | RUN | 0.124200 | 0.397089 | 0.439505 | 0.000870 | 0.000914 | 0.000946 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.983× | 0.991×, 0.974× | 0.986× |
| clang | 0.987× | 0.987×, 0.986× | 1.007× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53260633985).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.000797s | 0.000814s | 0.000818s | byte equality observed |
| quick.test | 10 | 0.000803s | 0.000364s | 0.000811s | byte equality observed |
| variant_alternative.test | 10 | 0.000819s | 0.000817s | 0.000779s | byte equality observed |
| variant_convert_construct.test | 10 | 0.000828s | 0.000781s | 0.000803s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.000856s | 0.000816s | 0.000822s | byte equality observed |
| variant_copy_assign.test | 10 | 0.000826s | 0.000791s | 0.000815s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.000833s | 0.000813s | 0.000831s | byte equality observed |
| variant_copy_construct.test | 10 | 0.000832s | 0.000806s | 0.000839s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.000846s | 0.000826s | 0.000843s | byte equality observed |
| variant_default_construct.test | 10 | 0.000835s | 0.000805s | 0.000836s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.000826s | 0.000780s | 0.000814s | byte equality observed |
| variant_destroy.test | 10 | 0.000819s | 0.000800s | 0.000810s | byte equality observed |
| variant_emplace_index.test | 10 | 0.000810s | 0.000822s | 0.000831s | byte equality observed |
| variant_emplace_type.test | 10 | 0.000812s | 0.000791s | 0.000808s | byte equality observed |
| variant_eq_ne.test | 10 | 0.000815s | 0.000827s | 0.000795s | byte equality observed |
| variant_get_by_index.test | 10 | 0.000869s | 0.000847s | 0.000846s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.000823s | 0.000819s | 0.000793s | byte equality observed |
| variant_get_by_type.test | 10 | 0.000837s | 0.000860s | 0.000842s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.000811s | 0.000829s | 0.000819s | byte equality observed |
| variant_hash.test | 10 | 0.000813s | 0.000802s | 0.000798s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.000796s | 0.000811s | 0.000815s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.000816s | 0.000788s | 0.000814s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.000808s | 0.000809s | 0.000802s | byte equality observed |
| variant_index_type_126.test | 10 | 0.000791s | 0.000814s | 0.000833s | byte equality observed |
| variant_index_type_127.test | 10 | 0.000811s | 0.000789s | 0.000789s | byte equality observed |
| variant_index_type_128.test | 10 | 0.000800s | 0.000783s | 0.000788s | byte equality observed |
| variant_index_type_129.test | 10 | 0.000804s | 0.000800s | 0.000798s | byte equality observed |
| variant_index_type_254.test | 10 | 0.000809s | 0.000802s | 0.000807s | byte equality observed |
| variant_index_type_255.test | 10 | 0.000809s | 0.000788s | 0.000828s | byte equality observed |
| variant_index_type_256.test | 10 | 0.000834s | 0.000798s | 0.000803s | byte equality observed |
| variant_index_type_257.test | 10 | 0.000820s | 0.000827s | 0.000809s | byte equality observed |
| variant_issue_55.test | 10 | 0.000831s | 0.000819s | 0.000851s | byte equality observed |
| variant_json_value_from.test | 10 | 0.000846s | 0.000826s | 0.000828s | byte equality observed |
| variant_json_value_to.test | 10 | 0.000857s | 0.000825s | 0.000821s | byte equality observed |
| variant_lt_gt.test | 10 | 0.000823s | 0.000803s | 0.000823s | byte equality observed |
| variant_many_types.test | 10 | 0.000833s | 0.000822s | 0.000833s | byte equality observed |
| variant_move_assign.test | 10 | 0.000829s | 0.000789s | 0.000833s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.000824s | 0.000825s | 0.000819s | byte equality observed |
| variant_move_construct.test | 10 | 0.000833s | 0.000817s | 0.000825s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.000863s | 0.000818s | 0.000810s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.000852s | 0.000843s | 0.000817s | byte equality observed |
| variant_size.test | 10 | 0.000833s | 0.000848s | 0.000791s | byte equality observed |
| variant_special.test | 10 | 0.000848s | 0.000881s | 0.000833s | byte equality observed |
| variant_subset.test | 10 | 0.000843s | 0.000842s | 0.000854s | byte equality observed |
| variant_subset_nx.test | 10 | 0.000791s | 0.000819s | 0.000828s | byte equality observed |
| variant_swap.test | 10 | 0.000826s | 0.000844s | 0.000833s | byte equality observed |
| variant_trivial.test | 10 | 0.000841s | 0.000839s | 0.000836s | byte equality observed |
| variant_value_assign.test | 10 | 0.000809s | 0.000826s | 0.000813s | byte equality observed |
| variant_value_construct.test | 10 | 0.000840s | 0.000811s | 0.000848s | byte equality observed |
| variant_valueless.test | 10 | 0.000848s | 0.000828s | 0.000836s | byte equality observed |
| variant_visit.test | 10 | 0.000836s | 0.000820s | 0.000805s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.000834s | 0.000817s | 0.000803s | byte equality observed |
| variant_visit_derived.test | 10 | 0.000805s | 0.000802s | 0.000806s | byte equality observed |
| variant_visit_r.test | 10 | 0.000792s | 0.000791s | 0.000786s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53260633985).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
