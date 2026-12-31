# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 8.102186 | 41.470428 | 38.472252 | 0.007210 | 0.005743 | 0.010375 |
| vector_options_test.test | RUN | 0.421418 | 1.995490 | 1.752600 | 0.002285 | 0.002314 | 0.002358 |
| uses_allocator_test.test | RUN | 0.076416 | 0.168480 | 0.245454 | 0.000798 | 0.000830 | 0.002042 |
| uses_allocator_construction_test.test | RUN | 0.232459 | 0.636770 | 0.876184 | 0.001930 | 0.001896 | 0.001978 |
| unsynchronized_pool_resource_test.test | RUN | 0.297753 | 1.865601 | 1.052206 | 0.002122 | 0.002326 | 0.002081 |
| tree_test.test | RUN | 1.188604 | 6.321788 | 5.733325 | 0.001697 | 0.002025 | 0.002006 |
| throw_exception_test.test | RUN | 0.178450 | 0.349974 | 0.527041 | 0.001928 | 0.002084 | 0.002052 |
| synchronized_pool_resource_test.test | RUN | 0.304836 | 1.850278 | 1.052165 | 0.001916 | 0.002290 | 0.002212 |
| string_view_compat_test.test | RUN | 0.509148 | 3.645350 | 2.112224 | 0.001882 | 0.002112 | 0.002092 |
| string_test.test | RUN | 2.225094 | 13.446502 | 10.716197 | 0.021636 | 0.021833 | 0.022477 |
| string_options_test.test | RUN | 0.420633 | 2.986385 | 1.649380 | 0.002076 | 0.002211 | 0.002062 |
| static_vector_test.test | RUN | 2.106105 | 11.091486 | 10.494568 | 0.002738 | 0.002744 | 0.002725 |
| static_vector_options_test.test | RUN | 0.283285 | 0.805714 | 1.056370 | 0.002048 | 0.002230 | 0.002234 |
| stable_vector_test.test | RUN | 4.793849 | 22.477566 | 19.534080 | 0.035809 | 0.036982 | 0.038508 |
| small_vector_test.test | RUN | 3.337089 | 15.796271 | 14.209039 | 0.004547 | 0.004074 | 0.007156 |
| small_vector_options_test.test | RUN | 0.467131 | 1.960708 | 2.035356 | 0.002238 | 0.002204 | 0.002295 |
| slist_test.test | RUN | 2.801940 | 14.205719 | 12.801200 | 0.031592 | 0.033801 | 0.033898 |
| set_test.test | RUN | 4.154122 | 26.725522 | 23.392330 | 0.020454 | 0.017862 | 0.019776 |
| segtor_test.test | RUN | 5.827934 | 29.381544 | 25.756226 | 0.969366 | 0.916337 | 0.922335 |
| segtor_options_test.test | RUN | 0.343522 | 0.878571 | 1.317923 | 0.002138 | 0.002077 | 0.002113 |
| scoped_allocator_usage_test.test | RUN | 1.066257 | 4.628329 | 4.540327 | 0.002107 | 0.001895 | 0.001883 |
| scoped_allocator_adaptor_test.test | RUN | 0.549748 | 1.321037 | 2.143024 | 0.001946 | 0.001897 | 0.001972 |
| resource_adaptor_test.test | RUN | 0.259985 | 0.771446 | 0.918753 | 0.001914 | 0.002227 | 0.002103 |
| polymorphic_allocator_test.test | RUN | 0.229994 | 0.641522 | 0.798224 | 0.001908 | 0.002066 | 0.002018 |
| pmr_vector_test.test | RUN | 0.120324 | 0.258698 | 0.388058 | 0.000818 | 0.000883 | 0.001896 |
| pmr_string_test.test | RUN | 0.242621 | 0.531426 | 0.775687 | 0.000791 | 0.000907 | 0.001904 |
| pmr_stable_vector_test.test | RUN | 0.258735 | 0.808509 | 1.045325 | 0.001829 | 0.002062 | 0.002071 |
| pmr_small_vector_test.test | RUN | 0.144727 | 0.337940 | 0.497236 | 0.001828 | 0.002032 | 0.002041 |
| pmr_slist_test.test | RUN | 0.206166 | 1.007543 | 1.012740 | 0.001687 | 0.001942 | 0.001911 |
| pmr_set_test.test | RUN | 0.231989 | 0.541797 | 0.836647 | 0.001864 | 0.001968 | 0.001959 |
| pmr_nest_test.test | RUN | 0.177188 | 0.391742 | 0.553083 | 0.001832 | 0.002068 | 0.001831 |
| pmr_map_test.test | RUN | 0.241196 | 0.598611 | 0.772526 | 0.001763 | 0.002126 | 0.002028 |
| pmr_list_test.test | RUN | 0.166126 | 0.365847 | 0.576453 | 0.001972 | 0.002066 | 0.001880 |
| pmr_hub_test.test | RUN | 0.225379 | 0.511684 | 0.742053 | 0.001948 | 0.002173 | 0.002042 |
| pmr_flat_set_test.test | RUN | 0.170025 | 0.383646 | 0.564331 | 0.001829 | 0.002206 | 0.002035 |
| pmr_flat_map_test.test | RUN | 0.210864 | 0.439143 | 0.753429 | 0.001940 | 0.001918 | 0.001744 |
| pmr_devector_test.test | RUN | 0.139660 | 0.387418 | 0.470580 | 0.001842 | 0.001946 | 0.001596 |
| pmr_deque_test.test | RUN | 0.133706 | 0.325197 | 0.476377 | 0.001830 | 0.001967 | 0.001802 |
| pair_test.test | RUN | 0.367357 | 0.785835 | 1.135209 | 0.001994 | 0.002101 | 0.002067 |
| null_iterators_test.test | RUN | 0.515729 | 1.463525 | 1.806424 | 0.001643 | 0.002076 | 0.001960 |
| node_handle_test.test | RUN | 0.250039 | 1.820148 | 0.756580 | 0.001614 | 0.002114 | 0.002077 |
| node_allocator_test.test | RUN | 3.228745 | 17.602542 | 15.540658 | 0.013552 | 0.011678 | 0.012876 |
| new_delete_resource_test.test | RUN | 0.270943 | 1.134401 | 1.092713 | 0.002953 | 0.002899 | 0.002822 |
| nest_test.test | RUN | 0.634629 | 4.883430 | 3.624590 | 0.001794 | 0.002204 | 0.002028 |
| nest_api_test.test | RUN | 1.206802 | 9.286625 | 7.017341 | 0.003105 | 0.003225 | 0.003160 |
| monotonic_buffer_resource_test.test | RUN | 0.300780 | 1.917027 | 1.085737 | 0.001784 | 0.002014 | 0.001760 |
| memory_resource_test.test | RUN | 0.184245 | 0.562614 | 0.647577 | 0.001867 | 0.002106 | 0.002054 |
| map_test.test | RUN | 5.781222 | 30.558873 | 33.497613 | 0.014585 | 0.015019 | 0.013840 |
| list_test.test | RUN | 3.148783 | 15.671533 | 13.447516 | 0.033732 | 0.034166 | 0.033116 |
| is_constructible_test.test | RUN | 0.109722 | 0.207105 | 0.387983 | 0.000852 | 0.000836 | 0.002070 |
| insert_vs_emplace_test.test | RUN | 0.343787 | 1.310405 | 2.044883 | 0.002028 | 0.002112 | 0.002148 |
| hub_uses_allocator_test.test | RUN | 0.370358 | 1.089659 | 1.515714 | 0.001998 | 0.002024 | 0.002026 |
| hub_stability_test.test | RUN | 0.783269 | 5.073871 | 4.521517 | 0.002224 | 0.002498 | 0.002292 |
| hub_sort_test.test | RUN | 0.504288 | 2.373895 | 2.307786 | 0.639385 | 0.641499 | 0.617376 |
| hub_pocxx_test.test | RUN | 0.425631 | 2.737398 | 1.734255 | 0.002057 | 0.002335 | 0.001715 |
| hub_new_extended_alignment_test.test | RUN | 0.270628 | 0.824936 | 0.955910 | 0.002080 | 0.001908 | 0.001950 |
| hub_exception_safety_test.test | RUN | 1.016135 | 6.405021 | 4.461932 | 0.104242 | 0.118113 | 0.107571 |
| hub_empty_sort_test.test | RUN | 0.295451 | 0.778624 | 1.172890 | 0.001974 | 0.002376 | 0.002036 |
| hub_api_test.test | RUN | 3.170472 | 26.087476 | 15.170141 | 0.004931 | 0.004571 | 0.004227 |
| global_resource_test.test | RUN | 0.181750 | 0.541731 | 0.643911 | 0.002231 | 0.002121 | 0.002116 |
| flat_tree_test.test | RUN | 5.410634 | 38.467589 | 27.606891 | 0.001832 | 0.001782 | 0.001726 |
| flat_set_test.test | RUN | 6.558933 | 48.814716 | 34.348873 | 0.010788 | 0.009657 | 0.010155 |
| flat_set_adaptor_test.test | RUN | 5.120842 | 43.846429 | 27.617529 | 0.010483 | 0.009723 | 0.010678 |
| flat_map_test.test | RUN | 10.409601 | 72.591579 | 57.997876 | 0.011656 | 0.011460 | 0.010880 |
| flat_map_adaptor_test.test | RUN | 6.892215 | 54.007817 | 41.613657 | 0.010932 | 0.010447 | 0.010293 |
| explicit_inst_vector_test.test | RUN | 1.113567 | 7.347745 | 6.135424 | 0.002017 | 0.002030 | 0.001855 |
| explicit_inst_string_test.test | RUN | 1.533743 | 12.501795 | 8.353477 | 0.001860 | 0.001956 | 0.001794 |
| explicit_inst_static_vector_test.test | RUN | 0.154199 | 0.506382 | 0.649311 | 0.001920 | 0.001774 | 0.001948 |
| explicit_inst_stable_vector_test.test | RUN | 0.922380 | 4.571786 | 4.023322 | 0.001964 | 0.002038 | 0.001830 |
| explicit_inst_small_vector_test.test | RUN | 0.758812 | 4.161166 | 3.626313 | 0.001790 | 0.002067 | 0.002100 |
| explicit_inst_slist_test.test | RUN | 0.606220 | 3.809951 | 3.023433 | 0.001952 | 0.002102 | 0.001910 |
| explicit_inst_set_test.test | RUN | 0.820676 | 4.519664 | 3.513430 | 0.001958 | 0.002106 | 0.001972 |
| explicit_inst_map_test.test | RUN | 0.876017 | 4.662496 | 3.874775 | 0.001969 | 0.002080 | 0.002036 |
| explicit_inst_list_test.test | RUN | 0.211058 | 1.063571 | 1.023367 | 0.001925 | 0.002221 | 0.001933 |
| explicit_inst_flat_set_test.test | RUN | 4.312504 | 33.009766 | 21.479847 | 0.002189 | 0.002014 | 0.001883 |
| explicit_inst_flat_map_test.test | RUN | 4.845029 | 34.597584 | 23.838182 | 0.002164 | 0.002048 | 0.002040 |
| explicit_inst_devector_test.test | RUN | 0.636641 | 4.155606 | 3.021700 | 0.002010 | 0.002112 | 0.001833 |
| explicit_inst_deque_test.test | RUN | 0.665658 | 4.585212 | 3.212916 | 0.002178 | 0.002244 | 0.001882 |
| devector_test.test | RUN | 8.807206 | 52.714959 | 37.127999 | 0.004130 | 0.004208 | 0.005412 |
| devector_options_test.test | RUN | 0.423063 | 2.538225 | 2.007190 | 0.002584 | 0.002409 | 0.002230 |
| deque_test.test | RUN | 5.970540 | 31.390175 | 27.144808 | 0.427532 | 0.431104 | 0.544768 |
| deque_options_test.test | RUN | 0.353045 | 0.954199 | 1.279914 | 0.002227 | 0.002166 | 0.002034 |
| copy_move_algo_test.test | RUN | 0.318524 | 1.147491 | 1.244569 | 0.002388 | 0.002198 | 0.002299 |
| common_iterator_test.test | RUN | 0.024880 | 0.063738 | 0.068555 | 0.000787 | 0.000754 | 0.002025 |
| boost_iterator_comp_test.test | RUN | 0.460410 | 1.344841 | 1.930402 | 0.002104 | 0.002108 | 0.002118 |
| allocator_traits_test.test | RUN | 0.274749 | 0.638766 | 0.934329 | 0.002048 | 0.002133 | 0.002022 |
| alloc_full_test.test | RUN | 0.289455 | 1.247601 | 1.098525 | 0.005954 | 0.006382 | 0.006216 |
| alloc_basic_test.test | RUN | 0.252450 | 0.909840 | 0.928217 | 0.002244 | 0.002134 | 0.002254 |
| adaptive_pool_test.test | RUN | 2.435977 | 12.814077 | 15.647790 | 0.012472 | 0.011835 | 0.019813 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.994× | 0.995×, 0.993× | 1.001× |
| clang | 1.037× | 1.030×, 1.044× | 1.006× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52942221194).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 2 | 0.012944s | 0.011729s | 0.013438s | byte equality observed |
| alloc_basic_test.test | 10 | 0.001239s | 0.001217s | 0.001200s | byte equality observed |
| alloc_full_test.test | 6 | 0.003764s | 0.003808s | 0.003794s | byte equality observed |
| allocator_traits_test.test | 10 | 0.001140s | 0.001121s | 0.001137s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.001225s | 0.001199s | 0.001200s | byte equality observed |
| common_iterator_test.test | 10 | 0.000578s | 0.000588s | 0.001126s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001404s | 0.001353s | 0.001331s | byte equality observed |
| deque_options_test.test | 10 | 0.001238s | 0.001267s | 0.001245s | byte equality observed |
| deque_test.test | 1 | 0.487897s | 0.476744s | 0.588166s | byte equality observed |
| devector_options_test.test | 10 | 0.001360s | 0.001266s | 0.001241s | byte equality observed |
| devector_test.test | 4 | 0.003622s | 0.003539s | 0.004785s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.001069s | 0.001112s | 0.001077s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.001082s | 0.001098s | 0.001077s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.001078s | 0.001103s | 0.001083s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.001071s | 0.001102s | 0.001068s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.001061s | 0.001087s | 0.001064s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.001082s | 0.001103s | 0.001078s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.001074s | 0.001091s | 0.001090s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.001075s | 0.001094s | 0.001082s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.001075s | 0.001097s | 0.001081s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.001078s | 0.001098s | 0.001082s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.001081s | 0.001071s | 0.001066s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.001073s | 0.001088s | 0.001082s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.001072s | 0.001106s | 0.001074s | byte equality observed |
| flat_map_adaptor_test.test | 3 | 0.006939s | 0.006738s | 0.006773s | byte equality observed |
| flat_map_test.test | 3 | 0.007414s | 0.007187s | 0.007010s | byte equality observed |
| flat_set_adaptor_test.test | 3 | 0.007075s | 0.006421s | 0.006978s | byte equality observed |
| flat_set_test.test | 3 | 0.006931s | 0.006175s | 0.006882s | byte equality observed |
| flat_tree_test.test | 10 | 0.001087s | 0.001118s | 0.001101s | byte equality observed |
| global_resource_test.test | 10 | 0.001108s | 0.001132s | 0.001123s | byte equality observed |
| hub_api_test.test | 6 | 0.002955s | 0.002768s | 0.002628s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.001079s | 0.001122s | 0.001097s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.073519s | 0.080600s | 0.072102s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.001165s | 0.001188s | 0.001156s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.001133s | 0.001189s | 0.001147s | byte equality observed |
| hub_sort_test.test | 1 | 0.513672s | 0.515213s | 0.496229s | byte equality observed |
| hub_stability_test.test | 10 | 0.001391s | 0.001375s | 0.001381s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.001119s | 0.001097s | 0.001075s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.001140s | 0.001148s | 0.001101s | byte equality observed |
| is_constructible_test.test | 10 | 0.000544s | 0.000535s | 0.001047s | byte equality observed |
| list_test.test | 1 | 0.021396s | 0.020739s | 0.021132s | byte equality observed |
| map_test.test | 3 | 0.009245s | 0.009281s | 0.009092s | byte equality observed |
| memory_resource_test.test | 10 | 0.001122s | 0.001125s | 0.001093s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.001128s | 0.001121s | 0.001131s | byte equality observed |
| nest_api_test.test | 9 | 0.001896s | 0.001933s | 0.001946s | byte equality observed |
| nest_test.test | 10 | 0.001161s | 0.001152s | 0.001112s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001656s | 0.001673s | 0.001638s | byte equality observed |
| node_allocator_test.test | 3 | 0.008718s | 0.008476s | 0.008522s | byte equality observed |
| node_handle_test.test | 10 | 0.001143s | 0.001124s | 0.001098s | byte equality observed |
| null_iterators_test.test | 10 | 0.001119s | 0.001118s | 0.001085s | byte equality observed |
| pair_test.test | 10 | 0.001112s | 0.001108s | 0.001073s | byte equality observed |
| pmr_deque_test.test | 10 | 0.001101s | 0.001101s | 0.001056s | byte equality observed |
| pmr_devector_test.test | 10 | 0.001099s | 0.001089s | 0.001063s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.001093s | 0.001095s | 0.001056s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.001092s | 0.001110s | 0.001063s | byte equality observed |
| pmr_hub_test.test | 10 | 0.001098s | 0.001117s | 0.001065s | byte equality observed |
| pmr_list_test.test | 10 | 0.001090s | 0.001111s | 0.001076s | byte equality observed |
| pmr_map_test.test | 10 | 0.001095s | 0.001102s | 0.001108s | byte equality observed |
| pmr_nest_test.test | 10 | 0.001096s | 0.001112s | 0.001146s | byte equality observed |
| pmr_set_test.test | 10 | 0.001096s | 0.001096s | 0.001167s | byte equality observed |
| pmr_slist_test.test | 10 | 0.001096s | 0.001114s | 0.001187s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.001100s | 0.001117s | 0.001148s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.001098s | 0.001120s | 0.001224s | byte equality observed |
| pmr_string_test.test | 10 | 0.000554s | 0.000553s | 0.001137s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000552s | 0.000546s | 0.001203s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.001160s | 0.001158s | 0.001170s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.001133s | 0.001205s | 0.001235s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.001201s | 0.001227s | 0.001198s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.001207s | 0.001232s | 0.001203s | byte equality observed |
| segtor_options_test.test | 10 | 0.001176s | 0.001230s | 0.001168s | byte equality observed |
| segtor_test.test | 1 | 0.465375s | 0.449711s | 0.455817s | byte equality observed |
| set_test.test | 2 | 0.013158s | 0.011835s | 0.013139s | byte equality observed |
| slist_test.test | 1 | 0.020197s | 0.020145s | 0.020176s | byte equality observed |
| small_vector_options_test.test | 10 | 0.001228s | 0.001183s | 0.001188s | byte equality observed |
| small_vector_test.test | 5 | 0.002411s | 0.002213s | 0.004041s | byte equality observed |
| stable_vector_test.test | 1 | 0.029215s | 0.029687s | 0.030590s | byte equality observed |
| static_vector_options_test.test | 10 | 0.001190s | 0.001138s | 0.001146s | byte equality observed |
| static_vector_test.test | 10 | 0.001495s | 0.001439s | 0.001477s | byte equality observed |
| string_options_test.test | 10 | 0.001162s | 0.001157s | 0.001129s | byte equality observed |
| string_test.test | 2 | 0.014288s | 0.015282s | 0.014875s | byte equality observed |
| string_view_compat_test.test | 10 | 0.001110s | 0.001109s | 0.001092s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.001159s | 0.001192s | 0.001158s | byte equality observed |
| throw_exception_test.test | 10 | 0.001073s | 0.001105s | 0.001087s | byte equality observed |
| tree_test.test | 10 | 0.001087s | 0.001123s | 0.001085s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.001167s | 0.001174s | 0.001148s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.001090s | 0.001111s | 0.001072s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000546s | 0.000551s | 0.001076s | byte equality observed |
| vector_options_test.test | 10 | 0.001271s | 0.001304s | 0.001240s | byte equality observed |
| vector_test.test | 4 | 0.003942s | 0.003890s | 0.005480s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52942221194).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
