# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.050568 | 0.095993 | 0.170205 | — | — | — |
| complex_h.test | COMPILE | 0.205511 | 0.417887 | 0.789008 | — | — | — |
| mp_size.test | RUN | 0.239378 | 1.289321 | 0.936589 | 0.001803 | 0.002019 | 0.001776 |
| mp_size_2.test | RUN | 0.020340 | 0.045788 | 0.074026 | 0.000831 | 0.000891 | 0.001822 |
| mp_empty.test | RUN | 0.232795 | 0.805504 | 0.845329 | 0.001795 | 0.002130 | 0.002092 |
| mp_empty_2.test | RUN | 0.021064 | 0.051168 | 0.081743 | 0.000712 | 0.000865 | 0.002004 |
| mp_assign.test | RUN | 0.253380 | 1.693369 | 1.086392 | 0.001699 | 0.002168 | 0.001953 |
| mp_assign_2.test | RUN | 0.021956 | 0.051173 | 0.073692 | 0.000771 | 0.000815 | 0.001640 |
| mp_clear.test | RUN | 0.229189 | 0.752741 | 0.885844 | 0.001840 | 0.002062 | 0.002097 |
| mp_clear_2.test | RUN | 0.021495 | 0.049272 | 0.077638 | 0.000884 | 0.000719 | 0.001992 |
| mp_front.test | RUN | 0.250919 | 1.173220 | 0.987990 | 0.001890 | 0.002026 | 0.001830 |
| mp_front_2.test | RUN | 0.022256 | 0.046492 | 0.078317 | 0.000725 | 0.000890 | 0.001647 |
| mp_pop_front.test | RUN | 0.245202 | 1.190613 | 0.958512 | 0.001862 | 0.001848 | 0.001689 |
| mp_pop_front_2.test | RUN | 0.020830 | 0.051462 | 0.080658 | 0.000765 | 0.000860 | 0.001701 |
| mp_second.test | RUN | 0.238062 | 0.789261 | 0.922247 | 0.001810 | 0.001744 | 0.001869 |
| mp_second_2.test | RUN | 0.020171 | 0.048922 | 0.066866 | 0.000782 | 0.000884 | 0.001959 |
| mp_third.test | RUN | 0.227904 | 0.726889 | 0.817785 | 0.001956 | 0.001944 | 0.001960 |
| mp_third_2.test | RUN | 0.021041 | 0.046551 | 0.082799 | 0.000915 | 0.000745 | 0.001955 |
| mp_push_front.test | RUN | 0.297672 | 2.542287 | 1.424767 | 0.001855 | 0.001751 | 0.002022 |
| mp_push_front_2.test | RUN | 0.019986 | 0.049425 | 0.079457 | 0.000779 | 0.000787 | 0.001452 |
| mp_push_back.test | RUN | 0.293020 | 2.545919 | 1.488810 | 0.001696 | 0.001776 | 0.001952 |
| mp_push_back_2.test | RUN | 0.021159 | 0.045466 | 0.074461 | 0.000777 | 0.000762 | 0.002047 |
| mp_rename.test | RUN | 0.283778 | 2.346428 | 1.339005 | 0.002008 | 0.002002 | 0.001579 |
| mp_rename_2.test | RUN | 0.019958 | 0.050758 | 0.076558 | 0.000684 | 0.000906 | 0.001856 |
| mp_append.test | RUN | 0.291182 | 2.668906 | 1.405780 | 0.001929 | 0.002049 | 0.001808 |
| mp_append_2.test | RUN | 0.657881 | 5.908508 | 1.786001 | 0.001785 | 0.002089 | 0.002100 |
| mp_append_3.test | RUN | 0.021269 | 0.048589 | 0.076375 | 0.000734 | 0.000728 | 0.002017 |
| mp_append_sf.test | RUN | 0.229211 | 0.692630 | 0.805366 | 0.001922 | 0.002019 | 0.001895 |
| mp_replace_front.test | RUN | 0.269636 | 1.868513 | 1.209475 | 0.001938 | 0.002044 | 0.001987 |
| mp_replace_front_2.test | RUN | 0.022244 | 0.051696 | 0.079587 | 0.000691 | 0.000751 | 0.001984 |
| mp_replace_second.test | RUN | 0.254331 | 1.250964 | 1.106890 | 0.001994 | 0.001924 | 0.001968 |
| mp_replace_second_2.test | RUN | 0.021307 | 0.050896 | 0.080512 | 0.000736 | 0.000883 | 0.001854 |
| mp_replace_third.test | RUN | 0.245929 | 1.029281 | 0.924603 | 0.001886 | 0.001895 | 0.001976 |
| mp_replace_third_2.test | RUN | 0.021736 | 0.048959 | 0.080567 | 0.000779 | 0.000922 | 0.001732 |
| mp_apply_q.test | RUN | 0.274444 | 2.335640 | 1.294417 | 0.001868 | 0.002000 | 0.001811 |
| mp_apply_q_sf.test | RUN | 0.214257 | 0.691021 | 0.848057 | 0.001796 | 0.001942 | 0.001908 |
| mp_is_list.test | RUN | 0.233771 | 0.830424 | 0.849467 | 0.001765 | 0.002024 | 0.001740 |
| mp_list_c.test | RUN | 0.245443 | 0.983739 | 0.960933 | 0.001864 | 0.002074 | 0.001888 |
| mp_transform_front.test | RUN | 0.262776 | 1.905237 | 1.063881 | 0.001856 | 0.001984 | 0.001712 |
| mp_transform_front_2.test | RUN | 0.021591 | 0.049325 | 0.079669 | 0.000707 | 0.000876 | 0.002024 |
| mp_transform_second.test | RUN | 0.252701 | 1.621679 | 1.077553 | 0.001764 | 0.001865 | 0.001544 |
| mp_transform_second_2.test | RUN | 0.021527 | 0.049116 | 0.079162 | 0.000893 | 0.000881 | 0.001927 |
| mp_transform_third.test | RUN | 0.238638 | 1.239155 | 0.988927 | 0.001711 | 0.002098 | 0.002103 |
| mp_transform_third_2.test | RUN | 0.021971 | 0.049068 | 0.068173 | 0.000688 | 0.000840 | 0.001674 |
| mp_list_v.test | RUN | 0.020206 | 0.049346 | 0.073030 | 0.000785 | 0.000892 | 0.001672 |
| mp_rename_v.test | RUN | 0.020244 | 0.049083 | 0.067414 | 0.000696 | 0.000857 | 0.001721 |
| mp_is_value_list.test | RUN | 0.221079 | 0.521546 | 0.797146 | 0.001825 | 0.001894 | 0.001957 |
| mp_transform.test | RUN | 0.553167 | 3.950327 | 2.317737 | 0.001856 | 0.001809 | 0.002218 |
| mp_transform_2.test | RUN | 0.212664 | 0.504587 | 0.821287 | 0.001862 | 0.001859 | 0.001896 |
| mp_transform_q.test | RUN | 0.542818 | 3.781538 | 2.294183 | 0.001386 | 0.002096 | 0.001826 |
| mp_transform_q_2.test | RUN | 0.545496 | 1.248668 | 2.967181 | 0.002086 | 0.001973 | 0.001624 |
| mp_transform_sf.test | RUN | 0.246446 | 0.712950 | 0.880111 | 0.001889 | 0.001790 | 0.002056 |
| mp_transform_if.test | RUN | 0.288568 | 1.888049 | 1.284221 | 0.001834 | 0.001871 | 0.002028 |
| mp_transform_if_q.test | RUN | 0.292240 | 1.901384 | 1.312284 | 0.001774 | 0.001751 | 0.001826 |
| mp_filter.test | RUN | 0.255517 | 1.163022 | 1.028203 | 0.001849 | 0.001893 | 0.002166 |
| mp_fill.test | RUN | 0.241612 | 0.867643 | 0.955124 | 0.001929 | 0.001821 | 0.001914 |
| mp_fill_2.test | RUN | 0.035422 | 0.073343 | 0.137112 | 0.000851 | 0.000885 | 0.002158 |
| mp_count.test | RUN | 0.464014 | 2.019796 | 1.496380 | 0.001778 | 0.001829 | 0.001856 |
| mp_count_if.test | RUN | 0.486292 | 2.070776 | 1.646460 | 0.001766 | 0.001894 | 0.002096 |
| mp_count_if_q.test | RUN | 0.247894 | 1.384042 | 0.954383 | 0.001627 | 0.002087 | 0.002054 |
| mp_contains.test | RUN | 0.230117 | 0.853743 | 0.849306 | 0.001789 | 0.001996 | 0.001790 |
| mp_starts_with.test | RUN | 0.237351 | 0.842050 | 0.908955 | 0.001634 | 0.001953 | 0.002095 |
| mp_starts_with_sf.test | RUN | 0.235699 | 0.724375 | 0.853379 | 0.001908 | 0.001966 | 0.002118 |
| mp_repeat.test | RUN | 0.313731 | 3.357579 | 1.682101 | 0.001886 | 0.001599 | 0.001830 |
| mp_repeat_2.test | RUN | 0.038571 | 0.075581 | 0.146889 | 0.000851 | 0.000903 | 0.002085 |
| mp_repeat_3.test | RUN | 0.282823 | 0.487792 | 0.796217 | 0.001764 | 0.002060 | 0.001963 |
| mp_product.test | RUN | 0.274383 | 2.068799 | 1.250123 | 0.001983 | 0.002083 | 0.001831 |
| mp_drop.test | RUN | 0.292289 | 2.543938 | 1.297091 | 0.001728 | 0.001844 | 0.001972 |
| mp_drop_2.test | RUN | 0.035623 | 0.076747 | 0.134807 | 0.000840 | 0.000875 | 0.001758 |
| mp_iota.test | RUN | 0.282313 | 2.154616 | 1.267070 | 0.001452 | 0.001934 | 0.002158 |
| mp_iota_2.test | RUN | 0.302035 | 2.632084 | 1.370642 | 0.001712 | 0.002088 | 0.002168 |
| mp_at.test | RUN | 0.257141 | 1.131379 | 1.023502 | 0.001392 | 0.001852 | 0.002081 |
| mp_at_2.test | RUN | 0.037842 | 0.071878 | 0.146666 | 0.000834 | 0.000787 | 0.002148 |
| mp_at_sf.test | RUN | 0.230380 | 0.722188 | 0.849023 | 0.001772 | 0.001853 | 0.001746 |
| mp_take.test | RUN | 0.385972 | 3.325835 | 1.643983 | 0.001789 | 0.001760 | 0.002013 |
| mp_take_2.test | RUN | 0.038188 | 0.078989 | 0.149076 | 0.000787 | 0.000878 | 0.001810 |
| mp_slice.test | RUN | 0.485018 | 3.329524 | 2.051236 | 0.002140 | 0.001963 | 0.001638 |
| mp_slice_2.test | RUN | 0.038236 | 0.079013 | 0.132372 | 0.000886 | 0.000860 | 0.002062 |
| mp_replace.test | RUN | 0.291030 | 1.700225 | 1.331840 | 0.001861 | 0.001859 | 0.002086 |
| mp_replace_if.test | RUN | 0.269998 | 1.508236 | 1.306350 | 0.001861 | 0.001978 | 0.002014 |
| mp_replace_if_q.test | RUN | 0.274038 | 1.514935 | 1.240504 | 0.001808 | 0.001927 | 0.002036 |
| mp_copy_if.test | RUN | 0.282900 | 2.137915 | 1.205172 | 0.001858 | 0.002033 | 0.001938 |
| mp_copy_if_q.test | RUN | 0.285401 | 2.116968 | 1.178384 | 0.001770 | 0.001956 | 0.002074 |
| mp_remove.test | RUN | 0.284169 | 1.416323 | 1.211303 | 0.002050 | 0.002098 | 0.001895 |
| mp_remove_if.test | RUN | 0.297760 | 2.228145 | 1.241754 | 0.001900 | 0.001959 | 0.002100 |
| mp_remove_if_q.test | RUN | 0.290340 | 2.228716 | 1.255949 | 0.001850 | 0.001718 | 0.002050 |
| mp_partition.test | RUN | 0.286671 | 2.048277 | 1.352059 | 0.001910 | 0.001892 | 0.002038 |
| mp_partition_q.test | RUN | 0.289700 | 2.118995 | 1.336721 | 0.002062 | 0.001984 | 0.001884 |
| mp_sort.test | RUN | 0.267978 | 1.523588 | 1.167875 | 0.001903 | 0.001912 | 0.002116 |
| mp_sort_q.test | RUN | 0.269280 | 1.500852 | 1.205450 | 0.001869 | 0.001901 | 0.002072 |
| mp_find.test | RUN | 0.264774 | 1.618756 | 1.057607 | 0.001817 | 0.001965 | 0.001969 |
| mp_find_if.test | RUN | 0.267321 | 1.512348 | 0.993361 | 0.001932 | 0.002012 | 0.001999 |
| mp_find_if_q.test | RUN | 0.296686 | 1.697785 | 1.253117 | 0.001569 | 0.001969 | 0.002096 |
| mp_reverse.test | RUN | 0.555553 | 4.338656 | 2.232813 | 0.001594 | 0.001975 | 0.002126 |
| mp_fold.test | RUN | 0.941572 | 3.363147 | 5.420999 | 0.001777 | 0.001980 | 0.002220 |
| mp_fold_q.test | RUN | 0.265399 | 1.494664 | 1.169066 | 0.001905 | 0.001946 | 0.002072 |
| mp_fold_q_sf.test | RUN | 0.241530 | 0.701370 | 0.902096 | 0.001704 | 0.001856 | 0.002044 |
| mp_reverse_fold.test | RUN | 0.474007 | 3.241649 | 1.615641 | 0.002082 | 0.002117 | 0.002108 |
| mp_reverse_fold_q.test | RUN | 0.262108 | 1.832640 | 1.180108 | 0.001776 | 0.002000 | 0.002008 |
| mp_unique.test | RUN | 0.270393 | 1.643184 | 1.162054 | 0.001718 | 0.001864 | 0.001943 |
| mp_unique_if.test | RUN | 0.512395 | 3.303851 | 1.778325 | 0.001789 | 0.002188 | 0.001686 |
| mp_unique_if_q.test | RUN | 0.444431 | 3.339561 | 1.517108 | 0.001678 | 0.001920 | 0.001968 |
| mp_all_of.test | RUN | 0.674562 | 1.834736 | 2.014767 | 0.001908 | 0.002010 | 0.002106 |
| mp_all_of_q.test | RUN | 0.231113 | 0.818771 | 0.914985 | 0.001822 | 0.002054 | 0.001954 |
| mp_any_of.test | RUN | 0.634230 | 1.884565 | 1.954828 | 0.002058 | 0.001905 | 0.001902 |
| mp_any_of_q.test | RUN | 0.237411 | 0.835380 | 0.923657 | 0.001906 | 0.002103 | 0.001849 |
| mp_none_of.test | RUN | 0.644621 | 1.921222 | 2.051081 | 0.001734 | 0.001914 | 0.002120 |
| mp_none_of_q.test | RUN | 0.224999 | 0.807084 | 0.881597 | 0.001888 | 0.002076 | 0.001753 |
| mp_replace_at.test | RUN | 0.268089 | 1.632782 | 1.275144 | 0.002038 | 0.001948 | 0.002070 |
| mp_replace_at_c.test | RUN | 0.283903 | 1.626321 | 1.281647 | 0.001874 | 0.001734 | 0.002147 |
| mp_for_each.test | RUN | 0.283985 | 1.220168 | 1.540530 | 0.001873 | 0.002020 | 0.001815 |
| mp_insert.test | RUN | 0.453386 | 3.269277 | 1.827002 | 0.002080 | 0.001938 | 0.002038 |
| mp_insert_2.test | RUN | 0.038171 | 0.076531 | 0.141130 | 0.000676 | 0.000799 | 0.001922 |
| mp_erase.test | RUN | 0.512266 | 3.507076 | 2.172123 | 0.001899 | 0.002030 | 0.001996 |
| mp_erase_2.test | RUN | 0.036565 | 0.073611 | 0.142251 | 0.000806 | 0.000830 | 0.001905 |
| mp_with_index.test | RUN | 0.685599 | 7.215329 | 4.721362 | 0.002548 | 0.002432 | 0.002458 |
| mp_with_index_cx.test | RUN | 0.003712 | 0.021803 | 0.031320 | 0.000877 | 0.000849 | 0.001935 |
| mp_from_sequence.test | RUN | 0.280649 | 1.883864 | 1.231663 | 0.001689 | 0.001940 | 0.002062 |
| mp_from_sequence_2.test | RUN | 0.297767 | 2.217967 | 1.368863 | 0.001951 | 0.001966 | 0.001896 |
| mp_from_sequence_3.test | RUN | 0.246246 | 1.002473 | 1.010927 | 0.001841 | 0.002108 | 0.001652 |
| mp_min_element.test | RUN | 0.237571 | 0.911583 | 0.896781 | 0.001912 | 0.001958 | 0.001860 |
| mp_min_element_2.test | RUN | 0.038997 | 0.076267 | 0.145068 | 0.000690 | 0.000835 | 0.002002 |
| mp_min_element_q.test | RUN | 0.248913 | 0.892383 | 0.897396 | 0.001913 | 0.001934 | 0.001958 |
| mp_min_element_q_2.test | RUN | 0.039248 | 0.077741 | 0.127502 | 0.000778 | 0.000711 | 0.001924 |
| mp_max_element.test | RUN | 0.248956 | 0.891182 | 0.860264 | 0.002050 | 0.002102 | 0.001807 |
| mp_max_element_2.test | RUN | 0.039117 | 0.076785 | 0.139376 | 0.000724 | 0.000885 | 0.002090 |
| mp_max_element_q.test | RUN | 0.244771 | 0.899669 | 0.891640 | 0.001951 | 0.002046 | 0.002054 |
| mp_max_element_q_2.test | RUN | 0.038837 | 0.080862 | 0.145298 | 0.000638 | 0.000806 | 0.002040 |
| mp_nth_element.test | RUN | 0.276061 | 1.271100 | 1.095882 | 0.002108 | 0.001952 | 0.002044 |
| mp_nth_element_q.test | RUN | 0.268296 | 1.252635 | 1.062812 | 0.001822 | 0.001865 | 0.001880 |
| mp_back.test | RUN | 0.261177 | 1.029714 | 1.009985 | 0.001815 | 0.001896 | 0.002096 |
| mp_back_2.test | RUN | 0.039036 | 0.077364 | 0.144145 | 0.000788 | 0.000855 | 0.001972 |
| mp_pop_back.test | RUN | 0.736480 | 6.665925 | 2.019314 | 0.001874 | 0.002038 | 0.001500 |
| mp_pop_back_2.test | RUN | 0.037283 | 0.080675 | 0.145992 | 0.000929 | 0.000828 | 0.001965 |
| mp_flatten.test | RUN | 0.313655 | 2.392901 | 1.484705 | 0.002214 | 0.001973 | 0.001796 |
| mp_rotate_left.test | RUN | 0.310624 | 2.574663 | 1.460951 | 0.001889 | 0.002060 | 0.001760 |
| mp_rotate_right.test | RUN | 0.306104 | 2.573075 | 1.458024 | 0.002012 | 0.002082 | 0.001862 |
| mp_power_set.test | RUN | 0.294872 | 2.479427 | 1.474537 | 0.002052 | 0.001940 | 0.001960 |
| mp_partial_sum.test | RUN | 0.423620 | 3.293733 | 1.642691 | 0.002140 | 0.001792 | 0.002107 |
| mp_iterate.test | RUN | 0.275981 | 1.004760 | 1.183918 | 0.001794 | 0.002108 | 0.001802 |
| mp_pairwise_fold.test | RUN | 0.302487 | 2.253126 | 1.465695 | 0.001872 | 0.002128 | 0.001726 |
| mp_pairwise_fold_q.test | RUN | 0.241661 | 0.686718 | 0.867464 | 0.002136 | 0.002011 | 0.002080 |
| mp_sliding_fold.test | RUN | 0.627386 | 4.315297 | 2.674592 | 0.002027 | 0.001962 | 0.002048 |
| mp_sliding_fold_q.test | RUN | 0.619290 | 4.325864 | 2.666013 | 0.001826 | 0.001766 | 0.001560 |
| mp_intersperse.test | RUN | 0.280902 | 1.640665 | 1.322267 | 0.002530 | 0.002044 | 0.001965 |
| mp_split.test | RUN | 0.432278 | 3.132359 | 1.781344 | 0.001967 | 0.001982 | 0.001878 |
| mp_join.test | RUN | 0.311594 | 2.616824 | 1.581189 | 0.001830 | 0.002114 | 0.002052 |
| integral.test | RUN | 0.250967 | 1.190825 | 0.975366 | 0.002035 | 0.002080 | 0.001972 |
| mp_value.test | RUN | 0.016519 | 0.040163 | 0.053612 | 0.000927 | 0.000815 | 0.001519 |
| mp_identity.test | RUN | 0.239754 | 1.084910 | 0.973969 | 0.001826 | 0.001906 | 0.001872 |
| mp_inherit.test | RUN | 0.225099 | 0.799233 | 0.907703 | 0.001816 | 0.001673 | 0.001723 |
| mp_if.test | RUN | 0.239135 | 0.909909 | 0.883258 | 0.001788 | 0.001846 | 0.002043 |
| mp_if_sf.test | RUN | 0.225898 | 0.680203 | 0.807658 | 0.002014 | 0.002118 | 0.002016 |
| mp_eval_if.test | RUN | 0.230266 | 0.956394 | 0.949541 | 0.001850 | 0.001952 | 0.001691 |
| mp_eval_if_sf.test | RUN | 0.226398 | 0.686164 | 0.875172 | 0.001933 | 0.002064 | 0.001966 |
| mp_valid.test | RUN | 0.230172 | 0.702356 | 0.845684 | 0.001798 | 0.002106 | 0.001950 |
| mp_defer.test | RUN | 0.244056 | 1.150262 | 0.994852 | 0.002122 | 0.001952 | 0.001988 |
| mp_quote.test | RUN | 0.237173 | 1.161927 | 1.052471 | 0.002028 | 0.002088 | 0.001774 |
| mp_invoke_q.test | RUN | 0.266511 | 1.520354 | 1.141008 | 0.001979 | 0.002258 | 0.001619 |
| mp_invoke_q_sf.test | RUN | 0.228968 | 0.694818 | 0.816836 | 0.001782 | 0.002154 | 0.002056 |
| mp_quote_trait.test | RUN | 0.239048 | 1.265355 | 1.002462 | 0.002106 | 0.001944 | 0.001940 |
| mp_cond.test | RUN | 0.232804 | 0.784755 | 0.895459 | 0.002134 | 0.001952 | 0.001482 |
| mp_cond_sf.test | RUN | 0.224669 | 0.697506 | 0.844384 | 0.001984 | 0.001880 | 0.001850 |
| mp_not_fn.test | RUN | 0.225660 | 0.675319 | 0.812266 | 0.001718 | 0.002016 | 0.001623 |
| mp_eval_if_not.test | RUN | 0.235473 | 0.956141 | 0.922047 | 0.002046 | 0.001862 | 0.002012 |
| mp_eval_or.test | RUN | 0.232958 | 0.534487 | 0.850709 | 0.001806 | 0.002063 | 0.002100 |
| mp_compose.test | RUN | 0.247247 | 1.545268 | 1.094011 | 0.001822 | 0.001810 | 0.002002 |
| mp_valid_and_true.test | RUN | 0.227369 | 0.806417 | 0.896405 | 0.001836 | 0.001963 | 0.001456 |
| mp_compose_sf.test | COMPILE | 0.054155 | 0.101204 | 0.182167 | — | — | — |
| integer_sequence.test | RUN | 0.273773 | 1.514123 | 1.218336 | 0.001970 | 0.001790 | 0.001737 |
| tuple_for_each.test | RUN | 0.240854 | 0.619073 | 0.914596 | 0.001798 | 0.002124 | 0.002091 |
| tuple_for_each_cx.test | COMPILE | 0.044690 | 0.084706 | 0.156833 | — | — | — |
| tuple_apply.test | RUN | 0.237786 | 0.589714 | 0.947996 | 0.001956 | 0.001952 | 0.001663 |
| tuple_apply_cx.test | COMPILE | 0.065835 | 0.127449 | 0.223583 | — | — | — |
| construct_from_tuple.test | RUN | 0.231330 | 0.641134 | 0.900418 | 0.002023 | 0.002168 | 0.002214 |
| construct_from_tuple_cx.test | COMPILE | 0.062304 | 0.123153 | 0.231803 | — | — | — |
| tuple_transform.test | RUN | 0.379643 | 1.265407 | 1.784093 | 0.001988 | 0.001708 | 0.001865 |
| tuple_transform_2.test | RUN | 0.336591 | 0.953838 | 1.669530 | 0.002008 | 0.001916 | 0.001890 |
| tuple_transform_cx.test | COMPILE | 0.058863 | 0.119705 | 0.186198 | — | — | — |
| mp_set_contains.test | RUN | 0.241291 | 0.829370 | 0.918154 | 0.001922 | 0.001930 | 0.002000 |
| mp_set_push_back.test | RUN | 0.298453 | 2.480772 | 1.478015 | 0.002122 | 0.001825 | 0.002100 |
| mp_set_push_front.test | RUN | 0.420404 | 2.943828 | 1.694168 | 0.001977 | 0.002161 | 0.001718 |
| mp_is_set.test | RUN | 0.237683 | 0.829611 | 0.911837 | 0.002092 | 0.001938 | 0.001888 |
| mp_set_union.test | RUN | 0.299887 | 2.110567 | 1.390521 | 0.001939 | 0.002086 | 0.002032 |
| mp_set_union_sf.test | RUN | 0.227431 | 0.663330 | 0.844771 | 0.001880 | 0.002009 | 0.002010 |
| mp_set_difference.test | RUN | 0.274951 | 1.647644 | 1.203671 | 0.002068 | 0.001898 | 0.002052 |
| mp_set_difference_sf.test | RUN | 0.232341 | 0.657962 | 0.870063 | 0.002004 | 0.002045 | 0.001805 |
| mp_set_intersection.test | RUN | 0.266775 | 1.634744 | 1.180102 | 0.002072 | 0.001964 | 0.001613 |
| mp_set_intersection_sf.test | RUN | 0.228077 | 0.666167 | 0.853681 | 0.001838 | 0.001876 | 0.001612 |
| mp_all.test | RUN | 0.240946 | 0.820588 | 0.910644 | 0.001915 | 0.002000 | 0.001844 |
| mp_all_2.test | RUN | 0.710194 | 1.747084 | 1.975570 | 0.002018 | 0.002104 | 0.001978 |
| mp_and.test | RUN | 0.244184 | 0.790744 | 0.918539 | 0.001758 | 0.002024 | 0.001862 |
| mp_any.test | RUN | 0.249573 | 0.833179 | 0.934084 | 0.001800 | 0.001899 | 0.001846 |
| mp_any_2.test | RUN | 0.645982 | 1.735786 | 1.807067 | 0.002054 | 0.002012 | 0.001322 |
| mp_or.test | RUN | 0.237929 | 0.805709 | 0.932768 | 0.002020 | 0.002190 | 0.002032 |
| mp_same.test | RUN | 0.459044 | 1.304998 | 1.397010 | 0.001787 | 0.001959 | 0.001642 |
| mp_plus.test | RUN | 0.237733 | 0.973430 | 0.909917 | 0.001968 | 0.001788 | 0.001934 |
| mp_less.test | RUN | 0.228246 | 0.831673 | 0.883346 | 0.002092 | 0.001877 | 0.002056 |
| mp_min.test | RUN | 0.233596 | 0.753154 | 0.858273 | 0.002124 | 0.002128 | 0.001983 |
| mp_max.test | RUN | 0.234314 | 0.835010 | 0.883678 | 0.001817 | 0.002019 | 0.001922 |
| mp_similar.test | RUN | 0.232342 | 0.825600 | 0.906411 | 0.001996 | 0.002133 | 0.002080 |
| mp_map_find.test | RUN | 0.268447 | 1.500768 | 1.116260 | 0.002158 | 0.001793 | 0.001954 |
| mp_map_find_2.test | RUN | 0.253942 | 0.587368 | 0.990979 | 0.001942 | 0.002219 | 0.001962 |
| mp_map_find_3.test | RUN | 0.263333 | 0.592434 | 1.007173 | 0.001749 | 0.002088 | 0.001790 |
| mp_map_find_4.test | RUN | 0.250368 | 0.543253 | 0.923521 | 0.001887 | 0.001899 | 0.001775 |
| mp_map_contains.test | RUN | 0.239974 | 0.861218 | 0.884475 | 0.002146 | 0.002177 | 0.002000 |
| mp_map_insert.test | RUN | 0.306326 | 2.753506 | 1.564472 | 0.002107 | 0.002128 | 0.002064 |
| mp_map_replace.test | RUN | 0.447512 | 3.096802 | 1.805782 | 0.001725 | 0.002216 | 0.002122 |
| mp_map_erase.test | RUN | 0.313141 | 2.354070 | 1.513669 | 0.001685 | 0.001926 | 0.001736 |
| mp_map_update.test | RUN | 0.271235 | 1.519523 | 1.219938 | 0.001924 | 0.001744 | 0.002008 |
| mp_map_update_q.test | RUN | 0.267283 | 1.550207 | 1.186313 | 0.001951 | 0.001729 | 0.002050 |
| mp_map_keys.test | RUN | 0.269393 | 1.389274 | 1.182813 | 0.001855 | 0.001822 | 0.001674 |
| mp_is_map.test | RUN | 0.252523 | 0.859024 | 0.987932 | 0.001799 | 0.001827 | 0.001797 |
| mp_bind.test | RUN | 0.304357 | 2.433222 | 1.361289 | 0.002052 | 0.001974 | 0.001968 |
| mp_bind_q.test | RUN | 0.262954 | 1.509715 | 1.110830 | 0.001934 | 0.001976 | 0.001880 |
| mp_bind_front.test | RUN | 0.268434 | 1.660872 | 1.125704 | 0.002049 | 0.002014 | 0.001686 |
| mp_bind_back.test | RUN | 0.262475 | 1.672792 | 1.125903 | 0.001816 | 0.001807 | 0.001634 |
| mp_lambda.test | RUN | 0.617296 | 4.880475 | 2.758527 | 0.001958 | 0.001599 | 0.001710 |
| mpl.test | RUN | 0.529551 | 1.319859 | 2.238296 | 0.001980 | 0.001733 | 0.001648 |
| mpl_list.test | RUN | 0.304377 | 1.035371 | 1.097146 | 0.001627 | 0.001954 | 0.001870 |
| mpl_tuple.test | RUN | 0.295131 | 1.015729 | 1.112967 | 0.001710 | 0.001618 | 0.001616 |
| version.test | RUN | 0.152865 | 0.373817 | 0.582414 | 0.001772 | 0.001844 | 0.001593 |
| mp11_version.test | RUN | 0.182008 | 0.427395 | 0.673869 | 0.001722 | 0.001766 | 0.001765 |
| list_version.test | RUN | 0.153632 | 0.392337 | 0.590123 | 0.001846 | 0.001435 | 0.001940 |
| algorithm_version.test | RUN | 0.169893 | 0.410525 | 0.649134 | 0.001630 | 0.001932 | 0.001730 |
| integral_version.test | RUN | 0.155741 | 0.380130 | 0.588003 | 0.001880 | 0.001791 | 0.001744 |
| utility_version.test | RUN | 0.155350 | 0.385776 | 0.596886 | 0.001776 | 0.001810 | 0.001564 |
| function_version.test | RUN | 0.162465 | 0.391683 | 0.597070 | 0.001708 | 0.001948 | 0.001765 |
| map_version.test | RUN | 0.175014 | 0.412027 | 0.658962 | 0.001896 | 0.001767 | 0.002109 |
| set_version.test | RUN | 0.162367 | 0.394683 | 0.606368 | 0.001893 | 0.001780 | 0.001588 |
| bind_version.test | RUN | 0.168088 | 0.415720 | 0.625255 | 0.001604 | 0.001856 | 0.001727 |
| integer_sequence_version.test | RUN | 0.151755 | 0.377666 | 0.552932 | 0.001862 | 0.001896 | 0.001412 |
| tuple_version.test | RUN | 0.174209 | 0.413607 | 0.572601 | 0.001431 | 0.001852 | 0.001451 |
| mpl_version.test | RUN | 0.112833 | 0.272689 | 0.386846 | 0.001685 | 0.001493 | 0.001392 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.003× | 1.007×, 0.998× | 1.002× |
| clang | 1.085× | 1.084×, 1.086× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52942221194).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.001098s | 0.001095s | 0.001112s | byte equality observed |
| bind_version.test | 10 | 0.001106s | 0.001086s | 0.001123s | byte equality observed |
| construct_from_tuple.test | 10 | 0.001095s | 0.001095s | 0.001128s | byte equality observed |
| function_version.test | 10 | 0.001088s | 0.001087s | 0.001110s | byte equality observed |
| integer_sequence.test | 10 | 0.001080s | 0.001107s | 0.001142s | byte equality observed |
| integer_sequence_version.test | 10 | 0.001065s | 0.001096s | 0.001203s | byte equality observed |
| integral.test | 10 | 0.001085s | 0.001113s | 0.001212s | byte equality observed |
| integral_version.test | 10 | 0.001080s | 0.001089s | 0.001199s | byte equality observed |
| list_version.test | 10 | 0.001081s | 0.001089s | 0.001175s | byte equality observed |
| map_version.test | 10 | 0.001071s | 0.001086s | 0.001179s | byte equality observed |
| mp11_version.test | 10 | 0.001079s | 0.001091s | 0.001209s | byte equality observed |
| mp_all.test | 10 | 0.001082s | 0.001090s | 0.001174s | byte equality observed |
| mp_all_2.test | 10 | 0.001083s | 0.001081s | 0.001226s | byte equality observed |
| mp_all_of.test | 10 | 0.001094s | 0.001081s | 0.001220s | byte equality observed |
| mp_all_of_q.test | 10 | 0.001075s | 0.001073s | 0.001209s | byte equality observed |
| mp_and.test | 10 | 0.001069s | 0.001085s | 0.001214s | byte equality observed |
| mp_any.test | 10 | 0.001087s | 0.001101s | 0.001195s | byte equality observed |
| mp_any_2.test | 10 | 0.001078s | 0.001092s | 0.001188s | byte equality observed |
| mp_any_of.test | 10 | 0.001087s | 0.001091s | 0.001183s | byte equality observed |
| mp_any_of_q.test | 10 | 0.001108s | 0.001115s | 0.001181s | byte equality observed |
| mp_append.test | 10 | 0.001108s | 0.001105s | 0.001192s | byte equality observed |
| mp_append_2.test | 10 | 0.001181s | 0.001118s | 0.001256s | byte equality observed |
| mp_append_3.test | 10 | 0.000562s | 0.000544s | 0.001144s | byte equality observed |
| mp_append_sf.test | 10 | 0.001188s | 0.001108s | 0.001137s | byte equality observed |
| mp_apply_q.test | 10 | 0.001198s | 0.001114s | 0.001143s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.001177s | 0.001093s | 0.001197s | byte equality observed |
| mp_assign.test | 10 | 0.001208s | 0.001140s | 0.001218s | byte equality observed |
| mp_assign_2.test | 10 | 0.000566s | 0.000563s | 0.001170s | byte equality observed |
| mp_at.test | 10 | 0.001223s | 0.001192s | 0.001161s | byte equality observed |
| mp_at_2.test | 10 | 0.000575s | 0.000571s | 0.001144s | byte equality observed |
| mp_at_sf.test | 10 | 0.001197s | 0.001205s | 0.001143s | byte equality observed |
| mp_back.test | 10 | 0.001180s | 0.001233s | 0.001143s | byte equality observed |
| mp_back_2.test | 10 | 0.000564s | 0.000560s | 0.001149s | byte equality observed |
| mp_bind.test | 10 | 0.001221s | 0.001202s | 0.001197s | byte equality observed |
| mp_bind_back.test | 10 | 0.001200s | 0.001195s | 0.001251s | byte equality observed |
| mp_bind_front.test | 10 | 0.001174s | 0.001186s | 0.001213s | byte equality observed |
| mp_bind_q.test | 10 | 0.001165s | 0.001235s | 0.001224s | byte equality observed |
| mp_clear.test | 10 | 0.001209s | 0.001236s | 0.001212s | byte equality observed |
| mp_clear_2.test | 10 | 0.000578s | 0.000574s | 0.001312s | byte equality observed |
| mp_compose.test | 10 | 0.001153s | 0.001218s | 0.001171s | byte equality observed |
| mp_cond.test | 10 | 0.001211s | 0.001176s | 0.001241s | byte equality observed |
| mp_cond_sf.test | 10 | 0.001194s | 0.001185s | 0.001244s | byte equality observed |
| mp_contains.test | 10 | 0.001217s | 0.001187s | 0.001194s | byte equality observed |
| mp_copy_if.test | 10 | 0.001189s | 0.001228s | 0.001213s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.001221s | 0.001220s | 0.001167s | byte equality observed |
| mp_count.test | 10 | 0.001211s | 0.001258s | 0.001234s | byte equality observed |
| mp_count_if.test | 10 | 0.001198s | 0.001191s | 0.001197s | byte equality observed |
| mp_count_if_q.test | 10 | 0.001190s | 0.001199s | 0.001233s | byte equality observed |
| mp_defer.test | 10 | 0.001198s | 0.001232s | 0.001181s | byte equality observed |
| mp_drop.test | 10 | 0.001218s | 0.001231s | 0.001186s | byte equality observed |
| mp_drop_2.test | 10 | 0.000558s | 0.000563s | 0.001143s | byte equality observed |
| mp_empty.test | 10 | 0.001221s | 0.001236s | 0.001169s | byte equality observed |
| mp_empty_2.test | 10 | 0.000576s | 0.000578s | 0.001273s | byte equality observed |
| mp_erase.test | 10 | 0.001246s | 0.001231s | 0.001156s | byte equality observed |
| mp_erase_2.test | 10 | 0.000577s | 0.000576s | 0.001232s | byte equality observed |
| mp_eval_if.test | 10 | 0.001176s | 0.001183s | 0.001188s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.001236s | 0.001218s | 0.001244s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.001216s | 0.001198s | 0.001255s | byte equality observed |
| mp_eval_or.test | 10 | 0.001191s | 0.001197s | 0.001199s | byte equality observed |
| mp_fill.test | 10 | 0.001204s | 0.001209s | 0.001187s | byte equality observed |
| mp_fill_2.test | 10 | 0.000585s | 0.000568s | 0.001170s | byte equality observed |
| mp_filter.test | 10 | 0.001209s | 0.001228s | 0.001189s | byte equality observed |
| mp_find.test | 10 | 0.001214s | 0.001209s | 0.001226s | byte equality observed |
| mp_find_if.test | 10 | 0.001222s | 0.001207s | 0.001189s | byte equality observed |
| mp_find_if_q.test | 10 | 0.001207s | 0.001263s | 0.001202s | byte equality observed |
| mp_flatten.test | 10 | 0.001178s | 0.001232s | 0.001190s | byte equality observed |
| mp_fold.test | 10 | 0.001262s | 0.001222s | 0.001191s | byte equality observed |
| mp_fold_q.test | 10 | 0.001187s | 0.001225s | 0.001191s | byte equality observed |
| mp_fold_q_sf.test | 6 | 0.001182s | 0.001241s | 0.001149s | byte equality observed |
| mp_for_each.test | 10 | 0.001194s | 0.001196s | 0.001228s | byte equality observed |
| mp_from_sequence.test | 10 | 0.001186s | 0.001232s | 0.001200s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.001204s | 0.001213s | 0.001213s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.001242s | 0.001164s | 0.001249s | byte equality observed |
| mp_front.test | 10 | 0.001210s | 0.001242s | 0.001207s | byte equality observed |
| mp_front_2.test | 10 | 0.000574s | 0.000566s | 0.001178s | byte equality observed |
| mp_identity.test | 10 | 0.001214s | 0.001193s | 0.001185s | byte equality observed |
| mp_if.test | 10 | 0.001209s | 0.001195s | 0.001231s | byte equality observed |
| mp_if_sf.test | 10 | 0.001226s | 0.001195s | 0.001193s | byte equality observed |
| mp_inherit.test | 10 | 0.001223s | 0.001254s | 0.001176s | byte equality observed |
| mp_insert.test | 10 | 0.001223s | 0.001220s | 0.001168s | byte equality observed |
| mp_insert_2.test | 10 | 0.000571s | 0.000569s | 0.001134s | byte equality observed |
| mp_intersperse.test | 10 | 0.001175s | 0.001187s | 0.001197s | byte equality observed |
| mp_invoke_q.test | 10 | 0.001209s | 0.001165s | 0.001208s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.001200s | 0.001216s | 0.001202s | byte equality observed |
| mp_iota.test | 10 | 0.001181s | 0.001210s | 0.001226s | byte equality observed |
| mp_iota_2.test | 10 | 0.001211s | 0.001216s | 0.001214s | byte equality observed |
| mp_is_list.test | 10 | 0.001224s | 0.001214s | 0.001202s | byte equality observed |
| mp_is_map.test | 10 | 0.001211s | 0.001170s | 0.001231s | byte equality observed |
| mp_is_set.test | 10 | 0.001210s | 0.001196s | 0.001228s | byte equality observed |
| mp_is_value_list.test | 10 | 0.001191s | 0.001274s | 0.001231s | byte equality observed |
| mp_iterate.test | 10 | 0.001164s | 0.001211s | 0.001197s | byte equality observed |
| mp_join.test | 10 | 0.001204s | 0.001223s | 0.001197s | byte equality observed |
| mp_lambda.test | 10 | 0.001224s | 0.001227s | 0.001181s | byte equality observed |
| mp_less.test | 10 | 0.001225s | 0.001229s | 0.001163s | byte equality observed |
| mp_list_c.test | 10 | 0.001198s | 0.001210s | 0.001160s | byte equality observed |
| mp_list_v.test | 10 | 0.000577s | 0.000579s | 0.001168s | byte equality observed |
| mp_map_contains.test | 10 | 0.001204s | 0.001209s | 0.001168s | byte equality observed |
| mp_map_erase.test | 10 | 0.001226s | 0.001202s | 0.001158s | byte equality observed |
| mp_map_find.test | 10 | 0.001217s | 0.001229s | 0.001186s | byte equality observed |
| mp_map_find_2.test | 10 | 0.001200s | 0.001225s | 0.001173s | byte equality observed |
| mp_map_find_3.test | 10 | 0.001209s | 0.001165s | 0.001201s | byte equality observed |
| mp_map_find_4.test | 10 | 0.001221s | 0.001235s | 0.001249s | byte equality observed |
| mp_map_insert.test | 10 | 0.001184s | 0.001226s | 0.001269s | byte equality observed |
| mp_map_keys.test | 10 | 0.001211s | 0.001183s | 0.001230s | byte equality observed |
| mp_map_replace.test | 10 | 0.001223s | 0.001177s | 0.001204s | byte equality observed |
| mp_map_update.test | 10 | 0.001263s | 0.001252s | 0.001205s | byte equality observed |
| mp_map_update_q.test | 10 | 0.001214s | 0.001171s | 0.001153s | byte equality observed |
| mp_max.test | 10 | 0.001217s | 0.001197s | 0.001199s | byte equality observed |
| mp_max_element.test | 10 | 0.001180s | 0.001218s | 0.001206s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000578s | 0.000567s | 0.001172s | byte equality observed |
| mp_max_element_q.test | 10 | 0.001196s | 0.001222s | 0.001172s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000567s | 0.000565s | 0.001194s | byte equality observed |
| mp_min.test | 10 | 0.001187s | 0.001218s | 0.001186s | byte equality observed |
| mp_min_element.test | 10 | 0.001198s | 0.001212s | 0.001173s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000569s | 0.000563s | 0.001171s | byte equality observed |
| mp_min_element_q.test | 10 | 0.001218s | 0.001212s | 0.001174s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000568s | 0.000559s | 0.001194s | byte equality observed |
| mp_none_of.test | 10 | 0.001212s | 0.001215s | 0.001155s | byte equality observed |
| mp_none_of_q.test | 10 | 0.001186s | 0.001197s | 0.001183s | byte equality observed |
| mp_not_fn.test | 10 | 0.001184s | 0.001195s | 0.001211s | byte equality observed |
| mp_nth_element.test | 10 | 0.001192s | 0.001209s | 0.001208s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.001219s | 0.001239s | 0.001192s | byte equality observed |
| mp_or.test | 10 | 0.001222s | 0.001199s | 0.001247s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.001223s | 0.001194s | 0.001199s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.001201s | 0.001218s | 0.001206s | byte equality observed |
| mp_partial_sum.test | 10 | 0.001229s | 0.001188s | 0.001262s | byte equality observed |
| mp_partition.test | 10 | 0.001198s | 0.001168s | 0.001189s | byte equality observed |
| mp_partition_q.test | 10 | 0.001224s | 0.001224s | 0.001202s | byte equality observed |
| mp_plus.test | 10 | 0.001203s | 0.001204s | 0.001236s | byte equality observed |
| mp_pop_back.test | 10 | 0.001233s | 0.001217s | 0.001212s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000569s | 0.000561s | 0.001165s | byte equality observed |
| mp_pop_front.test | 10 | 0.001239s | 0.001257s | 0.001146s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000571s | 0.000563s | 0.001153s | byte equality observed |
| mp_power_set.test | 10 | 0.001180s | 0.001168s | 0.001180s | byte equality observed |
| mp_product.test | 10 | 0.001255s | 0.001178s | 0.001181s | byte equality observed |
| mp_push_back.test | 10 | 0.001224s | 0.001230s | 0.001165s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000571s | 0.000558s | 0.001137s | byte equality observed |
| mp_push_front.test | 10 | 0.001213s | 0.001204s | 0.001173s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000572s | 0.000540s | 0.001161s | byte equality observed |
| mp_quote.test | 10 | 0.001149s | 0.001202s | 0.001225s | byte equality observed |
| mp_quote_trait.test | 10 | 0.001160s | 0.001260s | 0.001266s | byte equality observed |
| mp_remove.test | 10 | 0.001202s | 0.001186s | 0.001202s | byte equality observed |
| mp_remove_if.test | 10 | 0.001207s | 0.001187s | 0.001194s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.001204s | 0.001199s | 0.001193s | byte equality observed |
| mp_rename.test | 10 | 0.001223s | 0.001287s | 0.001243s | byte equality observed |
| mp_rename_2.test | 10 | 0.000582s | 0.000580s | 0.001221s | byte equality observed |
| mp_rename_v.test | 10 | 0.000588s | 0.000583s | 0.001146s | byte equality observed |
| mp_repeat.test | 10 | 0.001239s | 0.001248s | 0.001147s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000573s | 0.000537s | 0.001131s | byte equality observed |
| mp_repeat_3.test | 10 | 0.001205s | 0.001163s | 0.001190s | byte equality observed |
| mp_replace.test | 10 | 0.001210s | 0.001220s | 0.001179s | byte equality observed |
| mp_replace_at.test | 10 | 0.001186s | 0.001182s | 0.001222s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.001197s | 0.001215s | 0.001184s | byte equality observed |
| mp_replace_front.test | 10 | 0.001216s | 0.001230s | 0.001169s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000576s | 0.000575s | 0.001189s | byte equality observed |
| mp_replace_if.test | 10 | 0.001230s | 0.001175s | 0.001207s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.001203s | 0.001197s | 0.001212s | byte equality observed |
| mp_replace_second.test | 10 | 0.001201s | 0.001206s | 0.001163s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000574s | 0.000572s | 0.001192s | byte equality observed |
| mp_replace_third.test | 10 | 0.001209s | 0.001243s | 0.001176s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000572s | 0.000571s | 0.001195s | byte equality observed |
| mp_reverse.test | 10 | 0.001221s | 0.001194s | 0.001246s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.001230s | 0.001182s | 0.001196s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.001183s | 0.001204s | 0.001205s | byte equality observed |
| mp_rotate_left.test | 10 | 0.001174s | 0.001189s | 0.001237s | byte equality observed |
| mp_rotate_right.test | 10 | 0.001187s | 0.001228s | 0.001252s | byte equality observed |
| mp_same.test | 10 | 0.001209s | 0.001196s | 0.001179s | byte equality observed |
| mp_second.test | 10 | 0.001195s | 0.001227s | 0.001204s | byte equality observed |
| mp_second_2.test | 10 | 0.000575s | 0.000582s | 0.001123s | byte equality observed |
| mp_set_contains.test | 10 | 0.001178s | 0.001212s | 0.001194s | byte equality observed |
| mp_set_difference.test | 10 | 0.001201s | 0.001229s | 0.001211s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.001207s | 0.001215s | 0.001209s | byte equality observed |
| mp_set_intersection.test | 10 | 0.001182s | 0.001228s | 0.001190s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.001186s | 0.001265s | 0.001263s | byte equality observed |
| mp_set_push_back.test | 10 | 0.001209s | 0.001253s | 0.001181s | byte equality observed |
| mp_set_push_front.test | 10 | 0.001197s | 0.001186s | 0.001205s | byte equality observed |
| mp_set_union.test | 10 | 0.001206s | 0.001272s | 0.001189s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.001190s | 0.001182s | 0.001199s | byte equality observed |
| mp_similar.test | 10 | 0.001203s | 0.001235s | 0.001181s | byte equality observed |
| mp_size.test | 10 | 0.001213s | 0.001244s | 0.001163s | byte equality observed |
| mp_size_2.test | 10 | 0.000546s | 0.000570s | 0.001143s | byte equality observed |
| mp_slice.test | 10 | 0.001248s | 0.001248s | 0.001152s | byte equality observed |
| mp_slice_2.test | 10 | 0.000576s | 0.000571s | 0.001133s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.001225s | 0.001213s | 0.001188s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.001227s | 0.001204s | 0.001214s | byte equality observed |
| mp_sort.test | 10 | 0.001189s | 0.001229s | 0.001159s | byte equality observed |
| mp_sort_q.test | 10 | 0.001168s | 0.001204s | 0.001217s | byte equality observed |
| mp_split.test | 10 | 0.001228s | 0.001193s | 0.001202s | byte equality observed |
| mp_starts_with.test | 10 | 0.001184s | 0.001229s | 0.001217s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.001207s | 0.001232s | 0.001172s | byte equality observed |
| mp_take.test | 10 | 0.001223s | 0.001226s | 0.001204s | byte equality observed |
| mp_take_2.test | 10 | 0.000570s | 0.000573s | 0.001166s | byte equality observed |
| mp_third.test | 10 | 0.001239s | 0.001229s | 0.001138s | byte equality observed |
| mp_third_2.test | 10 | 0.000577s | 0.000567s | 0.001165s | byte equality observed |
| mp_transform.test | 10 | 0.001202s | 0.001191s | 0.001157s | byte equality observed |
| mp_transform_2.test | 10 | 0.001166s | 0.001155s | 0.001136s | byte equality observed |
| mp_transform_front.test | 10 | 0.001205s | 0.001217s | 0.001197s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000555s | 0.000574s | 0.001112s | byte equality observed |
| mp_transform_if.test | 10 | 0.001188s | 0.001178s | 0.001206s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.001193s | 0.001181s | 0.001227s | byte equality observed |
| mp_transform_q.test | 10 | 0.001246s | 0.001184s | 0.001196s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.001207s | 0.001187s | 0.001232s | byte equality observed |
| mp_transform_second.test | 10 | 0.001191s | 0.001238s | 0.001181s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000580s | 0.000577s | 0.001143s | byte equality observed |
| mp_transform_sf.test | 10 | 0.001174s | 0.001186s | 0.001213s | byte equality observed |
| mp_transform_third.test | 10 | 0.001180s | 0.001209s | 0.001164s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000564s | 0.000578s | 0.001194s | byte equality observed |
| mp_unique.test | 10 | 0.001191s | 0.001214s | 0.001193s | byte equality observed |
| mp_unique_if.test | 10 | 0.001204s | 0.001273s | 0.001238s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.001196s | 0.001234s | 0.001169s | byte equality observed |
| mp_valid.test | 10 | 0.001218s | 0.001213s | 0.001212s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.001192s | 0.001220s | 0.001207s | byte equality observed |
| mp_value.test | 10 | 0.000564s | 0.000566s | 0.001171s | byte equality observed |
| mp_with_index.test | 10 | 0.001649s | 0.001589s | 0.001469s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000559s | 0.000561s | 0.001167s | byte equality observed |
| mpl.test | 10 | 0.001212s | 0.001165s | 0.001203s | byte equality observed |
| mpl_list.test | 10 | 0.001220s | 0.001190s | 0.001200s | byte equality observed |
| mpl_tuple.test | 10 | 0.001211s | 0.001220s | 0.001183s | byte equality observed |
| mpl_version.test | 10 | 0.001218s | 0.001213s | 0.001170s | byte equality observed |
| set_version.test | 10 | 0.001237s | 0.001226s | 0.001206s | byte equality observed |
| tuple_apply.test | 10 | 0.001235s | 0.001189s | 0.001154s | byte equality observed |
| tuple_for_each.test | 10 | 0.001241s | 0.001240s | 0.001194s | byte equality observed |
| tuple_transform.test | 10 | 0.001206s | 0.001181s | 0.001189s | byte equality observed |
| tuple_transform_2.test | 10 | 0.001197s | 0.001244s | 0.001163s | byte equality observed |
| tuple_version.test | 10 | 0.001182s | 0.001210s | 0.001148s | byte equality observed |
| utility_version.test | 10 | 0.001191s | 0.001170s | 0.001183s | byte equality observed |
| version.test | 10 | 0.001162s | 0.001199s | 0.001225s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52942221194).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
