# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 6.067110 | 29.786408 | 24.626485 | 0.004466 | 0.004621 | 0.005918 |
| vector_options_test.test | RUN | 0.270405 | 1.312506 | 0.998146 | 0.001439 | 0.001560 | 0.001437 |
| uses_allocator_test.test | RUN | 0.043458 | 0.099632 | 0.125211 | 0.000515 | 0.000540 | 0.001227 |
| uses_allocator_construction_test.test | RUN | 0.134553 | 0.381198 | 0.427984 | 0.001267 | 0.001298 | 0.001245 |
| unsynchronized_pool_resource_test.test | RUN | 0.181917 | 1.207939 | 0.572042 | 0.001382 | 0.001422 | 0.001441 |
| tree_test.test | RUN | 0.814899 | 4.403308 | 3.328055 | 0.001308 | 0.001291 | 0.001307 |
| throw_exception_test.test | RUN | 0.098881 | 0.249331 | 0.285194 | 0.001356 | 0.001477 | 0.001225 |
| synchronized_pool_resource_test.test | RUN | 0.183426 | 1.202625 | 0.572089 | 0.001541 | 0.001427 | 0.001441 |
| string_view_compat_test.test | RUN | 0.323453 | 2.458653 | 1.121530 | 0.001285 | 0.001531 | 0.001526 |
| string_test.test | RUN | 1.622506 | 9.479564 | 6.371555 | 0.013640 | 0.013009 | 0.013325 |
| string_options_test.test | RUN | 0.266280 | 1.952616 | 0.992845 | 0.001318 | 0.001392 | 0.001333 |
| static_vector_test.test | RUN | 1.541034 | 7.815513 | 6.447317 | 0.002006 | 0.001730 | 0.001754 |
| static_vector_options_test.test | RUN | 0.176245 | 0.500912 | 0.555396 | 0.001261 | 0.001467 | 0.001458 |
| stable_vector_test.test | RUN | 3.687975 | 16.489200 | 12.698328 | 0.032001 | 0.032216 | 0.033343 |
| small_vector_test.test | RUN | 2.440607 | 11.437114 | 9.020239 | 0.002709 | 0.002461 | 0.004526 |
| small_vector_options_test.test | RUN | 0.316723 | 1.322623 | 1.161344 | 0.001388 | 0.001534 | 0.001376 |
| slist_test.test | RUN | 2.076348 | 10.349426 | 7.932240 | 0.022379 | 0.021842 | 0.022895 |
| set_test.test | RUN | 3.072139 | 19.320200 | 14.693330 | 0.014633 | 0.013026 | 0.013774 |
| segtor_test.test | RUN | 4.474910 | 21.202113 | 16.422821 | 0.726241 | 0.745332 | 0.718981 |
| segtor_options_test.test | RUN | 0.206664 | 0.574614 | 0.678480 | 0.001473 | 0.001509 | 0.001502 |
| scoped_allocator_usage_test.test | RUN | 0.713992 | 3.089112 | 2.630679 | 0.001485 | 0.001447 | 0.001220 |
| scoped_allocator_adaptor_test.test | RUN | 0.336339 | 0.852861 | 1.121968 | 0.001259 | 0.001172 | 0.001276 |
| resource_adaptor_test.test | RUN | 0.161518 | 0.490180 | 0.497303 | 0.001484 | 0.001320 | 0.001305 |
| polymorphic_allocator_test.test | RUN | 0.135142 | 0.396879 | 0.410903 | 0.001484 | 0.001447 | 0.001117 |
| pmr_vector_test.test | RUN | 0.074541 | 0.146773 | 0.209809 | 0.000543 | 0.000564 | 0.001064 |
| pmr_string_test.test | RUN | 0.147332 | 0.309653 | 0.413694 | 0.000589 | 0.000563 | 0.001273 |
| pmr_stable_vector_test.test | RUN | 0.174353 | 0.526711 | 0.595521 | 0.001543 | 0.001293 | 0.001229 |
| pmr_small_vector_test.test | RUN | 0.092319 | 0.204305 | 0.262032 | 0.001494 | 0.001276 | 0.001234 |
| pmr_slist_test.test | RUN | 0.137744 | 0.712047 | 0.601819 | 0.001451 | 0.001487 | 0.001235 |
| pmr_set_test.test | RUN | 0.144401 | 0.345413 | 0.446266 | 0.001313 | 0.001388 | 0.001229 |
| pmr_nest_test.test | RUN | 0.104453 | 0.236054 | 0.298562 | 0.001204 | 0.001450 | 0.001410 |
| pmr_map_test.test | RUN | 0.152241 | 0.360226 | 0.442387 | 0.001186 | 0.001339 | 0.001321 |
| pmr_list_test.test | RUN | 0.095315 | 0.220479 | 0.286831 | 0.001245 | 0.001171 | 0.001246 |
| pmr_hub_test.test | RUN | 0.135650 | 0.301658 | 0.370805 | 0.001230 | 0.001059 | 0.001360 |
| pmr_flat_set_test.test | RUN | 0.104419 | 0.241371 | 0.333779 | 0.001271 | 0.001331 | 0.001224 |
| pmr_flat_map_test.test | RUN | 0.126854 | 0.275624 | 0.364208 | 0.001099 | 0.001152 | 0.001408 |
| pmr_devector_test.test | RUN | 0.086704 | 0.244112 | 0.290484 | 0.001246 | 0.001209 | 0.001454 |
| pmr_deque_test.test | RUN | 0.084721 | 0.195177 | 0.269877 | 0.001136 | 0.001522 | 0.001340 |
| pair_test.test | RUN | 0.211535 | 0.479341 | 0.626544 | 0.001336 | 0.001385 | 0.001225 |
| null_iterators_test.test | RUN | 0.324866 | 0.952276 | 0.997053 | 0.001164 | 0.001320 | 0.001256 |
| node_handle_test.test | RUN | 0.150888 | 1.225165 | 0.422587 | 0.001193 | 0.001435 | 0.001186 |
| node_allocator_test.test | RUN | 2.410320 | 12.773321 | 9.879240 | 0.009838 | 0.009526 | 0.009451 |
| new_delete_resource_test.test | RUN | 0.176156 | 0.724792 | 0.584102 | 0.001854 | 0.001964 | 0.001838 |
| nest_test.test | RUN | 0.498325 | 3.446619 | 2.126843 | 0.001382 | 0.001388 | 0.001304 |
| nest_api_test.test | RUN | 0.776478 | 6.661600 | 4.214266 | 0.002148 | 0.002560 | 0.002292 |
| monotonic_buffer_resource_test.test | RUN | 0.191567 | 1.322497 | 0.600744 | 0.001340 | 0.001521 | 0.001145 |
| memory_resource_test.test | RUN | 0.110230 | 0.367750 | 0.345672 | 0.001250 | 0.001468 | 0.001330 |
| map_test.test | RUN | 4.302029 | 21.864572 | 20.937124 | 0.010880 | 0.010014 | 0.009912 |
| list_test.test | RUN | 2.265578 | 11.142970 | 8.876199 | 0.021404 | 0.022070 | 0.021506 |
| is_constructible_test.test | RUN | 0.066619 | 0.129816 | 0.190350 | 0.000514 | 0.000563 | 0.001177 |
| insert_vs_emplace_test.test | RUN | 0.221526 | 0.860286 | 1.121160 | 0.001342 | 0.001526 | 0.001345 |
| hub_uses_allocator_test.test | RUN | 0.236998 | 0.730450 | 0.804710 | 0.001208 | 0.001519 | 0.001332 |
| hub_stability_test.test | RUN | 0.524011 | 3.503077 | 2.928089 | 0.001444 | 0.001715 | 0.001617 |
| hub_sort_test.test | RUN | 0.329388 | 1.576627 | 1.357728 | 0.524074 | 0.555917 | 0.510475 |
| hub_pocxx_test.test | RUN | 0.290564 | 1.868503 | 0.992016 | 0.001326 | 0.001382 | 0.001326 |
| hub_new_extended_alignment_test.test | RUN | 0.166913 | 0.559916 | 0.522970 | 0.001334 | 0.001549 | 0.001296 |
| hub_exception_safety_test.test | RUN | 0.736902 | 4.437969 | 2.943906 | 0.066817 | 0.071310 | 0.070551 |
| hub_empty_sort_test.test | RUN | 0.182284 | 0.499639 | 0.610605 | 0.001241 | 0.001423 | 0.001252 |
| hub_api_test.test | RUN | 2.362421 | 17.643598 | 9.514714 | 0.003760 | 0.003231 | 0.003225 |
| global_resource_test.test | RUN | 0.100224 | 0.339465 | 0.309217 | 0.001263 | 0.001328 | 0.001481 |
| flat_tree_test.test | RUN | 4.209782 | 27.526656 | 17.985032 | 0.001254 | 0.001384 | 0.001401 |
| flat_set_test.test | RUN | 5.049178 | 34.895620 | 23.414822 | 0.007320 | 0.006849 | 0.007150 |
| flat_set_adaptor_test.test | RUN | 3.880454 | 30.379938 | 18.125495 | 0.007076 | 0.006937 | 0.007197 |
| flat_map_test.test | RUN | 8.037346 | 51.932369 | 37.777491 | 0.008705 | 0.008256 | 0.007881 |
| flat_map_adaptor_test.test | RUN | 5.337668 | 37.538956 | 26.372889 | 0.007702 | 0.007778 | 0.007507 |
| explicit_inst_vector_test.test | RUN | 0.780572 | 5.061664 | 4.100164 | 0.001224 | 0.001220 | 0.001363 |
| explicit_inst_string_test.test | RUN | 1.134952 | 8.944307 | 5.715454 | 0.001206 | 0.001392 | 0.001265 |
| explicit_inst_static_vector_test.test | RUN | 0.095789 | 0.318497 | 0.387620 | 0.001157 | 0.001191 | 0.001372 |
| explicit_inst_stable_vector_test.test | RUN | 0.649396 | 3.206621 | 2.618970 | 0.001286 | 0.001323 | 0.001455 |
| explicit_inst_small_vector_test.test | RUN | 0.529881 | 2.934716 | 2.308948 | 0.001258 | 0.001266 | 0.001253 |
| explicit_inst_slist_test.test | RUN | 0.404112 | 2.623463 | 1.787407 | 0.001280 | 0.001446 | 0.001245 |
| explicit_inst_set_test.test | RUN | 0.553250 | 3.037500 | 2.082478 | 0.001280 | 0.001320 | 0.001226 |
| explicit_inst_map_test.test | RUN | 0.603426 | 3.215430 | 2.349246 | 0.001381 | 0.001340 | 0.001200 |
| explicit_inst_list_test.test | RUN | 0.139049 | 0.715726 | 0.582980 | 0.001255 | 0.001504 | 0.001248 |
| explicit_inst_flat_set_test.test | RUN | 3.310663 | 23.397652 | 13.868368 | 0.001387 | 0.001692 | 0.001251 |
| explicit_inst_flat_map_test.test | RUN | 3.709519 | 24.567611 | 15.424337 | 0.001323 | 0.001269 | 0.001209 |
| explicit_inst_devector_test.test | RUN | 0.442078 | 2.860415 | 1.885010 | 0.001367 | 0.001381 | 0.001230 |
| explicit_inst_deque_test.test | RUN | 0.446647 | 3.091866 | 2.027102 | 0.001244 | 0.001273 | 0.001227 |
| devector_test.test | RUN | 6.564583 | 35.375355 | 25.702794 | 0.003135 | 0.003148 | 0.003838 |
| devector_options_test.test | RUN | 0.278950 | 1.704172 | 1.044431 | 0.001535 | 0.001710 | 0.001438 |
| deque_test.test | RUN | 4.490108 | 24.486789 | 17.987247 | 0.359419 | 0.363845 | 0.438089 |
| deque_options_test.test | RUN | 0.218922 | 0.605171 | 0.740807 | 0.001346 | 0.001594 | 0.001297 |
| copy_move_algo_test.test | RUN | 0.199695 | 0.701647 | 0.590253 | 0.001639 | 0.001651 | 0.001394 |
| common_iterator_test.test | RUN | 0.013699 | 0.035973 | 0.036978 | 0.000503 | 0.000596 | 0.001289 |
| boost_iterator_comp_test.test | RUN | 0.281457 | 0.893509 | 1.009982 | 0.001131 | 0.001092 | 0.001326 |
| allocator_traits_test.test | RUN | 0.161197 | 0.374686 | 0.458941 | 0.001282 | 0.001142 | 0.001471 |
| alloc_full_test.test | RUN | 0.178870 | 0.821345 | 0.717961 | 0.003998 | 0.004152 | 0.004265 |
| alloc_basic_test.test | RUN | 0.153237 | 0.582034 | 0.522835 | 0.001334 | 0.001372 | 0.001324 |
| adaptive_pool_test.test | RUN | 2.080962 | 13.868500 | 9.862532 | 0.012358 | 0.011870 | 0.012330 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.009× | 1.006×, 1.012× | 1.004× |
| clang | 1.064× | 1.068×, 1.061× | 0.999× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52910826791).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 3 | 0.008696s | 0.008252s | 0.009129s | byte equality observed |
| alloc_basic_test.test | 10 | 0.000808s | 0.000793s | 0.000774s | byte equality observed |
| alloc_full_test.test | 8 | 0.002710s | 0.002658s | 0.002826s | byte equality observed |
| allocator_traits_test.test | 10 | 0.000747s | 0.000755s | 0.000756s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.000767s | 0.000784s | 0.000761s | byte equality observed |
| common_iterator_test.test | 10 | 0.000362s | 0.000358s | 0.000764s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001165s | 0.000881s | 0.000962s | byte equality observed |
| deque_options_test.test | 10 | 0.000836s | 0.000818s | 0.000799s | byte equality observed |
| deque_test.test | 1 | 0.367918s | 0.369522s | 0.443537s | byte equality observed |
| devector_options_test.test | 10 | 0.000875s | 0.000828s | 0.000824s | byte equality observed |
| devector_test.test | 5 | 0.002861s | 0.002774s | 0.003576s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.000711s | 0.000705s | 0.000700s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.000702s | 0.000693s | 0.000711s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.000705s | 0.000709s | 0.000707s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.000717s | 0.000715s | 0.000708s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.000702s | 0.000696s | 0.000697s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.000713s | 0.000710s | 0.000705s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.000718s | 0.000720s | 0.000706s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.000715s | 0.000713s | 0.000707s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.000715s | 0.000715s | 0.000706s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.000708s | 0.000720s | 0.000704s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.000701s | 0.000694s | 0.000698s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.000707s | 0.000717s | 0.000705s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.000707s | 0.000699s | 0.000706s | byte equality observed |
| flat_map_adaptor_test.test | 4 | 0.005669s | 0.005323s | 0.005386s | byte equality observed |
| flat_map_test.test | 4 | 0.006151s | 0.005695s | 0.005467s | byte equality observed |
| flat_set_adaptor_test.test | 4 | 0.005505s | 0.004987s | 0.005295s | byte equality observed |
| flat_set_test.test | 4 | 0.005444s | 0.004798s | 0.005149s | byte equality observed |
| flat_tree_test.test | 10 | 0.000716s | 0.000710s | 0.000709s | byte equality observed |
| global_resource_test.test | 10 | 0.000733s | 0.000731s | 0.000743s | byte equality observed |
| hub_api_test.test | 8 | 0.002370s | 0.002220s | 0.002141s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.000725s | 0.000738s | 0.000726s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.051492s | 0.052674s | 0.050803s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.000761s | 0.000760s | 0.000750s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.000760s | 0.000750s | 0.000746s | byte equality observed |
| hub_sort_test.test | 1 | 0.425782s | 0.438908s | 0.409809s | byte equality observed |
| hub_stability_test.test | 10 | 0.000965s | 0.000944s | 0.000969s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.000738s | 0.000740s | 0.000728s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.000741s | 0.000753s | 0.000760s | byte equality observed |
| is_constructible_test.test | 10 | 0.000342s | 0.000350s | 0.000715s | byte equality observed |
| list_test.test | 2 | 0.015309s | 0.015503s | 0.016239s | byte equality observed |
| map_test.test | 2 | 0.007556s | 0.007304s | 0.007202s | byte equality observed |
| memory_resource_test.test | 10 | 0.000734s | 0.000742s | 0.000740s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.000764s | 0.000740s | 0.000756s | byte equality observed |
| nest_api_test.test | 10 | 0.001630s | 0.001626s | 0.001645s | byte equality observed |
| nest_test.test | 10 | 0.000778s | 0.000758s | 0.000774s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001098s | 0.001149s | 0.001095s | byte equality observed |
| node_allocator_test.test | 3 | 0.006498s | 0.006622s | 0.006629s | byte equality observed |
| node_handle_test.test | 10 | 0.000750s | 0.000753s | 0.000739s | byte equality observed |
| null_iterators_test.test | 10 | 0.000751s | 0.000739s | 0.000730s | byte equality observed |
| pair_test.test | 10 | 0.000740s | 0.000740s | 0.000743s | byte equality observed |
| pmr_deque_test.test | 10 | 0.000727s | 0.000711s | 0.000718s | byte equality observed |
| pmr_devector_test.test | 10 | 0.000727s | 0.000708s | 0.000720s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.000716s | 0.000716s | 0.000707s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.000737s | 0.000703s | 0.000718s | byte equality observed |
| pmr_hub_test.test | 10 | 0.000718s | 0.000721s | 0.000729s | byte equality observed |
| pmr_list_test.test | 10 | 0.000732s | 0.000716s | 0.000732s | byte equality observed |
| pmr_map_test.test | 10 | 0.000723s | 0.000725s | 0.000719s | byte equality observed |
| pmr_nest_test.test | 10 | 0.000715s | 0.000730s | 0.000720s | byte equality observed |
| pmr_set_test.test | 10 | 0.000728s | 0.000720s | 0.000726s | byte equality observed |
| pmr_slist_test.test | 10 | 0.000725s | 0.000719s | 0.000724s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.000714s | 0.000723s | 0.000727s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.000733s | 0.000720s | 0.000741s | byte equality observed |
| pmr_string_test.test | 10 | 0.000345s | 0.000347s | 0.000734s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000341s | 0.000348s | 0.000762s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.000743s | 0.000746s | 0.000774s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.000740s | 0.000751s | 0.000787s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.000734s | 0.000740s | 0.000773s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.000732s | 0.000749s | 0.000787s | byte equality observed |
| segtor_options_test.test | 10 | 0.000793s | 0.000788s | 0.000806s | byte equality observed |
| segtor_test.test | 1 | 0.459081s | 0.462835s | 0.492871s | byte equality observed |
| set_test.test | 2 | 0.010834s | 0.009475s | 0.010281s | byte equality observed |
| slist_test.test | 2 | 0.016192s | 0.016022s | 0.015880s | byte equality observed |
| small_vector_options_test.test | 10 | 0.000822s | 0.000791s | 0.000804s | byte equality observed |
| small_vector_test.test | 7 | 0.001653s | 0.001564s | 0.002725s | byte equality observed |
| stable_vector_test.test | 1 | 0.027522s | 0.027939s | 0.028363s | byte equality observed |
| static_vector_options_test.test | 10 | 0.000778s | 0.000772s | 0.000781s | byte equality observed |
| static_vector_test.test | 10 | 0.001015s | 0.000966s | 0.001016s | byte equality observed |
| string_options_test.test | 10 | 0.000756s | 0.000778s | 0.000774s | byte equality observed |
| string_test.test | 3 | 0.008898s | 0.008903s | 0.009248s | byte equality observed |
| string_view_compat_test.test | 10 | 0.000727s | 0.000735s | 0.000734s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.000767s | 0.000768s | 0.000765s | byte equality observed |
| throw_exception_test.test | 10 | 0.000711s | 0.000715s | 0.000727s | byte equality observed |
| tree_test.test | 10 | 0.000720s | 0.000720s | 0.000712s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.000764s | 0.000775s | 0.000756s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.000719s | 0.000728s | 0.000710s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000345s | 0.000357s | 0.000694s | byte equality observed |
| vector_options_test.test | 10 | 0.000835s | 0.000841s | 0.000824s | byte equality observed |
| vector_test.test | 5 | 0.002850s | 0.002975s | 0.003891s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52910826791).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
