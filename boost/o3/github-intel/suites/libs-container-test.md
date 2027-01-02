# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 6.065203 | 30.374374 | 24.429300 | 0.004463 | 0.004425 | 0.005893 |
| vector_options_test.test | RUN | 0.282070 | 1.295778 | 0.985542 | 0.001371 | 0.001561 | 0.001426 |
| uses_allocator_test.test | RUN | 0.043599 | 0.100475 | 0.123836 | 0.000485 | 0.000551 | 0.001275 |
| uses_allocator_construction_test.test | RUN | 0.133378 | 0.387085 | 0.445291 | 0.001200 | 0.001300 | 0.001173 |
| unsynchronized_pool_resource_test.test | RUN | 0.187617 | 1.224258 | 0.590789 | 0.001341 | 0.001345 | 0.001373 |
| tree_test.test | RUN | 0.832605 | 4.553204 | 3.418058 | 0.001306 | 0.001366 | 0.001379 |
| throw_exception_test.test | RUN | 0.097694 | 0.248333 | 0.295235 | 0.001324 | 0.001304 | 0.001086 |
| synchronized_pool_resource_test.test | RUN | 0.186386 | 1.212844 | 0.584830 | 0.001402 | 0.001346 | 0.001401 |
| string_view_compat_test.test | RUN | 0.325936 | 2.421354 | 1.123271 | 0.001338 | 0.001394 | 0.001364 |
| string_test.test | RUN | 1.615351 | 9.480795 | 6.165649 | 0.013421 | 0.012660 | 0.013176 |
| string_options_test.test | RUN | 0.267106 | 1.978474 | 1.014036 | 0.001296 | 0.001482 | 0.001330 |
| static_vector_test.test | RUN | 1.526368 | 7.910194 | 6.460186 | 0.001655 | 0.001908 | 0.001890 |
| static_vector_options_test.test | RUN | 0.174183 | 0.491511 | 0.541989 | 0.001463 | 0.001375 | 0.001254 |
| stable_vector_test.test | RUN | 3.668518 | 16.597535 | 12.790429 | 0.031703 | 0.032327 | 0.033320 |
| small_vector_test.test | RUN | 2.445217 | 11.565403 | 8.948838 | 0.002796 | 0.002750 | 0.004318 |
| small_vector_options_test.test | RUN | 0.307945 | 1.336849 | 1.159815 | 0.001318 | 0.001395 | 0.001523 |
| slist_test.test | RUN | 2.046628 | 10.512711 | 8.002612 | 0.023020 | 0.022003 | 0.021966 |
| set_test.test | RUN | 3.004675 | 19.792611 | 14.584695 | 0.014128 | 0.013300 | 0.013624 |
| segtor_test.test | RUN | 4.420010 | 21.542782 | 16.533069 | 0.753734 | 0.749324 | 0.716360 |
| segtor_options_test.test | RUN | 0.209589 | 0.577695 | 0.709423 | 0.001396 | 0.001372 | 0.001440 |
| scoped_allocator_usage_test.test | RUN | 0.719873 | 3.109989 | 2.693957 | 0.001326 | 0.001324 | 0.001215 |
| scoped_allocator_adaptor_test.test | RUN | 0.334597 | 0.840833 | 1.121058 | 0.001222 | 0.001236 | 0.001128 |
| resource_adaptor_test.test | RUN | 0.162345 | 0.483561 | 0.510289 | 0.001301 | 0.001271 | 0.001278 |
| polymorphic_allocator_test.test | RUN | 0.135229 | 0.403365 | 0.427500 | 0.001300 | 0.001365 | 0.001214 |
| pmr_vector_test.test | RUN | 0.073539 | 0.148693 | 0.206768 | 0.000534 | 0.000596 | 0.001223 |
| pmr_string_test.test | RUN | 0.146151 | 0.315958 | 0.422918 | 0.000520 | 0.000598 | 0.001217 |
| pmr_stable_vector_test.test | RUN | 0.175102 | 0.533021 | 0.593055 | 0.001261 | 0.001212 | 0.001119 |
| pmr_small_vector_test.test | RUN | 0.089680 | 0.206827 | 0.277346 | 0.001306 | 0.001187 | 0.001220 |
| pmr_slist_test.test | RUN | 0.133830 | 0.715584 | 0.607145 | 0.001254 | 0.001469 | 0.001126 |
| pmr_set_test.test | RUN | 0.142495 | 0.347946 | 0.419638 | 0.001237 | 0.001290 | 0.001156 |
| pmr_nest_test.test | RUN | 0.108855 | 0.238921 | 0.308071 | 0.001230 | 0.001499 | 0.001100 |
| pmr_map_test.test | RUN | 0.148676 | 0.368703 | 0.441925 | 0.001264 | 0.001167 | 0.001084 |
| pmr_list_test.test | RUN | 0.097214 | 0.221576 | 0.291189 | 0.001219 | 0.001196 | 0.001128 |
| pmr_hub_test.test | RUN | 0.134286 | 0.307327 | 0.364387 | 0.001223 | 0.001175 | 0.001191 |
| pmr_flat_set_test.test | RUN | 0.107239 | 0.237709 | 0.329069 | 0.001143 | 0.001172 | 0.001125 |
| pmr_flat_map_test.test | RUN | 0.126604 | 0.277121 | 0.352476 | 0.001179 | 0.001482 | 0.001202 |
| pmr_devector_test.test | RUN | 0.085987 | 0.246419 | 0.289723 | 0.001203 | 0.001236 | 0.001250 |
| pmr_deque_test.test | RUN | 0.085092 | 0.202681 | 0.294748 | 0.001233 | 0.001449 | 0.001183 |
| pair_test.test | RUN | 0.216838 | 0.486249 | 0.585264 | 0.001256 | 0.001424 | 0.001164 |
| null_iterators_test.test | RUN | 0.325413 | 0.969351 | 1.047758 | 0.001290 | 0.001296 | 0.001127 |
| node_handle_test.test | RUN | 0.152700 | 1.236512 | 0.408760 | 0.001171 | 0.001519 | 0.001246 |
| node_allocator_test.test | RUN | 2.351371 | 13.017707 | 10.054239 | 0.010222 | 0.009665 | 0.009312 |
| new_delete_resource_test.test | RUN | 0.177091 | 0.736397 | 0.580970 | 0.002118 | 0.001908 | 0.001763 |
| nest_test.test | RUN | 0.498719 | 3.465331 | 2.107127 | 0.001285 | 0.001492 | 0.001367 |
| nest_api_test.test | RUN | 0.889763 | 6.768300 | 4.184762 | 0.002326 | 0.002540 | 0.002338 |
| monotonic_buffer_resource_test.test | RUN | 0.189873 | 1.366083 | 0.590109 | 0.001212 | 0.001382 | 0.001075 |
| memory_resource_test.test | RUN | 0.103860 | 0.363953 | 0.269567 | 0.001151 | 0.001380 | 0.001150 |
| map_test.test | RUN | 4.222122 | 22.114678 | 21.093942 | 0.010791 | 0.010253 | 0.010132 |
| list_test.test | RUN | 2.271296 | 11.464809 | 8.587210 | 0.022625 | 0.022580 | 0.021954 |
| is_constructible_test.test | RUN | 0.066184 | 0.125177 | 0.191834 | 0.000499 | 0.000622 | 0.001214 |
| insert_vs_emplace_test.test | RUN | 0.226248 | 0.878339 | 1.160159 | 0.001290 | 0.001390 | 0.001264 |
| hub_uses_allocator_test.test | RUN | 0.241603 | 0.735587 | 0.793475 | 0.001270 | 0.001432 | 0.001252 |
| hub_stability_test.test | RUN | 0.519580 | 3.594569 | 2.935027 | 0.001554 | 0.001614 | 0.001706 |
| hub_sort_test.test | RUN | 0.323807 | 1.587681 | 1.414387 | 0.541719 | 0.550746 | 0.507033 |
| hub_pocxx_test.test | RUN | 0.309173 | 1.884336 | 1.029294 | 0.001312 | 0.001349 | 0.001330 |
| hub_new_extended_alignment_test.test | RUN | 0.155850 | 0.536703 | 0.545351 | 0.001204 | 0.001393 | 0.001220 |
| hub_exception_safety_test.test | RUN | 0.746622 | 4.498686 | 2.976299 | 0.069453 | 0.073636 | 0.069207 |
| hub_empty_sort_test.test | RUN | 0.190277 | 0.512436 | 0.617628 | 0.001305 | 0.001478 | 0.001205 |
| hub_api_test.test | RUN | 2.275050 | 18.169480 | 9.681566 | 0.003499 | 0.003441 | 0.003380 |
| global_resource_test.test | RUN | 0.101593 | 0.343221 | 0.311059 | 0.001303 | 0.001416 | 0.001331 |
| flat_tree_test.test | RUN | 4.131469 | 28.317407 | 18.290225 | 0.001235 | 0.001276 | 0.001357 |
| flat_set_test.test | RUN | 5.008841 | 35.502946 | 23.749415 | 0.007432 | 0.006737 | 0.007072 |
| flat_set_adaptor_test.test | RUN | 3.776793 | 31.236710 | 18.562277 | 0.007662 | 0.007316 | 0.006987 |
| flat_map_test.test | RUN | 8.025718 | 53.221470 | 38.436749 | 0.008698 | 0.008431 | 0.007966 |
| flat_map_adaptor_test.test | RUN | 5.281371 | 38.449137 | 26.957073 | 0.007934 | 0.007633 | 0.007591 |
| explicit_inst_vector_test.test | RUN | 0.791263 | 5.210052 | 4.026201 | 0.001282 | 0.001493 | 0.001290 |
| explicit_inst_string_test.test | RUN | 1.156776 | 9.165882 | 5.572202 | 0.001213 | 0.001411 | 0.001217 |
| explicit_inst_static_vector_test.test | RUN | 0.097731 | 0.328783 | 0.365474 | 0.001243 | 0.001459 | 0.001045 |
| explicit_inst_stable_vector_test.test | RUN | 0.664502 | 3.330397 | 2.511127 | 0.001313 | 0.001336 | 0.001229 |
| explicit_inst_small_vector_test.test | RUN | 0.535852 | 2.923193 | 2.346404 | 0.001302 | 0.001380 | 0.001279 |
| explicit_inst_slist_test.test | RUN | 0.410593 | 2.698878 | 1.823407 | 0.001291 | 0.001380 | 0.001224 |
| explicit_inst_set_test.test | RUN | 0.564550 | 3.094467 | 2.113198 | 0.001231 | 0.001436 | 0.001126 |
| explicit_inst_map_test.test | RUN | 0.620445 | 3.244213 | 2.294567 | 0.001446 | 0.001295 | 0.001170 |
| explicit_inst_list_test.test | RUN | 0.142104 | 0.736990 | 0.578356 | 0.001295 | 0.001251 | 0.001126 |
| explicit_inst_flat_set_test.test | RUN | 3.307122 | 23.339394 | 13.700946 | 0.001199 | 0.001243 | 0.001235 |
| explicit_inst_flat_map_test.test | RUN | 3.660031 | 24.498341 | 15.387677 | 0.001343 | 0.001266 | 0.001120 |
| explicit_inst_devector_test.test | RUN | 0.451795 | 2.900640 | 1.952662 | 0.001290 | 0.001363 | 0.001175 |
| explicit_inst_deque_test.test | RUN | 0.448706 | 3.172398 | 2.059731 | 0.001336 | 0.001366 | 0.001166 |
| devector_test.test | RUN | 6.349530 | 35.561407 | 25.928151 | 0.003140 | 0.003089 | 0.003889 |
| devector_options_test.test | RUN | 0.298636 | 1.720221 | 1.110174 | 0.001556 | 0.001668 | 0.001482 |
| deque_test.test | RUN | 4.629997 | 23.989566 | 17.903986 | 0.369027 | 0.362115 | 0.438879 |
| deque_options_test.test | RUN | 0.214461 | 0.607066 | 0.742431 | 0.001345 | 0.001545 | 0.001271 |
| copy_move_algo_test.test | RUN | 0.193362 | 0.761612 | 0.670809 | 0.001638 | 0.001598 | 0.001604 |
| common_iterator_test.test | RUN | 0.013180 | 0.037744 | 0.038038 | 0.000473 | 0.000488 | 0.001172 |
| boost_iterator_comp_test.test | RUN | 0.282376 | 0.908850 | 1.024877 | 0.001150 | 0.001304 | 0.001294 |
| allocator_traits_test.test | RUN | 0.161530 | 0.383953 | 0.482102 | 0.001449 | 0.001433 | 0.001237 |
| alloc_full_test.test | RUN | 0.178027 | 0.834789 | 0.712289 | 0.004022 | 0.004373 | 0.004024 |
| alloc_basic_test.test | RUN | 0.152638 | 0.573941 | 0.522535 | 0.001214 | 0.001352 | 0.001261 |
| adaptive_pool_test.test | RUN | 2.507991 | 13.848688 | 9.535638 | 0.012007 | 0.011474 | 0.012782 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.010× | 1.015×, 1.004× | 1.004× |
| clang | 1.065× | 1.060×, 1.071× | 0.999× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53260633985).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 3 | 0.008846s | 0.008337s | 0.008878s | byte equality observed |
| alloc_basic_test.test | 10 | 0.000812s | 0.000791s | 0.000818s | byte equality observed |
| alloc_full_test.test | 7 | 0.002695s | 0.002708s | 0.002891s | byte equality observed |
| allocator_traits_test.test | 10 | 0.000768s | 0.000769s | 0.000752s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.000799s | 0.000779s | 0.000781s | byte equality observed |
| common_iterator_test.test | 10 | 0.000370s | 0.000379s | 0.000769s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001177s | 0.000900s | 0.001011s | byte equality observed |
| deque_options_test.test | 10 | 0.000856s | 0.000837s | 0.000816s | byte equality observed |
| deque_test.test | 1 | 0.370726s | 0.370260s | 0.443557s | byte equality observed |
| devector_options_test.test | 10 | 0.000880s | 0.000850s | 0.000838s | byte equality observed |
| devector_test.test | 5 | 0.002915s | 0.002804s | 0.003598s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.000705s | 0.000708s | 0.000722s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.000689s | 0.000708s | 0.000713s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.000704s | 0.000726s | 0.000721s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.000706s | 0.000716s | 0.000730s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.000690s | 0.000715s | 0.000719s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.000698s | 0.000733s | 0.000710s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.000699s | 0.000720s | 0.000734s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.000698s | 0.000726s | 0.000729s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.000698s | 0.000719s | 0.000713s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.000716s | 0.000727s | 0.000726s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.000690s | 0.000712s | 0.000717s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.000709s | 0.000730s | 0.000730s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.000707s | 0.000724s | 0.000729s | byte equality observed |
| flat_map_adaptor_test.test | 4 | 0.005646s | 0.005338s | 0.005420s | byte equality observed |
| flat_map_test.test | 4 | 0.006130s | 0.005724s | 0.005525s | byte equality observed |
| flat_set_adaptor_test.test | 4 | 0.005526s | 0.005006s | 0.005341s | byte equality observed |
| flat_set_test.test | 4 | 0.005423s | 0.004836s | 0.005201s | byte equality observed |
| flat_tree_test.test | 10 | 0.000720s | 0.000740s | 0.000741s | byte equality observed |
| global_resource_test.test | 10 | 0.000734s | 0.000756s | 0.000756s | byte equality observed |
| hub_api_test.test | 8 | 0.002381s | 0.002235s | 0.002182s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.000734s | 0.000745s | 0.000747s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.050491s | 0.055840s | 0.053708s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.000754s | 0.000793s | 0.000785s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.000781s | 0.000776s | 0.000758s | byte equality observed |
| hub_sort_test.test | 1 | 0.431360s | 0.440351s | 0.415076s | byte equality observed |
| hub_stability_test.test | 10 | 0.000964s | 0.000970s | 0.001006s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.000733s | 0.000752s | 0.000752s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.000741s | 0.000771s | 0.000766s | byte equality observed |
| is_constructible_test.test | 10 | 0.000331s | 0.000359s | 0.000725s | byte equality observed |
| list_test.test | 2 | 0.015269s | 0.015503s | 0.015966s | byte equality observed |
| map_test.test | 3 | 0.007567s | 0.007334s | 0.007244s | byte equality observed |
| memory_resource_test.test | 10 | 0.000732s | 0.000756s | 0.000758s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.000750s | 0.000769s | 0.000768s | byte equality observed |
| nest_api_test.test | 10 | 0.001636s | 0.001640s | 0.001664s | byte equality observed |
| nest_test.test | 10 | 0.000758s | 0.000798s | 0.000788s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001111s | 0.001113s | 0.001116s | byte equality observed |
| node_allocator_test.test | 3 | 0.006527s | 0.006573s | 0.006704s | byte equality observed |
| node_handle_test.test | 10 | 0.000760s | 0.000740s | 0.000733s | byte equality observed |
| null_iterators_test.test | 10 | 0.000751s | 0.000759s | 0.000733s | byte equality observed |
| pair_test.test | 10 | 0.000758s | 0.000753s | 0.000738s | byte equality observed |
| pmr_deque_test.test | 10 | 0.000731s | 0.000743s | 0.000737s | byte equality observed |
| pmr_devector_test.test | 10 | 0.000747s | 0.000744s | 0.000743s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.000752s | 0.000734s | 0.000733s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.000743s | 0.000737s | 0.000736s | byte equality observed |
| pmr_hub_test.test | 10 | 0.000746s | 0.000750s | 0.000737s | byte equality observed |
| pmr_list_test.test | 10 | 0.000730s | 0.000738s | 0.000730s | byte equality observed |
| pmr_map_test.test | 10 | 0.000731s | 0.000733s | 0.000735s | byte equality observed |
| pmr_nest_test.test | 10 | 0.000744s | 0.000741s | 0.000746s | byte equality observed |
| pmr_set_test.test | 10 | 0.000744s | 0.000722s | 0.000746s | byte equality observed |
| pmr_slist_test.test | 10 | 0.000740s | 0.000731s | 0.000731s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.000739s | 0.000743s | 0.000738s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.000737s | 0.000738s | 0.000743s | byte equality observed |
| pmr_string_test.test | 10 | 0.000361s | 0.000358s | 0.000775s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000361s | 0.000360s | 0.000817s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.000772s | 0.000773s | 0.000807s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.000769s | 0.000768s | 0.000822s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.000762s | 0.000753s | 0.000797s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.000761s | 0.000757s | 0.000784s | byte equality observed |
| segtor_options_test.test | 10 | 0.000808s | 0.000797s | 0.000821s | byte equality observed |
| segtor_test.test | 1 | 0.462846s | 0.463817s | 0.502590s | byte equality observed |
| set_test.test | 2 | 0.010806s | 0.009445s | 0.010336s | byte equality observed |
| slist_test.test | 2 | 0.016150s | 0.015984s | 0.016029s | byte equality observed |
| small_vector_options_test.test | 10 | 0.000840s | 0.000806s | 0.000819s | byte equality observed |
| small_vector_test.test | 7 | 0.001694s | 0.001589s | 0.002731s | byte equality observed |
| stable_vector_test.test | 1 | 0.027463s | 0.027936s | 0.028413s | byte equality observed |
| static_vector_options_test.test | 10 | 0.000788s | 0.000759s | 0.000789s | byte equality observed |
| static_vector_test.test | 10 | 0.001048s | 0.000977s | 0.001009s | byte equality observed |
| string_options_test.test | 10 | 0.000779s | 0.000780s | 0.000757s | byte equality observed |
| string_test.test | 3 | 0.008913s | 0.008937s | 0.009240s | byte equality observed |
| string_view_compat_test.test | 10 | 0.000752s | 0.000757s | 0.000725s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.000783s | 0.000781s | 0.000776s | byte equality observed |
| throw_exception_test.test | 10 | 0.000718s | 0.000728s | 0.000734s | byte equality observed |
| tree_test.test | 10 | 0.000727s | 0.000715s | 0.000726s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.000776s | 0.000771s | 0.000803s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.000725s | 0.000710s | 0.000725s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000320s | 0.000327s | 0.000710s | byte equality observed |
| vector_options_test.test | 10 | 0.000840s | 0.000858s | 0.000833s | byte equality observed |
| vector_test.test | 5 | 0.002885s | 0.003074s | 0.003934s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53260633985).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
