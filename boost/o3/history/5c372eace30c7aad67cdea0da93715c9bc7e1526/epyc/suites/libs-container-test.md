# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 6.443367 | 31.765970 | 27.943294 | 0.006110 | 0.005506 | 0.007565 |
| vector_options_test.test | RUN | 0.349902 | 1.456828 | 1.191625 | 0.002404 | 0.001600 | 0.002144 |
| uses_allocator_test.test | RUN | 0.061244 | 0.123258 | 0.170635 | 0.000773 | 0.000692 | 0.001746 |
| uses_allocator_construction_test.test | RUN | 0.187068 | 0.457732 | 0.581876 | 0.001813 | 0.001725 | 0.001664 |
| unsynchronized_pool_resource_test.test | RUN | 0.244173 | 1.290837 | 0.766335 | 0.001752 | 0.001874 | 0.001912 |
| tree_test.test | RUN | 0.952122 | 4.761137 | 4.003155 | 0.001691 | 0.001834 | 0.001941 |
| throw_exception_test.test | RUN | 0.138816 | 0.286145 | 0.404238 | 0.001724 | 0.001791 | 0.001782 |
| synchronized_pool_resource_test.test | RUN | 0.247536 | 1.316941 | 0.764664 | 0.001742 | 0.001936 | 0.001936 |
| string_view_compat_test.test | RUN | 0.417177 | 2.629810 | 1.432922 | 0.001762 | 0.001869 | 0.001854 |
| string_test.test | RUN | 1.800596 | 10.048821 | 7.573438 | 0.015097 | 0.015478 | 0.015470 |
| string_options_test.test | RUN | 0.321574 | 2.094561 | 1.238566 | 0.002042 | 0.001833 | 0.001693 |
| static_vector_test.test | RUN | 1.694002 | 8.382104 | 7.814102 | 0.002349 | 0.002274 | 0.002458 |
| static_vector_options_test.test | RUN | 0.225874 | 0.543875 | 0.727121 | 0.002012 | 0.001791 | 0.002036 |
| stable_vector_test.test | RUN | 3.801204 | 17.470690 | 14.544191 | 0.030194 | 0.032295 | 0.033034 |
| small_vector_test.test | RUN | 2.622895 | 12.238064 | 10.446641 | 0.003688 | 0.003426 | 0.005413 |
| small_vector_options_test.test | RUN | 0.383912 | 1.477453 | 1.427360 | 0.002066 | 0.002049 | 0.001986 |
| slist_test.test | RUN | 2.230826 | 11.052003 | 9.434580 | 0.024673 | 0.024872 | 0.024785 |
| set_test.test | RUN | 3.335388 | 21.729117 | 16.826502 | 0.015035 | 0.013939 | 0.014839 |
| segtor_test.test | RUN | 4.608124 | 22.938100 | 18.676931 | 0.681162 | 0.646909 | 0.663910 |
| segtor_options_test.test | RUN | 0.250604 | 0.684367 | 0.788562 | 0.001948 | 0.001905 | 0.001841 |
| scoped_allocator_usage_test.test | RUN | 0.810935 | 3.419953 | 3.148505 | 0.001881 | 0.001531 | 0.001699 |
| scoped_allocator_adaptor_test.test | RUN | 0.427124 | 1.037968 | 1.463029 | 0.001648 | 0.001724 | 0.001652 |
| resource_adaptor_test.test | RUN | 0.205744 | 0.567012 | 0.660304 | 0.001644 | 0.001660 | 0.001718 |
| polymorphic_allocator_test.test | RUN | 0.169225 | 0.462802 | 0.535163 | 0.001828 | 0.001689 | 0.001602 |
| pmr_vector_test.test | RUN | 0.096562 | 0.171769 | 0.291582 | 0.000782 | 0.000828 | 0.001517 |
| pmr_string_test.test | RUN | 0.187806 | 0.370359 | 0.515162 | 0.000756 | 0.000819 | 0.001713 |
| pmr_stable_vector_test.test | RUN | 0.213355 | 0.594311 | 0.760465 | 0.001619 | 0.001794 | 0.001696 |
| pmr_small_vector_test.test | RUN | 0.113886 | 0.255606 | 0.321138 | 0.002229 | 0.001760 | 0.001767 |
| pmr_slist_test.test | RUN | 0.167100 | 0.792601 | 0.665542 | 0.001775 | 0.001884 | 0.001749 |
| pmr_set_test.test | RUN | 0.185732 | 0.438998 | 0.536202 | 0.001617 | 0.001946 | 0.001425 |
| pmr_nest_test.test | RUN | 0.144740 | 0.279465 | 0.355288 | 0.001558 | 0.001792 | 0.001774 |
| pmr_map_test.test | RUN | 0.190074 | 0.444318 | 0.610193 | 0.001795 | 0.001895 | 0.001710 |
| pmr_list_test.test | RUN | 0.125630 | 0.277850 | 0.404339 | 0.001801 | 0.001909 | 0.001543 |
| pmr_hub_test.test | RUN | 0.174075 | 0.376060 | 0.533612 | 0.001542 | 0.001583 | 0.001698 |
| pmr_flat_set_test.test | RUN | 0.136913 | 0.300203 | 0.398320 | 0.001792 | 0.001710 | 0.001734 |
| pmr_flat_map_test.test | RUN | 0.159460 | 0.338424 | 0.432010 | 0.001827 | 0.001731 | 0.001584 |
| pmr_devector_test.test | RUN | 0.106058 | 0.286823 | 0.346030 | 0.001580 | 0.001757 | 0.001660 |
| pmr_deque_test.test | RUN | 0.111996 | 0.247027 | 0.334176 | 0.001756 | 0.001906 | 0.001745 |
| pair_test.test | RUN | 0.266049 | 0.568897 | 0.837321 | 0.001880 | 0.001818 | 0.001857 |
| null_iterators_test.test | RUN | 0.404026 | 1.135830 | 1.355760 | 0.001884 | 0.001950 | 0.001487 |
| node_handle_test.test | RUN | 0.176220 | 1.348672 | 0.563929 | 0.001594 | 0.001891 | 0.001593 |
| node_allocator_test.test | RUN | 2.588830 | 13.883229 | 11.651144 | 0.010710 | 0.010681 | 0.010592 |
| new_delete_resource_test.test | RUN | 0.240245 | 0.838859 | 0.779905 | 0.002377 | 0.002528 | 0.002510 |
| nest_test.test | RUN | 0.561790 | 3.806341 | 2.497806 | 0.001959 | 0.001924 | 0.001808 |
| nest_api_test.test | RUN | 0.983599 | 7.105264 | 4.841562 | 0.002785 | 0.002649 | 0.002638 |
| monotonic_buffer_resource_test.test | RUN | 0.243816 | 1.487185 | 0.742240 | 0.001877 | 0.001915 | 0.001764 |
| memory_resource_test.test | RUN | 0.145972 | 0.443654 | 0.437952 | 0.001648 | 0.001925 | 0.001560 |
| map_test.test | RUN | 4.640139 | 23.724659 | 24.255333 | 0.010948 | 0.010372 | 0.011102 |
| list_test.test | RUN | 2.507064 | 12.328212 | 9.909518 | 0.025035 | 0.025356 | 0.025575 |
| is_constructible_test.test | RUN | 0.094216 | 0.163352 | 0.232229 | 0.000860 | 0.000861 | 0.001712 |
| insert_vs_emplace_test.test | RUN | 0.283585 | 0.962527 | 1.367275 | 0.001981 | 0.001946 | 0.001776 |
| hub_uses_allocator_test.test | RUN | 0.319148 | 0.857885 | 0.958234 | 0.001905 | 0.001732 | 0.001754 |
| hub_stability_test.test | RUN | 0.637268 | 3.933808 | 3.375790 | 0.002472 | 0.002308 | 0.002130 |
| hub_sort_test.test | RUN | 0.381586 | 1.721840 | 1.631206 | 0.535225 | 0.536788 | 0.511007 |
| hub_pocxx_test.test | RUN | 0.347982 | 2.067023 | 1.130445 | 0.001672 | 0.002021 | 0.001820 |
| hub_new_extended_alignment_test.test | RUN | 0.211646 | 0.647026 | 0.669112 | 0.001994 | 0.001775 | 0.001948 |
| hub_exception_safety_test.test | RUN | 0.822927 | 4.860974 | 3.579490 | 0.100674 | 0.092939 | 0.091821 |
| hub_empty_sort_test.test | RUN | 0.234710 | 0.593326 | 0.762553 | 0.001931 | 0.001876 | 0.001674 |
| hub_api_test.test | RUN | 2.522093 | 20.441191 | 11.477207 | 0.004192 | 0.003730 | 0.003592 |
| global_resource_test.test | RUN | 0.139466 | 0.407091 | 0.395002 | 0.001784 | 0.001854 | 0.001878 |
| flat_tree_test.test | RUN | 4.389774 | 29.412252 | 20.089767 | 0.001886 | 0.001485 | 0.001597 |
| flat_set_test.test | RUN | 5.389887 | 37.490971 | 26.474388 | 0.008785 | 0.007298 | 0.008302 |
| flat_set_adaptor_test.test | RUN | 3.938774 | 32.922245 | 20.517497 | 0.008668 | 0.007829 | 0.008300 |
| flat_map_test.test | RUN | 8.318209 | 54.873537 | 43.698781 | 0.009316 | 0.008877 | 0.008726 |
| flat_map_adaptor_test.test | RUN | 5.434437 | 39.910755 | 30.808220 | 0.008763 | 0.008030 | 0.008099 |
| explicit_inst_vector_test.test | RUN | 0.914016 | 5.470828 | 4.611414 | 0.001808 | 0.001725 | 0.001709 |
| explicit_inst_string_test.test | RUN | 1.257612 | 9.617184 | 6.183647 | 0.001900 | 0.001849 | 0.001788 |
| explicit_inst_static_vector_test.test | RUN | 0.126285 | 0.357647 | 0.435485 | 0.001657 | 0.001706 | 0.001746 |
| explicit_inst_stable_vector_test.test | RUN | 0.716346 | 3.490122 | 2.799183 | 0.001960 | 0.001838 | 0.001739 |
| explicit_inst_small_vector_test.test | RUN | 0.603162 | 3.132251 | 2.724369 | 0.001729 | 0.001768 | 0.001545 |
| explicit_inst_slist_test.test | RUN | 0.483030 | 2.824513 | 2.116875 | 0.001634 | 0.001918 | 0.001820 |
| explicit_inst_set_test.test | RUN | 0.648912 | 3.264043 | 2.488251 | 0.001893 | 0.001764 | 0.001767 |
| explicit_inst_map_test.test | RUN | 0.705193 | 3.407043 | 2.688104 | 0.001804 | 0.001759 | 0.001672 |
| explicit_inst_list_test.test | RUN | 0.159588 | 0.774053 | 0.687180 | 0.001789 | 0.001642 | 0.001646 |
| explicit_inst_flat_set_test.test | RUN | 3.359112 | 24.443591 | 15.859449 | 0.001848 | 0.001768 | 0.001728 |
| explicit_inst_flat_map_test.test | RUN | 3.822447 | 25.480801 | 17.798892 | 0.001856 | 0.001760 | 0.001617 |
| explicit_inst_devector_test.test | RUN | 0.513907 | 3.116853 | 2.170880 | 0.001873 | 0.001823 | 0.001731 |
| explicit_inst_deque_test.test | RUN | 0.534159 | 3.341578 | 2.377393 | 0.002002 | 0.001772 | 0.001605 |
| devector_test.test | RUN | 7.287243 | 41.019070 | 32.925520 | 0.003968 | 0.003598 | 0.004778 |
| devector_options_test.test | RUN | 0.352827 | 1.894458 | 1.473846 | 0.002336 | 0.001975 | 0.002225 |
| deque_test.test | RUN | 4.515068 | 21.385134 | 18.839251 | 0.427897 | 0.697344 | 0.427047 |
| deque_options_test.test | RUN | 0.275944 | 0.710045 | 0.899058 | 0.001972 | 0.001860 | 0.001794 |
| copy_move_algo_test.test | RUN | 0.242684 | 0.800689 | 0.846257 | 0.002112 | 0.001869 | 0.001872 |
| common_iterator_test.test | RUN | 0.019884 | 0.046987 | 0.046792 | 0.000733 | 0.000767 | 0.001849 |
| boost_iterator_comp_test.test | RUN | 0.357849 | 1.019451 | 1.297758 | 0.001858 | 0.001837 | 0.001920 |
| allocator_traits_test.test | RUN | 0.212081 | 0.456192 | 0.655427 | 0.001798 | 0.001788 | 0.002095 |
| alloc_full_test.test | RUN | 0.217330 | 0.870183 | 0.881915 | 0.004815 | 0.004887 | 0.004980 |
| alloc_basic_test.test | RUN | 0.192431 | 0.657529 | 0.659642 | 0.002072 | 0.001460 | 0.002018 |
| adaptive_pool_test.test | RUN | 2.132707 | 14.090021 | 9.445952 | 0.010421 | 0.009874 | 0.010633 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.949× | 0.952×, 0.946× | 0.998× |
| clang | 1.012× | 1.019×, 1.004× | 1.025× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53202787784).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 2 | 0.010651s | 0.009968s | 0.010462s | byte equality observed |
| alloc_basic_test.test | 10 | 0.001108s | 0.001119s | 0.001083s | byte equality observed |
| alloc_full_test.test | 7 | 0.003019s | 0.003053s | 0.003175s | byte equality observed |
| allocator_traits_test.test | 10 | 0.001010s | 0.000981s | 0.000993s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.001085s | 0.001082s | 0.001016s | byte equality observed |
| common_iterator_test.test | 10 | 0.000487s | 0.000467s | 0.001007s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001243s | 0.001113s | 0.001149s | byte equality observed |
| deque_options_test.test | 10 | 0.001082s | 0.001043s | 0.001038s | byte equality observed |
| deque_test.test | 1 | 0.400877s | 0.398402s | 0.460670s | byte equality observed |
| devector_options_test.test | 10 | 0.001174s | 0.001114s | 0.001133s | byte equality observed |
| devector_test.test | 5 | 0.003563s | 0.003272s | 0.004411s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.001029s | 0.000978s | 0.000960s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.000947s | 0.000926s | 0.000948s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.000953s | 0.000936s | 0.000948s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.000956s | 0.000936s | 0.000947s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.000940s | 0.000918s | 0.000936s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.000969s | 0.000939s | 0.000940s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.000949s | 0.000940s | 0.000952s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.000967s | 0.000936s | 0.000944s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.000958s | 0.000944s | 0.000952s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.000968s | 0.000940s | 0.000971s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.000954s | 0.000920s | 0.000959s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.000983s | 0.000947s | 0.000949s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.000986s | 0.000955s | 0.000957s | byte equality observed |
| flat_map_adaptor_test.test | 4 | 0.006069s | 0.005685s | 0.005794s | byte equality observed |
| flat_map_test.test | 3 | 0.006698s | 0.006220s | 0.006097s | byte equality observed |
| flat_set_adaptor_test.test | 4 | 0.006238s | 0.005596s | 0.006055s | byte equality observed |
| flat_set_test.test | 4 | 0.006126s | 0.005382s | 0.006022s | byte equality observed |
| flat_tree_test.test | 10 | 0.001050s | 0.000975s | 0.000990s | byte equality observed |
| global_resource_test.test | 10 | 0.001004s | 0.000957s | 0.000980s | byte equality observed |
| hub_api_test.test | 8 | 0.002613s | 0.002267s | 0.002220s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.001065s | 0.001026s | 0.001009s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.075095s | 0.068277s | 0.068825s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.001046s | 0.001074s | 0.001004s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.001094s | 0.001045s | 0.000994s | byte equality observed |
| hub_sort_test.test | 1 | 0.440204s | 0.429566s | 0.427397s | byte equality observed |
| hub_stability_test.test | 10 | 0.001292s | 0.001207s | 0.001251s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.000977s | 0.000983s | 0.001020s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.001026s | 0.001093s | 0.001018s | byte equality observed |
| is_constructible_test.test | 10 | 0.000462s | 0.000472s | 0.000933s | byte equality observed |
| list_test.test | 1 | 0.017736s | 0.017896s | 0.017836s | byte equality observed |
| map_test.test | 3 | 0.008151s | 0.008186s | 0.007968s | byte equality observed |
| memory_resource_test.test | 10 | 0.001099s | 0.001125s | 0.001037s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.001029s | 0.001029s | 0.000982s | byte equality observed |
| nest_api_test.test | 10 | 0.001614s | 0.001662s | 0.001662s | byte equality observed |
| nest_test.test | 10 | 0.001053s | 0.001038s | 0.001034s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001624s | 0.001482s | 0.001466s | byte equality observed |
| node_allocator_test.test | 3 | 0.007586s | 0.007314s | 0.007769s | byte equality observed |
| node_handle_test.test | 10 | 0.001091s | 0.001007s | 0.001015s | byte equality observed |
| null_iterators_test.test | 10 | 0.001031s | 0.000990s | 0.001005s | byte equality observed |
| pair_test.test | 10 | 0.001001s | 0.000966s | 0.001013s | byte equality observed |
| pmr_deque_test.test | 10 | 0.000984s | 0.000974s | 0.000972s | byte equality observed |
| pmr_devector_test.test | 10 | 0.000990s | 0.001010s | 0.000981s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.000974s | 0.000965s | 0.000968s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.000992s | 0.000985s | 0.000976s | byte equality observed |
| pmr_hub_test.test | 10 | 0.000960s | 0.001019s | 0.000965s | byte equality observed |
| pmr_list_test.test | 10 | 0.000977s | 0.000972s | 0.000993s | byte equality observed |
| pmr_map_test.test | 10 | 0.000975s | 0.000986s | 0.000963s | byte equality observed |
| pmr_nest_test.test | 10 | 0.001005s | 0.001015s | 0.000969s | byte equality observed |
| pmr_set_test.test | 10 | 0.000980s | 0.000980s | 0.000967s | byte equality observed |
| pmr_slist_test.test | 10 | 0.001002s | 0.000987s | 0.000964s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.001002s | 0.000984s | 0.000954s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.001033s | 0.001026s | 0.000997s | byte equality observed |
| pmr_string_test.test | 10 | 0.000490s | 0.000476s | 0.001006s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000488s | 0.000486s | 0.000988s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.001056s | 0.001031s | 0.001017s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.001047s | 0.001028s | 0.000997s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.001025s | 0.001000s | 0.000996s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.001000s | 0.000990s | 0.000994s | byte equality observed |
| segtor_options_test.test | 10 | 0.001032s | 0.001036s | 0.001034s | byte equality observed |
| segtor_test.test | 1 | 0.405917s | 0.370972s | 0.367398s | byte equality observed |
| set_test.test | 2 | 0.011152s | 0.009885s | 0.011199s | byte equality observed |
| slist_test.test | 2 | 0.017372s | 0.017476s | 0.017541s | byte equality observed |
| small_vector_options_test.test | 10 | 0.001215s | 0.001181s | 0.001231s | byte equality observed |
| small_vector_test.test | 6 | 0.002325s | 0.001985s | 0.003670s | byte equality observed |
| stable_vector_test.test | 1 | 0.025652s | 0.025564s | 0.026759s | byte equality observed |
| static_vector_options_test.test | 10 | 0.001144s | 0.001067s | 0.001176s | byte equality observed |
| static_vector_test.test | 10 | 0.001324s | 0.001272s | 0.001322s | byte equality observed |
| string_options_test.test | 10 | 0.001044s | 0.001062s | 0.001038s | byte equality observed |
| string_test.test | 2 | 0.011212s | 0.012190s | 0.011606s | byte equality observed |
| string_view_compat_test.test | 10 | 0.001033s | 0.001084s | 0.001061s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.001079s | 0.001077s | 0.001145s | byte equality observed |
| throw_exception_test.test | 10 | 0.000976s | 0.001008s | 0.001010s | byte equality observed |
| tree_test.test | 10 | 0.000956s | 0.000999s | 0.000952s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.001067s | 0.001033s | 0.001064s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.001035s | 0.000972s | 0.000998s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000462s | 0.000452s | 0.000940s | byte equality observed |
| vector_options_test.test | 10 | 0.001164s | 0.001165s | 0.001152s | byte equality observed |
| vector_test.test | 4 | 0.003822s | 0.003682s | 0.005286s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53202787784).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
