# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 4.841558 | 27.396021 | 21.728185 | 0.004228 | 0.004709 | 0.005788 |
| vector_options_test.test | RUN | 0.245813 | 1.208062 | 0.850181 | 0.001718 | 0.001842 | 0.001729 |
| uses_allocator_test.test | RUN | 0.043342 | 0.097117 | 0.110519 | 0.000653 | 0.000717 | 0.001551 |
| uses_allocator_construction_test.test | RUN | 0.127291 | 0.364623 | 0.392103 | 0.001524 | 0.001334 | 0.001638 |
| unsynchronized_pool_resource_test.test | RUN | 0.165026 | 1.078479 | 0.490150 | 0.001524 | 0.001873 | 0.001696 |
| tree_test.test | RUN | 0.695951 | 4.199063 | 2.888487 | 0.001627 | 0.001691 | 0.001574 |
| throw_exception_test.test | RUN | 0.097448 | 0.235359 | 0.250180 | 0.001670 | 0.001928 | 0.001663 |
| synchronized_pool_resource_test.test | RUN | 0.172419 | 1.099064 | 0.492775 | 0.001612 | 0.001992 | 0.001646 |
| string_view_compat_test.test | RUN | 0.284941 | 2.187836 | 0.962458 | 0.001456 | 0.001784 | 0.001677 |
| string_test.test | RUN | 1.317585 | 8.457246 | 5.679446 | 0.011257 | 0.011555 | 0.011937 |
| string_options_test.test | RUN | 0.239344 | 1.781656 | 0.861266 | 0.001662 | 0.001829 | 0.001622 |
| static_vector_test.test | RUN | 1.242842 | 7.134901 | 5.862920 | 0.001984 | 0.002114 | 0.002032 |
| static_vector_options_test.test | RUN | 0.165987 | 0.484350 | 0.487165 | 0.001706 | 0.001752 | 0.001648 |
| stable_vector_test.test | RUN | 2.968829 | 15.185548 | 11.236712 | 0.023389 | 0.024972 | 0.026127 |
| small_vector_test.test | RUN | 2.025057 | 10.571631 | 8.149884 | 0.002686 | 0.002437 | 0.004343 |
| small_vector_options_test.test | RUN | 0.270465 | 1.276306 | 0.950732 | 0.001636 | 0.001896 | 0.001686 |
| slist_test.test | RUN | 1.672153 | 9.557379 | 7.350357 | 0.017931 | 0.019760 | 0.019558 |
| set_test.test | RUN | 2.523131 | 17.318628 | 13.604114 | 0.011901 | 0.010926 | 0.012035 |
| segtor_test.test | RUN | 3.562457 | 18.600047 | 15.207867 | 0.453654 | 0.421760 | 0.384994 |
| segtor_options_test.test | RUN | 0.196943 | 0.576691 | 0.626089 | 0.001668 | 0.001889 | 0.001778 |
| scoped_allocator_usage_test.test | RUN | 0.661391 | 2.848243 | 2.546526 | 0.001567 | 0.001728 | 0.001612 |
| scoped_allocator_adaptor_test.test | RUN | 0.317221 | 0.816934 | 1.021639 | 0.001554 | 0.001765 | 0.001566 |
| resource_adaptor_test.test | RUN | 0.151359 | 0.469061 | 0.453205 | 0.001497 | 0.001796 | 0.001602 |
| polymorphic_allocator_test.test | RUN | 0.123424 | 0.394272 | 0.403496 | 0.001615 | 0.001637 | 0.001646 |
| pmr_vector_test.test | RUN | 0.068727 | 0.151055 | 0.203012 | 0.000727 | 0.000733 | 0.001488 |
| pmr_string_test.test | RUN | 0.139538 | 0.311491 | 0.398163 | 0.000665 | 0.000813 | 0.001667 |
| pmr_stable_vector_test.test | RUN | 0.153071 | 0.496975 | 0.581129 | 0.001495 | 0.001568 | 0.001666 |
| pmr_small_vector_test.test | RUN | 0.079206 | 0.198294 | 0.269119 | 0.001293 | 0.001490 | 0.001678 |
| pmr_slist_test.test | RUN | 0.121262 | 0.609129 | 0.588983 | 0.001600 | 0.001604 | 0.001660 |
| pmr_set_test.test | RUN | 0.125330 | 0.325825 | 0.351405 | 0.001335 | 0.001709 | 0.001438 |
| pmr_nest_test.test | RUN | 0.102998 | 0.219984 | 0.231401 | 0.001534 | 0.001638 | 0.001778 |
| pmr_map_test.test | RUN | 0.131728 | 0.339022 | 0.394154 | 0.001287 | 0.001610 | 0.001699 |
| pmr_list_test.test | RUN | 0.089199 | 0.210761 | 0.295367 | 0.001584 | 0.001594 | 0.001694 |
| pmr_hub_test.test | RUN | 0.133316 | 0.281914 | 0.343527 | 0.001542 | 0.001680 | 0.001706 |
| pmr_flat_set_test.test | RUN | 0.100977 | 0.223059 | 0.281816 | 0.001486 | 0.001654 | 0.001675 |
| pmr_flat_map_test.test | RUN | 0.116439 | 0.262007 | 0.347517 | 0.001207 | 0.001644 | 0.001500 |
| pmr_devector_test.test | RUN | 0.077438 | 0.232737 | 0.249712 | 0.001591 | 0.001649 | 0.001521 |
| pmr_deque_test.test | RUN | 0.081418 | 0.187180 | 0.250647 | 0.001545 | 0.001624 | 0.001608 |
| pair_test.test | RUN | 0.200185 | 0.459424 | 0.563588 | 0.001548 | 0.001681 | 0.001671 |
| null_iterators_test.test | RUN | 0.295720 | 0.881728 | 0.922721 | 0.001420 | 0.001639 | 0.001518 |
| node_handle_test.test | RUN | 0.133301 | 1.034644 | 0.393919 | 0.001184 | 0.001646 | 0.001712 |
| node_allocator_test.test | RUN | 1.937550 | 11.189333 | 9.161537 | 0.008034 | 0.008208 | 0.009137 |
| new_delete_resource_test.test | RUN | 0.164881 | 0.621935 | 0.558764 | 0.002094 | 0.002146 | 0.002312 |
| nest_test.test | RUN | 0.412269 | 2.991417 | 2.003724 | 0.001636 | 0.001668 | 0.001625 |
| nest_api_test.test | RUN | 0.743628 | 5.614100 | 3.872259 | 0.002288 | 0.002296 | 0.002260 |
| monotonic_buffer_resource_test.test | RUN | 0.178651 | 1.178108 | 0.450165 | 0.001718 | 0.001553 | 0.001466 |
| memory_resource_test.test | RUN | 0.114157 | 0.296794 | 0.299558 | 0.001677 | 0.001638 | 0.001644 |
| map_test.test | RUN | 3.456292 | 19.613163 | 18.883590 | 0.008978 | 0.009287 | 0.008817 |
| list_test.test | RUN | 1.836716 | 9.891204 | 7.809264 | 0.017629 | 0.018656 | 0.018021 |
| is_constructible_test.test | RUN | 0.062999 | 0.120340 | 0.168421 | 0.000593 | 0.000696 | 0.001521 |
| insert_vs_emplace_test.test | RUN | 0.195493 | 0.729892 | 0.997668 | 0.001568 | 0.001819 | 0.001664 |
| hub_uses_allocator_test.test | RUN | 0.225575 | 0.656929 | 0.729660 | 0.001551 | 0.001707 | 0.001614 |
| hub_stability_test.test | RUN | 0.470807 | 3.254148 | 2.722049 | 0.001844 | 0.001825 | 0.001826 |
| hub_sort_test.test | RUN | 0.285487 | 1.430475 | 1.329368 | 0.441964 | 0.481817 | 0.440084 |
| hub_pocxx_test.test | RUN | 0.269345 | 1.647687 | 0.915821 | 0.001624 | 0.001721 | 0.001656 |
| hub_new_extended_alignment_test.test | RUN | 0.151443 | 0.517391 | 0.522050 | 0.001482 | 0.001756 | 0.001326 |
| hub_exception_safety_test.test | RUN | 0.634469 | 3.966190 | 2.832432 | 0.070290 | 0.073254 | 0.078291 |
| hub_empty_sort_test.test | RUN | 0.167726 | 0.466731 | 0.559673 | 0.001537 | 0.001743 | 0.001704 |
| hub_api_test.test | RUN | 1.932695 | 17.425200 | 8.829269 | 0.003358 | 0.003396 | 0.003012 |
| global_resource_test.test | RUN | 0.103920 | 0.319538 | 0.293963 | 0.001638 | 0.001752 | 0.001717 |
| flat_tree_test.test | RUN | 3.341237 | 25.830220 | 16.341992 | 0.001571 | 0.001680 | 0.001616 |
| flat_set_test.test | RUN | 4.107994 | 32.853833 | 21.179167 | 0.007143 | 0.006585 | 0.006683 |
| flat_set_adaptor_test.test | RUN | 3.125092 | 29.258391 | 16.141930 | 0.006934 | 0.006813 | 0.006830 |
| flat_map_test.test | RUN | 6.463767 | 48.161392 | 35.101671 | 0.007645 | 0.007811 | 0.007583 |
| flat_map_adaptor_test.test | RUN | 4.326542 | 34.623844 | 24.622960 | 0.007199 | 0.007551 | 0.007296 |
| explicit_inst_vector_test.test | RUN | 0.664466 | 4.710737 | 3.785598 | 0.001672 | 0.001607 | 0.001780 |
| explicit_inst_string_test.test | RUN | 0.952881 | 8.356321 | 5.189335 | 0.001573 | 0.001822 | 0.001612 |
| explicit_inst_static_vector_test.test | RUN | 0.099344 | 0.309261 | 0.350865 | 0.001572 | 0.001705 | 0.001729 |
| explicit_inst_stable_vector_test.test | RUN | 0.566931 | 3.074681 | 2.401640 | 0.001606 | 0.001720 | 0.001728 |
| explicit_inst_small_vector_test.test | RUN | 0.484585 | 2.753131 | 2.248408 | 0.001648 | 0.001724 | 0.001666 |
| explicit_inst_slist_test.test | RUN | 0.379997 | 2.424507 | 1.708260 | 0.001584 | 0.001664 | 0.001559 |
| explicit_inst_set_test.test | RUN | 0.509738 | 2.787765 | 1.892072 | 0.001573 | 0.001682 | 0.001612 |
| explicit_inst_map_test.test | RUN | 0.557382 | 2.948092 | 2.081922 | 0.001591 | 0.001724 | 0.001645 |
| explicit_inst_list_test.test | RUN | 0.126849 | 0.677646 | 0.551109 | 0.001517 | 0.001739 | 0.001607 |
| explicit_inst_flat_set_test.test | RUN | 2.668713 | 21.387539 | 12.729899 | 0.001541 | 0.001757 | 0.001691 |
| explicit_inst_flat_map_test.test | RUN | 2.981833 | 22.402382 | 14.135277 | 0.001460 | 0.001694 | 0.001641 |
| explicit_inst_devector_test.test | RUN | 0.399360 | 2.635291 | 1.701944 | 0.001685 | 0.001678 | 0.001699 |
| explicit_inst_deque_test.test | RUN | 0.416627 | 2.884821 | 1.956809 | 0.001626 | 0.001696 | 0.001688 |
| devector_test.test | RUN | 5.487068 | 34.932471 | 26.042664 | 0.003111 | 0.003508 | 0.003700 |
| devector_options_test.test | RUN | 0.266156 | 1.556197 | 1.008308 | 0.001881 | 0.001990 | 0.001810 |
| deque_test.test | RUN | 3.563095 | 20.503449 | 13.574163 | 0.330141 | 0.312190 | 0.377644 |
| deque_options_test.test | RUN | 0.199094 | 0.544251 | 0.719148 | 0.001686 | 0.001842 | 0.001870 |
| copy_move_algo_test.test | RUN | 0.191239 | 0.683984 | 0.660931 | 0.001886 | 0.001843 | 0.001540 |
| common_iterator_test.test | RUN | 0.017264 | 0.039898 | 0.040316 | 0.000549 | 0.000760 | 0.001607 |
| boost_iterator_comp_test.test | RUN | 0.274390 | 0.815249 | 0.885260 | 0.001561 | 0.001624 | 0.001667 |
| allocator_traits_test.test | RUN | 0.159073 | 0.379195 | 0.436958 | 0.001358 | 0.001543 | 0.001684 |
| alloc_full_test.test | RUN | 0.170795 | 0.746008 | 0.667091 | 0.003604 | 0.003964 | 0.004246 |
| alloc_basic_test.test | RUN | 0.145033 | 0.540973 | 0.486761 | 0.001574 | 0.001697 | 0.001755 |
| adaptive_pool_test.test | RUN | 2.036585 | 8.572984 | 9.168267 | 0.007601 | 0.007122 | 0.007970 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.985× | 0.998×, 0.972× | 0.984× |
| clang | 0.955× | 0.948×, 0.962× | 1.022× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52977589836).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 3 | 0.007485s | 0.007398s | 0.007808s | byte equality observed |
| alloc_basic_test.test | 10 | 0.000918s | 0.000967s | 0.000926s | byte equality observed |
| alloc_full_test.test | 8 | 0.002472s | 0.002647s | 0.002678s | byte equality observed |
| allocator_traits_test.test | 10 | 0.000850s | 0.000892s | 0.000862s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.000860s | 0.000923s | 0.000879s | byte equality observed |
| common_iterator_test.test | 10 | 0.000415s | 0.000438s | 0.000857s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001017s | 0.000997s | 0.000961s | byte equality observed |
| deque_options_test.test | 10 | 0.000900s | 0.000952s | 0.000885s | byte equality observed |
| deque_test.test | 1 | 0.352665s | 0.343913s | 0.327879s | byte equality observed |
| devector_options_test.test | 10 | 0.000958s | 0.000976s | 0.000942s | byte equality observed |
| devector_test.test | 6 | 0.002607s | 0.002826s | 0.003566s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.000819s | 0.000857s | 0.000833s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.000814s | 0.000849s | 0.000803s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.000804s | 0.000857s | 0.000821s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.000805s | 0.000857s | 0.000795s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.000812s | 0.000850s | 0.000797s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.000807s | 0.000878s | 0.000816s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.000804s | 0.000865s | 0.000820s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.000816s | 0.000868s | 0.000816s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.000818s | 0.000885s | 0.000824s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.000827s | 0.000872s | 0.000830s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.000809s | 0.000852s | 0.000805s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.000849s | 0.000887s | 0.000831s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.000828s | 0.000859s | 0.000828s | byte equality observed |
| flat_map_adaptor_test.test | 4 | 0.004732s | 0.004851s | 0.004829s | byte equality observed |
| flat_map_test.test | 4 | 0.005137s | 0.005284s | 0.004996s | byte equality observed |
| flat_set_adaptor_test.test | 4 | 0.004600s | 0.004378s | 0.004630s | byte equality observed |
| flat_set_test.test | 4 | 0.004612s | 0.004363s | 0.004603s | byte equality observed |
| flat_tree_test.test | 10 | 0.000820s | 0.000940s | 0.000892s | byte equality observed |
| global_resource_test.test | 10 | 0.000871s | 0.000916s | 0.000863s | byte equality observed |
| hub_api_test.test | 9 | 0.002024s | 0.002025s | 0.001902s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.000845s | 0.000904s | 0.000839s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.056686s | 0.060714s | 0.056023s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.000979s | 0.001058s | 0.000882s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.000901s | 0.000960s | 0.000944s | byte equality observed |
| hub_sort_test.test | 1 | 0.411123s | 0.429569s | 0.391364s | byte equality observed |
| hub_stability_test.test | 10 | 0.001069s | 0.001156s | 0.001178s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.000830s | 0.000900s | 0.000840s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.000866s | 0.000902s | 0.000861s | byte equality observed |
| is_constructible_test.test | 10 | 0.000393s | 0.000418s | 0.000795s | byte equality observed |
| list_test.test | 2 | 0.012713s | 0.013711s | 0.012865s | byte equality observed |
| map_test.test | 4 | 0.006294s | 0.006743s | 0.006259s | byte equality observed |
| memory_resource_test.test | 10 | 0.000906s | 0.001041s | 0.000912s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.000847s | 0.000918s | 0.000845s | byte equality observed |
| nest_api_test.test | 6 | 0.001347s | 0.001480s | 0.001387s | byte equality observed |
| nest_test.test | 10 | 0.000857s | 0.000945s | 0.000861s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001271s | 0.001337s | 0.001233s | byte equality observed |
| node_allocator_test.test | 3 | 0.005864s | 0.006237s | 0.006041s | byte equality observed |
| node_handle_test.test | 10 | 0.000869s | 0.001016s | 0.000939s | byte equality observed |
| null_iterators_test.test | 10 | 0.000829s | 0.000911s | 0.000847s | byte equality observed |
| pair_test.test | 10 | 0.000833s | 0.000908s | 0.000828s | byte equality observed |
| pmr_deque_test.test | 10 | 0.000817s | 0.000891s | 0.000829s | byte equality observed |
| pmr_devector_test.test | 10 | 0.000826s | 0.000885s | 0.000819s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.000826s | 0.000869s | 0.000849s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.000830s | 0.000868s | 0.000844s | byte equality observed |
| pmr_hub_test.test | 10 | 0.000835s | 0.000867s | 0.000844s | byte equality observed |
| pmr_list_test.test | 10 | 0.000839s | 0.000896s | 0.000834s | byte equality observed |
| pmr_map_test.test | 10 | 0.000815s | 0.000864s | 0.000841s | byte equality observed |
| pmr_nest_test.test | 10 | 0.000829s | 0.000883s | 0.000844s | byte equality observed |
| pmr_set_test.test | 10 | 0.000821s | 0.000872s | 0.000821s | byte equality observed |
| pmr_slist_test.test | 10 | 0.000814s | 0.000867s | 0.000830s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.000832s | 0.000887s | 0.000832s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.000846s | 0.000883s | 0.000825s | byte equality observed |
| pmr_string_test.test | 10 | 0.000404s | 0.000427s | 0.000845s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000405s | 0.000424s | 0.000867s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.000931s | 0.001011s | 0.000896s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.000880s | 0.000935s | 0.000916s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.000886s | 0.000928s | 0.000881s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.000868s | 0.000906s | 0.000894s | byte equality observed |
| segtor_options_test.test | 10 | 0.000917s | 0.000916s | 0.000882s | byte equality observed |
| segtor_test.test | 1 | 0.292557s | 0.281358s | 0.255800s | byte equality observed |
| set_test.test | 3 | 0.008251s | 0.007924s | 0.008408s | byte equality observed |
| slist_test.test | 2 | 0.012667s | 0.013625s | 0.013081s | byte equality observed |
| small_vector_options_test.test | 10 | 0.000979s | 0.001100s | 0.001048s | byte equality observed |
| small_vector_test.test | 7 | 0.001606s | 0.001629s | 0.002739s | byte equality observed |
| stable_vector_test.test | 1 | 0.019649s | 0.021487s | 0.021102s | byte equality observed |
| static_vector_options_test.test | 10 | 0.000956s | 0.001034s | 0.001008s | byte equality observed |
| static_vector_test.test | 10 | 0.001095s | 0.001120s | 0.001112s | byte equality observed |
| string_options_test.test | 10 | 0.000888s | 0.000926s | 0.000875s | byte equality observed |
| string_test.test | 3 | 0.007565s | 0.008772s | 0.008221s | byte equality observed |
| string_view_compat_test.test | 10 | 0.000858s | 0.000961s | 0.000921s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.000899s | 0.000950s | 0.000898s | byte equality observed |
| throw_exception_test.test | 10 | 0.000828s | 0.000875s | 0.000842s | byte equality observed |
| tree_test.test | 10 | 0.000846s | 0.000865s | 0.000827s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.000897s | 0.000931s | 0.000886s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.000831s | 0.000864s | 0.000854s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000398s | 0.000407s | 0.000852s | byte equality observed |
| vector_options_test.test | 10 | 0.000972s | 0.001031s | 0.000991s | byte equality observed |
| vector_test.test | 5 | 0.002802s | 0.003196s | 0.004000s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52977589836).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
