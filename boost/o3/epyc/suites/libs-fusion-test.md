# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.259424 | 0.618819 | 0.742925 | 0.001225 | 0.001468 | 0.001516 |
| any.test | RUN | 0.250499 | 0.565082 | 0.709327 | 0.001526 | 0.001440 | 0.001340 |
| clear.test | RUN | 0.185733 | 0.536170 | 0.586142 | 0.001161 | 0.001798 | 0.001580 |
| copy.test | RUN | 0.155624 | 0.391020 | 0.473363 | 0.001407 | 0.001697 | 0.001760 |
| count.test | RUN | 0.176853 | 0.441330 | 0.546515 | 0.001460 | 0.001708 | 0.001593 |
| count_if.test | RUN | 0.168208 | 0.405870 | 0.503295 | 0.001294 | 0.001638 | 0.001546 |
| erase.test | RUN | 0.238239 | 0.729711 | 0.799714 | 0.001261 | 0.001728 | 0.001416 |
| erase_key.test | RUN | 0.232617 | 0.727482 | 0.767909 | 0.001686 | 0.001746 | 0.001666 |
| filter.test | RUN | 0.215724 | 0.600298 | 0.697293 | 0.001517 | 0.001818 | 0.001660 |
| filter_if.test | RUN | 0.235058 | 0.724064 | 0.815242 | 0.001498 | 0.001708 | 0.001722 |
| find.test | RUN | 0.206234 | 0.496240 | 0.627448 | 0.001520 | 0.001718 | 0.001351 |
| find_if.test | RUN | 0.196896 | 0.452919 | 0.564222 | 0.001629 | 0.001458 | 0.001493 |
| fold.test | RUN | 0.229950 | 0.574913 | 0.698947 | 0.001393 | 0.001867 | 0.001616 |
| for_each.test | RUN | 0.205021 | 0.527081 | 0.607952 | 0.001619 | 0.001696 | 0.001630 |
| insert.test | RUN | 0.295905 | 0.905029 | 0.985049 | 0.001707 | 0.001980 | 0.001826 |
| insert_range.test | RUN | 0.288724 | 0.934076 | 0.987933 | 0.001408 | 0.001483 | 0.001440 |
| iter_fold.test | RUN | 0.347740 | 0.873944 | 1.135599 | 0.001600 | 0.001809 | 0.001791 |
| move.test | RUN | 0.169914 | 0.420882 | 0.496764 | 0.001702 | 0.001679 | 0.001697 |
| none.test | RUN | 0.278891 | 0.592053 | 0.739994 | 0.001712 | 0.001808 | 0.001384 |
| pop_back.test | RUN | 0.277119 | 0.792999 | 0.890924 | 0.001400 | 0.001450 | 0.001703 |
| pop_front.test | RUN | 0.232330 | 0.651801 | 0.664263 | 0.001836 | 0.001550 | 0.001738 |
| push_back.test | RUN | 0.285056 | 0.979604 | 0.953332 | 0.001520 | 0.001784 | 0.001744 |
| push_front.test | RUN | 0.256465 | 0.814139 | 0.809922 | 0.001352 | 0.001881 | 0.001530 |
| remove.test | RUN | 0.272580 | 0.891803 | 0.946011 | 0.001380 | 0.001802 | 0.001712 |
| remove_if.test | RUN | 0.244516 | 0.769958 | 0.810712 | 0.001682 | 0.001683 | 0.001377 |
| replace.test | RUN | 0.227799 | 0.701786 | 0.762123 | 0.001598 | 0.001809 | 0.001495 |
| replace_if.test | RUN | 0.225718 | 0.694937 | 0.738146 | 0.001444 | 0.001809 | 0.001451 |
| reverse_fold.test | RUN | 0.347645 | 0.984079 | 1.258605 | 0.001646 | 0.001726 | 0.001542 |
| reverse_iter_fold.test | RUN | 0.366794 | 0.996255 | 1.352231 | 0.001488 | 0.001876 | 0.001784 |
| reverse.test | RUN | 0.229616 | 0.722235 | 0.767813 | 0.001656 | 0.001864 | 0.001709 |
| segmented_for_each.test | RUN | 0.384083 | 1.364549 | 1.516038 | 0.001615 | 0.001465 | 0.001581 |
| segmented_find.test | RUN | 0.237521 | 0.706037 | 0.854238 | 0.001398 | 0.001543 | 0.001803 |
| segmented_find_if.test | RUN | 0.242667 | 0.742399 | 0.859138 | 0.001562 | 0.001643 | 0.001626 |
| segmented_fold.test | RUN | 0.288995 | 0.925018 | 1.099252 | 0.001404 | 0.001858 | 0.001620 |
| transform.test | RUN | 0.228193 | 0.740515 | 0.755380 | 0.001305 | 0.001916 | 0.001653 |
| join.test | RUN | 0.172798 | 0.454060 | 0.546346 | 0.001430 | 0.001820 | 0.001392 |
| zip.test | RUN | 0.298339 | 0.835886 | 1.017193 | 0.001532 | 0.001846 | 0.001335 |
| zip2.test | RUN | 0.302155 | 0.801208 | 1.001978 | 0.001534 | 0.001738 | 0.001515 |
| zip_ignore.test | RUN | 0.226258 | 0.576662 | 0.655438 | 0.001194 | 0.001520 | 0.001416 |
| flatten.test | RUN | 0.206920 | 0.655904 | 0.672526 | 0.001450 | 0.001801 | 0.001582 |
| ticket-5490.test | COMPILE | 0.112709 | 0.277270 | 0.290027 | — | — | — |
| as_deque.test | RUN | 0.212156 | 0.607867 | 0.711806 | 0.001712 | 0.001840 | 0.001475 |
| as_list.test | RUN | 0.239789 | 0.747973 | 0.765978 | 0.001350 | 0.001563 | 0.001626 |
| as_map.test | RUN | 0.237897 | 0.735556 | 0.769578 | 0.001418 | 0.001821 | 0.001612 |
| as_map_assoc.test | RUN | 0.233777 | 0.697272 | 0.711051 | 0.001455 | 0.001749 | 0.001396 |
| as_set.test | RUN | 0.273496 | 0.864212 | 0.946162 | 0.001379 | 0.001544 | 0.001653 |
| as_vector.test | RUN | 0.238426 | 0.765316 | 0.829106 | 0.001267 | 0.001666 | 0.001343 |
| boost_tuple.test | RUN | 0.240925 | 0.767338 | 0.769414 | 0.001454 | 0.001542 | 0.001267 |
| boost_tuple_iterator.test | RUN | 0.162721 | 0.448644 | 0.476277 | 0.001555 | 0.001483 | 0.001804 |
| cons.test | RUN | 0.303413 | 0.868910 | 0.940056 | 0.001369 | 0.001852 | 0.001566 |
| convert_boost_tuple.test | RUN | 0.190566 | 0.648174 | 0.624080 | 0.001461 | 0.001856 | 0.001366 |
| convert_deque.test | RUN | 0.189530 | 0.650094 | 0.630364 | 0.001373 | 0.001523 | 0.001391 |
| convert_list.test | RUN | 0.188869 | 0.651993 | 0.627355 | 0.001021 | 0.001535 | 0.001064 |
| convert_std_pair.test | RUN | 0.199788 | 0.651998 | 0.610995 | 0.001428 | 0.001734 | 0.001407 |
| convert_std_tuple.test | RUN | 0.187649 | 0.641763 | 0.593466 | 0.001142 | 0.001710 | 0.001554 |
| convert_vector.test | RUN | 0.189847 | 0.640750 | 0.606365 | 0.001160 | 0.001486 | 0.001236 |
| filter_view.test | RUN | 0.229354 | 0.713145 | 0.722105 | 0.001495 | 0.001767 | 0.001613 |
| hash.test | RUN | 0.227361 | 0.617247 | 0.680114 | 0.001167 | 0.001849 | 0.001776 |
| io.test | RUN | 0.240875 | 0.902181 | 0.846833 | 0.001436 | 0.002088 | 0.001537 |
| iterator_range.test | RUN | 0.215165 | 0.665232 | 0.703169 | 0.001564 | 0.001828 | 0.001435 |
| joint_view.test | RUN | 0.282985 | 1.141786 | 1.015940 | 0.001601 | 0.001602 | 0.001729 |
| list_comparison.test | RUN | 0.163060 | 0.468404 | 0.486787 | 0.001277 | 0.001631 | 0.001502 |
| list_construction.test | RUN | 0.161769 | 0.445133 | 0.455986 | 0.001514 | 0.001213 | 0.001268 |
| list_copy.test | RUN | 0.238578 | 0.791890 | 0.814373 | 0.001551 | 0.001510 | 0.001470 |
| list_iterator.test | RUN | 0.164538 | 0.446484 | 0.460540 | 0.001364 | 0.001479 | 0.001244 |
| list_hash.test | RUN | 0.220033 | 0.844366 | 0.672992 | 0.001393 | 0.001595 | 0.001610 |
| list_make.test | RUN | 0.171563 | 0.481149 | 0.511440 | 0.001623 | 0.001730 | 0.001519 |
| list_misc.test | RUN | 0.224775 | 0.579054 | 0.642993 | 0.001374 | 0.001715 | 0.001635 |
| list_mutate.test | RUN | 0.151975 | 0.390131 | 0.433523 | 0.001361 | 0.001613 | 0.001521 |
| list_nest.test | RUN | 0.291426 | 1.076360 | 1.188999 | 0.001208 | 0.001560 | 0.001538 |
| list_tie.test | RUN | 0.166020 | 0.453628 | 0.508077 | 0.001358 | 0.001748 | 0.001642 |
| list_value_at.test | RUN | 0.162746 | 0.401630 | 0.452291 | 0.001380 | 0.001747 | 0.001668 |
| deque_comparison.test | RUN | 0.167359 | 0.465773 | 0.531186 | 0.001255 | 0.001852 | 0.001430 |
| deque_construction.test | RUN | 0.166641 | 0.458488 | 0.490956 | 0.001451 | 0.001909 | 0.001759 |
| deque_copy.test | RUN | 0.231352 | 0.755635 | 0.821963 | 0.001409 | 0.001840 | 0.001445 |
| deque_iterator.test | RUN | 0.162262 | 0.471243 | 0.483501 | 0.001373 | 0.001808 | 0.001697 |
| deque_hash.test | RUN | 0.227296 | 0.835665 | 0.717483 | 0.001323 | 0.001934 | 0.001729 |
| deque_is_constructible.test | COMPILE | 0.085736 | 0.198070 | 0.237657 | — | — | — |
| deque_make.test | RUN | 0.166240 | 0.476270 | 0.527465 | 0.001433 | 0.001747 | 0.001645 |
| deque_misc.test | RUN | 0.220180 | 0.563576 | 0.658733 | 0.001359 | 0.001814 | 0.001569 |
| deque_move.test | RUN | 0.167638 | 0.491173 | 0.487095 | 0.001443 | 0.001456 | 0.001588 |
| deque_mutate.test | RUN | 0.152217 | 0.400347 | 0.450174 | 0.001483 | 0.001889 | 0.001586 |
| deque_nest.test | RUN | 0.439927 | 1.779459 | 1.971528 | 0.001662 | 0.001518 | 0.001520 |
| deque_tie.test | RUN | 0.155657 | 0.411149 | 0.451365 | 0.001423 | 0.001659 | 0.001676 |
| deque_value_at.test | RUN | 0.153154 | 0.402233 | 0.478091 | 0.001620 | 0.001666 | 0.001574 |
| front_extended_deque.test | RUN | 0.220579 | 0.610890 | 0.686178 | 0.001472 | 0.001882 | 0.001632 |
| back_extended_deque.test | RUN | 0.223637 | 0.607668 | 0.679124 | 0.001405 | 0.001701 | 0.001631 |
| make_list.test | RUN | 0.183562 | 0.498786 | 0.555470 | 0.001522 | 0.001744 | 0.001430 |
| make_vector.test | RUN | 0.174870 | 0.497384 | 0.512540 | 0.001560 | 0.001471 | 0.001624 |
| map.test | RUN | 0.238285 | 0.738287 | 0.829514 | 0.001396 | 0.001718 | 0.001616 |
| map_comparison.test | RUN | 0.167038 | 0.478894 | 0.545338 | 0.001438 | 0.001558 | 0.001864 |
| map_construction.test | RUN | 0.170673 | 0.444951 | 0.570990 | 0.001343 | 0.001560 | 0.001311 |
| map_copy.test | RUN | 0.205283 | 0.567056 | 0.688259 | 0.001586 | 0.001799 | 0.001691 |
| map_misc.test | RUN | 0.214434 | 0.547862 | 0.649623 | 0.001553 | 0.001710 | 0.001642 |
| map_move.test | RUN | 0.173887 | 0.471185 | 0.517525 | 0.001401 | 0.001786 | 0.001323 |
| map_mutate.test | RUN | 0.155777 | 0.377807 | 0.447004 | 0.001233 | 0.001451 | 0.001424 |
| map_tie.test | RUN | 0.158908 | 0.370855 | 0.453212 | 0.001537 | 0.001679 | 0.001636 |
| nil.test | RUN | 0.109933 | 0.266833 | 0.304774 | 0.001562 | 0.001835 | 0.001686 |
| nview.test | RUN | 0.209109 | 0.557631 | 0.673493 | 0.001478 | 0.001806 | 0.001641 |
| reverse_view.test | RUN | 0.274793 | 0.922348 | 0.974359 | 0.001558 | 0.001791 | 0.001743 |
| segmented_iterator_range.test | RUN | 0.326679 | 1.078498 | 1.204827 | 0.001619 | 0.001563 | 0.001694 |
| set.test | RUN | 0.208191 | 0.647794 | 0.677872 | 0.001494 | 0.001510 | 0.001698 |
| single_view.test | RUN | 0.196773 | 0.576658 | 0.638664 | 0.001521 | 0.001787 | 0.001498 |
| std_pair.test | RUN | 0.241226 | 0.759664 | 0.793494 | 0.001637 | 0.001630 | 0.001313 |
| boost_array.test | RUN | 0.200119 | 0.518333 | 0.576645 | 0.001415 | 0.001792 | 0.001436 |
| array.test | RUN | 0.197110 | 0.496892 | 0.581724 | 0.001375 | 0.001500 | 0.001546 |
| std_array.test | RUN | 0.195817 | 0.506932 | 0.576698 | 0.001552 | 0.001812 | 0.001563 |
| tuple_comparison.test | RUN | 0.178151 | 0.467768 | 0.536458 | 0.001558 | 0.001812 | 0.001464 |
| tuple_construction.test | RUN | 0.183903 | 0.473206 | 0.541817 | 0.001626 | 0.001698 | 0.001491 |
| tuple_conversion.test | RUN | 0.371323 | 1.434757 | 1.818781 | 0.001145 | 0.001556 | 0.001371 |
| tuple_copy.test | RUN | 0.252905 | 0.836372 | 0.942054 | 0.001362 | 0.001546 | 0.001533 |
| tuple_element.test | RUN | 0.172284 | 0.413787 | 0.519872 | 0.001264 | 0.001902 | 0.001542 |
| tuple_make.test | RUN | 0.183481 | 0.501368 | 0.564555 | 0.001657 | 0.001602 | 0.001406 |
| tuple_misc.test | RUN | 0.230942 | 0.595306 | 0.702121 | 0.001283 | 0.001778 | 0.001634 |
| tuple_mutate.test | RUN | 0.167156 | 0.399168 | 0.461886 | 0.001480 | 0.001678 | 0.001626 |
| tuple_nest.test | RUN | 0.628641 | 2.993162 | 3.433638 | 0.001518 | 0.001763 | 0.001779 |
| tuple_hash.test | RUN | 0.245146 | 0.817215 | 0.696306 | 0.001475 | 0.001662 | 0.001538 |
| tuple_tie.test | RUN | 0.177510 | 0.450597 | 0.523899 | 0.001609 | 0.001788 | 0.001641 |
| tuple_traits__maybe_variadic.test | RUN | 0.188975 | 0.525965 | 0.560295 | 0.001401 | 0.001437 | 0.001519 |
| tuple_traits__no_variadic.test | RUN | 0.215019 | 0.534226 | 0.600174 | 0.001548 | 0.001652 | 0.001572 |
| transform_view.test | RUN | 0.294373 | 0.936606 | 0.996292 | 0.001451 | 0.001811 | 0.001598 |
| identity_view.test | RUN | 0.283903 | 0.785666 | 0.923274 | 0.001358 | 0.001753 | 0.001159 |
| vector_comparison.test | RUN | 0.179039 | 0.446119 | 0.576415 | 0.001562 | 0.001502 | 0.001725 |
| vector_construction.test | RUN | 0.172585 | 0.412831 | 0.526315 | 0.001770 | 0.001764 | 0.001603 |
| vector_conversion.test | RUN | 0.450980 | 1.923009 | 2.321895 | 0.001474 | 0.001722 | 0.001684 |
| vector_copy.test | RUN | 0.256443 | 0.857170 | 0.918307 | 0.001660 | 0.001474 | 0.001538 |
| vector_iterator.test | RUN | 0.168794 | 0.486581 | 0.501300 | 0.001648 | 0.001596 | 0.001368 |
| vector_make.test | RUN | 0.181681 | 0.458798 | 0.535390 | 0.001646 | 0.001742 | 0.001488 |
| vector_misc.test | RUN | 0.235510 | 0.545185 | 0.612472 | 0.001562 | 0.001542 | 0.001508 |
| vector_move.test | RUN | 0.185562 | 0.453116 | 0.494426 | 0.001335 | 0.001141 | 0.001454 |
| vector_mutate.test | RUN | 0.164253 | 0.384130 | 0.429066 | 0.001638 | 0.001325 | 0.001386 |
| vector_n.test | RUN | 0.206782 | 0.467332 | 0.593406 | 0.001700 | 0.001728 | 0.001682 |
| vector_nest.test | RUN | 0.653532 | 3.063108 | 3.512683 | 0.001592 | 0.001751 | 0.001700 |
| vector_hash.test | RUN | 0.238580 | 0.785792 | 0.713628 | 0.001656 | 0.001782 | 0.001517 |
| vector_tie.test | RUN | 0.171834 | 0.411433 | 0.479267 | 0.001470 | 0.001570 | 0.001466 |
| vector_traits__maybe_variadic.test | RUN | 0.181112 | 0.502560 | 0.512748 | 0.001552 | 0.001682 | 0.001672 |
| vector_traits__no_variadic.test | RUN | 0.204701 | 0.507350 | 0.566186 | 0.001370 | 0.001720 | 0.001673 |
| vector_value_at.test | RUN | 0.168424 | 0.386487 | 0.458910 | 0.001460 | 0.001737 | 0.001682 |
| zip_view.test | RUN | 0.339462 | 0.886609 | 1.199279 | 0.001698 | 0.001697 | 0.001666 |
| zip_view2.test | RUN | 0.270381 | 0.685151 | 0.911628 | 0.001325 | 0.001449 | 0.001460 |
| zip_view_ignore.test | RUN | 0.248719 | 0.642176 | 0.793012 | 0.001490 | 0.001615 | 0.001756 |
| repetitive_view.test | RUN | 0.430784 | 1.224103 | 1.558687 | 0.001520 | 0.001740 | 0.001504 |
| deduce_sequence.test | RUN | 0.205182 | 0.506034 | 0.622670 | 0.001339 | 0.001519 | 0.001650 |
| adapt_adt_named.test | RUN | 0.244644 | 0.737951 | 0.801964 | 0.001537 | 0.001706 | 0.001634 |
| adapt_adt_named_empty.test | RUN | 0.216390 | 0.571733 | 0.636228 | 0.001742 | 0.001447 | 0.001662 |
| adapt_adt.test | RUN | 0.286726 | 0.955928 | 0.952035 | 0.001432 | 0.001429 | 0.001768 |
| adapt_adt_empty.test | RUN | 0.221182 | 0.575652 | 0.629505 | 0.001549 | 0.001813 | 0.001679 |
| adapt_assoc_adt_named.test | RUN | 0.267127 | 0.757673 | 0.855752 | 0.001349 | 0.001415 | 0.001760 |
| adapt_assoc_adt_named_empty.test | RUN | 0.209858 | 0.574182 | 0.641928 | 0.001658 | 0.001623 | 0.001672 |
| adapt_assoc_adt.test | RUN | 0.275460 | 0.774732 | 0.865486 | 0.001534 | 0.001661 | 0.001441 |
| adapt_assoc_adt_empty.test | RUN | 0.207876 | 0.580538 | 0.660028 | 0.001602 | 0.001739 | 0.001722 |
| adapt_assoc_struct_named.test | RUN | 0.262705 | 0.740222 | 0.832020 | 0.001400 | 0.001698 | 0.001487 |
| adapt_assoc_struct_named_empty.test | RUN | 0.205806 | 0.570255 | 0.623954 | 0.001408 | 0.001516 | 0.001673 |
| adapt_assoc_struct.test | RUN | 0.237264 | 0.693641 | 0.778699 | 0.001339 | 0.001634 | 0.001621 |
| adapt_assoc_struct_empty.test | RUN | 0.207173 | 0.585665 | 0.630572 | 0.001409 | 0.001330 | 0.001467 |
| adapt_assoc_tpl_adt.test | RUN | 0.269661 | 0.800908 | 0.895425 | 0.001556 | 0.001706 | 0.001518 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.211579 | 0.582611 | 0.651059 | 0.001560 | 0.001652 | 0.001648 |
| adapt_assoc_tpl_struct.test | RUN | 0.234498 | 0.700520 | 0.780450 | 0.001772 | 0.001856 | 0.001481 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.212942 | 0.592398 | 0.661265 | 0.001850 | 0.002116 | 0.001657 |
| adapt_struct_named.test | RUN | 0.255990 | 0.733170 | 0.744809 | 0.001514 | 0.001648 | 0.001685 |
| adapt_struct_named_empty.test | RUN | 0.229541 | 0.593844 | 0.641830 | 0.001700 | 0.001774 | 0.001292 |
| adapt_struct.test | RUN | 0.287758 | 0.823088 | 0.837190 | 0.001506 | 0.001792 | 0.001639 |
| adapt_struct_empty.test | RUN | 0.225521 | 0.596610 | 0.629121 | 0.001611 | 0.001694 | 0.001621 |
| adapt_tpl_adt.test | RUN | 0.288912 | 0.955062 | 0.906003 | 0.001419 | 0.001742 | 0.001472 |
| adapt_tpl_adt_empty.test | RUN | 0.226426 | 0.575798 | 0.628523 | 0.001636 | 0.001859 | 0.001774 |
| adapt_tpl_struct.test | RUN | 0.235187 | 0.683899 | 0.731669 | 0.001659 | 0.001816 | 0.001448 |
| adapt_tpl_struct_empty.test | RUN | 0.223572 | 0.581311 | 0.631940 | 0.001846 | 0.002519 | 0.001659 |
| adt_attribute_proxy.test | RUN | 0.261138 | 0.623469 | 0.665946 | 0.001744 | 0.001788 | 0.001640 |
| define_struct.test | RUN | 0.320057 | 0.854721 | 0.895358 | 0.002216 | 0.001673 | 0.001594 |
| define_struct_empty.test | RUN | 0.283625 | 0.696272 | 0.744839 | 0.001760 | 0.001801 | 0.001495 |
| define_struct_move.test | RUN | 0.184418 | 0.376138 | 0.436057 | 0.001786 | 0.001724 | 0.001385 |
| define_struct_inline.test | RUN | 0.335319 | 0.970385 | 1.002550 | 0.001730 | 0.001697 | 0.001707 |
| define_struct_inline_empty.test | RUN | 0.280761 | 0.647836 | 0.750852 | 0.001785 | 0.001283 | 0.001646 |
| define_struct_inline_move.test | RUN | 0.190187 | 0.392016 | 0.447524 | 0.001687 | 0.001523 | 0.001518 |
| define_assoc_struct.test | RUN | 0.314286 | 0.780073 | 0.879105 | 0.001922 | 0.001807 | 0.001647 |
| define_assoc_struct_empty.test | RUN | 0.277752 | 0.640214 | 0.747092 | 0.001589 | 0.001768 | 0.001700 |
| define_assoc_struct_move.test | RUN | 0.182342 | 0.367221 | 0.436156 | 0.001622 | 0.001741 | 0.001647 |
| define_tpl_struct.test | RUN | 0.307176 | 0.789975 | 0.841542 | 0.001883 | 0.001794 | 0.001336 |
| define_tpl_struct_empty.test | RUN | 0.281283 | 0.684255 | 0.752918 | 0.001820 | 0.001775 | 0.001702 |
| define_tpl_struct_move.test | RUN | 0.188999 | 0.373943 | 0.454430 | 0.001775 | 0.001592 | 0.001622 |
| define_tpl_struct_inline.test | RUN | 0.319266 | 0.881521 | 0.943573 | 0.001826 | 0.001645 | 0.001465 |
| define_tpl_struct_inline_empty.test | RUN | 0.288634 | 0.646830 | 0.738802 | 0.001784 | 0.001564 | 0.001485 |
| define_tpl_struct_inline_move.test | RUN | 0.188096 | 0.368566 | 0.469162 | 0.001772 | 0.001667 | 0.001470 |
| define_assoc_tpl_struct.test | RUN | 0.312223 | 0.783724 | 0.856562 | 0.001644 | 0.001788 | 0.001726 |
| define_assoc_tpl_struct_empty.test | RUN | 0.277208 | 0.650555 | 0.739798 | 0.001819 | 0.001444 | 0.001331 |
| define_assoc_tpl_struct_move.test | RUN | 0.184929 | 0.376875 | 0.456748 | 0.001547 | 0.001560 | 0.001627 |
| std_tuple.test | RUN | 0.195543 | 0.415595 | 0.497579 | 0.001918 | 0.001566 | 0.001652 |
| std_tuple_iterator.test | RUN | 0.189389 | 0.440078 | 0.492445 | 0.001572 | 0.001757 | 0.001579 |
| ref_vector.test | RUN | 0.208849 | 0.441321 | 0.499273 | 0.001793 | 0.001785 | 0.001667 |
| flatten_view.test | RUN | 0.231886 | 0.553055 | 0.608072 | 0.001812 | 0.001698 | 0.001617 |
| github-159.test | COMPILE | 0.097963 | 0.203033 | 0.236653 | — | — | — |
| github-176.test | RUN | 0.214366 | 0.496074 | 0.518679 | 0.001824 | 0.001684 | 0.001643 |
| size.test | COMPILE | 0.182727 | 0.359109 | 0.415314 | — | — | — |
| fused.test | RUN | 0.248272 | 0.524985 | 0.599273 | 0.001811 | 0.001564 | 0.001603 |
| fused_function_object.test | RUN | 0.188238 | 0.416281 | 0.454801 | 0.001469 | 0.001636 | 0.001660 |
| fused_procedure.test | RUN | 0.240980 | 0.510603 | 0.574966 | 0.001826 | 0.001676 | 0.001420 |
| unfused.test | RUN | 0.200278 | 0.429259 | 0.466006 | 0.001829 | 0.001712 | 0.001566 |
| unfused_typed.test | RUN | 0.196821 | 0.438472 | 0.480810 | 0.001774 | 0.001697 | 0.001551 |
| make_fused.test | RUN | 0.243005 | 0.519297 | 0.576794 | 0.001637 | 0.001638 | 0.001558 |
| make_fused_function_object.test | RUN | 0.192284 | 0.400489 | 0.451331 | 0.001505 | 0.001414 | 0.001123 |
| make_fused_procedure.test | RUN | 0.244013 | 0.489482 | 0.530445 | 0.001749 | 0.001763 | 0.001624 |
| make_unfused.test | RUN | 0.188582 | 0.410773 | 0.437833 | 0.001780 | 0.001610 | 0.001595 |
| invoke.test | RUN | 0.475473 | 1.468168 | 1.624871 | 0.001837 | 0.001446 | 0.001784 |
| invoke_function_object.test | RUN | 0.222479 | 0.526149 | 0.580015 | 0.002258 | 0.001783 | 0.001661 |
| invoke_procedure.test | RUN | 0.361618 | 1.058766 | 1.184603 | 0.001384 | 0.001570 | 0.001704 |
| swap.test | RUN | 0.283366 | 0.681936 | 0.768882 | 0.001362 | 0.001601 | 0.001636 |
| is_sequence.test | COMPILE | 0.048178 | 0.096054 | 0.102581 | — | — | — |
| is_view.test | COMPILE | 0.045675 | 0.099066 | 0.100811 | — | — | — |
| pair_deque.test | COMPILE | 0.099460 | 0.220532 | 0.249070 | — | — | — |
| pair_list.test | COMPILE | 0.090916 | 0.209399 | 0.250722 | — | — | — |
| pair_map.test | COMPILE | 0.093569 | 0.215015 | 0.240557 | — | — | — |
| pair_set.test | COMPILE | 0.090144 | 0.216411 | 0.246283 | — | — | — |
| pair_vector.test | COMPILE | 0.093478 | 0.202819 | 0.231738 | — | — | — |
| pair_nest.test | COMPILE | 0.041847 | 0.090396 | 0.096459 | — | — | — |
| index_sequence.test | COMPILE | 0.033858 | 0.060226 | 0.073552 | — | — | — |
| and.test | COMPILE | 0.026023 | 0.046984 | 0.056370 | — | — | — |
| tag_of.test | COMPILE | 0.042309 | 0.085158 | 0.098795 | — | — | — |
| unused.test | COMPILE | 0.025218 | 0.058241 | 0.062020 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.040375 | 0.072599 | 0.097016 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.037133 | 0.085410 | 0.077302 | — | — | — |
| quick.test | RUN | 0.126583 | 0.283599 | 0.298397 | 0.000507 | 0.001149 | 0.001136 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.052× | 1.072×, 1.032× | 1.033× |
| clang | 1.009× | 0.994×, 1.024× | 1.003× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52977589836).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.000880s | 0.000951s | 0.000902s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.000862s | 0.000939s | 0.000896s | byte equality observed |
| adapt_adt_named.test | 10 | 0.000871s | 0.000925s | 0.000879s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.000871s | 0.000929s | 0.000872s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.000846s | 0.000924s | 0.000884s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.000846s | 0.000930s | 0.000879s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.000854s | 0.000912s | 0.000852s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.000848s | 0.000929s | 0.000863s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.000847s | 0.000945s | 0.000846s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.000845s | 0.000910s | 0.000864s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.000848s | 0.000929s | 0.000864s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.000843s | 0.000913s | 0.000864s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.000853s | 0.000906s | 0.000850s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.000850s | 0.000913s | 0.000851s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.000880s | 0.000952s | 0.000888s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.000862s | 0.000932s | 0.000880s | byte equality observed |
| adapt_struct.test | 10 | 0.000880s | 0.000947s | 0.000883s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.000858s | 0.000951s | 0.000860s | byte equality observed |
| adapt_struct_named.test | 10 | 0.000855s | 0.000947s | 0.000889s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.000852s | 0.000910s | 0.000867s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.000874s | 0.000925s | 0.000881s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.000870s | 0.000902s | 0.000860s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.000865s | 0.000933s | 0.000870s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.000876s | 0.000927s | 0.000887s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.000844s | 0.000919s | 0.000843s | byte equality observed |
| all.test | 10 | 0.000848s | 0.000896s | 0.000843s | byte equality observed |
| any.test | 10 | 0.000850s | 0.000924s | 0.000873s | byte equality observed |
| array.test | 10 | 0.000840s | 0.000920s | 0.000859s | byte equality observed |
| as_deque.test | 10 | 0.000839s | 0.000915s | 0.000849s | byte equality observed |
| as_list.test | 10 | 0.000884s | 0.000945s | 0.000882s | byte equality observed |
| as_map.test | 10 | 0.000861s | 0.000942s | 0.000873s | byte equality observed |
| as_map_assoc.test | 10 | 0.000849s | 0.000908s | 0.000880s | byte equality observed |
| as_set.test | 10 | 0.000867s | 0.000929s | 0.000879s | byte equality observed |
| as_vector.test | 10 | 0.000877s | 0.000939s | 0.000873s | byte equality observed |
| back_extended_deque.test | 10 | 0.000841s | 0.000907s | 0.000853s | byte equality observed |
| boost_array.test | 10 | 0.000851s | 0.000888s | 0.000833s | byte equality observed |
| boost_tuple.test | 10 | 0.000875s | 0.000934s | 0.000887s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.000855s | 0.000907s | 0.000841s | byte equality observed |
| clear.test | 10 | 0.000861s | 0.000932s | 0.000858s | byte equality observed |
| cons.test | 10 | 0.000889s | 0.000946s | 0.000876s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.000846s | 0.000926s | 0.000859s | byte equality observed |
| convert_deque.test | 10 | 0.000863s | 0.000912s | 0.000856s | byte equality observed |
| convert_list.test | 10 | 0.000865s | 0.000934s | 0.000884s | byte equality observed |
| convert_std_pair.test | 10 | 0.000853s | 0.000915s | 0.000882s | byte equality observed |
| convert_std_tuple.test | 10 | 0.000862s | 0.000941s | 0.000860s | byte equality observed |
| convert_vector.test | 10 | 0.000855s | 0.000930s | 0.000850s | byte equality observed |
| copy.test | 10 | 0.000847s | 0.000922s | 0.000848s | byte equality observed |
| count.test | 10 | 0.000869s | 0.000917s | 0.000828s | byte equality observed |
| count_if.test | 10 | 0.000849s | 0.000907s | 0.000884s | byte equality observed |
| deduce_sequence.test | 10 | 0.000860s | 0.000938s | 0.000856s | byte equality observed |
| define_assoc_struct.test | 10 | 0.000869s | 0.000941s | 0.000869s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.000872s | 0.000948s | 0.000882s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.000840s | 0.000907s | 0.000855s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.000872s | 0.000919s | 0.000866s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.000878s | 0.000929s | 0.000856s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.000850s | 0.000910s | 0.000838s | byte equality observed |
| define_struct.test | 10 | 0.000890s | 0.000930s | 0.000872s | byte equality observed |
| define_struct_empty.test | 10 | 0.000875s | 0.000946s | 0.000878s | byte equality observed |
| define_struct_inline.test | 10 | 0.000894s | 0.000934s | 0.000873s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.000881s | 0.000933s | 0.000866s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.000855s | 0.000912s | 0.000858s | byte equality observed |
| define_struct_move.test | 10 | 0.000845s | 0.000904s | 0.000858s | byte equality observed |
| define_tpl_struct.test | 10 | 0.000881s | 0.000927s | 0.000870s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.000882s | 0.000912s | 0.000861s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.000862s | 0.000922s | 0.000870s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.000864s | 0.000926s | 0.000872s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.000855s | 0.000917s | 0.000850s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.000846s | 0.000912s | 0.000837s | byte equality observed |
| deque_comparison.test | 10 | 0.000839s | 0.000908s | 0.000833s | byte equality observed |
| deque_construction.test | 10 | 0.000869s | 0.000905s | 0.000860s | byte equality observed |
| deque_copy.test | 10 | 0.000846s | 0.000910s | 0.000862s | byte equality observed |
| deque_hash.test | 10 | 0.000843s | 0.000902s | 0.000858s | byte equality observed |
| deque_iterator.test | 10 | 0.000860s | 0.000909s | 0.000897s | byte equality observed |
| deque_make.test | 10 | 0.000875s | 0.000912s | 0.000858s | byte equality observed |
| deque_misc.test | 10 | 0.000856s | 0.000905s | 0.000857s | byte equality observed |
| deque_move.test | 10 | 0.000871s | 0.000933s | 0.000880s | byte equality observed |
| deque_mutate.test | 10 | 0.000857s | 0.000913s | 0.000870s | byte equality observed |
| deque_nest.test | 10 | 0.000842s | 0.000912s | 0.000870s | byte equality observed |
| deque_tie.test | 10 | 0.000841s | 0.000919s | 0.000864s | byte equality observed |
| deque_value_at.test | 10 | 0.000851s | 0.000899s | 0.000879s | byte equality observed |
| erase.test | 10 | 0.000873s | 0.000932s | 0.000867s | byte equality observed |
| erase_key.test | 10 | 0.000887s | 0.000978s | 0.000857s | byte equality observed |
| filter.test | 10 | 0.000881s | 0.000947s | 0.000836s | byte equality observed |
| filter_if.test | 10 | 0.000884s | 0.000953s | 0.000861s | byte equality observed |
| filter_view.test | 10 | 0.000888s | 0.000932s | 0.000848s | byte equality observed |
| find.test | 10 | 0.000889s | 0.000939s | 0.000858s | byte equality observed |
| find_if.test | 10 | 0.000856s | 0.000928s | 0.000884s | byte equality observed |
| flatten.test | 10 | 0.000862s | 0.000924s | 0.000863s | byte equality observed |
| flatten_view.test | 10 | 0.000876s | 0.000915s | 0.000877s | byte equality observed |
| fold.test | 10 | 0.000885s | 0.000940s | 0.000864s | byte equality observed |
| for_each.test | 10 | 0.000901s | 0.000951s | 0.000877s | byte equality observed |
| front_extended_deque.test | 10 | 0.000892s | 0.000911s | 0.000846s | byte equality observed |
| fused.test | 10 | 0.000884s | 0.000909s | 0.000873s | byte equality observed |
| fused_function_object.test | 10 | 0.000873s | 0.000944s | 0.000843s | byte equality observed |
| fused_procedure.test | 10 | 0.000875s | 0.000926s | 0.000884s | byte equality observed |
| github-176.test | 10 | 0.000882s | 0.000924s | 0.000847s | byte equality observed |
| hash.test | 10 | 0.000872s | 0.000906s | 0.000844s | byte equality observed |
| identity_view.test | 10 | 0.000903s | 0.000946s | 0.000896s | byte equality observed |
| insert.test | 10 | 0.000890s | 0.000962s | 0.000896s | byte equality observed |
| insert_range.test | 10 | 0.000894s | 0.000946s | 0.000875s | byte equality observed |
| invoke.test | 10 | 0.000864s | 0.000923s | 0.000861s | byte equality observed |
| invoke_function_object.test | 10 | 0.000873s | 0.000904s | 0.000839s | byte equality observed |
| invoke_procedure.test | 10 | 0.000867s | 0.000923s | 0.000849s | byte equality observed |
| io.test | 10 | 0.001006s | 0.001046s | 0.000999s | byte equality observed |
| iter_fold.test | 10 | 0.000893s | 0.000944s | 0.000910s | byte equality observed |
| iterator_range.test | 10 | 0.000898s | 0.000969s | 0.000905s | byte equality observed |
| join.test | 10 | 0.000863s | 0.000902s | 0.000854s | byte equality observed |
| joint_view.test | 10 | 0.000916s | 0.000963s | 0.000888s | byte equality observed |
| list_comparison.test | 10 | 0.000864s | 0.000918s | 0.000845s | byte equality observed |
| list_construction.test | 10 | 0.000852s | 0.000948s | 0.000847s | byte equality observed |
| list_copy.test | 10 | 0.000883s | 0.000908s | 0.000865s | byte equality observed |
| list_hash.test | 10 | 0.000877s | 0.000946s | 0.000848s | byte equality observed |
| list_iterator.test | 10 | 0.000867s | 0.000916s | 0.000858s | byte equality observed |
| list_make.test | 10 | 0.000872s | 0.000912s | 0.000870s | byte equality observed |
| list_misc.test | 10 | 0.000881s | 0.000920s | 0.000839s | byte equality observed |
| list_mutate.test | 10 | 0.000871s | 0.000935s | 0.000844s | byte equality observed |
| list_nest.test | 10 | 0.000876s | 0.000911s | 0.000878s | byte equality observed |
| list_tie.test | 10 | 0.000863s | 0.000909s | 0.000841s | byte equality observed |
| list_value_at.test | 10 | 0.000871s | 0.000895s | 0.000868s | byte equality observed |
| make_fused.test | 10 | 0.000870s | 0.000919s | 0.000865s | byte equality observed |
| make_fused_function_object.test | 10 | 0.000880s | 0.000909s | 0.000863s | byte equality observed |
| make_fused_procedure.test | 10 | 0.000854s | 0.000892s | 0.000855s | byte equality observed |
| make_list.test | 10 | 0.000868s | 0.000932s | 0.000862s | byte equality observed |
| make_unfused.test | 10 | 0.000869s | 0.000926s | 0.000852s | byte equality observed |
| make_vector.test | 10 | 0.000861s | 0.000921s | 0.000868s | byte equality observed |
| map.test | 10 | 0.000883s | 0.000932s | 0.000875s | byte equality observed |
| map_comparison.test | 10 | 0.000852s | 0.000905s | 0.000848s | byte equality observed |
| map_construction.test | 10 | 0.000859s | 0.000902s | 0.000890s | byte equality observed |
| map_copy.test | 10 | 0.000876s | 0.000920s | 0.000858s | byte equality observed |
| map_misc.test | 10 | 0.000835s | 0.000916s | 0.000849s | byte equality observed |
| map_move.test | 10 | 0.000862s | 0.000908s | 0.000877s | byte equality observed |
| map_mutate.test | 10 | 0.000867s | 0.000910s | 0.000842s | byte equality observed |
| map_tie.test | 10 | 0.000837s | 0.000905s | 0.000858s | byte equality observed |
| move.test | 10 | 0.000841s | 0.000904s | 0.000862s | byte equality observed |
| nil.test | 10 | 0.000862s | 0.000885s | 0.000867s | byte equality observed |
| none.test | 10 | 0.000858s | 0.000910s | 0.000858s | byte equality observed |
| nview.test | 10 | 0.000882s | 0.000922s | 0.000837s | byte equality observed |
| pop_back.test | 10 | 0.000879s | 0.000969s | 0.000872s | byte equality observed |
| pop_front.test | 10 | 0.000868s | 0.000945s | 0.000867s | byte equality observed |
| push_back.test | 10 | 0.000900s | 0.000957s | 0.000874s | byte equality observed |
| push_front.test | 10 | 0.000891s | 0.000939s | 0.000875s | byte equality observed |
| quick.test | 10 | 0.000410s | 0.000910s | 0.000830s | byte equality observed |
| ref_vector.test | 10 | 0.000862s | 0.000917s | 0.000858s | byte equality observed |
| remove.test | 10 | 0.000884s | 0.000957s | 0.000885s | byte equality observed |
| remove_if.test | 10 | 0.000882s | 0.000937s | 0.000883s | byte equality observed |
| repetitive_view.test | 10 | 0.000836s | 0.000906s | 0.000865s | byte equality observed |
| replace.test | 10 | 0.000861s | 0.000905s | 0.000889s | byte equality observed |
| replace_if.test | 10 | 0.000892s | 0.000930s | 0.000901s | byte equality observed |
| reverse.test | 10 | 0.000874s | 0.000931s | 0.000897s | byte equality observed |
| reverse_fold.test | 10 | 0.000862s | 0.000923s | 0.000884s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.000874s | 0.000917s | 0.000924s | byte equality observed |
| reverse_view.test | 10 | 0.000861s | 0.000924s | 0.000872s | byte equality observed |
| segmented_find.test | 10 | 0.000857s | 0.000892s | 0.000890s | byte equality observed |
| segmented_find_if.test | 10 | 0.000845s | 0.000941s | 0.000866s | byte equality observed |
| segmented_fold.test | 10 | 0.000879s | 0.000940s | 0.000879s | byte equality observed |
| segmented_for_each.test | 10 | 0.000883s | 0.000933s | 0.000892s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.000893s | 0.000960s | 0.000888s | byte equality observed |
| set.test | 10 | 0.000904s | 0.000945s | 0.000871s | byte equality observed |
| single_view.test | 10 | 0.000888s | 0.000938s | 0.000888s | byte equality observed |
| std_array.test | 10 | 0.000866s | 0.000893s | 0.000864s | byte equality observed |
| std_pair.test | 10 | 0.000894s | 0.000944s | 0.000889s | byte equality observed |
| std_tuple.test | 10 | 0.000856s | 0.000927s | 0.000851s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.000872s | 0.000897s | 0.000873s | byte equality observed |
| swap.test | 10 | 0.000876s | 0.000905s | 0.000838s | byte equality observed |
| transform.test | 10 | 0.000878s | 0.000922s | 0.000883s | byte equality observed |
| transform_view.test | 10 | 0.000905s | 0.000962s | 0.000873s | byte equality observed |
| tuple_comparison.test | 10 | 0.000848s | 0.000911s | 0.000855s | byte equality observed |
| tuple_construction.test | 10 | 0.000863s | 0.000907s | 0.000837s | byte equality observed |
| tuple_conversion.test | 10 | 0.000859s | 0.000909s | 0.000843s | byte equality observed |
| tuple_copy.test | 10 | 0.000870s | 0.000922s | 0.000852s | byte equality observed |
| tuple_element.test | 10 | 0.000860s | 0.000927s | 0.000868s | byte equality observed |
| tuple_hash.test | 10 | 0.000878s | 0.000899s | 0.000852s | byte equality observed |
| tuple_make.test | 10 | 0.000887s | 0.000899s | 0.000864s | byte equality observed |
| tuple_misc.test | 10 | 0.000875s | 0.000900s | 0.000858s | byte equality observed |
| tuple_mutate.test | 10 | 0.000858s | 0.000893s | 0.000857s | byte equality observed |
| tuple_nest.test | 10 | 0.000851s | 0.000898s | 0.000863s | byte equality observed |
| tuple_tie.test | 10 | 0.000858s | 0.000910s | 0.000858s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.000862s | 0.000896s | 0.000858s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.000857s | 0.000909s | 0.000847s | byte equality observed |
| unfused.test | 10 | 0.000854s | 0.000921s | 0.000829s | byte equality observed |
| unfused_typed.test | 10 | 0.000854s | 0.000891s | 0.000874s | byte equality observed |
| vector_comparison.test | 10 | 0.000849s | 0.000910s | 0.000864s | byte equality observed |
| vector_construction.test | 10 | 0.000845s | 0.000920s | 0.000848s | byte equality observed |
| vector_conversion.test | 10 | 0.000842s | 0.000901s | 0.000859s | byte equality observed |
| vector_copy.test | 10 | 0.000858s | 0.000912s | 0.000851s | byte equality observed |
| vector_hash.test | 10 | 0.000866s | 0.000915s | 0.000865s | byte equality observed |
| vector_iterator.test | 10 | 0.000850s | 0.000921s | 0.000852s | byte equality observed |
| vector_make.test | 10 | 0.000860s | 0.000914s | 0.000856s | byte equality observed |
| vector_misc.test | 10 | 0.000856s | 0.000904s | 0.000844s | byte equality observed |
| vector_move.test | 10 | 0.000881s | 0.000932s | 0.000862s | byte equality observed |
| vector_mutate.test | 10 | 0.000870s | 0.000882s | 0.000848s | byte equality observed |
| vector_n.test | 10 | 0.000878s | 0.000932s | 0.000879s | byte equality observed |
| vector_nest.test | 10 | 0.000859s | 0.000899s | 0.000858s | byte equality observed |
| vector_tie.test | 10 | 0.000857s | 0.000903s | 0.000862s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.000846s | 0.000909s | 0.000864s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.000850s | 0.000904s | 0.000865s | byte equality observed |
| vector_value_at.test | 10 | 0.000867s | 0.000916s | 0.000853s | byte equality observed |
| zip.test | 10 | 0.000875s | 0.000913s | 0.000863s | byte equality observed |
| zip2.test | 10 | 0.000868s | 0.000893s | 0.000872s | byte equality observed |
| zip_ignore.test | 10 | 0.000867s | 0.000888s | 0.000858s | byte equality observed |
| zip_view.test | 10 | 0.000872s | 0.000892s | 0.000864s | byte equality observed |
| zip_view2.test | 10 | 0.000868s | 0.000892s | 0.000837s | byte equality observed |
| zip_view_ignore.test | 10 | 0.000851s | 0.000897s | 0.000834s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52977589836).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
