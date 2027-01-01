# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.037583 | 0.071604 | 0.113182 | — | — | — |
| complex_h.test | COMPILE | 0.160812 | 0.323525 | 0.490398 | — | — | — |
| mp_size.test | RUN | 0.183980 | 0.965188 | 0.590726 | 0.001585 | 0.001778 | 0.001565 |
| mp_size_2.test | RUN | 0.015811 | 0.036834 | 0.054882 | 0.000821 | 0.000830 | 0.001652 |
| mp_empty.test | RUN | 0.169188 | 0.624406 | 0.598458 | 0.001690 | 0.001873 | 0.001914 |
| mp_empty_2.test | RUN | 0.016990 | 0.040512 | 0.060485 | 0.000743 | 0.000757 | 0.001548 |
| mp_assign.test | RUN | 0.200620 | 1.289215 | 0.738639 | 0.001606 | 0.001910 | 0.001423 |
| mp_assign_2.test | RUN | 0.016251 | 0.037801 | 0.050207 | 0.000633 | 0.000807 | 0.001654 |
| mp_clear.test | RUN | 0.172582 | 0.554007 | 0.581822 | 0.001764 | 0.001567 | 0.001820 |
| mp_clear_2.test | RUN | 0.016701 | 0.039463 | 0.060973 | 0.000778 | 0.000795 | 0.001678 |
| mp_front.test | RUN | 0.181242 | 0.876117 | 0.661685 | 0.001587 | 0.001920 | 0.001836 |
| mp_front_2.test | RUN | 0.015720 | 0.035668 | 0.055373 | 0.000678 | 0.000588 | 0.001336 |
| mp_pop_front.test | RUN | 0.180693 | 0.925833 | 0.623017 | 0.001799 | 0.001713 | 0.001505 |
| mp_pop_front_2.test | RUN | 0.016815 | 0.035856 | 0.053658 | 0.000650 | 0.000816 | 0.001752 |
| mp_second.test | RUN | 0.181945 | 0.604427 | 0.582888 | 0.001491 | 0.001511 | 0.001575 |
| mp_second_2.test | RUN | 0.016344 | 0.039241 | 0.058626 | 0.000745 | 0.000780 | 0.001819 |
| mp_third.test | RUN | 0.170118 | 0.540808 | 0.562732 | 0.001504 | 0.001806 | 0.001501 |
| mp_third_2.test | RUN | 0.015427 | 0.037662 | 0.056398 | 0.000789 | 0.000676 | 0.001387 |
| mp_push_front.test | RUN | 0.229334 | 1.915854 | 1.071162 | 0.001488 | 0.001867 | 0.001631 |
| mp_push_front_2.test | RUN | 0.015217 | 0.035889 | 0.058283 | 0.000749 | 0.000802 | 0.001670 |
| mp_push_back.test | RUN | 0.226349 | 1.925175 | 1.039912 | 0.001607 | 0.001560 | 0.001425 |
| mp_push_back_2.test | RUN | 0.014925 | 0.039650 | 0.053076 | 0.000822 | 0.000852 | 0.001963 |
| mp_rename.test | RUN | 0.213133 | 1.776545 | 0.873026 | 0.001842 | 0.001918 | 0.001825 |
| mp_rename_2.test | RUN | 0.015728 | 0.038061 | 0.056769 | 0.000615 | 0.000791 | 0.001700 |
| mp_append.test | RUN | 0.221970 | 1.972105 | 0.961515 | 0.001996 | 0.001900 | 0.001584 |
| mp_append_2.test | RUN | 0.498092 | 4.437770 | 1.287292 | 0.001687 | 0.001934 | 0.001461 |
| mp_append_3.test | RUN | 0.016733 | 0.039347 | 0.061765 | 0.000809 | 0.000704 | 0.001688 |
| mp_append_sf.test | RUN | 0.164087 | 0.524564 | 0.549069 | 0.001683 | 0.001746 | 0.001850 |
| mp_replace_front.test | RUN | 0.212632 | 1.406134 | 0.828663 | 0.001536 | 0.001874 | 0.001620 |
| mp_replace_front_2.test | RUN | 0.016174 | 0.036402 | 0.053753 | 0.000584 | 0.000733 | 0.001794 |
| mp_replace_second.test | RUN | 0.197948 | 0.930714 | 0.719449 | 0.001596 | 0.001750 | 0.001767 |
| mp_replace_second_2.test | RUN | 0.016930 | 0.037351 | 0.059240 | 0.000682 | 0.000819 | 0.001569 |
| mp_replace_third.test | RUN | 0.188483 | 0.789387 | 0.655293 | 0.001617 | 0.001726 | 0.001821 |
| mp_replace_third_2.test | RUN | 0.016306 | 0.037210 | 0.053904 | 0.000629 | 0.000609 | 0.001726 |
| mp_apply_q.test | RUN | 0.200581 | 1.755139 | 0.882376 | 0.001670 | 0.001683 | 0.001495 |
| mp_apply_q_sf.test | RUN | 0.174154 | 0.517353 | 0.581334 | 0.001626 | 0.001811 | 0.001570 |
| mp_is_list.test | RUN | 0.172023 | 0.607442 | 0.576226 | 0.001521 | 0.001900 | 0.001832 |
| mp_list_c.test | RUN | 0.180966 | 0.745201 | 0.612323 | 0.001608 | 0.001850 | 0.001742 |
| mp_transform_front.test | RUN | 0.197135 | 1.435746 | 0.756719 | 0.001732 | 0.001882 | 0.001492 |
| mp_transform_front_2.test | RUN | 0.015678 | 0.038279 | 0.059798 | 0.000532 | 0.000641 | 0.001740 |
| mp_transform_second.test | RUN | 0.188047 | 1.239193 | 0.706136 | 0.001722 | 0.001662 | 0.001511 |
| mp_transform_second_2.test | RUN | 0.016016 | 0.036286 | 0.054523 | 0.000789 | 0.000666 | 0.001499 |
| mp_transform_third.test | RUN | 0.173657 | 0.940082 | 0.637427 | 0.001746 | 0.001626 | 0.001867 |
| mp_transform_third_2.test | RUN | 0.015330 | 0.039343 | 0.059288 | 0.000596 | 0.000671 | 0.001504 |
| mp_list_v.test | RUN | 0.017364 | 0.038186 | 0.052936 | 0.000720 | 0.000775 | 0.001635 |
| mp_rename_v.test | RUN | 0.015717 | 0.038856 | 0.060375 | 0.000579 | 0.000626 | 0.001380 |
| mp_is_value_list.test | RUN | 0.169316 | 0.397635 | 0.575016 | 0.001842 | 0.001907 | 0.001712 |
| mp_transform.test | RUN | 0.404899 | 3.021564 | 1.620699 | 0.001740 | 0.001743 | 0.001774 |
| mp_transform_2.test | RUN | 0.164399 | 0.365677 | 0.496976 | 0.001759 | 0.001801 | 0.001595 |
| mp_transform_q.test | RUN | 0.403778 | 2.850240 | 1.561904 | 0.001618 | 0.001751 | 0.001876 |
| mp_transform_q_2.test | RUN | 0.409868 | 0.947355 | 2.100760 | 0.001776 | 0.001849 | 0.001424 |
| mp_transform_sf.test | RUN | 0.184656 | 0.538175 | 0.610859 | 0.001798 | 0.001438 | 0.001710 |
| mp_transform_if.test | RUN | 0.215419 | 1.442341 | 0.876566 | 0.001789 | 0.001812 | 0.001738 |
| mp_transform_if_q.test | RUN | 0.220866 | 1.437748 | 0.865106 | 0.001587 | 0.001971 | 0.001851 |
| mp_filter.test | RUN | 0.205656 | 0.883183 | 0.700182 | 0.001894 | 0.001530 | 0.001570 |
| mp_fill.test | RUN | 0.189939 | 0.670578 | 0.648379 | 0.001536 | 0.001815 | 0.001857 |
| mp_fill_2.test | RUN | 0.028614 | 0.061156 | 0.088369 | 0.000660 | 0.000833 | 0.001646 |
| mp_count.test | RUN | 0.375952 | 1.610239 | 0.981679 | 0.001892 | 0.001846 | 0.001683 |
| mp_count_if.test | RUN | 0.389398 | 1.623646 | 1.119909 | 0.001831 | 0.001686 | 0.001684 |
| mp_count_if_q.test | RUN | 0.196294 | 1.052036 | 0.625067 | 0.001596 | 0.001796 | 0.001817 |
| mp_contains.test | RUN | 0.174281 | 0.619583 | 0.577123 | 0.001675 | 0.001948 | 0.001659 |
| mp_starts_with.test | RUN | 0.181934 | 0.629814 | 0.644956 | 0.001542 | 0.001927 | 0.001681 |
| mp_starts_with_sf.test | RUN | 0.178481 | 0.536232 | 0.621247 | 0.001591 | 0.001760 | 0.001391 |
| mp_repeat.test | RUN | 0.233922 | 2.579599 | 1.078062 | 0.001607 | 0.001565 | 0.001514 |
| mp_repeat_2.test | RUN | 0.030975 | 0.058612 | 0.101535 | 0.000797 | 0.000671 | 0.001793 |
| mp_repeat_3.test | RUN | 0.227018 | 0.353748 | 0.603399 | 0.001642 | 0.001998 | 0.001450 |
| mp_product.test | RUN | 0.201132 | 1.608603 | 0.861249 | 0.001632 | 0.001898 | 0.001382 |
| mp_drop.test | RUN | 0.219944 | 1.964735 | 0.960269 | 0.001524 | 0.001765 | 0.001865 |
| mp_drop_2.test | RUN | 0.030072 | 0.060073 | 0.093881 | 0.000706 | 0.000844 | 0.001383 |
| mp_iota.test | RUN | 0.215192 | 1.667947 | 0.826222 | 0.001631 | 0.001699 | 0.001822 |
| mp_iota_2.test | RUN | 0.231688 | 2.037694 | 0.908013 | 0.001921 | 0.001776 | 0.001798 |
| mp_at.test | RUN | 0.196520 | 0.879044 | 0.667451 | 0.001578 | 0.001253 | 0.001624 |
| mp_at_2.test | RUN | 0.030090 | 0.056068 | 0.100678 | 0.000649 | 0.000859 | 0.001747 |
| mp_at_sf.test | RUN | 0.180711 | 0.552991 | 0.568806 | 0.001736 | 0.001669 | 0.001690 |
| mp_take.test | RUN | 0.277966 | 2.571244 | 1.113224 | 0.001936 | 0.001883 | 0.001857 |
| mp_take_2.test | RUN | 0.029929 | 0.057620 | 0.103093 | 0.000603 | 0.000860 | 0.001588 |
| mp_slice.test | RUN | 0.351888 | 2.588650 | 1.436336 | 0.001939 | 0.001896 | 0.001606 |
| mp_slice_2.test | RUN | 0.031284 | 0.060379 | 0.088172 | 0.000620 | 0.000833 | 0.001748 |
| mp_replace.test | RUN | 0.215350 | 1.317371 | 0.893784 | 0.001820 | 0.001680 | 0.001846 |
| mp_replace_if.test | RUN | 0.207399 | 1.177577 | 0.872807 | 0.001934 | 0.001576 | 0.001682 |
| mp_replace_if_q.test | RUN | 0.208763 | 1.194630 | 0.807705 | 0.001806 | 0.002228 | 0.001859 |
| mp_copy_if.test | RUN | 0.216772 | 1.663076 | 0.809330 | 0.001774 | 0.001680 | 0.001738 |
| mp_copy_if_q.test | RUN | 0.209061 | 1.642296 | 0.808266 | 0.001763 | 0.001672 | 0.001748 |
| mp_remove.test | RUN | 0.206598 | 1.106699 | 0.802749 | 0.001751 | 0.001745 | 0.001571 |
| mp_remove_if.test | RUN | 0.211865 | 1.739544 | 0.853009 | 0.001819 | 0.001868 | 0.001846 |
| mp_remove_if_q.test | RUN | 0.219068 | 1.711159 | 0.867363 | 0.001811 | 0.001458 | 0.001798 |
| mp_partition.test | RUN | 0.216691 | 1.634034 | 0.912109 | 0.001816 | 0.001756 | 0.001748 |
| mp_partition_q.test | RUN | 0.221771 | 1.629229 | 0.918122 | 0.001843 | 0.001562 | 0.001598 |
| mp_sort.test | RUN | 0.212781 | 1.176718 | 0.817669 | 0.001779 | 0.001893 | 0.001813 |
| mp_sort_q.test | RUN | 0.202622 | 1.182205 | 0.808977 | 0.001916 | 0.001674 | 0.001832 |
| mp_find.test | RUN | 0.200539 | 1.282119 | 0.706139 | 0.001843 | 0.001889 | 0.001433 |
| mp_find_if.test | RUN | 0.189633 | 1.163131 | 0.664179 | 0.001875 | 0.001614 | 0.001681 |
| mp_find_if_q.test | RUN | 0.209160 | 1.310155 | 0.861893 | 0.001796 | 0.002012 | 0.001948 |
| mp_reverse.test | RUN | 0.418900 | 3.385645 | 1.575984 | 0.001542 | 0.001698 | 0.001900 |
| mp_fold.test | RUN | 0.711385 | 2.695063 | 3.942277 | 0.001910 | 0.001918 | 0.001862 |
| mp_fold_q.test | RUN | 0.203547 | 1.145718 | 0.820683 | 0.001796 | 0.001910 | 0.001808 |
| mp_fold_q_sf.test | RUN | 0.184404 | 0.582326 | 0.633910 | 0.001698 | 0.001730 | 0.001696 |
| mp_reverse_fold.test | RUN | 0.363041 | 2.527645 | 1.086774 | 0.001800 | 0.001954 | 0.001579 |
| mp_reverse_fold_q.test | RUN | 0.201931 | 1.405503 | 0.812863 | 0.001593 | 0.001975 | 0.001562 |
| mp_unique.test | RUN | 0.211121 | 1.271753 | 0.801985 | 0.001575 | 0.001750 | 0.001701 |
| mp_unique_if.test | RUN | 0.374100 | 2.711466 | 1.279677 | 0.001681 | 0.001602 | 0.001802 |
| mp_unique_if_q.test | RUN | 0.336060 | 2.722378 | 1.031688 | 0.001496 | 0.001540 | 0.001474 |
| mp_all_of.test | RUN | 0.550845 | 1.471389 | 1.401177 | 0.001740 | 0.001802 | 0.001827 |
| mp_all_of_q.test | RUN | 0.191903 | 0.605689 | 0.575130 | 0.001712 | 0.001784 | 0.001886 |
| mp_any_of.test | RUN | 0.534343 | 1.538459 | 1.357180 | 0.001702 | 0.001978 | 0.001862 |
| mp_any_of_q.test | RUN | 0.185279 | 0.598644 | 0.601085 | 0.001697 | 0.001682 | 0.003289 |
| mp_none_of.test | RUN | 0.518021 | 1.541166 | 1.347554 | 0.001326 | 0.001889 | 0.001794 |
| mp_none_of_q.test | RUN | 0.178628 | 0.630042 | 0.609334 | 0.001758 | 0.001832 | 0.001838 |
| mp_replace_at.test | RUN | 0.216466 | 1.306371 | 0.878306 | 0.001842 | 0.001644 | 0.001905 |
| mp_replace_at_c.test | RUN | 0.219636 | 1.306003 | 0.869519 | 0.001702 | 0.001848 | 0.001704 |
| mp_for_each.test | RUN | 0.217356 | 0.900342 | 1.006386 | 0.001701 | 0.001823 | 0.001730 |
| mp_insert.test | RUN | 0.343666 | 2.570950 | 1.261658 | 0.001669 | 0.002018 | 0.001918 |
| mp_insert_2.test | RUN | 0.030122 | 0.057473 | 0.100359 | 0.000781 | 0.000648 | 0.001408 |
| mp_erase.test | RUN | 0.372264 | 2.734552 | 1.450341 | 0.003508 | 0.002034 | 0.001683 |
| mp_erase_2.test | RUN | 0.028742 | 0.058484 | 0.096199 | 0.000774 | 0.000901 | 0.001566 |
| mp_with_index.test | RUN | 0.545131 | 5.628979 | 3.326918 | 0.002666 | 0.002415 | 0.002067 |
| mp_with_index_cx.test | RUN | 0.003728 | 0.019936 | 0.027988 | 0.000860 | 0.000797 | 0.001778 |
| mp_from_sequence.test | RUN | 0.226848 | 1.488911 | 0.839540 | 0.001838 | 0.001934 | 0.001563 |
| mp_from_sequence_2.test | RUN | 0.270386 | 1.715516 | 0.977094 | 0.001661 | 0.001748 | 0.001842 |
| mp_from_sequence_3.test | RUN | 0.195292 | 0.781807 | 0.644051 | 0.001713 | 0.001864 | 0.001520 |
| mp_min_element.test | RUN | 0.182930 | 0.695076 | 0.651618 | 0.001558 | 0.001605 | 0.001482 |
| mp_min_element_2.test | RUN | 0.028364 | 0.057407 | 0.100887 | 0.000667 | 0.000707 | 0.001501 |
| mp_min_element_q.test | RUN | 0.184371 | 0.687459 | 0.656624 | 0.001549 | 0.001841 | 0.001508 |
| mp_min_element_q_2.test | RUN | 0.029867 | 0.057777 | 0.093832 | 0.000704 | 0.000803 | 0.001709 |
| mp_max_element.test | RUN | 0.189873 | 0.677591 | 0.660554 | 0.001709 | 0.001828 | 0.001601 |
| mp_max_element_2.test | RUN | 0.030384 | 0.057721 | 0.092259 | 0.000665 | 0.000861 | 0.001678 |
| mp_max_element_q.test | RUN | 0.185528 | 0.691928 | 0.605975 | 0.001778 | 0.001834 | 0.001871 |
| mp_max_element_q_2.test | RUN | 0.030091 | 0.058212 | 0.088204 | 0.000670 | 0.000591 | 0.001768 |
| mp_nth_element.test | RUN | 0.205770 | 0.980967 | 0.778028 | 0.001816 | 0.001808 | 0.001482 |
| mp_nth_element_q.test | RUN | 0.202772 | 0.981674 | 0.775496 | 0.001603 | 0.001785 | 0.001634 |
| mp_back.test | RUN | 0.196360 | 0.795235 | 0.679925 | 0.001591 | 0.001898 | 0.001833 |
| mp_back_2.test | RUN | 0.030177 | 0.057520 | 0.099420 | 0.000770 | 0.000698 | 0.001529 |
| mp_pop_back.test | RUN | 0.548406 | 5.313333 | 1.465795 | 0.001401 | 0.001832 | 0.001410 |
| mp_pop_back_2.test | RUN | 0.029965 | 0.060893 | 0.087496 | 0.000838 | 0.000763 | 0.001292 |
| mp_flatten.test | RUN | 0.226281 | 1.860376 | 1.012318 | 0.001911 | 0.001948 | 0.001770 |
| mp_rotate_left.test | RUN | 0.232597 | 2.017533 | 1.006012 | 0.001562 | 0.001873 | 0.001178 |
| mp_rotate_right.test | RUN | 0.223299 | 2.010964 | 1.001252 | 0.001789 | 0.001832 | 0.001423 |
| mp_power_set.test | RUN | 0.219917 | 1.936753 | 1.011912 | 0.001720 | 0.001843 | 0.001616 |
| mp_partial_sum.test | RUN | 0.320706 | 2.586474 | 1.135740 | 0.001685 | 0.001860 | 0.001823 |
| mp_iterate.test | RUN | 0.202982 | 0.795776 | 0.804781 | 0.001572 | 0.001874 | 0.001418 |
| mp_pairwise_fold.test | RUN | 0.225673 | 1.797630 | 1.003874 | 0.001489 | 0.001785 | 0.001826 |
| mp_pairwise_fold_q.test | RUN | 0.176808 | 0.563041 | 0.589728 | 0.001856 | 0.001900 | 0.001784 |
| mp_sliding_fold.test | RUN | 0.483649 | 3.368895 | 1.831866 | 0.001800 | 0.001908 | 0.001674 |
| mp_sliding_fold_q.test | RUN | 0.473508 | 3.418307 | 1.839522 | 0.001688 | 0.001758 | 0.001469 |
| mp_intersperse.test | RUN | 0.211487 | 1.297484 | 0.896996 | 0.001876 | 0.001867 | 0.001799 |
| mp_split.test | RUN | 0.319346 | 2.445838 | 1.231476 | 0.001572 | 0.001944 | 0.001832 |
| mp_join.test | RUN | 0.237052 | 2.027279 | 1.087174 | 0.001525 | 0.002092 | 0.001859 |
| integral.test | RUN | 0.186842 | 0.903153 | 0.657218 | 0.001888 | 0.002002 | 0.001786 |
| mp_value.test | RUN | 0.013079 | 0.033318 | 0.047406 | 0.000744 | 0.000750 | 0.001692 |
| mp_identity.test | RUN | 0.176507 | 0.836515 | 0.644814 | 0.001609 | 0.001864 | 0.001810 |
| mp_inherit.test | RUN | 0.172974 | 0.621557 | 0.595869 | 0.002526 | 0.001731 | 0.001857 |
| mp_if.test | RUN | 0.173243 | 0.679403 | 0.606345 | 0.002450 | 0.001778 | 0.001684 |
| mp_if_sf.test | RUN | 0.198773 | 0.514940 | 0.516374 | 0.001610 | 0.001792 | 0.001833 |
| mp_eval_if.test | RUN | 0.201885 | 0.733419 | 0.639592 | 0.001672 | 0.001605 | 0.001853 |
| mp_eval_if_sf.test | RUN | 0.173938 | 0.534156 | 0.575393 | 0.001772 | 0.001829 | 0.001782 |
| mp_valid.test | RUN | 0.174209 | 0.528949 | 0.552639 | 0.001650 | 0.001657 | 0.001770 |
| mp_defer.test | RUN | 0.179196 | 0.900884 | 0.663163 | 0.001652 | 0.001957 | 0.001834 |
| mp_quote.test | RUN | 0.182745 | 0.909872 | 0.696787 | 0.001633 | 0.001841 | 0.001760 |
| mp_invoke_q.test | RUN | 0.190369 | 1.175801 | 0.759456 | 0.001512 | 0.002074 | 0.001637 |
| mp_invoke_q_sf.test | RUN | 0.161799 | 0.518508 | 0.523390 | 0.001702 | 0.002020 | 0.001819 |
| mp_quote_trait.test | RUN | 0.186326 | 0.992662 | 0.657117 | 0.001828 | 0.001727 | 0.001756 |
| mp_cond.test | RUN | 0.177286 | 0.622528 | 0.565705 | 0.001573 | 0.001831 | 0.001616 |
| mp_cond_sf.test | RUN | 0.176309 | 0.528155 | 0.520928 | 0.001844 | 0.001896 | 0.001802 |
| mp_not_fn.test | RUN | 0.175389 | 0.535220 | 0.570554 | 0.001724 | 0.002038 | 0.001765 |
| mp_eval_if_not.test | RUN | 0.180392 | 0.753353 | 0.610490 | 0.001217 | 0.001952 | 0.001649 |
| mp_eval_or.test | RUN | 0.171099 | 0.405634 | 0.574688 | 0.001664 | 0.001987 | 0.001908 |
| mp_compose.test | RUN | 0.191461 | 1.237412 | 0.726452 | 0.001614 | 0.001786 | 0.001537 |
| mp_valid_and_true.test | RUN | 0.170581 | 0.639069 | 0.559265 | 0.001576 | 0.002046 | 0.001818 |
| mp_compose_sf.test | COMPILE | 0.039761 | 0.082272 | 0.149532 | — | — | — |
| integer_sequence.test | RUN | 0.202300 | 1.202149 | 0.787632 | 0.001610 | 0.001576 | 0.001537 |
| tuple_for_each.test | RUN | 0.180850 | 0.472877 | 0.596426 | 0.001878 | 0.001557 | 0.001694 |
| tuple_for_each_cx.test | COMPILE | 0.035288 | 0.070353 | 0.112512 | — | — | — |
| tuple_apply.test | RUN | 0.178749 | 0.472928 | 0.601487 | 0.001579 | 0.001752 | 0.001422 |
| tuple_apply_cx.test | COMPILE | 0.045836 | 0.092336 | 0.152078 | — | — | — |
| construct_from_tuple.test | RUN | 0.178403 | 0.490399 | 0.589023 | 0.001757 | 0.002101 | 0.001808 |
| construct_from_tuple_cx.test | COMPILE | 0.046614 | 0.097005 | 0.118537 | — | — | — |
| tuple_transform.test | RUN | 0.290666 | 1.023694 | 1.197516 | 0.001534 | 0.001581 | 0.001772 |
| tuple_transform_2.test | RUN | 0.244758 | 0.749037 | 1.075469 | 0.001805 | 0.001750 | 0.001715 |
| tuple_transform_cx.test | COMPILE | 0.043892 | 0.092990 | 0.151355 | — | — | — |
| mp_set_contains.test | RUN | 0.189394 | 0.633216 | 0.615640 | 0.001694 | 0.001580 | 0.001822 |
| mp_set_push_back.test | RUN | 0.221551 | 1.926236 | 1.013133 | 0.001817 | 0.001955 | 0.001796 |
| mp_set_push_front.test | RUN | 0.305449 | 2.299364 | 1.140191 | 0.001744 | 0.001876 | 0.001422 |
| mp_is_set.test | RUN | 0.181976 | 0.633501 | 0.583542 | 0.001515 | 0.001953 | 0.001768 |
| mp_set_union.test | RUN | 0.221098 | 1.619638 | 0.983858 | 0.001449 | 0.001871 | 0.001835 |
| mp_set_union_sf.test | RUN | 0.173547 | 0.525301 | 0.551102 | 0.001592 | 0.001935 | 0.001768 |
| mp_set_difference.test | RUN | 0.202658 | 1.290738 | 0.803244 | 0.001681 | 0.001971 | 0.001850 |
| mp_set_difference_sf.test | RUN | 0.171347 | 0.515381 | 0.575302 | 0.001812 | 0.001873 | 0.001526 |
| mp_set_intersection.test | RUN | 0.199548 | 1.245567 | 0.800617 | 0.001530 | 0.001484 | 0.001847 |
| mp_set_intersection_sf.test | RUN | 0.174867 | 0.520929 | 0.544057 | 0.001605 | 0.001914 | 0.001812 |
| mp_all.test | RUN | 0.185248 | 0.632944 | 0.590750 | 0.001672 | 0.001842 | 0.001718 |
| mp_all_2.test | RUN | 0.533076 | 1.450585 | 1.313645 | 0.001728 | 0.001738 | 0.001646 |
| mp_and.test | RUN | 0.187486 | 0.611192 | 0.585250 | 0.001716 | 0.001760 | 0.001662 |
| mp_any.test | RUN | 0.195535 | 0.635675 | 0.564294 | 0.001607 | 0.001821 | 0.001759 |
| mp_any_2.test | RUN | 0.513249 | 1.388885 | 1.289097 | 0.001686 | 0.001962 | 0.001493 |
| mp_or.test | RUN | 0.183952 | 0.615182 | 0.631817 | 0.001742 | 0.001849 | 0.001624 |
| mp_same.test | RUN | 0.370625 | 1.004561 | 0.958930 | 0.001533 | 0.001865 | 0.001812 |
| mp_plus.test | RUN | 0.178386 | 0.747057 | 0.608568 | 0.001638 | 0.001769 | 0.001572 |
| mp_less.test | RUN | 0.176440 | 0.628994 | 0.562569 | 0.001782 | 0.001650 | 0.001664 |
| mp_min.test | RUN | 0.176778 | 0.582327 | 0.585018 | 0.001831 | 0.001881 | 0.001426 |
| mp_max.test | RUN | 0.173715 | 0.644034 | 0.569852 | 0.001694 | 0.001530 | 0.001631 |
| mp_similar.test | RUN | 0.176324 | 0.627242 | 0.603133 | 0.001613 | 0.001842 | 0.001591 |
| mp_map_find.test | RUN | 0.201666 | 1.153661 | 0.753563 | 0.001838 | 0.001764 | 0.001703 |
| mp_map_find_2.test | RUN | 0.197863 | 0.454793 | 0.677066 | 0.001740 | 0.001612 | 0.001606 |
| mp_map_find_3.test | RUN | 0.190829 | 0.466508 | 0.679500 | 0.001664 | 0.001957 | 0.001586 |
| mp_map_find_4.test | RUN | 0.187832 | 0.445167 | 0.578252 | 0.001594 | 0.001608 | 0.001512 |
| mp_map_contains.test | RUN | 0.187309 | 0.653448 | 0.607859 | 0.001850 | 0.002018 | 0.001778 |
| mp_map_insert.test | RUN | 0.233124 | 2.125242 | 1.063657 | 0.001738 | 0.001897 | 0.001686 |
| mp_map_replace.test | RUN | 0.330874 | 2.421394 | 1.227879 | 0.001749 | 0.002011 | 0.001617 |
| mp_map_erase.test | RUN | 0.238117 | 1.809130 | 1.042952 | 0.001654 | 0.001882 | 0.001294 |
| mp_map_update.test | RUN | 0.207995 | 1.191138 | 0.806814 | 0.001644 | 0.002012 | 0.001598 |
| mp_map_update_q.test | RUN | 0.207909 | 1.192587 | 0.797427 | 0.001700 | 0.001589 | 0.001554 |
| mp_map_keys.test | RUN | 0.201816 | 1.012893 | 0.773516 | 0.001608 | 0.001998 | 0.001553 |
| mp_is_map.test | RUN | 0.194611 | 0.663820 | 0.649847 | 0.001726 | 0.001514 | 0.001426 |
| mp_bind.test | RUN | 0.232298 | 1.925996 | 0.936244 | 0.001898 | 0.001812 | 0.001762 |
| mp_bind_q.test | RUN | 0.201978 | 1.234173 | 0.750398 | 0.001666 | 0.001854 | 0.001638 |
| mp_bind_front.test | RUN | 0.198177 | 1.368020 | 0.760722 | 0.001642 | 0.001580 | 0.001573 |
| mp_bind_back.test | RUN | 0.203302 | 1.378928 | 0.764560 | 0.001854 | 0.001843 | 0.001426 |
| mp_lambda.test | RUN | 0.466377 | 3.892598 | 1.927280 | 0.001728 | 0.001634 | 0.001637 |
| mpl.test | RUN | 0.406210 | 1.023237 | 1.572098 | 0.001882 | 0.002008 | 0.001656 |
| mpl_list.test | RUN | 0.224497 | 0.781410 | 0.764248 | 0.001616 | 0.001667 | 0.001771 |
| mpl_tuple.test | RUN | 0.222269 | 0.778230 | 0.759382 | 0.001844 | 0.001994 | 0.001488 |
| version.test | RUN | 0.113666 | 0.282894 | 0.382931 | 0.001863 | 0.001938 | 0.001511 |
| mp11_version.test | RUN | 0.146330 | 0.328834 | 0.450803 | 0.001528 | 0.001895 | 0.001672 |
| list_version.test | RUN | 0.118576 | 0.299538 | 0.368968 | 0.001867 | 0.001732 | 0.001527 |
| algorithm_version.test | RUN | 0.132596 | 0.312764 | 0.415772 | 0.001774 | 0.001602 | 0.001576 |
| integral_version.test | RUN | 0.113407 | 0.294460 | 0.356435 | 0.001896 | 0.001855 | 0.001829 |
| utility_version.test | RUN | 0.117017 | 0.288621 | 0.376116 | 0.001484 | 0.001659 | 0.001520 |
| function_version.test | RUN | 0.117211 | 0.304355 | 0.371291 | 0.001801 | 0.001773 | 0.001605 |
| map_version.test | RUN | 0.127328 | 0.318134 | 0.416113 | 0.001797 | 0.001855 | 0.001557 |
| set_version.test | RUN | 0.122800 | 0.303932 | 0.371576 | 0.001806 | 0.001728 | 0.001582 |
| bind_version.test | RUN | 0.129065 | 0.306182 | 0.424671 | 0.001683 | 0.001652 | 0.001690 |
| integer_sequence_version.test | RUN | 0.113378 | 0.287033 | 0.328736 | 0.001468 | 0.001841 | 0.001262 |
| tuple_version.test | RUN | 0.132121 | 0.303017 | 0.366501 | 0.001423 | 0.001866 | 0.001185 |
| mpl_version.test | RUN | 0.110938 | 0.235404 | 0.358946 | 0.001431 | 0.001469 | 0.001243 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.001× | 0.987×, 1.016× | 1.004× |
| clang | 1.062× | 1.070×, 1.054× | 0.978× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53202787784).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.000983s | 0.000991s | 0.000988s | byte equality observed |
| bind_version.test | 10 | 0.000990s | 0.000996s | 0.000989s | byte equality observed |
| construct_from_tuple.test | 10 | 0.001015s | 0.001054s | 0.000975s | byte equality observed |
| function_version.test | 10 | 0.001014s | 0.001058s | 0.000993s | byte equality observed |
| integer_sequence.test | 10 | 0.001001s | 0.000995s | 0.000968s | byte equality observed |
| integer_sequence_version.test | 10 | 0.000997s | 0.000991s | 0.000985s | byte equality observed |
| integral.test | 10 | 0.001016s | 0.000995s | 0.001007s | byte equality observed |
| integral_version.test | 10 | 0.001002s | 0.000983s | 0.000972s | byte equality observed |
| list_version.test | 10 | 0.001011s | 0.001023s | 0.000991s | byte equality observed |
| map_version.test | 10 | 0.001018s | 0.001007s | 0.000992s | byte equality observed |
| mp11_version.test | 10 | 0.001050s | 0.001008s | 0.001017s | byte equality observed |
| mp_all.test | 10 | 0.001024s | 0.000992s | 0.000998s | byte equality observed |
| mp_all_2.test | 10 | 0.001007s | 0.001003s | 0.000995s | byte equality observed |
| mp_all_of.test | 10 | 0.000988s | 0.001004s | 0.001021s | byte equality observed |
| mp_all_of_q.test | 10 | 0.001036s | 0.001043s | 0.001025s | byte equality observed |
| mp_and.test | 10 | 0.001045s | 0.001017s | 0.000996s | byte equality observed |
| mp_any.test | 10 | 0.001026s | 0.001027s | 0.000998s | byte equality observed |
| mp_any_2.test | 10 | 0.001021s | 0.001012s | 0.000986s | byte equality observed |
| mp_any_of.test | 10 | 0.001030s | 0.001011s | 0.001017s | byte equality observed |
| mp_any_of_q.test | 10 | 0.001036s | 0.001006s | 0.001023s | byte equality observed |
| mp_append.test | 10 | 0.001031s | 0.001025s | 0.000994s | byte equality observed |
| mp_append_2.test | 10 | 0.001043s | 0.001045s | 0.000996s | byte equality observed |
| mp_append_3.test | 10 | 0.000478s | 0.000487s | 0.000962s | byte equality observed |
| mp_append_sf.test | 10 | 0.001031s | 0.001035s | 0.000978s | byte equality observed |
| mp_apply_q.test | 10 | 0.001027s | 0.001009s | 0.000972s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.001003s | 0.001030s | 0.001002s | byte equality observed |
| mp_assign.test | 10 | 0.001033s | 0.001055s | 0.000977s | byte equality observed |
| mp_assign_2.test | 10 | 0.000482s | 0.000462s | 0.000977s | byte equality observed |
| mp_at.test | 10 | 0.001039s | 0.001047s | 0.000984s | byte equality observed |
| mp_at_2.test | 10 | 0.000485s | 0.000470s | 0.001000s | byte equality observed |
| mp_at_sf.test | 10 | 0.001019s | 0.001010s | 0.000988s | byte equality observed |
| mp_back.test | 10 | 0.001060s | 0.001036s | 0.000992s | byte equality observed |
| mp_back_2.test | 10 | 0.000479s | 0.000455s | 0.000972s | byte equality observed |
| mp_bind.test | 10 | 0.001021s | 0.001033s | 0.000978s | byte equality observed |
| mp_bind_back.test | 10 | 0.000992s | 0.001041s | 0.000992s | byte equality observed |
| mp_bind_front.test | 10 | 0.000992s | 0.001016s | 0.000996s | byte equality observed |
| mp_bind_q.test | 10 | 0.001008s | 0.001012s | 0.000973s | byte equality observed |
| mp_clear.test | 10 | 0.001048s | 0.001047s | 0.001008s | byte equality observed |
| mp_clear_2.test | 10 | 0.000484s | 0.000473s | 0.000972s | byte equality observed |
| mp_compose.test | 10 | 0.001014s | 0.001013s | 0.000990s | byte equality observed |
| mp_cond.test | 10 | 0.001017s | 0.001015s | 0.001002s | byte equality observed |
| mp_cond_sf.test | 10 | 0.001032s | 0.001001s | 0.000973s | byte equality observed |
| mp_contains.test | 10 | 0.001028s | 0.001021s | 0.001008s | byte equality observed |
| mp_copy_if.test | 10 | 0.001028s | 0.001003s | 0.001023s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.000995s | 0.001002s | 0.001025s | byte equality observed |
| mp_count.test | 10 | 0.001036s | 0.001005s | 0.001004s | byte equality observed |
| mp_count_if.test | 10 | 0.000998s | 0.000998s | 0.000994s | byte equality observed |
| mp_count_if_q.test | 10 | 0.001020s | 0.001001s | 0.001034s | byte equality observed |
| mp_defer.test | 10 | 0.001025s | 0.001001s | 0.000996s | byte equality observed |
| mp_drop.test | 10 | 0.001047s | 0.001030s | 0.000989s | byte equality observed |
| mp_drop_2.test | 10 | 0.000477s | 0.000473s | 0.000979s | byte equality observed |
| mp_empty.test | 10 | 0.001030s | 0.001025s | 0.001028s | byte equality observed |
| mp_empty_2.test | 10 | 0.000479s | 0.000474s | 0.000964s | byte equality observed |
| mp_erase.test | 10 | 0.001065s | 0.001039s | 0.000985s | byte equality observed |
| mp_erase_2.test | 10 | 0.000481s | 0.000469s | 0.000994s | byte equality observed |
| mp_eval_if.test | 10 | 0.001053s | 0.001035s | 0.000988s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.001009s | 0.001070s | 0.000983s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.001007s | 0.001021s | 0.001012s | byte equality observed |
| mp_eval_or.test | 10 | 0.001011s | 0.001034s | 0.000994s | byte equality observed |
| mp_fill.test | 10 | 0.001041s | 0.001012s | 0.001008s | byte equality observed |
| mp_fill_2.test | 10 | 0.000478s | 0.000481s | 0.000997s | byte equality observed |
| mp_filter.test | 10 | 0.001032s | 0.001036s | 0.001011s | byte equality observed |
| mp_find.test | 10 | 0.001014s | 0.000994s | 0.001038s | byte equality observed |
| mp_find_if.test | 10 | 0.001012s | 0.001033s | 0.000991s | byte equality observed |
| mp_find_if_q.test | 10 | 0.001022s | 0.001008s | 0.001000s | byte equality observed |
| mp_flatten.test | 10 | 0.001016s | 0.000989s | 0.001016s | byte equality observed |
| mp_fold.test | 10 | 0.001053s | 0.001013s | 0.001021s | byte equality observed |
| mp_fold_q.test | 10 | 0.001009s | 0.001012s | 0.001007s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.001015s | 0.001030s | 0.001011s | byte equality observed |
| mp_for_each.test | 10 | 0.001002s | 0.001015s | 0.001024s | byte equality observed |
| mp_from_sequence.test | 10 | 0.001019s | 0.001005s | 0.001016s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.001000s | 0.001024s | 0.001006s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.001022s | 0.000999s | 0.000991s | byte equality observed |
| mp_front.test | 10 | 0.001024s | 0.001025s | 0.000984s | byte equality observed |
| mp_front_2.test | 10 | 0.000485s | 0.000479s | 0.000975s | byte equality observed |
| mp_identity.test | 10 | 0.001023s | 0.001018s | 0.000997s | byte equality observed |
| mp_if.test | 10 | 0.001013s | 0.001027s | 0.000995s | byte equality observed |
| mp_if_sf.test | 10 | 0.001020s | 0.000967s | 0.001019s | byte equality observed |
| mp_inherit.test | 10 | 0.001010s | 0.000990s | 0.001040s | byte equality observed |
| mp_insert.test | 10 | 0.001075s | 0.001040s | 0.001016s | byte equality observed |
| mp_insert_2.test | 10 | 0.000477s | 0.000483s | 0.000994s | byte equality observed |
| mp_intersperse.test | 10 | 0.001037s | 0.001021s | 0.001003s | byte equality observed |
| mp_invoke_q.test | 10 | 0.001026s | 0.001023s | 0.001022s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.001043s | 0.001008s | 0.001017s | byte equality observed |
| mp_iota.test | 10 | 0.001068s | 0.001025s | 0.000994s | byte equality observed |
| mp_iota_2.test | 10 | 0.001023s | 0.001000s | 0.001010s | byte equality observed |
| mp_is_list.test | 10 | 0.000990s | 0.001001s | 0.001023s | byte equality observed |
| mp_is_map.test | 10 | 0.000996s | 0.001026s | 0.001043s | byte equality observed |
| mp_is_set.test | 10 | 0.001023s | 0.001022s | 0.001056s | byte equality observed |
| mp_is_value_list.test | 10 | 0.001019s | 0.001030s | 0.000999s | byte equality observed |
| mp_iterate.test | 10 | 0.001039s | 0.001024s | 0.000990s | byte equality observed |
| mp_join.test | 10 | 0.001028s | 0.000987s | 0.001039s | byte equality observed |
| mp_lambda.test | 10 | 0.001048s | 0.001042s | 0.000990s | byte equality observed |
| mp_less.test | 10 | 0.001019s | 0.000989s | 0.001019s | byte equality observed |
| mp_list_c.test | 10 | 0.001025s | 0.001036s | 0.000996s | byte equality observed |
| mp_list_v.test | 10 | 0.000482s | 0.000482s | 0.001010s | byte equality observed |
| mp_map_contains.test | 10 | 0.001009s | 0.001009s | 0.000996s | byte equality observed |
| mp_map_erase.test | 10 | 0.001027s | 0.001019s | 0.001029s | byte equality observed |
| mp_map_find.test | 10 | 0.001022s | 0.001024s | 0.001056s | byte equality observed |
| mp_map_find_2.test | 10 | 0.001020s | 0.000996s | 0.001009s | byte equality observed |
| mp_map_find_3.test | 10 | 0.001000s | 0.001012s | 0.001012s | byte equality observed |
| mp_map_find_4.test | 10 | 0.001006s | 0.001014s | 0.000999s | byte equality observed |
| mp_map_insert.test | 10 | 0.001015s | 0.001044s | 0.001001s | byte equality observed |
| mp_map_keys.test | 10 | 0.001031s | 0.001041s | 0.000991s | byte equality observed |
| mp_map_replace.test | 10 | 0.001017s | 0.001028s | 0.001048s | byte equality observed |
| mp_map_update.test | 10 | 0.001028s | 0.001009s | 0.000984s | byte equality observed |
| mp_map_update_q.test | 10 | 0.001006s | 0.001003s | 0.001016s | byte equality observed |
| mp_max.test | 10 | 0.001030s | 0.001064s | 0.000990s | byte equality observed |
| mp_max_element.test | 10 | 0.001072s | 0.001033s | 0.001021s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000481s | 0.000482s | 0.000994s | byte equality observed |
| mp_max_element_q.test | 10 | 0.001037s | 0.001057s | 0.001017s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000474s | 0.000475s | 0.000972s | byte equality observed |
| mp_min.test | 10 | 0.001002s | 0.001026s | 0.001004s | byte equality observed |
| mp_min_element.test | 10 | 0.001030s | 0.001050s | 0.001016s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000480s | 0.000481s | 0.000977s | byte equality observed |
| mp_min_element_q.test | 10 | 0.001022s | 0.001067s | 0.001009s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000469s | 0.000478s | 0.000979s | byte equality observed |
| mp_none_of.test | 10 | 0.001013s | 0.001028s | 0.001020s | byte equality observed |
| mp_none_of_q.test | 10 | 0.001013s | 0.001023s | 0.001032s | byte equality observed |
| mp_not_fn.test | 10 | 0.001013s | 0.000988s | 0.001022s | byte equality observed |
| mp_nth_element.test | 10 | 0.001024s | 0.000993s | 0.001019s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.001001s | 0.000990s | 0.001054s | byte equality observed |
| mp_or.test | 10 | 0.000992s | 0.001049s | 0.001027s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.001027s | 0.001007s | 0.000980s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.001050s | 0.001051s | 0.000991s | byte equality observed |
| mp_partial_sum.test | 10 | 0.001032s | 0.001008s | 0.001054s | byte equality observed |
| mp_partition.test | 10 | 0.001032s | 0.001021s | 0.000996s | byte equality observed |
| mp_partition_q.test | 10 | 0.001006s | 0.001006s | 0.000999s | byte equality observed |
| mp_plus.test | 10 | 0.001011s | 0.001023s | 0.000974s | byte equality observed |
| mp_pop_back.test | 10 | 0.001051s | 0.001060s | 0.000996s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000487s | 0.000465s | 0.000972s | byte equality observed |
| mp_pop_front.test | 10 | 0.001046s | 0.001040s | 0.001023s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000477s | 0.000473s | 0.000980s | byte equality observed |
| mp_power_set.test | 10 | 0.001003s | 0.001033s | 0.000990s | byte equality observed |
| mp_product.test | 10 | 0.000998s | 0.000997s | 0.001049s | byte equality observed |
| mp_push_back.test | 10 | 0.001019s | 0.001085s | 0.001022s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000480s | 0.000485s | 0.000988s | byte equality observed |
| mp_push_front.test | 10 | 0.001031s | 0.001058s | 0.001010s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000466s | 0.000482s | 0.001021s | byte equality observed |
| mp_quote.test | 10 | 0.001016s | 0.001043s | 0.001005s | byte equality observed |
| mp_quote_trait.test | 10 | 0.001029s | 0.001043s | 0.001015s | byte equality observed |
| mp_remove.test | 10 | 0.001056s | 0.001068s | 0.001003s | byte equality observed |
| mp_remove_if.test | 10 | 0.000999s | 0.001016s | 0.001046s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.001015s | 0.000977s | 0.000998s | byte equality observed |
| mp_rename.test | 10 | 0.001063s | 0.001073s | 0.000988s | byte equality observed |
| mp_rename_2.test | 10 | 0.000481s | 0.000507s | 0.001003s | byte equality observed |
| mp_rename_v.test | 10 | 0.000481s | 0.000495s | 0.000955s | byte equality observed |
| mp_repeat.test | 10 | 0.001050s | 0.001134s | 0.000984s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000485s | 0.000505s | 0.001052s | byte equality observed |
| mp_repeat_3.test | 10 | 0.001035s | 0.001124s | 0.001072s | byte equality observed |
| mp_replace.test | 10 | 0.001021s | 0.001087s | 0.001090s | byte equality observed |
| mp_replace_at.test | 10 | 0.001004s | 0.001091s | 0.001047s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.001020s | 0.001082s | 0.001063s | byte equality observed |
| mp_replace_front.test | 10 | 0.001051s | 0.001037s | 0.001053s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000484s | 0.000485s | 0.000967s | byte equality observed |
| mp_replace_if.test | 10 | 0.001058s | 0.001064s | 0.001010s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.001021s | 0.001006s | 0.001013s | byte equality observed |
| mp_replace_second.test | 10 | 0.001045s | 0.001054s | 0.000990s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000491s | 0.000507s | 0.000960s | byte equality observed |
| mp_replace_third.test | 10 | 0.001043s | 0.001110s | 0.001017s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000483s | 0.000505s | 0.001003s | byte equality observed |
| mp_reverse.test | 10 | 0.001060s | 0.001116s | 0.001029s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.001075s | 0.001054s | 0.000998s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.001032s | 0.001087s | 0.001028s | byte equality observed |
| mp_rotate_left.test | 10 | 0.001021s | 0.001113s | 0.001014s | byte equality observed |
| mp_rotate_right.test | 10 | 0.001022s | 0.001118s | 0.001017s | byte equality observed |
| mp_same.test | 10 | 0.001026s | 0.001093s | 0.001006s | byte equality observed |
| mp_second.test | 10 | 0.001027s | 0.001079s | 0.000996s | byte equality observed |
| mp_second_2.test | 10 | 0.000481s | 0.000494s | 0.001029s | byte equality observed |
| mp_set_contains.test | 10 | 0.001009s | 0.001081s | 0.000987s | byte equality observed |
| mp_set_difference.test | 10 | 0.001032s | 0.001040s | 0.001004s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.001009s | 0.001105s | 0.001003s | byte equality observed |
| mp_set_intersection.test | 10 | 0.000995s | 0.001081s | 0.000989s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.000993s | 0.001074s | 0.001047s | byte equality observed |
| mp_set_push_back.test | 10 | 0.001001s | 0.001085s | 0.001024s | byte equality observed |
| mp_set_push_front.test | 10 | 0.001068s | 0.001092s | 0.001047s | byte equality observed |
| mp_set_union.test | 10 | 0.000996s | 0.001060s | 0.000998s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.001009s | 0.001047s | 0.001016s | byte equality observed |
| mp_similar.test | 10 | 0.001031s | 0.001062s | 0.000984s | byte equality observed |
| mp_size.test | 10 | 0.001041s | 0.001078s | 0.000986s | byte equality observed |
| mp_size_2.test | 10 | 0.000490s | 0.000495s | 0.000977s | byte equality observed |
| mp_slice.test | 10 | 0.001105s | 0.001118s | 0.001002s | byte equality observed |
| mp_slice_2.test | 10 | 0.000485s | 0.000500s | 0.001010s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.001043s | 0.001107s | 0.001037s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.001050s | 0.001123s | 0.001021s | byte equality observed |
| mp_sort.test | 10 | 0.001057s | 0.001083s | 0.001024s | byte equality observed |
| mp_sort_q.test | 10 | 0.001020s | 0.001089s | 0.001022s | byte equality observed |
| mp_split.test | 10 | 0.001080s | 0.001082s | 0.001023s | byte equality observed |
| mp_starts_with.test | 10 | 0.001041s | 0.001059s | 0.001015s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.001081s | 0.001024s | 0.001058s | byte equality observed |
| mp_take.test | 10 | 0.001115s | 0.001049s | 0.001023s | byte equality observed |
| mp_take_2.test | 10 | 0.000496s | 0.000502s | 0.001007s | byte equality observed |
| mp_third.test | 10 | 0.001125s | 0.001100s | 0.001002s | byte equality observed |
| mp_third_2.test | 10 | 0.000493s | 0.000492s | 0.000991s | byte equality observed |
| mp_transform.test | 10 | 0.001092s | 0.001090s | 0.000999s | byte equality observed |
| mp_transform_2.test | 10 | 0.001001s | 0.001041s | 0.000986s | byte equality observed |
| mp_transform_front.test | 10 | 0.001070s | 0.001082s | 0.001014s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000495s | 0.000507s | 0.000997s | byte equality observed |
| mp_transform_if.test | 10 | 0.001040s | 0.001071s | 0.001041s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.001067s | 0.001070s | 0.000990s | byte equality observed |
| mp_transform_q.test | 10 | 0.001069s | 0.001099s | 0.001009s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.001046s | 0.001093s | 0.000985s | byte equality observed |
| mp_transform_second.test | 10 | 0.001077s | 0.001105s | 0.000987s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000490s | 0.000501s | 0.000967s | byte equality observed |
| mp_transform_sf.test | 10 | 0.001043s | 0.001088s | 0.001014s | byte equality observed |
| mp_transform_third.test | 10 | 0.001020s | 0.001088s | 0.000988s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000493s | 0.000500s | 0.001006s | byte equality observed |
| mp_unique.test | 10 | 0.001055s | 0.001061s | 0.001034s | byte equality observed |
| mp_unique_if.test | 10 | 0.001070s | 0.001088s | 0.001045s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.001059s | 0.001074s | 0.001018s | byte equality observed |
| mp_valid.test | 10 | 0.001084s | 0.001072s | 0.001035s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.001084s | 0.001086s | 0.000994s | byte equality observed |
| mp_value.test | 10 | 0.000497s | 0.000499s | 0.000999s | byte equality observed |
| mp_with_index.test | 10 | 0.001491s | 0.001413s | 0.001296s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000480s | 0.000491s | 0.001018s | byte equality observed |
| mpl.test | 10 | 0.001052s | 0.001059s | 0.001030s | byte equality observed |
| mpl_list.test | 10 | 0.001065s | 0.001086s | 0.001052s | byte equality observed |
| mpl_tuple.test | 10 | 0.001073s | 0.001068s | 0.001024s | byte equality observed |
| mpl_version.test | 10 | 0.001041s | 0.001070s | 0.001032s | byte equality observed |
| set_version.test | 10 | 0.001069s | 0.001071s | 0.001005s | byte equality observed |
| tuple_apply.test | 10 | 0.001041s | 0.001083s | 0.000982s | byte equality observed |
| tuple_for_each.test | 10 | 0.001076s | 0.001100s | 0.001034s | byte equality observed |
| tuple_transform.test | 10 | 0.001078s | 0.001102s | 0.001018s | byte equality observed |
| tuple_transform_2.test | 10 | 0.001043s | 0.001055s | 0.001049s | byte equality observed |
| tuple_version.test | 10 | 0.001042s | 0.001051s | 0.001027s | byte equality observed |
| utility_version.test | 10 | 0.001076s | 0.001074s | 0.001004s | byte equality observed |
| version.test | 10 | 0.001106s | 0.001050s | 0.001009s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53202787784).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
