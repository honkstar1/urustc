# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.359564 | 0.796671 | 1.067286 | 0.001864 | 0.001516 | 0.001792 |
| any.test | RUN | 0.352867 | 0.756563 | 0.993584 | 0.001878 | 0.001540 | 0.001879 |
| clear.test | RUN | 0.256478 | 0.674320 | 0.828297 | 0.001578 | 0.001592 | 0.001727 |
| copy.test | RUN | 0.221231 | 0.519501 | 0.676571 | 0.001627 | 0.001443 | 0.001909 |
| count.test | RUN | 0.244405 | 0.540727 | 0.736326 | 0.001821 | 0.001819 | 0.002088 |
| count_if.test | RUN | 0.237564 | 0.505512 | 0.679491 | 0.001512 | 0.001738 | 0.001533 |
| erase.test | RUN | 0.332460 | 0.887946 | 1.099228 | 0.001366 | 0.001690 | 0.001411 |
| erase_key.test | RUN | 0.325698 | 0.883541 | 1.043183 | 0.001773 | 0.001529 | 0.001728 |
| filter.test | RUN | 0.286193 | 0.741582 | 0.947105 | 0.001684 | 0.001975 | 0.001830 |
| filter_if.test | RUN | 0.317758 | 0.881102 | 1.126017 | 0.001626 | 0.001594 | 0.001878 |
| find.test | RUN | 0.283509 | 0.607194 | 0.853738 | 0.001540 | 0.001893 | 0.001662 |
| find_if.test | RUN | 0.260998 | 0.564213 | 0.794908 | 0.001821 | 0.001737 | 0.004324 |
| fold.test | RUN | 0.283134 | 0.661827 | 1.024362 | 0.001832 | 0.001926 | 0.001788 |
| for_each.test | RUN | 0.260237 | 0.619586 | 0.873875 | 0.001680 | 0.001947 | 0.001927 |
| insert.test | RUN | 0.378666 | 1.098664 | 1.360302 | 0.001700 | 0.001654 | 0.001929 |
| insert_range.test | RUN | 0.374410 | 1.132450 | 1.377508 | 0.001750 | 0.001844 | 0.001696 |
| iter_fold.test | RUN | 0.454194 | 1.075435 | 1.594237 | 0.001894 | 0.001966 | 0.001922 |
| move.test | RUN | 0.226363 | 0.519623 | 0.709261 | 0.001864 | 0.001503 | 0.001744 |
| none.test | RUN | 0.370207 | 0.741450 | 1.073462 | 0.001579 | 0.001882 | 0.001761 |
| pop_back.test | RUN | 0.355148 | 0.978875 | 1.221944 | 0.001576 | 0.001740 | 0.001944 |
| pop_front.test | RUN | 0.290981 | 0.797434 | 0.962841 | 0.001993 | 0.001846 | 0.001792 |
| push_back.test | RUN | 0.360955 | 1.129817 | 1.342832 | 0.001749 | 0.001852 | 0.001898 |
| push_front.test | RUN | 0.325741 | 0.927393 | 1.119386 | 0.001832 | 0.001844 | 0.001896 |
| remove.test | RUN | 0.357300 | 1.054251 | 1.350769 | 0.001573 | 0.001810 | 0.001644 |
| remove_if.test | RUN | 0.328737 | 0.892743 | 1.129486 | 0.001826 | 0.001413 | 0.001863 |
| replace.test | RUN | 0.310968 | 0.847321 | 1.043435 | 0.001645 | 0.001892 | 0.001939 |
| replace_if.test | RUN | 0.315255 | 0.863113 | 1.022158 | 0.001889 | 0.001900 | 0.001763 |
| reverse_fold.test | RUN | 0.485094 | 1.200593 | 1.824721 | 0.001798 | 0.001619 | 0.001936 |
| reverse_iter_fold.test | RUN | 0.504512 | 1.229276 | 1.891490 | 0.001823 | 0.001604 | 0.001481 |
| reverse.test | RUN | 0.312582 | 0.890499 | 1.046757 | 0.002164 | 0.001948 | 0.001744 |
| segmented_for_each.test | RUN | 0.549166 | 1.726426 | 2.178028 | 0.001955 | 0.001898 | 0.001738 |
| segmented_find.test | RUN | 0.349015 | 0.882149 | 1.214899 | 0.001587 | 0.001550 | 0.001754 |
| segmented_find_if.test | RUN | 0.348717 | 0.876117 | 1.241535 | 0.001720 | 0.001580 | 0.001784 |
| segmented_fold.test | RUN | 0.434784 | 1.173877 | 1.527568 | 0.002100 | 0.001768 | 0.001825 |
| transform.test | RUN | 0.341463 | 0.940552 | 1.092299 | 0.001675 | 0.001860 | 0.001906 |
| join.test | RUN | 0.260798 | 0.580541 | 0.795640 | 0.001894 | 0.001839 | 0.001688 |
| zip.test | RUN | 0.451900 | 1.065665 | 1.487727 | 0.001796 | 0.001730 | 0.001839 |
| zip2.test | RUN | 0.448164 | 1.054638 | 1.427173 | 0.001881 | 0.001671 | 0.001505 |
| zip_ignore.test | RUN | 0.317236 | 0.693793 | 0.942525 | 0.001702 | 0.001692 | 0.001786 |
| flatten.test | RUN | 0.302238 | 0.784265 | 0.958069 | 0.001589 | 0.001969 | 0.001794 |
| ticket-5490.test | COMPILE | 0.152066 | 0.336309 | 0.425006 | — | — | — |
| as_deque.test | RUN | 0.294600 | 0.747886 | 1.030359 | 0.001754 | 0.001948 | 0.001852 |
| as_list.test | RUN | 0.337408 | 0.924610 | 1.107060 | 0.001518 | 0.001653 | 0.001781 |
| as_map.test | RUN | 0.331898 | 0.897004 | 1.102417 | 0.001447 | 0.001633 | 0.001480 |
| as_map_assoc.test | RUN | 0.318749 | 0.839461 | 1.033476 | 0.001836 | 0.001842 | 0.001671 |
| as_set.test | RUN | 0.361203 | 1.064140 | 1.311151 | 0.001697 | 0.001681 | 0.001671 |
| as_vector.test | RUN | 0.337513 | 0.935875 | 1.156964 | 0.001897 | 0.001721 | 0.001873 |
| boost_tuple.test | RUN | 0.337102 | 0.935986 | 1.094181 | 0.001523 | 0.001576 | 0.001710 |
| boost_tuple_iterator.test | RUN | 0.226331 | 0.563346 | 0.705571 | 0.001493 | 0.001686 | 0.001854 |
| cons.test | RUN | 0.418647 | 1.033428 | 1.326743 | 0.001542 | 0.001525 | 0.001828 |
| convert_boost_tuple.test | RUN | 0.266377 | 0.773966 | 0.874687 | 0.001553 | 0.001726 | 0.001376 |
| convert_deque.test | RUN | 0.267812 | 0.782537 | 0.867470 | 0.001653 | 0.001560 | 0.001662 |
| convert_list.test | RUN | 0.263650 | 0.791794 | 0.879496 | 0.001588 | 0.001538 | 0.001552 |
| convert_std_pair.test | RUN | 0.280730 | 0.796823 | 0.886026 | 0.001882 | 0.001408 | 0.001516 |
| convert_std_tuple.test | RUN | 0.264658 | 0.786602 | 0.882395 | 0.001577 | 0.001555 | 0.001647 |
| convert_vector.test | RUN | 0.263702 | 0.774639 | 0.886112 | 0.001352 | 0.001607 | 0.001744 |
| filter_view.test | RUN | 0.317179 | 0.832710 | 1.064561 | 0.001914 | 0.001674 | 0.001914 |
| hash.test | RUN | 0.315406 | 0.747757 | 1.021042 | 0.001849 | 0.001784 | 0.001686 |
| io.test | RUN | 0.339320 | 1.062882 | 1.182548 | 0.001741 | 0.002061 | 0.002123 |
| iterator_range.test | RUN | 0.302071 | 0.797680 | 1.012947 | 0.001836 | 0.001777 | 0.001675 |
| joint_view.test | RUN | 0.395514 | 1.321161 | 1.539010 | 0.001955 | 0.001704 | 0.001776 |
| list_comparison.test | RUN | 0.231352 | 0.548122 | 0.752084 | 0.001794 | 0.001620 | 0.001596 |
| list_construction.test | RUN | 0.237314 | 0.539273 | 0.722540 | 0.001597 | 0.001863 | 0.001684 |
| list_copy.test | RUN | 0.328244 | 0.942811 | 1.212519 | 0.001834 | 0.001726 | 0.001888 |
| list_iterator.test | RUN | 0.228394 | 0.523001 | 0.691965 | 0.001652 | 0.001817 | 0.001762 |
| list_hash.test | RUN | 0.311098 | 1.012585 | 0.975035 | 0.001698 | 0.001644 | 0.001908 |
| list_make.test | RUN | 0.242950 | 0.594273 | 0.754453 | 0.001840 | 0.001811 | 0.001849 |
| list_misc.test | RUN | 0.307521 | 0.672745 | 0.898165 | 0.001663 | 0.001558 | 0.001958 |
| list_mutate.test | RUN | 0.216558 | 0.470333 | 0.632350 | 0.001851 | 0.001579 | 0.001690 |
| list_nest.test | RUN | 0.413801 | 1.274106 | 1.757792 | 0.001610 | 0.001664 | 0.001834 |
| list_tie.test | RUN | 0.234485 | 0.539669 | 0.677853 | 0.001929 | 0.001838 | 0.001767 |
| list_value_at.test | RUN | 0.228335 | 0.486325 | 0.660057 | 0.001764 | 0.001594 | 0.001696 |
| deque_comparison.test | RUN | 0.229132 | 0.546485 | 0.734736 | 0.001273 | 0.001678 | 0.001832 |
| deque_construction.test | RUN | 0.230900 | 0.516471 | 0.777453 | 0.001880 | 0.001667 | 0.001920 |
| deque_copy.test | RUN | 0.325819 | 0.867874 | 1.118700 | 0.001582 | 0.001647 | 0.001850 |
| deque_iterator.test | RUN | 0.228691 | 0.563432 | 0.687180 | 0.001756 | 0.001635 | 0.001814 |
| deque_hash.test | RUN | 0.325379 | 0.952863 | 0.985847 | 0.001679 | 0.001827 | 0.001920 |
| deque_is_constructible.test | COMPILE | 0.125709 | 0.248238 | 0.330216 | — | — | — |
| deque_make.test | RUN | 0.240337 | 0.548121 | 0.775572 | 0.001712 | 0.001752 | 0.001850 |
| deque_misc.test | RUN | 0.299603 | 0.691523 | 0.929626 | 0.001514 | 0.001761 | 0.001863 |
| deque_move.test | RUN | 0.235005 | 0.567185 | 0.714368 | 0.001604 | 0.001518 | 0.001610 |
| deque_mutate.test | RUN | 0.212986 | 0.461340 | 0.623400 | 0.001605 | 0.001932 | 0.001858 |
| deque_nest.test | RUN | 0.632262 | 2.099880 | 2.734846 | 0.001772 | 0.001768 | 0.001933 |
| deque_tie.test | RUN | 0.218749 | 0.487494 | 0.668994 | 0.001530 | 0.001662 | 0.001554 |
| deque_value_at.test | RUN | 0.220436 | 0.481748 | 0.656556 | 0.001527 | 0.001606 | 0.001574 |
| front_extended_deque.test | RUN | 0.305953 | 0.722476 | 1.009033 | 0.001722 | 0.001885 | 0.001846 |
| back_extended_deque.test | RUN | 0.312517 | 0.716574 | 0.964187 | 0.001577 | 0.001750 | 0.001582 |
| make_list.test | RUN | 0.238598 | 0.578591 | 0.769533 | 0.001768 | 0.001634 | 0.001692 |
| make_vector.test | RUN | 0.241236 | 0.597561 | 0.783916 | 0.001782 | 0.001422 | 0.001774 |
| map.test | RUN | 0.326209 | 0.872431 | 1.067906 | 0.001811 | 0.001922 | 0.001812 |
| map_comparison.test | RUN | 0.237871 | 0.559496 | 0.764216 | 0.001704 | 0.001812 | 0.001696 |
| map_construction.test | RUN | 0.236536 | 0.553722 | 0.730581 | 0.001479 | 0.001725 | 0.001784 |
| map_copy.test | RUN | 0.278083 | 0.693933 | 0.884728 | 0.001875 | 0.001790 | 0.001916 |
| map_misc.test | RUN | 0.297002 | 0.721502 | 0.897728 | 0.001516 | 0.001997 | 0.001713 |
| map_move.test | RUN | 0.234746 | 0.600372 | 0.737268 | 0.001618 | 0.001517 | 0.001689 |
| map_mutate.test | RUN | 0.217456 | 0.468034 | 0.598788 | 0.001517 | 0.001517 | 0.001598 |
| map_tie.test | RUN | 0.222724 | 0.489260 | 0.656151 | 0.001708 | 0.001737 | 0.001773 |
| nil.test | RUN | 0.149451 | 0.331321 | 0.460872 | 0.001776 | 0.001919 | 0.001801 |
| nview.test | RUN | 0.289790 | 0.691376 | 0.938642 | 0.002350 | 0.001874 | 0.001918 |
| reverse_view.test | RUN | 0.375498 | 1.129570 | 1.378889 | 0.001906 | 0.002094 | 0.001872 |
| segmented_iterator_range.test | RUN | 0.448228 | 1.330811 | 1.771809 | 0.001782 | 0.001789 | 0.001717 |
| set.test | RUN | 0.290468 | 0.734309 | 0.948965 | 0.001592 | 0.001896 | 0.001847 |
| single_view.test | RUN | 0.275420 | 0.685170 | 0.862747 | 0.001835 | 0.001839 | 0.001932 |
| std_pair.test | RUN | 0.338750 | 0.864619 | 1.085990 | 0.001875 | 0.001675 | 0.001496 |
| boost_array.test | RUN | 0.279342 | 0.598858 | 0.834571 | 0.001743 | 0.001479 | 0.001531 |
| array.test | RUN | 0.280040 | 0.619988 | 0.824231 | 0.001698 | 0.001643 | 0.001764 |
| std_array.test | RUN | 0.276725 | 0.623148 | 0.840829 | 0.001755 | 0.001638 | 0.001617 |
| tuple_comparison.test | RUN | 0.250240 | 0.562672 | 0.748179 | 0.001822 | 0.001690 | 0.001643 |
| tuple_construction.test | RUN | 0.252378 | 0.570568 | 0.760531 | 0.001797 | 0.001826 | 0.001440 |
| tuple_conversion.test | RUN | 0.530946 | 1.785264 | 2.603187 | 0.001499 | 0.001963 | 0.001803 |
| tuple_copy.test | RUN | 0.372425 | 1.004188 | 1.364186 | 0.001645 | 0.001588 | 0.001916 |
| tuple_element.test | RUN | 0.235518 | 0.535303 | 0.711578 | 0.001660 | 0.001862 | 0.001756 |
| tuple_make.test | RUN | 0.254655 | 0.608234 | 0.778277 | 0.001838 | 0.001754 | 0.001824 |
| tuple_misc.test | RUN | 0.318469 | 0.736176 | 0.989013 | 0.001796 | 0.001756 | 0.001781 |
| tuple_mutate.test | RUN | 0.229507 | 0.515201 | 0.702107 | 0.001804 | 0.001725 | 0.001486 |
| tuple_nest.test | RUN | 0.883925 | 3.620937 | 4.822444 | 0.001756 | 0.001703 | 0.001984 |
| tuple_hash.test | RUN | 0.325297 | 1.048021 | 1.015343 | 0.001844 | 0.001937 | 0.001554 |
| tuple_tie.test | RUN | 0.244135 | 0.542250 | 0.773242 | 0.001816 | 0.001970 | 0.001832 |
| tuple_traits__maybe_variadic.test | RUN | 0.260858 | 0.665604 | 0.806082 | 0.001757 | 0.001577 | 0.001840 |
| tuple_traits__no_variadic.test | RUN | 0.287606 | 0.687442 | 0.900319 | 0.001800 | 0.001905 | 0.001599 |
| transform_view.test | RUN | 0.388325 | 1.094557 | 1.379181 | 0.001804 | 0.001754 | 0.001820 |
| identity_view.test | RUN | 0.369359 | 1.022321 | 1.306415 | 0.001597 | 0.001772 | 0.001507 |
| vector_comparison.test | RUN | 0.236254 | 0.571788 | 0.794647 | 0.001626 | 0.001638 | 0.001560 |
| vector_construction.test | RUN | 0.237403 | 0.528731 | 0.738540 | 0.001591 | 0.001782 | 0.001820 |
| vector_conversion.test | RUN | 0.618155 | 2.330234 | 3.229992 | 0.001856 | 0.001894 | 0.001878 |
| vector_copy.test | RUN | 0.344324 | 0.990542 | 1.313932 | 0.001600 | 0.001914 | 0.001735 |
| vector_iterator.test | RUN | 0.224894 | 0.565718 | 0.728112 | 0.001972 | 0.001790 | 0.001942 |
| vector_make.test | RUN | 0.241711 | 0.568218 | 0.752216 | 0.001580 | 0.001729 | 0.001866 |
| vector_misc.test | RUN | 0.305739 | 0.699000 | 0.912795 | 0.001586 | 0.001815 | 0.001800 |
| vector_move.test | RUN | 0.241680 | 0.616955 | 0.718587 | 0.001874 | 0.001656 | 0.001623 |
| vector_mutate.test | RUN | 0.217747 | 0.483391 | 0.644448 | 0.001734 | 0.001720 | 0.001314 |
| vector_n.test | RUN | 0.264286 | 0.583377 | 0.877286 | 0.001858 | 0.001873 | 0.001958 |
| vector_nest.test | RUN | 0.898548 | 3.688458 | 4.884477 | 0.001864 | 0.001530 | 0.001786 |
| vector_hash.test | RUN | 0.319378 | 1.009412 | 0.970769 | 0.001626 | 0.001870 | 0.001765 |
| vector_tie.test | RUN | 0.229227 | 0.517241 | 0.743570 | 0.001869 | 0.001800 | 0.001504 |
| vector_traits__maybe_variadic.test | RUN | 0.244398 | 0.604306 | 0.726911 | 0.001818 | 0.001814 | 0.001786 |
| vector_traits__no_variadic.test | RUN | 0.272925 | 0.634486 | 0.738011 | 0.001535 | 0.001652 | 0.001534 |
| vector_value_at.test | RUN | 0.221961 | 0.464329 | 0.674962 | 0.001524 | 0.001716 | 0.001570 |
| zip_view.test | RUN | 0.465670 | 1.141988 | 1.736272 | 0.001737 | 0.001804 | 0.001775 |
| zip_view2.test | RUN | 0.361659 | 0.906294 | 1.250621 | 0.001751 | 0.001597 | 0.001916 |
| zip_view_ignore.test | RUN | 0.342160 | 0.858153 | 1.107218 | 0.001662 | 0.001895 | 0.001515 |
| repetitive_view.test | RUN | 0.570894 | 1.440512 | 2.223401 | 0.001706 | 0.001638 | 0.001950 |
| deduce_sequence.test | RUN | 0.273529 | 0.658345 | 0.962989 | 0.001699 | 0.001694 | 0.001470 |
| adapt_adt_named.test | RUN | 0.318054 | 0.915272 | 1.088636 | 0.001654 | 0.001751 | 0.001946 |
| adapt_adt_named_empty.test | RUN | 0.286143 | 0.726467 | 0.923350 | 0.001812 | 0.001837 | 0.001978 |
| adapt_adt.test | RUN | 0.363355 | 1.178608 | 1.308523 | 0.001792 | 0.001722 | 0.001836 |
| adapt_adt_empty.test | RUN | 0.280217 | 0.691604 | 0.889626 | 0.001662 | 0.001723 | 0.001829 |
| adapt_assoc_adt_named.test | RUN | 0.363180 | 0.937035 | 1.219835 | 0.001777 | 0.001902 | 0.001885 |
| adapt_assoc_adt_named_empty.test | RUN | 0.288502 | 0.718609 | 0.908789 | 0.001870 | 0.001600 | 0.001919 |
| adapt_assoc_adt.test | RUN | 0.365756 | 0.955636 | 1.225122 | 0.001714 | 0.001823 | 0.001720 |
| adapt_assoc_adt_empty.test | RUN | 0.283529 | 0.706752 | 0.929545 | 0.001952 | 0.001783 | 0.001658 |
| adapt_assoc_struct_named.test | RUN | 0.357288 | 0.917069 | 1.167626 | 0.001502 | 0.001972 | 0.001463 |
| adapt_assoc_struct_named_empty.test | RUN | 0.281988 | 0.717904 | 0.915034 | 0.001770 | 0.001736 | 0.001741 |
| adapt_assoc_struct.test | RUN | 0.327237 | 0.856662 | 1.097408 | 0.001789 | 0.001672 | 0.001749 |
| adapt_assoc_struct_empty.test | RUN | 0.277804 | 0.687681 | 0.923067 | 0.001576 | 0.001866 | 0.001724 |
| adapt_assoc_tpl_adt.test | RUN | 0.387850 | 0.991300 | 1.267171 | 0.001816 | 0.001965 | 0.001823 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.288234 | 0.715478 | 0.920584 | 0.001806 | 0.002016 | 0.001920 |
| adapt_assoc_tpl_struct.test | RUN | 0.327867 | 0.849668 | 1.071178 | 0.001782 | 0.001831 | 0.001888 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.282326 | 0.728744 | 0.932364 | 0.001722 | 0.001901 | 0.001753 |
| adapt_struct_named.test | RUN | 0.322066 | 0.899954 | 1.057987 | 0.001888 | 0.001748 | 0.001794 |
| adapt_struct_named_empty.test | RUN | 0.290362 | 0.723929 | 0.907827 | 0.001654 | 0.001909 | 0.001958 |
| adapt_struct.test | RUN | 0.365192 | 1.021664 | 1.214654 | 0.001794 | 0.001801 | 0.001956 |
| adapt_struct_empty.test | RUN | 0.290130 | 0.748573 | 0.928487 | 0.001963 | 0.001827 | 0.001948 |
| adapt_tpl_adt.test | RUN | 0.380407 | 1.166145 | 1.241381 | 0.001684 | 0.001724 | 0.001681 |
| adapt_tpl_adt_empty.test | RUN | 0.292932 | 0.741524 | 0.908901 | 0.001896 | 0.001896 | 0.001814 |
| adapt_tpl_struct.test | RUN | 0.300067 | 0.820351 | 0.986698 | 0.001908 | 0.001736 | 0.001643 |
| adapt_tpl_struct_empty.test | RUN | 0.287915 | 0.767004 | 0.898371 | 0.001714 | 0.001786 | 0.001760 |
| adt_attribute_proxy.test | RUN | 0.330143 | 0.719663 | 0.953127 | 0.001868 | 0.001873 | 0.001745 |
| define_struct.test | RUN | 0.391142 | 0.993599 | 1.261902 | 0.001862 | 0.001684 | 0.001804 |
| define_struct_empty.test | RUN | 0.349942 | 0.804640 | 1.060509 | 0.001740 | 0.001538 | 0.001787 |
| define_struct_move.test | RUN | 0.216413 | 0.489612 | 0.618427 | 0.001744 | 0.001435 | 0.001836 |
| define_struct_inline.test | RUN | 0.402028 | 1.209691 | 1.429362 | 0.001182 | 0.001755 | 0.001993 |
| define_struct_inline_empty.test | RUN | 0.330771 | 0.842532 | 1.074144 | 0.001616 | 0.001619 | 0.001953 |
| define_struct_inline_move.test | RUN | 0.222419 | 0.458844 | 0.645325 | 0.001526 | 0.001951 | 0.001700 |
| define_assoc_struct.test | RUN | 0.367651 | 0.949444 | 1.207583 | 0.001907 | 0.001878 | 0.001958 |
| define_assoc_struct_empty.test | RUN | 0.329436 | 0.803209 | 1.083693 | 0.001853 | 0.001882 | 0.002012 |
| define_assoc_struct_move.test | RUN | 0.216255 | 0.443726 | 0.586208 | 0.001588 | 0.001818 | 0.001850 |
| define_tpl_struct.test | RUN | 0.375305 | 0.938106 | 1.230952 | 0.001922 | 0.001662 | 0.001899 |
| define_tpl_struct_empty.test | RUN | 0.344311 | 0.805374 | 1.048731 | 0.001847 | 0.001477 | 0.001512 |
| define_tpl_struct_move.test | RUN | 0.225173 | 0.463946 | 0.654978 | 0.001757 | 0.001489 | 0.001838 |
| define_tpl_struct_inline.test | RUN | 0.393184 | 1.099127 | 1.337080 | 0.001592 | 0.001778 | 0.001822 |
| define_tpl_struct_inline_empty.test | RUN | 0.338810 | 0.807969 | 1.040080 | 0.001627 | 0.001683 | 0.001846 |
| define_tpl_struct_inline_move.test | RUN | 0.223633 | 0.487672 | 0.651446 | 0.001782 | 0.001881 | 0.001817 |
| define_assoc_tpl_struct.test | RUN | 0.368504 | 0.964107 | 1.225686 | 0.001887 | 0.001821 | 0.001917 |
| define_assoc_tpl_struct_empty.test | RUN | 0.339209 | 0.812322 | 1.046234 | 0.001615 | 0.001674 | 0.001570 |
| define_assoc_tpl_struct_move.test | RUN | 0.220170 | 0.477083 | 0.645723 | 0.001884 | 0.001949 | 0.001853 |
| std_tuple.test | RUN | 0.230842 | 0.512344 | 0.725458 | 0.001603 | 0.001922 | 0.001394 |
| std_tuple_iterator.test | RUN | 0.228174 | 0.572714 | 0.700097 | 0.001836 | 0.001899 | 0.001807 |
| ref_vector.test | RUN | 0.255563 | 0.560698 | 0.750027 | 0.001831 | 0.001876 | 0.001975 |
| flatten_view.test | RUN | 0.270603 | 0.708747 | 0.894671 | 0.001812 | 0.001514 | 0.001977 |
| github-159.test | COMPILE | 0.119776 | 0.253125 | 0.348911 | — | — | — |
| github-176.test | RUN | 0.256499 | 0.610694 | 0.763663 | 0.001754 | 0.001858 | 0.001897 |
| size.test | COMPILE | 0.223839 | 0.445467 | 0.600482 | — | — | — |
| fused.test | RUN | 0.304714 | 0.655407 | 0.914104 | 0.001502 | 0.001825 | 0.001561 |
| fused_function_object.test | RUN | 0.224216 | 0.498613 | 0.670087 | 0.001884 | 0.001566 | 0.001810 |
| fused_procedure.test | RUN | 0.299930 | 0.630011 | 0.861070 | 0.001582 | 0.001632 | 0.001788 |
| unfused.test | RUN | 0.231552 | 0.507259 | 0.715771 | 0.001686 | 0.001795 | 0.001545 |
| unfused_typed.test | RUN | 0.240151 | 0.552979 | 0.695646 | 0.001773 | 0.001963 | 0.001934 |
| make_fused.test | RUN | 0.295917 | 0.643139 | 0.883612 | 0.001403 | 0.001736 | 0.001669 |
| make_fused_function_object.test | RUN | 0.229776 | 0.508368 | 0.663655 | 0.001721 | 0.001775 | 0.001783 |
| make_fused_procedure.test | RUN | 0.295218 | 0.644221 | 0.870580 | 0.001728 | 0.001775 | 0.001748 |
| make_unfused.test | RUN | 0.230246 | 0.525308 | 0.675757 | 0.001752 | 0.001696 | 0.001904 |
| invoke.test | RUN | 0.574151 | 1.899055 | 2.344085 | 0.001724 | 0.001463 | 0.001803 |
| invoke_function_object.test | RUN | 0.279227 | 0.704658 | 0.882802 | 0.001800 | 0.001806 | 0.001853 |
| invoke_procedure.test | RUN | 0.455863 | 1.424396 | 1.811495 | 0.001533 | 0.001681 | 0.001810 |
| swap.test | RUN | 0.349256 | 0.931440 | 1.150714 | 0.001811 | 0.001667 | 0.001904 |
| is_sequence.test | COMPILE | 0.059144 | 0.122315 | 0.144539 | — | — | — |
| is_view.test | COMPILE | 0.062763 | 0.151059 | 0.144400 | — | — | — |
| pair_deque.test | COMPILE | 0.126921 | 0.276746 | 0.367922 | — | — | — |
| pair_list.test | COMPILE | 0.122354 | 0.256229 | 0.347074 | — | — | — |
| pair_map.test | COMPILE | 0.129314 | 0.263787 | 0.339825 | — | — | — |
| pair_set.test | COMPILE | 0.130666 | 0.277513 | 0.344201 | — | — | — |
| pair_vector.test | COMPILE | 0.128380 | 0.262310 | 0.331220 | — | — | — |
| pair_nest.test | COMPILE | 0.054963 | 0.106775 | 0.146762 | — | — | — |
| index_sequence.test | COMPILE | 0.045566 | 0.080880 | 0.097046 | — | — | — |
| and.test | COMPILE | 0.035807 | 0.060247 | 0.071730 | — | — | — |
| tag_of.test | COMPILE | 0.060746 | 0.115738 | 0.135372 | — | — | — |
| unused.test | COMPILE | 0.031940 | 0.075789 | 0.082566 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.058569 | 0.120552 | 0.128192 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.039395 | 0.110373 | 0.107843 | — | — | — |
| quick.test | RUN | 0.164862 | 0.361974 | 0.445292 | 0.000594 | 0.001324 | 0.001304 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.989× | 0.983×, 0.994× | 1.011× |
| clang | 0.992× | 0.998×, 0.986× | 1.038× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53202787784).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.001035s | 0.001040s | 0.001069s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.001022s | 0.001030s | 0.001067s | byte equality observed |
| adapt_adt_named.test | 10 | 0.001056s | 0.001018s | 0.001040s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.001046s | 0.000994s | 0.001035s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.001060s | 0.000999s | 0.001016s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.001039s | 0.001011s | 0.001008s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.001049s | 0.001014s | 0.001008s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.001032s | 0.001023s | 0.000998s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.001038s | 0.001002s | 0.001011s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.001032s | 0.001031s | 0.001026s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.001027s | 0.001036s | 0.001025s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.001048s | 0.001024s | 0.001016s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.001048s | 0.001031s | 0.001046s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.001016s | 0.001038s | 0.000998s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.001020s | 0.001056s | 0.001020s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.001016s | 0.001023s | 0.000997s | byte equality observed |
| adapt_struct.test | 10 | 0.001029s | 0.001021s | 0.001009s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.001033s | 0.001017s | 0.001020s | byte equality observed |
| adapt_struct_named.test | 10 | 0.001042s | 0.001016s | 0.001047s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.001015s | 0.001004s | 0.000994s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.001049s | 0.001045s | 0.001016s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.001031s | 0.001033s | 0.000992s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.001038s | 0.001036s | 0.001019s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.001037s | 0.001038s | 0.001016s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.000990s | 0.001016s | 0.001014s | byte equality observed |
| all.test | 10 | 0.000994s | 0.001007s | 0.001002s | byte equality observed |
| any.test | 10 | 0.000990s | 0.001003s | 0.000968s | byte equality observed |
| array.test | 10 | 0.000992s | 0.001015s | 0.000998s | byte equality observed |
| as_deque.test | 10 | 0.000997s | 0.001008s | 0.000981s | byte equality observed |
| as_list.test | 10 | 0.001043s | 0.001055s | 0.001047s | byte equality observed |
| as_map.test | 10 | 0.001024s | 0.001045s | 0.001006s | byte equality observed |
| as_map_assoc.test | 10 | 0.001020s | 0.001035s | 0.001003s | byte equality observed |
| as_set.test | 10 | 0.001023s | 0.001081s | 0.001014s | byte equality observed |
| as_vector.test | 10 | 0.001043s | 0.001069s | 0.001058s | byte equality observed |
| back_extended_deque.test | 10 | 0.000999s | 0.001032s | 0.000990s | byte equality observed |
| boost_array.test | 10 | 0.001013s | 0.001002s | 0.000988s | byte equality observed |
| boost_tuple.test | 10 | 0.001037s | 0.001085s | 0.001040s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.001009s | 0.000985s | 0.000990s | byte equality observed |
| clear.test | 10 | 0.001034s | 0.001007s | 0.001024s | byte equality observed |
| cons.test | 10 | 0.001067s | 0.001048s | 0.001064s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.001009s | 0.001003s | 0.000986s | byte equality observed |
| convert_deque.test | 10 | 0.001014s | 0.001038s | 0.000968s | byte equality observed |
| convert_list.test | 10 | 0.001026s | 0.001030s | 0.000992s | byte equality observed |
| convert_std_pair.test | 10 | 0.001008s | 0.001029s | 0.000989s | byte equality observed |
| convert_std_tuple.test | 10 | 0.001035s | 0.001003s | 0.000995s | byte equality observed |
| convert_vector.test | 10 | 0.001015s | 0.000996s | 0.000990s | byte equality observed |
| copy.test | 10 | 0.001020s | 0.001042s | 0.001017s | byte equality observed |
| count.test | 10 | 0.000989s | 0.001002s | 0.001018s | byte equality observed |
| count_if.test | 10 | 0.001010s | 0.001007s | 0.001022s | byte equality observed |
| deduce_sequence.test | 10 | 0.001054s | 0.000987s | 0.000998s | byte equality observed |
| define_assoc_struct.test | 10 | 0.001039s | 0.001005s | 0.001043s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.001037s | 0.001000s | 0.001019s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.001016s | 0.000977s | 0.001000s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.001043s | 0.000998s | 0.001049s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.001045s | 0.001018s | 0.001042s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.000992s | 0.001003s | 0.000999s | byte equality observed |
| define_struct.test | 10 | 0.001045s | 0.001019s | 0.001010s | byte equality observed |
| define_struct_empty.test | 10 | 0.001040s | 0.001033s | 0.001003s | byte equality observed |
| define_struct_inline.test | 10 | 0.001038s | 0.001025s | 0.001092s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.001019s | 0.001023s | 0.001039s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.001012s | 0.000994s | 0.001010s | byte equality observed |
| define_struct_move.test | 10 | 0.000999s | 0.000985s | 0.001010s | byte equality observed |
| define_tpl_struct.test | 10 | 0.001052s | 0.001020s | 0.000992s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.001046s | 0.001037s | 0.000997s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.001051s | 0.001041s | 0.001029s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.001017s | 0.001021s | 0.001039s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.000975s | 0.001007s | 0.001019s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.001015s | 0.001030s | 0.001008s | byte equality observed |
| deque_comparison.test | 10 | 0.000998s | 0.001020s | 0.001009s | byte equality observed |
| deque_construction.test | 10 | 0.000996s | 0.001018s | 0.001052s | byte equality observed |
| deque_copy.test | 10 | 0.001007s | 0.001057s | 0.001037s | byte equality observed |
| deque_hash.test | 10 | 0.001009s | 0.001000s | 0.001025s | byte equality observed |
| deque_iterator.test | 10 | 0.000990s | 0.001009s | 0.000986s | byte equality observed |
| deque_make.test | 10 | 0.001022s | 0.001016s | 0.000988s | byte equality observed |
| deque_misc.test | 10 | 0.001021s | 0.001031s | 0.000975s | byte equality observed |
| deque_move.test | 10 | 0.001037s | 0.001031s | 0.001007s | byte equality observed |
| deque_mutate.test | 10 | 0.001012s | 0.001004s | 0.001004s | byte equality observed |
| deque_nest.test | 10 | 0.000999s | 0.001012s | 0.000980s | byte equality observed |
| deque_tie.test | 10 | 0.001027s | 0.000981s | 0.001022s | byte equality observed |
| deque_value_at.test | 10 | 0.001013s | 0.000993s | 0.000977s | byte equality observed |
| erase.test | 10 | 0.001036s | 0.001027s | 0.001038s | byte equality observed |
| erase_key.test | 10 | 0.001044s | 0.001027s | 0.001027s | byte equality observed |
| filter.test | 10 | 0.001028s | 0.001035s | 0.001024s | byte equality observed |
| filter_if.test | 10 | 0.001068s | 0.001029s | 0.001048s | byte equality observed |
| filter_view.test | 10 | 0.001048s | 0.001043s | 0.001031s | byte equality observed |
| find.test | 10 | 0.001023s | 0.001053s | 0.001060s | byte equality observed |
| find_if.test | 10 | 0.001026s | 0.001030s | 0.001022s | byte equality observed |
| flatten.test | 10 | 0.001052s | 0.001002s | 0.001025s | byte equality observed |
| flatten_view.test | 10 | 0.001025s | 0.001006s | 0.001028s | byte equality observed |
| fold.test | 10 | 0.001033s | 0.001040s | 0.001015s | byte equality observed |
| for_each.test | 10 | 0.001042s | 0.001056s | 0.001008s | byte equality observed |
| front_extended_deque.test | 10 | 0.001007s | 0.001002s | 0.000968s | byte equality observed |
| fused.test | 10 | 0.001017s | 0.000995s | 0.000973s | byte equality observed |
| fused_function_object.test | 10 | 0.001015s | 0.001008s | 0.000981s | byte equality observed |
| fused_procedure.test | 10 | 0.001007s | 0.000992s | 0.001005s | byte equality observed |
| github-176.test | 10 | 0.001009s | 0.001006s | 0.000981s | byte equality observed |
| hash.test | 10 | 0.001013s | 0.001008s | 0.001024s | byte equality observed |
| identity_view.test | 10 | 0.001064s | 0.001066s | 0.001043s | byte equality observed |
| insert.test | 10 | 0.001058s | 0.001068s | 0.001054s | byte equality observed |
| insert_range.test | 10 | 0.001058s | 0.001073s | 0.001032s | byte equality observed |
| invoke.test | 10 | 0.001001s | 0.001014s | 0.001009s | byte equality observed |
| invoke_function_object.test | 10 | 0.001006s | 0.001042s | 0.001003s | byte equality observed |
| invoke_procedure.test | 10 | 0.001031s | 0.001001s | 0.001014s | byte equality observed |
| io.test | 10 | 0.001156s | 0.001182s | 0.001157s | byte equality observed |
| iter_fold.test | 10 | 0.001034s | 0.001028s | 0.001010s | byte equality observed |
| iterator_range.test | 10 | 0.001060s | 0.001051s | 0.001036s | byte equality observed |
| join.test | 10 | 0.001019s | 0.001018s | 0.001014s | byte equality observed |
| joint_view.test | 10 | 0.001097s | 0.001069s | 0.001046s | byte equality observed |
| list_comparison.test | 10 | 0.001001s | 0.001025s | 0.000978s | byte equality observed |
| list_construction.test | 10 | 0.001012s | 0.001061s | 0.000988s | byte equality observed |
| list_copy.test | 10 | 0.001033s | 0.001010s | 0.000973s | byte equality observed |
| list_hash.test | 10 | 0.001021s | 0.001016s | 0.001024s | byte equality observed |
| list_iterator.test | 10 | 0.001010s | 0.000990s | 0.000976s | byte equality observed |
| list_make.test | 10 | 0.001032s | 0.001012s | 0.001000s | byte equality observed |
| list_misc.test | 10 | 0.001016s | 0.000995s | 0.001017s | byte equality observed |
| list_mutate.test | 10 | 0.001023s | 0.000988s | 0.000982s | byte equality observed |
| list_nest.test | 10 | 0.001032s | 0.000986s | 0.001008s | byte equality observed |
| list_tie.test | 10 | 0.001016s | 0.000987s | 0.000992s | byte equality observed |
| list_value_at.test | 10 | 0.001006s | 0.000986s | 0.001047s | byte equality observed |
| make_fused.test | 10 | 0.000993s | 0.001017s | 0.000982s | byte equality observed |
| make_fused_function_object.test | 10 | 0.001023s | 0.001013s | 0.001015s | byte equality observed |
| make_fused_procedure.test | 10 | 0.000991s | 0.001030s | 0.001034s | byte equality observed |
| make_list.test | 10 | 0.001022s | 0.001006s | 0.000987s | byte equality observed |
| make_unfused.test | 10 | 0.001013s | 0.001014s | 0.000977s | byte equality observed |
| make_vector.test | 10 | 0.001029s | 0.000996s | 0.001027s | byte equality observed |
| map.test | 10 | 0.001033s | 0.001045s | 0.001065s | byte equality observed |
| map_comparison.test | 10 | 0.001016s | 0.000997s | 0.001003s | byte equality observed |
| map_construction.test | 10 | 0.001060s | 0.001003s | 0.000991s | byte equality observed |
| map_copy.test | 10 | 0.001021s | 0.001001s | 0.001002s | byte equality observed |
| map_misc.test | 10 | 0.001039s | 0.000998s | 0.000992s | byte equality observed |
| map_move.test | 10 | 0.001062s | 0.001022s | 0.001029s | byte equality observed |
| map_mutate.test | 10 | 0.001038s | 0.000987s | 0.001003s | byte equality observed |
| map_tie.test | 10 | 0.001045s | 0.000998s | 0.000976s | byte equality observed |
| move.test | 10 | 0.001028s | 0.000996s | 0.000977s | byte equality observed |
| nil.test | 10 | 0.001028s | 0.000974s | 0.001038s | byte equality observed |
| none.test | 10 | 0.001028s | 0.001001s | 0.000982s | byte equality observed |
| nview.test | 10 | 0.001031s | 0.001018s | 0.000989s | byte equality observed |
| pop_back.test | 10 | 0.001063s | 0.001071s | 0.001057s | byte equality observed |
| pop_front.test | 10 | 0.001089s | 0.001045s | 0.001037s | byte equality observed |
| push_back.test | 10 | 0.001077s | 0.001047s | 0.001070s | byte equality observed |
| push_front.test | 10 | 0.001092s | 0.001053s | 0.001021s | byte equality observed |
| quick.test | 10 | 0.000486s | 0.000980s | 0.000970s | byte equality observed |
| ref_vector.test | 10 | 0.001022s | 0.001005s | 0.001027s | byte equality observed |
| remove.test | 10 | 0.001057s | 0.001028s | 0.001022s | byte equality observed |
| remove_if.test | 10 | 0.001070s | 0.001024s | 0.001026s | byte equality observed |
| repetitive_view.test | 10 | 0.001041s | 0.000976s | 0.001000s | byte equality observed |
| replace.test | 10 | 0.001050s | 0.001011s | 0.001042s | byte equality observed |
| replace_if.test | 10 | 0.001054s | 0.001034s | 0.001027s | byte equality observed |
| reverse.test | 10 | 0.001058s | 0.001043s | 0.001047s | byte equality observed |
| reverse_fold.test | 10 | 0.001053s | 0.001076s | 0.001054s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.001060s | 0.001047s | 0.001020s | byte equality observed |
| reverse_view.test | 10 | 0.001119s | 0.001059s | 0.001052s | byte equality observed |
| segmented_find.test | 10 | 0.001041s | 0.001000s | 0.000976s | byte equality observed |
| segmented_find_if.test | 10 | 0.001035s | 0.001012s | 0.000994s | byte equality observed |
| segmented_fold.test | 10 | 0.001055s | 0.001050s | 0.001059s | byte equality observed |
| segmented_for_each.test | 10 | 0.001044s | 0.001010s | 0.001009s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.001068s | 0.001054s | 0.001007s | byte equality observed |
| set.test | 10 | 0.001023s | 0.001040s | 0.001017s | byte equality observed |
| single_view.test | 10 | 0.001049s | 0.001039s | 0.001021s | byte equality observed |
| std_array.test | 10 | 0.000998s | 0.001027s | 0.001002s | byte equality observed |
| std_pair.test | 10 | 0.001055s | 0.001046s | 0.001004s | byte equality observed |
| std_tuple.test | 10 | 0.001014s | 0.001007s | 0.001002s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.001030s | 0.000997s | 0.001031s | byte equality observed |
| swap.test | 10 | 0.001027s | 0.001028s | 0.000997s | byte equality observed |
| transform.test | 10 | 0.001047s | 0.001082s | 0.001020s | byte equality observed |
| transform_view.test | 10 | 0.001087s | 0.001052s | 0.001033s | byte equality observed |
| tuple_comparison.test | 10 | 0.001025s | 0.001036s | 0.000992s | byte equality observed |
| tuple_construction.test | 10 | 0.001013s | 0.001024s | 0.000984s | byte equality observed |
| tuple_conversion.test | 10 | 0.001016s | 0.000999s | 0.000999s | byte equality observed |
| tuple_copy.test | 10 | 0.001044s | 0.001035s | 0.000995s | byte equality observed |
| tuple_element.test | 10 | 0.001011s | 0.001002s | 0.000987s | byte equality observed |
| tuple_hash.test | 10 | 0.001011s | 0.000997s | 0.000988s | byte equality observed |
| tuple_make.test | 10 | 0.001011s | 0.001037s | 0.000976s | byte equality observed |
| tuple_misc.test | 10 | 0.001010s | 0.001018s | 0.000997s | byte equality observed |
| tuple_mutate.test | 10 | 0.000994s | 0.001004s | 0.001021s | byte equality observed |
| tuple_nest.test | 10 | 0.001013s | 0.001002s | 0.001002s | byte equality observed |
| tuple_tie.test | 10 | 0.001031s | 0.001009s | 0.001035s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.001016s | 0.001028s | 0.001010s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.001001s | 0.001007s | 0.001007s | byte equality observed |
| unfused.test | 10 | 0.001006s | 0.001018s | 0.001004s | byte equality observed |
| unfused_typed.test | 10 | 0.001021s | 0.001010s | 0.001046s | byte equality observed |
| vector_comparison.test | 10 | 0.001009s | 0.001043s | 0.001024s | byte equality observed |
| vector_construction.test | 10 | 0.001020s | 0.001038s | 0.001009s | byte equality observed |
| vector_conversion.test | 10 | 0.001012s | 0.001031s | 0.001007s | byte equality observed |
| vector_copy.test | 10 | 0.001017s | 0.001040s | 0.000996s | byte equality observed |
| vector_hash.test | 10 | 0.001001s | 0.000999s | 0.001001s | byte equality observed |
| vector_iterator.test | 10 | 0.001009s | 0.000992s | 0.001005s | byte equality observed |
| vector_make.test | 10 | 0.001013s | 0.001020s | 0.001013s | byte equality observed |
| vector_misc.test | 10 | 0.001008s | 0.001027s | 0.000994s | byte equality observed |
| vector_move.test | 10 | 0.001036s | 0.001021s | 0.001004s | byte equality observed |
| vector_mutate.test | 10 | 0.001006s | 0.001019s | 0.001030s | byte equality observed |
| vector_n.test | 10 | 0.001054s | 0.001014s | 0.001025s | byte equality observed |
| vector_nest.test | 10 | 0.001046s | 0.001002s | 0.001021s | byte equality observed |
| vector_tie.test | 10 | 0.001014s | 0.001002s | 0.001043s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.001013s | 0.000973s | 0.000993s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.001013s | 0.000993s | 0.001009s | byte equality observed |
| vector_value_at.test | 10 | 0.001002s | 0.000985s | 0.000989s | byte equality observed |
| zip.test | 10 | 0.001038s | 0.001010s | 0.000975s | byte equality observed |
| zip2.test | 10 | 0.001018s | 0.001026s | 0.001008s | byte equality observed |
| zip_ignore.test | 10 | 0.001018s | 0.001002s | 0.001009s | byte equality observed |
| zip_view.test | 10 | 0.001048s | 0.001040s | 0.000981s | byte equality observed |
| zip_view2.test | 10 | 0.000999s | 0.001008s | 0.000983s | byte equality observed |
| zip_view_ignore.test | 10 | 0.001033s | 0.001009s | 0.000983s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53202787784).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
