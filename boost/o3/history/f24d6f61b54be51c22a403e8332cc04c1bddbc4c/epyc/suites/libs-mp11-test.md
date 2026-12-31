# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.028141 | 0.058045 | 0.072102 | — | — | — |
| complex_h.test | COMPILE | 0.114527 | 0.249227 | 0.362830 | — | — | — |
| mp_size.test | RUN | 0.137161 | 0.788874 | 0.462637 | 0.001455 | 0.001787 | 0.001494 |
| mp_size_2.test | RUN | 0.012184 | 0.029633 | 0.039446 | 0.000646 | 0.000763 | 0.003514 |
| mp_empty.test | RUN | 0.131851 | 0.506027 | 0.431383 | 0.001515 | 0.001664 | 0.001437 |
| mp_empty_2.test | RUN | 0.012988 | 0.029014 | 0.045113 | 0.000661 | 0.000761 | 0.001485 |
| mp_assign.test | RUN | 0.158701 | 1.028712 | 0.542981 | 0.001442 | 0.001379 | 0.001556 |
| mp_assign_2.test | RUN | 0.014435 | 0.032241 | 0.042933 | 0.000634 | 0.000773 | 0.001238 |
| mp_clear.test | RUN | 0.129658 | 0.458172 | 0.409414 | 0.001706 | 0.001549 | 0.001254 |
| mp_clear_2.test | RUN | 0.013141 | 0.031657 | 0.042118 | 0.000581 | 0.000782 | 0.001578 |
| mp_front.test | RUN | 0.141952 | 0.721592 | 0.427067 | 0.001712 | 0.001618 | 0.001371 |
| mp_front_2.test | RUN | 0.013455 | 0.030749 | 0.042883 | 0.000695 | 0.000839 | 0.001406 |
| mp_pop_front.test | RUN | 0.132846 | 0.755338 | 0.458734 | 0.001574 | 0.001356 | 0.001539 |
| mp_pop_front_2.test | RUN | 0.013005 | 0.031273 | 0.039656 | 0.000589 | 0.000705 | 0.001518 |
| mp_second.test | RUN | 0.135350 | 0.490241 | 0.438550 | 0.001439 | 0.001740 | 0.001172 |
| mp_second_2.test | RUN | 0.013037 | 0.030615 | 0.040817 | 0.000760 | 0.000822 | 0.001624 |
| mp_third.test | RUN | 0.134320 | 0.458407 | 0.379345 | 0.001448 | 0.001748 | 0.001494 |
| mp_third_2.test | RUN | 0.013811 | 0.032062 | 0.043210 | 0.000550 | 0.000614 | 0.001302 |
| mp_push_front.test | RUN | 0.172432 | 1.603881 | 0.745461 | 0.001148 | 0.001576 | 0.001563 |
| mp_push_front_2.test | RUN | 0.012417 | 0.031315 | 0.039679 | 0.000506 | 0.000563 | 0.001514 |
| mp_push_back.test | RUN | 0.172131 | 1.601093 | 0.739330 | 0.001605 | 0.001814 | 0.001497 |
| mp_push_back_2.test | RUN | 0.013429 | 0.031685 | 0.041371 | 0.000603 | 0.001012 | 0.001611 |
| mp_rename.test | RUN | 0.157945 | 1.459606 | 0.600380 | 0.001543 | 0.001542 | 0.001402 |
| mp_rename_2.test | RUN | 0.012818 | 0.032774 | 0.041600 | 0.000552 | 0.000839 | 0.001534 |
| mp_append.test | RUN | 0.166858 | 1.663250 | 0.689174 | 0.001424 | 0.001645 | 0.001489 |
| mp_append_2.test | RUN | 0.365939 | 3.723391 | 0.941304 | 0.001594 | 0.001542 | 0.001204 |
| mp_append_3.test | RUN | 0.013764 | 0.031946 | 0.045921 | 0.000660 | 0.000771 | 0.001514 |
| mp_append_sf.test | RUN | 0.133544 | 0.418521 | 0.372964 | 0.001642 | 0.001688 | 0.001486 |
| mp_replace_front.test | RUN | 0.156174 | 1.180966 | 0.596071 | 0.001375 | 0.001839 | 0.001250 |
| mp_replace_front_2.test | RUN | 0.013944 | 0.032503 | 0.039535 | 0.000621 | 0.000766 | 0.001481 |
| mp_replace_second.test | RUN | 0.149779 | 0.761922 | 0.498673 | 0.001748 | 0.001516 | 0.001597 |
| mp_replace_second_2.test | RUN | 0.012324 | 0.031639 | 0.044444 | 0.000564 | 0.000810 | 0.001244 |
| mp_replace_third.test | RUN | 0.139105 | 0.636315 | 0.460421 | 0.001742 | 0.001778 | 0.001688 |
| mp_replace_third_2.test | RUN | 0.012457 | 0.031697 | 0.041774 | 0.000560 | 0.000742 | 0.001342 |
| mp_apply_q.test | RUN | 0.162599 | 1.463138 | 0.636359 | 0.001762 | 0.001711 | 0.001295 |
| mp_apply_q_sf.test | RUN | 0.141204 | 0.439550 | 0.398090 | 0.001610 | 0.001797 | 0.001160 |
| mp_is_list.test | RUN | 0.142134 | 0.494585 | 0.396457 | 0.001286 | 0.001780 | 0.001228 |
| mp_list_c.test | RUN | 0.149478 | 0.620137 | 0.437211 | 0.001515 | 0.001563 | 0.001650 |
| mp_transform_front.test | RUN | 0.160003 | 1.188340 | 0.573006 | 0.001536 | 0.001395 | 0.001274 |
| mp_transform_front_2.test | RUN | 0.013417 | 0.031738 | 0.044710 | 0.000504 | 0.000829 | 0.001563 |
| mp_transform_second.test | RUN | 0.154266 | 1.032049 | 0.527408 | 0.001621 | 0.001764 | 0.001129 |
| mp_transform_second_2.test | RUN | 0.012749 | 0.032045 | 0.038331 | 0.000517 | 0.000773 | 0.001532 |
| mp_transform_third.test | RUN | 0.141428 | 0.790491 | 0.456566 | 0.001344 | 0.001430 | 0.001621 |
| mp_transform_third_2.test | RUN | 0.013445 | 0.031540 | 0.044344 | 0.000597 | 0.000804 | 0.001274 |
| mp_list_v.test | RUN | 0.012473 | 0.030102 | 0.041998 | 0.000463 | 0.000706 | 0.001243 |
| mp_rename_v.test | RUN | 0.013312 | 0.030963 | 0.042994 | 0.000446 | 0.000677 | 0.001253 |
| mp_is_value_list.test | RUN | 0.124686 | 0.313274 | 0.366173 | 0.001707 | 0.001380 | 0.001551 |
| mp_transform.test | RUN | 0.294324 | 2.433932 | 1.187281 | 0.001647 | 0.001590 | 0.001709 |
| mp_transform_2.test | RUN | 0.119709 | 0.285262 | 0.344470 | 0.001444 | 0.001660 | 0.001471 |
| mp_transform_q.test | RUN | 0.287817 | 2.327903 | 1.164652 | 0.001471 | 0.001499 | 0.001746 |
| mp_transform_q_2.test | RUN | 0.289795 | 0.728668 | 1.606664 | 0.001394 | 0.001669 | 0.001358 |
| mp_transform_sf.test | RUN | 0.129550 | 0.428184 | 0.425189 | 0.001671 | 0.001496 | 0.001677 |
| mp_transform_if.test | RUN | 0.159950 | 1.166400 | 0.660827 | 0.001676 | 0.001612 | 0.001754 |
| mp_transform_if_q.test | RUN | 0.165981 | 1.181100 | 0.665528 | 0.001620 | 0.001596 | 0.001725 |
| mp_filter.test | RUN | 0.152989 | 0.699768 | 0.499021 | 0.001392 | 0.001816 | 0.001652 |
| mp_fill.test | RUN | 0.142073 | 0.538455 | 0.449199 | 0.001405 | 0.001528 | 0.001707 |
| mp_fill_2.test | RUN | 0.021919 | 0.044688 | 0.072187 | 0.000621 | 0.000751 | 0.001670 |
| mp_count.test | RUN | 0.271512 | 1.266887 | 0.728731 | 0.001308 | 0.001525 | 0.001353 |
| mp_count_if.test | RUN | 0.287009 | 1.294258 | 0.794642 | 0.001444 | 0.001794 | 0.001578 |
| mp_count_if_q.test | RUN | 0.142961 | 0.827984 | 0.470167 | 0.001149 | 0.001528 | 0.001592 |
| mp_contains.test | RUN | 0.137594 | 0.510331 | 0.438812 | 0.001338 | 0.001590 | 0.001682 |
| mp_starts_with.test | RUN | 0.130483 | 0.511628 | 0.455985 | 0.001671 | 0.001932 | 0.001311 |
| mp_starts_with_sf.test | RUN | 0.129078 | 0.431121 | 0.429714 | 0.001525 | 0.001756 | 0.001417 |
| mp_repeat.test | RUN | 0.175454 | 2.086121 | 0.771841 | 0.001544 | 0.001510 | 0.001424 |
| mp_repeat_2.test | RUN | 0.021388 | 0.047764 | 0.072496 | 0.000737 | 0.000816 | 0.001423 |
| mp_repeat_3.test | RUN | 0.178102 | 0.270757 | 0.387545 | 0.001357 | 0.001704 | 0.001253 |
| mp_product.test | RUN | 0.158538 | 1.270475 | 0.552078 | 0.001415 | 0.001722 | 0.001230 |
| mp_drop.test | RUN | 0.166209 | 1.573336 | 0.630826 | 0.001296 | 0.001674 | 0.001528 |
| mp_drop_2.test | RUN | 0.023319 | 0.047944 | 0.069601 | 0.000613 | 0.000759 | 0.001330 |
| mp_iota.test | RUN | 0.158097 | 1.322300 | 0.602769 | 0.001770 | 0.001762 | 0.001658 |
| mp_iota_2.test | RUN | 0.168094 | 1.595421 | 0.682587 | 0.001424 | 0.001605 | 0.001596 |
| mp_at.test | RUN | 0.142535 | 0.694546 | 0.496896 | 0.001523 | 0.001376 | 0.001450 |
| mp_at_2.test | RUN | 0.021273 | 0.049292 | 0.070708 | 0.000519 | 0.000619 | 0.001608 |
| mp_at_sf.test | RUN | 0.143430 | 0.439904 | 0.462147 | 0.001569 | 0.001584 | 0.001350 |
| mp_take.test | RUN | 0.220137 | 2.064857 | 0.880930 | 0.001552 | 0.001671 | 0.001702 |
| mp_take_2.test | RUN | 0.022836 | 0.047304 | 0.067294 | 0.000540 | 0.000822 | 0.001606 |
| mp_slice.test | RUN | 0.264996 | 2.103164 | 1.122101 | 0.001762 | 0.001748 | 0.001430 |
| mp_slice_2.test | RUN | 0.021823 | 0.046652 | 0.067450 | 0.000602 | 0.000683 | 0.001662 |
| mp_replace.test | RUN | 0.162213 | 1.055128 | 0.678550 | 0.001812 | 0.001562 | 0.001701 |
| mp_replace_if.test | RUN | 0.159491 | 0.939325 | 0.635519 | 0.001247 | 0.001378 | 0.001560 |
| mp_replace_if_q.test | RUN | 0.158953 | 0.945616 | 0.648853 | 0.001574 | 0.001836 | 0.001768 |
| mp_copy_if.test | RUN | 0.171283 | 1.305968 | 0.615929 | 0.001770 | 0.001370 | 0.001695 |
| mp_copy_if_q.test | RUN | 0.169209 | 1.312699 | 0.625397 | 0.001642 | 0.001422 | 0.001608 |
| mp_remove.test | RUN | 0.160269 | 0.889946 | 0.612404 | 0.001798 | 0.001753 | 0.001406 |
| mp_remove_if.test | RUN | 0.168505 | 1.417528 | 0.682801 | 0.001436 | 0.001755 | 0.001692 |
| mp_remove_if_q.test | RUN | 0.172162 | 1.410258 | 0.656639 | 0.001671 | 0.001770 | 0.001740 |
| mp_partition.test | RUN | 0.169827 | 1.295595 | 0.695499 | 0.001552 | 0.001701 | 0.001815 |
| mp_partition_q.test | RUN | 0.159548 | 1.313005 | 0.694498 | 0.001504 | 0.001690 | 0.001574 |
| mp_sort.test | RUN | 0.154436 | 0.946358 | 0.602291 | 0.001344 | 0.001767 | 0.001730 |
| mp_sort_q.test | RUN | 0.162595 | 0.921561 | 0.601401 | 0.001679 | 0.001739 | 0.001637 |
| mp_find.test | RUN | 0.151455 | 1.003247 | 0.526833 | 0.001478 | 0.001637 | 0.001291 |
| mp_find_if.test | RUN | 0.150163 | 0.920901 | 0.472562 | 0.001719 | 0.001479 | 0.001529 |
| mp_find_if_q.test | RUN | 0.167463 | 1.008129 | 0.585449 | 0.001484 | 0.001766 | 0.001567 |
| mp_reverse.test | RUN | 0.305264 | 2.750568 | 1.174517 | 0.001696 | 0.001590 | 0.001542 |
| mp_fold.test | RUN | 0.521707 | 2.157199 | 3.236917 | 0.001686 | 0.001665 | 0.001391 |
| mp_fold_q.test | RUN | 0.156696 | 0.932217 | 0.566639 | 0.001342 | 0.001764 | 0.001671 |
| mp_fold_q_sf.test | RUN | 0.142014 | 0.448000 | 0.430233 | 0.001464 | 0.001829 | 0.001736 |
| mp_reverse_fold.test | RUN | 0.277797 | 2.041042 | 0.847264 | 0.001680 | 0.001423 | 0.001627 |
| mp_reverse_fold_q.test | RUN | 0.163450 | 1.128770 | 0.623991 | 0.001646 | 0.001677 | 0.001359 |
| mp_unique.test | RUN | 0.152767 | 1.018000 | 0.606642 | 0.001332 | 0.001624 | 0.001612 |
| mp_unique_if.test | RUN | 0.289773 | 2.183995 | 0.994034 | 0.001789 | 0.001680 | 0.001772 |
| mp_unique_if_q.test | RUN | 0.249227 | 2.163710 | 0.767713 | 0.001472 | 0.001510 | 0.001808 |
| mp_all_of.test | RUN | 0.406877 | 1.176162 | 1.005679 | 0.001735 | 0.001702 | 0.001584 |
| mp_all_of_q.test | RUN | 0.147555 | 0.489529 | 0.437980 | 0.001696 | 0.001772 | 0.001678 |
| mp_any_of.test | RUN | 0.408221 | 1.232791 | 0.971179 | 0.001432 | 0.001782 | 0.001411 |
| mp_any_of_q.test | RUN | 0.141466 | 0.497752 | 0.433243 | 0.001682 | 0.001690 | 0.001658 |
| mp_none_of.test | RUN | 0.394961 | 1.209946 | 0.982250 | 0.001279 | 0.001784 | 0.001665 |
| mp_none_of_q.test | RUN | 0.141037 | 0.500610 | 0.439388 | 0.001589 | 0.001685 | 0.001635 |
| mp_replace_at.test | RUN | 0.164024 | 1.041864 | 0.666438 | 0.001677 | 0.001698 | 0.001587 |
| mp_replace_at_c.test | RUN | 0.171610 | 1.062015 | 0.652896 | 0.001589 | 0.001472 | 0.001490 |
| mp_for_each.test | RUN | 0.160553 | 0.693078 | 0.690929 | 0.001313 | 0.001396 | 0.001265 |
| mp_insert.test | RUN | 0.255080 | 2.095601 | 0.935180 | 0.001460 | 0.001608 | 0.001728 |
| mp_insert_2.test | RUN | 0.022577 | 0.047439 | 0.063163 | 0.000501 | 0.000586 | 0.001479 |
| mp_erase.test | RUN | 0.277420 | 2.240234 | 1.168630 | 0.001466 | 0.001839 | 0.001660 |
| mp_erase_2.test | RUN | 0.020923 | 0.046134 | 0.072314 | 0.000499 | 0.000826 | 0.001678 |
| mp_with_index.test | RUN | 0.352197 | 4.454529 | 2.466722 | 0.002020 | 0.002258 | 0.001769 |
| mp_with_index_cx.test | RUN | 0.002667 | 0.017096 | 0.024793 | 0.000641 | 0.000760 | 0.001542 |
| mp_from_sequence.test | RUN | 0.154349 | 1.166786 | 0.649722 | 0.001647 | 0.001807 | 0.001634 |
| mp_from_sequence_2.test | RUN | 0.167689 | 1.384679 | 0.713377 | 0.001547 | 0.001739 | 0.001629 |
| mp_from_sequence_3.test | RUN | 0.138639 | 0.600353 | 0.493851 | 0.001415 | 0.001752 | 0.001649 |
| mp_min_element.test | RUN | 0.143116 | 0.553162 | 0.429416 | 0.001562 | 0.001737 | 0.001538 |
| mp_min_element_2.test | RUN | 0.022120 | 0.047063 | 0.073467 | 0.000662 | 0.000706 | 0.001602 |
| mp_min_element_q.test | RUN | 0.139898 | 0.549085 | 0.460420 | 0.001361 | 0.001665 | 0.001471 |
| mp_min_element_q_2.test | RUN | 0.021602 | 0.047124 | 0.070405 | 0.000563 | 0.000752 | 0.001611 |
| mp_max_element.test | RUN | 0.139223 | 0.559654 | 0.423936 | 0.001341 | 0.001746 | 0.001274 |
| mp_max_element_2.test | RUN | 0.021896 | 0.047696 | 0.073081 | 0.000531 | 0.000830 | 0.001392 |
| mp_max_element_q.test | RUN | 0.140219 | 0.552395 | 0.433139 | 0.001540 | 0.001745 | 0.001489 |
| mp_max_element_q_2.test | RUN | 0.021276 | 0.044851 | 0.064098 | 0.000544 | 0.000813 | 0.001536 |
| mp_nth_element.test | RUN | 0.150550 | 0.781066 | 0.512525 | 0.001504 | 0.001583 | 0.001516 |
| mp_nth_element_q.test | RUN | 0.151351 | 0.757477 | 0.503382 | 0.001348 | 0.001547 | 0.001132 |
| mp_back.test | RUN | 0.149545 | 0.653144 | 0.499668 | 0.001442 | 0.001689 | 0.001416 |
| mp_back_2.test | RUN | 0.021201 | 0.048323 | 0.067527 | 0.000490 | 0.000545 | 0.001419 |
| mp_pop_back.test | RUN | 0.398532 | 4.270623 | 1.066401 | 0.001370 | 0.001767 | 0.001556 |
| mp_pop_back_2.test | RUN | 0.021498 | 0.048238 | 0.058625 | 0.000723 | 0.000803 | 0.001364 |
| mp_flatten.test | RUN | 0.167342 | 1.508006 | 0.697776 | 0.001633 | 0.001830 | 0.001647 |
| mp_rotate_left.test | RUN | 0.172239 | 1.628149 | 0.716943 | 0.001470 | 0.001495 | 0.001352 |
| mp_rotate_right.test | RUN | 0.164706 | 1.611587 | 0.696584 | 0.001606 | 0.001376 | 0.001537 |
| mp_power_set.test | RUN | 0.166389 | 1.531119 | 0.688654 | 0.001623 | 0.001770 | 0.001395 |
| mp_partial_sum.test | RUN | 0.235884 | 2.086543 | 0.793911 | 0.001422 | 0.001701 | 0.001572 |
| mp_iterate.test | RUN | 0.149589 | 0.636666 | 0.553626 | 0.001704 | 0.001793 | 0.001406 |
| mp_pairwise_fold.test | RUN | 0.169097 | 1.447173 | 0.703511 | 0.001431 | 0.001828 | 0.001405 |
| mp_pairwise_fold_q.test | RUN | 0.139129 | 0.434871 | 0.393212 | 0.001336 | 0.001642 | 0.001609 |
| mp_sliding_fold.test | RUN | 0.356127 | 2.772217 | 1.357088 | 0.001398 | 0.001847 | 0.001560 |
| mp_sliding_fold_q.test | RUN | 0.352035 | 2.766245 | 1.332652 | 0.001707 | 0.001774 | 0.001515 |
| mp_intersperse.test | RUN | 0.156279 | 1.028985 | 0.605301 | 0.001510 | 0.001838 | 0.001600 |
| mp_split.test | RUN | 0.233835 | 1.955467 | 0.850083 | 0.001540 | 0.001725 | 0.001499 |
| mp_join.test | RUN | 0.176685 | 1.679543 | 0.783430 | 0.001354 | 0.001792 | 0.001554 |
| integral.test | RUN | 0.137378 | 0.762793 | 0.473324 | 0.001570 | 0.001760 | 0.001603 |
| mp_value.test | RUN | 0.009342 | 0.028289 | 0.034677 | 0.000722 | 0.000675 | 0.001576 |
| mp_identity.test | RUN | 0.137603 | 0.674915 | 0.454509 | 0.001458 | 0.001585 | 0.001493 |
| mp_inherit.test | RUN | 0.129988 | 0.489314 | 0.430377 | 0.001604 | 0.001860 | 0.001263 |
| mp_if.test | RUN | 0.131892 | 0.555957 | 0.417154 | 0.001404 | 0.001843 | 0.001538 |
| mp_if_sf.test | RUN | 0.130252 | 0.423096 | 0.375046 | 0.001577 | 0.001661 | 0.001683 |
| mp_eval_if.test | RUN | 0.140264 | 0.610958 | 0.432898 | 0.001627 | 0.001747 | 0.001530 |
| mp_eval_if_sf.test | RUN | 0.133136 | 0.426767 | 0.395971 | 0.001584 | 0.001871 | 0.001296 |
| mp_valid.test | RUN | 0.135961 | 0.442762 | 0.387363 | 0.001637 | 0.001283 | 0.001587 |
| mp_defer.test | RUN | 0.142023 | 0.728171 | 0.461719 | 0.001648 | 0.001784 | 0.001624 |
| mp_quote.test | RUN | 0.145263 | 0.727199 | 0.477487 | 0.001490 | 0.001753 | 0.001374 |
| mp_invoke_q.test | RUN | 0.154100 | 0.930445 | 0.526749 | 0.001431 | 0.001762 | 0.002121 |
| mp_invoke_q_sf.test | RUN | 0.133219 | 0.410183 | 0.360001 | 0.001353 | 0.001824 | 0.001382 |
| mp_quote_trait.test | RUN | 0.138790 | 0.806334 | 0.502194 | 0.001537 | 0.001481 | 0.001537 |
| mp_cond.test | RUN | 0.132070 | 0.490944 | 0.428885 | 0.001426 | 0.001716 | 0.001525 |
| mp_cond_sf.test | RUN | 0.134609 | 0.436228 | 0.379712 | 0.001590 | 0.001724 | 0.001258 |
| mp_not_fn.test | RUN | 0.129723 | 0.416265 | 0.353831 | 0.001416 | 0.001752 | 0.001362 |
| mp_eval_if_not.test | RUN | 0.132389 | 0.582943 | 0.423339 | 0.001616 | 0.001722 | 0.001576 |
| mp_eval_or.test | RUN | 0.126018 | 0.316975 | 0.399264 | 0.001480 | 0.001624 | 0.001512 |
| mp_compose.test | RUN | 0.142412 | 0.974319 | 0.509536 | 0.001249 | 0.001435 | 0.001572 |
| mp_valid_and_true.test | RUN | 0.129832 | 0.519934 | 0.391439 | 0.001480 | 0.001838 | 0.001255 |
| mp_compose_sf.test | COMPILE | 0.033214 | 0.056919 | 0.094611 | — | — | — |
| integer_sequence.test | RUN | 0.147916 | 0.965683 | 0.561426 | 0.001209 | 0.001373 | 0.001398 |
| tuple_for_each.test | RUN | 0.130725 | 0.365660 | 0.409740 | 0.001113 | 0.001418 | 0.001387 |
| tuple_for_each_cx.test | COMPILE | 0.024303 | 0.054954 | 0.068233 | — | — | — |
| tuple_apply.test | RUN | 0.129760 | 0.373852 | 0.401544 | 0.001550 | 0.001679 | 0.001460 |
| tuple_apply_cx.test | COMPILE | 0.035606 | 0.070212 | 0.097152 | — | — | — |
| construct_from_tuple.test | RUN | 0.129652 | 0.377959 | 0.400285 | 0.001652 | 0.001530 | 0.001588 |
| construct_from_tuple_cx.test | COMPILE | 0.035700 | 0.072515 | 0.093882 | — | — | — |
| tuple_transform.test | RUN | 0.208026 | 0.761759 | 0.797052 | 0.001520 | 0.001710 | 0.001464 |
| tuple_transform_2.test | RUN | 0.185269 | 0.567437 | 0.700084 | 0.001719 | 0.001532 | 0.001476 |
| tuple_transform_cx.test | COMPILE | 0.029548 | 0.068547 | 0.098464 | — | — | — |
| mp_set_contains.test | RUN | 0.137129 | 0.507097 | 0.402459 | 0.001320 | 0.001700 | 0.001398 |
| mp_set_push_back.test | RUN | 0.170271 | 1.541004 | 0.698025 | 0.001607 | 0.001860 | 0.001587 |
| mp_set_push_front.test | RUN | 0.237252 | 1.852513 | 0.815523 | 0.001487 | 0.001528 | 0.001509 |
| mp_is_set.test | RUN | 0.134836 | 0.488899 | 0.397753 | 0.001760 | 0.001717 | 0.001628 |
| mp_set_union.test | RUN | 0.206560 | 1.292071 | 0.668666 | 0.001377 | 0.001746 | 0.001196 |
| mp_set_union_sf.test | RUN | 0.175845 | 0.419615 | 0.366173 | 0.001778 | 0.001540 | 0.001572 |
| mp_set_difference.test | RUN | 0.160563 | 1.037725 | 0.564480 | 0.001928 | 0.001779 | 0.001268 |
| mp_set_difference_sf.test | RUN | 0.134932 | 0.402027 | 0.386922 | 0.001662 | 0.001678 | 0.001496 |
| mp_set_intersection.test | RUN | 0.156139 | 1.036332 | 0.557830 | 0.001549 | 0.001501 | 0.001596 |
| mp_set_intersection_sf.test | RUN | 0.134400 | 0.407426 | 0.376813 | 0.001669 | 0.001701 | 0.001563 |
| mp_all.test | RUN | 0.128163 | 0.518978 | 0.390749 | 0.001755 | 0.001669 | 0.001612 |
| mp_all_2.test | RUN | 0.414897 | 1.134705 | 0.930658 | 0.001722 | 0.001654 | 0.001606 |
| mp_and.test | RUN | 0.130651 | 0.518658 | 0.392554 | 0.002277 | 0.001614 | 0.001640 |
| mp_any.test | RUN | 0.142004 | 0.534019 | 0.386352 | 0.001669 | 0.001755 | 0.001572 |
| mp_any_2.test | RUN | 0.431777 | 1.131960 | 0.929154 | 0.001820 | 0.001445 | 0.001339 |
| mp_or.test | RUN | 0.148173 | 0.519200 | 0.405317 | 0.001715 | 0.001699 | 0.001577 |
| mp_same.test | RUN | 0.282106 | 0.884493 | 0.628907 | 0.001443 | 0.001616 | 0.001326 |
| mp_plus.test | RUN | 0.143795 | 0.606196 | 0.458245 | 0.001487 | 0.001540 | 0.001274 |
| mp_less.test | RUN | 0.140496 | 0.509054 | 0.406117 | 0.001704 | 0.001570 | 0.001534 |
| mp_min.test | RUN | 0.135348 | 0.469571 | 0.376137 | 0.001365 | 0.001762 | 0.001462 |
| mp_max.test | RUN | 0.134735 | 0.518141 | 0.409726 | 0.001248 | 0.001488 | 0.001495 |
| mp_similar.test | RUN | 0.132270 | 0.506502 | 0.405454 | 0.001295 | 0.001527 | 0.001538 |
| mp_map_find.test | RUN | 0.154764 | 0.922156 | 0.524397 | 0.001700 | 0.001688 | 0.001604 |
| mp_map_find_2.test | RUN | 0.142477 | 0.366082 | 0.452198 | 0.001556 | 0.001817 | 0.001498 |
| mp_map_find_3.test | RUN | 0.142222 | 0.355222 | 0.453853 | 0.001336 | 0.001439 | 0.001491 |
| mp_map_find_4.test | RUN | 0.136701 | 0.336821 | 0.435797 | 0.001421 | 0.001713 | 0.001414 |
| mp_map_contains.test | RUN | 0.145270 | 0.521748 | 0.412402 | 0.001650 | 0.001724 | 0.001597 |
| mp_map_insert.test | RUN | 0.184362 | 1.758681 | 0.781961 | 0.001666 | 0.001844 | 0.001507 |
| mp_map_replace.test | RUN | 0.251022 | 2.014982 | 0.901840 | 0.001889 | 0.001838 | 0.001547 |
| mp_map_erase.test | RUN | 0.178616 | 1.465312 | 0.750937 | 0.001507 | 0.001846 | 0.001394 |
| mp_map_update.test | RUN | 0.166495 | 0.970666 | 0.577266 | 0.001428 | 0.001776 | 0.001378 |
| mp_map_update_q.test | RUN | 0.165357 | 0.956682 | 0.566687 | 0.001456 | 0.001668 | 0.001740 |
| mp_map_keys.test | RUN | 0.160907 | 0.867587 | 0.552928 | 0.001326 | 0.001806 | 0.001382 |
| mp_is_map.test | RUN | 0.147464 | 0.530176 | 0.444170 | 0.001542 | 0.001591 | 0.001273 |
| mp_bind.test | RUN | 0.168991 | 1.616413 | 0.666261 | 0.001676 | 0.001489 | 0.001646 |
| mp_bind_q.test | RUN | 0.162272 | 1.008130 | 0.536604 | 0.001352 | 0.001795 | 0.001354 |
| mp_bind_front.test | RUN | 0.157288 | 1.103562 | 0.532904 | 0.001345 | 0.001604 | 0.001397 |
| mp_bind_back.test | RUN | 0.149710 | 1.104926 | 0.524149 | 0.001668 | 0.001609 | 0.001261 |
| mp_lambda.test | RUN | 0.343699 | 3.304158 | 1.384539 | 0.001592 | 0.001327 | 0.001521 |
| mpl.test | RUN | 0.307725 | 0.854665 | 1.069360 | 0.001445 | 0.001844 | 0.001521 |
| mpl_list.test | RUN | 0.176419 | 0.618861 | 0.498327 | 0.001650 | 0.001675 | 0.001619 |
| mpl_tuple.test | RUN | 0.180176 | 0.630462 | 0.516556 | 0.001603 | 0.001794 | 0.001562 |
| version.test | RUN | 0.089942 | 0.232928 | 0.270442 | 0.001620 | 0.001649 | 0.001700 |
| mp11_version.test | RUN | 0.108149 | 0.274062 | 0.282966 | 0.001422 | 0.001701 | 0.001322 |
| list_version.test | RUN | 0.089884 | 0.232715 | 0.271156 | 0.001664 | 0.001824 | 0.001368 |
| algorithm_version.test | RUN | 0.102888 | 0.257044 | 0.288081 | 0.001644 | 0.001860 | 0.001453 |
| integral_version.test | RUN | 0.089415 | 0.252929 | 0.247226 | 0.001734 | 0.001725 | 0.001233 |
| utility_version.test | RUN | 0.090463 | 0.235779 | 0.264031 | 0.001373 | 0.001584 | 0.001501 |
| function_version.test | RUN | 0.093421 | 0.233164 | 0.267754 | 0.001744 | 0.001538 | 0.001474 |
| map_version.test | RUN | 0.105854 | 0.249012 | 0.295510 | 0.001744 | 0.001758 | 0.001397 |
| set_version.test | RUN | 0.095171 | 0.247052 | 0.260265 | 0.001918 | 0.001754 | 0.001404 |
| bind_version.test | RUN | 0.100875 | 0.247609 | 0.298922 | 0.001340 | 0.001766 | 0.001310 |
| integer_sequence_version.test | RUN | 0.085594 | 0.231873 | 0.250787 | 0.001619 | 0.001496 | 0.001648 |
| tuple_version.test | RUN | 0.095441 | 0.268423 | 0.206133 | 0.001324 | 0.001894 | 0.001302 |
| mpl_version.test | RUN | 0.083282 | 0.209511 | 0.252212 | 0.001261 | 0.001432 | 0.001217 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.051× | 1.068×, 1.033× | 1.003× |
| clang | 1.123× | 1.126×, 1.119× | 0.996× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52977589836).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.000824s | 0.000868s | 0.000864s | byte equality observed |
| bind_version.test | 10 | 0.000852s | 0.000886s | 0.000882s | byte equality observed |
| construct_from_tuple.test | 10 | 0.000858s | 0.000880s | 0.000859s | byte equality observed |
| function_version.test | 10 | 0.000838s | 0.000871s | 0.000864s | byte equality observed |
| integer_sequence.test | 10 | 0.000820s | 0.000883s | 0.000864s | byte equality observed |
| integer_sequence_version.test | 10 | 0.000832s | 0.000889s | 0.000843s | byte equality observed |
| integral.test | 10 | 0.000817s | 0.000901s | 0.000853s | byte equality observed |
| integral_version.test | 10 | 0.000820s | 0.000933s | 0.000856s | byte equality observed |
| list_version.test | 10 | 0.000823s | 0.000887s | 0.000855s | byte equality observed |
| map_version.test | 10 | 0.000835s | 0.000887s | 0.000847s | byte equality observed |
| mp11_version.test | 10 | 0.000869s | 0.000895s | 0.000838s | byte equality observed |
| mp_all.test | 10 | 0.000868s | 0.000884s | 0.000868s | byte equality observed |
| mp_all_2.test | 10 | 0.000864s | 0.000896s | 0.000857s | byte equality observed |
| mp_all_of.test | 10 | 0.000851s | 0.000893s | 0.000852s | byte equality observed |
| mp_all_of_q.test | 10 | 0.000870s | 0.000904s | 0.000855s | byte equality observed |
| mp_and.test | 10 | 0.000857s | 0.000890s | 0.000843s | byte equality observed |
| mp_any.test | 10 | 0.000872s | 0.000911s | 0.000867s | byte equality observed |
| mp_any_2.test | 10 | 0.000858s | 0.000916s | 0.000860s | byte equality observed |
| mp_any_of.test | 10 | 0.000851s | 0.000916s | 0.000868s | byte equality observed |
| mp_any_of_q.test | 10 | 0.000861s | 0.000915s | 0.000854s | byte equality observed |
| mp_append.test | 10 | 0.000862s | 0.000931s | 0.000863s | byte equality observed |
| mp_append_2.test | 10 | 0.000878s | 0.000918s | 0.000846s | byte equality observed |
| mp_append_3.test | 10 | 0.000412s | 0.000421s | 0.000820s | byte equality observed |
| mp_append_sf.test | 10 | 0.000876s | 0.000915s | 0.000854s | byte equality observed |
| mp_apply_q.test | 10 | 0.000848s | 0.000910s | 0.000849s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.000860s | 0.000912s | 0.000876s | byte equality observed |
| mp_assign.test | 10 | 0.000859s | 0.000927s | 0.000839s | byte equality observed |
| mp_assign_2.test | 10 | 0.000414s | 0.000427s | 0.000828s | byte equality observed |
| mp_at.test | 10 | 0.000857s | 0.000933s | 0.000843s | byte equality observed |
| mp_at_2.test | 10 | 0.000397s | 0.000431s | 0.000812s | byte equality observed |
| mp_at_sf.test | 10 | 0.000840s | 0.000917s | 0.000833s | byte equality observed |
| mp_back.test | 10 | 0.000852s | 0.000927s | 0.000820s | byte equality observed |
| mp_back_2.test | 10 | 0.000406s | 0.000432s | 0.000817s | byte equality observed |
| mp_bind.test | 10 | 0.000854s | 0.000923s | 0.000834s | byte equality observed |
| mp_bind_back.test | 10 | 0.000857s | 0.000900s | 0.000857s | byte equality observed |
| mp_bind_front.test | 10 | 0.000867s | 0.000914s | 0.000860s | byte equality observed |
| mp_bind_q.test | 10 | 0.000892s | 0.000926s | 0.000891s | byte equality observed |
| mp_clear.test | 10 | 0.000870s | 0.000908s | 0.000872s | byte equality observed |
| mp_clear_2.test | 10 | 0.000406s | 0.000432s | 0.000864s | byte equality observed |
| mp_compose.test | 10 | 0.000871s | 0.000913s | 0.000877s | byte equality observed |
| mp_cond.test | 10 | 0.000867s | 0.000913s | 0.000880s | byte equality observed |
| mp_cond_sf.test | 10 | 0.000862s | 0.000911s | 0.000879s | byte equality observed |
| mp_contains.test | 10 | 0.000865s | 0.000926s | 0.000856s | byte equality observed |
| mp_copy_if.test | 10 | 0.000857s | 0.000924s | 0.000875s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.000861s | 0.000935s | 0.000880s | byte equality observed |
| mp_count.test | 10 | 0.000855s | 0.000890s | 0.000896s | byte equality observed |
| mp_count_if.test | 10 | 0.000875s | 0.000915s | 0.000869s | byte equality observed |
| mp_count_if_q.test | 10 | 0.000849s | 0.000921s | 0.000876s | byte equality observed |
| mp_defer.test | 10 | 0.000889s | 0.000892s | 0.000870s | byte equality observed |
| mp_drop.test | 10 | 0.000848s | 0.000906s | 0.000855s | byte equality observed |
| mp_drop_2.test | 10 | 0.000410s | 0.000435s | 0.000850s | byte equality observed |
| mp_empty.test | 10 | 0.000866s | 0.000922s | 0.000863s | byte equality observed |
| mp_empty_2.test | 10 | 0.000403s | 0.000428s | 0.000856s | byte equality observed |
| mp_erase.test | 10 | 0.000872s | 0.000930s | 0.000872s | byte equality observed |
| mp_erase_2.test | 10 | 0.000408s | 0.000430s | 0.000850s | byte equality observed |
| mp_eval_if.test | 10 | 0.000843s | 0.000912s | 0.000872s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.000864s | 0.000920s | 0.000865s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.000842s | 0.000902s | 0.000880s | byte equality observed |
| mp_eval_or.test | 10 | 0.000845s | 0.000902s | 0.000858s | byte equality observed |
| mp_fill.test | 10 | 0.000852s | 0.000912s | 0.000859s | byte equality observed |
| mp_fill_2.test | 10 | 0.000400s | 0.000430s | 0.000824s | byte equality observed |
| mp_filter.test | 10 | 0.000869s | 0.000895s | 0.000862s | byte equality observed |
| mp_find.test | 10 | 0.000855s | 0.000902s | 0.000850s | byte equality observed |
| mp_find_if.test | 10 | 0.000841s | 0.000906s | 0.000845s | byte equality observed |
| mp_find_if_q.test | 10 | 0.000867s | 0.000923s | 0.000835s | byte equality observed |
| mp_flatten.test | 10 | 0.000847s | 0.000926s | 0.000881s | byte equality observed |
| mp_fold.test | 10 | 0.000889s | 0.000911s | 0.000865s | byte equality observed |
| mp_fold_q.test | 10 | 0.000842s | 0.000898s | 0.000871s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.000847s | 0.000909s | 0.000882s | byte equality observed |
| mp_for_each.test | 10 | 0.000833s | 0.000912s | 0.000887s | byte equality observed |
| mp_from_sequence.test | 10 | 0.000861s | 0.000917s | 0.000895s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.000848s | 0.000919s | 0.000889s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.000862s | 0.000949s | 0.000890s | byte equality observed |
| mp_front.test | 10 | 0.000857s | 0.000918s | 0.000893s | byte equality observed |
| mp_front_2.test | 10 | 0.000402s | 0.000436s | 0.000866s | byte equality observed |
| mp_identity.test | 10 | 0.000840s | 0.000912s | 0.000901s | byte equality observed |
| mp_if.test | 10 | 0.000848s | 0.000912s | 0.000860s | byte equality observed |
| mp_if_sf.test | 10 | 0.000857s | 0.000923s | 0.000888s | byte equality observed |
| mp_inherit.test | 10 | 0.000840s | 0.000926s | 0.000910s | byte equality observed |
| mp_insert.test | 10 | 0.000881s | 0.000924s | 0.000873s | byte equality observed |
| mp_insert_2.test | 10 | 0.000415s | 0.000430s | 0.000850s | byte equality observed |
| mp_intersperse.test | 10 | 0.000856s | 0.000937s | 0.000863s | byte equality observed |
| mp_invoke_q.test | 10 | 0.000850s | 0.000913s | 0.000886s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.000849s | 0.000921s | 0.000870s | byte equality observed |
| mp_iota.test | 10 | 0.000861s | 0.000927s | 0.000877s | byte equality observed |
| mp_iota_2.test | 10 | 0.000876s | 0.000923s | 0.000893s | byte equality observed |
| mp_is_list.test | 10 | 0.000848s | 0.000898s | 0.000883s | byte equality observed |
| mp_is_map.test | 10 | 0.000850s | 0.000932s | 0.000876s | byte equality observed |
| mp_is_set.test | 10 | 0.000877s | 0.000923s | 0.000895s | byte equality observed |
| mp_is_value_list.test | 10 | 0.000858s | 0.000888s | 0.000881s | byte equality observed |
| mp_iterate.test | 10 | 0.000855s | 0.000945s | 0.000919s | byte equality observed |
| mp_join.test | 10 | 0.000860s | 0.000921s | 0.000886s | byte equality observed |
| mp_lambda.test | 10 | 0.000878s | 0.000944s | 0.000891s | byte equality observed |
| mp_less.test | 10 | 0.000857s | 0.000937s | 0.000889s | byte equality observed |
| mp_list_c.test | 10 | 0.000873s | 0.000921s | 0.000898s | byte equality observed |
| mp_list_v.test | 10 | 0.000400s | 0.000440s | 0.000891s | byte equality observed |
| mp_map_contains.test | 10 | 0.000863s | 0.000935s | 0.000892s | byte equality observed |
| mp_map_erase.test | 10 | 0.000844s | 0.000939s | 0.000901s | byte equality observed |
| mp_map_find.test | 10 | 0.000846s | 0.000896s | 0.000892s | byte equality observed |
| mp_map_find_2.test | 10 | 0.000844s | 0.000920s | 0.000915s | byte equality observed |
| mp_map_find_3.test | 10 | 0.000839s | 0.000905s | 0.000882s | byte equality observed |
| mp_map_find_4.test | 10 | 0.000845s | 0.000902s | 0.000894s | byte equality observed |
| mp_map_insert.test | 10 | 0.000861s | 0.000938s | 0.000908s | byte equality observed |
| mp_map_keys.test | 10 | 0.000849s | 0.000920s | 0.000887s | byte equality observed |
| mp_map_replace.test | 10 | 0.000865s | 0.000931s | 0.000892s | byte equality observed |
| mp_map_update.test | 10 | 0.000906s | 0.000939s | 0.000907s | byte equality observed |
| mp_map_update_q.test | 10 | 0.000861s | 0.000931s | 0.000901s | byte equality observed |
| mp_max.test | 10 | 0.000850s | 0.000917s | 0.000888s | byte equality observed |
| mp_max_element.test | 10 | 0.000847s | 0.000930s | 0.000868s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000412s | 0.000429s | 0.000856s | byte equality observed |
| mp_max_element_q.test | 10 | 0.000865s | 0.000926s | 0.000868s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000400s | 0.000423s | 0.000838s | byte equality observed |
| mp_min.test | 10 | 0.000836s | 0.000917s | 0.000863s | byte equality observed |
| mp_min_element.test | 10 | 0.000856s | 0.000926s | 0.000855s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000411s | 0.000434s | 0.000840s | byte equality observed |
| mp_min_element_q.test | 10 | 0.000868s | 0.000921s | 0.000854s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000407s | 0.000426s | 0.000857s | byte equality observed |
| mp_none_of.test | 10 | 0.000841s | 0.000916s | 0.000884s | byte equality observed |
| mp_none_of_q.test | 10 | 0.000857s | 0.000913s | 0.000900s | byte equality observed |
| mp_not_fn.test | 10 | 0.000859s | 0.000939s | 0.000915s | byte equality observed |
| mp_nth_element.test | 10 | 0.000851s | 0.000916s | 0.000888s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.000863s | 0.000906s | 0.000903s | byte equality observed |
| mp_or.test | 10 | 0.000868s | 0.000941s | 0.000901s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.000869s | 0.000921s | 0.000879s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.000863s | 0.000914s | 0.000912s | byte equality observed |
| mp_partial_sum.test | 10 | 0.000864s | 0.000931s | 0.000894s | byte equality observed |
| mp_partition.test | 10 | 0.000859s | 0.000945s | 0.000897s | byte equality observed |
| mp_partition_q.test | 10 | 0.000864s | 0.000913s | 0.000906s | byte equality observed |
| mp_plus.test | 10 | 0.000850s | 0.000909s | 0.000909s | byte equality observed |
| mp_pop_back.test | 10 | 0.000886s | 0.000921s | 0.000886s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000405s | 0.000430s | 0.000881s | byte equality observed |
| mp_pop_front.test | 10 | 0.000849s | 0.000911s | 0.000888s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000404s | 0.000433s | 0.000857s | byte equality observed |
| mp_power_set.test | 10 | 0.000847s | 0.000901s | 0.000890s | byte equality observed |
| mp_product.test | 10 | 0.000853s | 0.000922s | 0.000914s | byte equality observed |
| mp_push_back.test | 10 | 0.000867s | 0.000940s | 0.000889s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000400s | 0.000424s | 0.000868s | byte equality observed |
| mp_push_front.test | 10 | 0.000859s | 0.000928s | 0.000866s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000402s | 0.000421s | 0.000843s | byte equality observed |
| mp_quote.test | 10 | 0.000861s | 0.000898s | 0.000878s | byte equality observed |
| mp_quote_trait.test | 10 | 0.000853s | 0.000935s | 0.000888s | byte equality observed |
| mp_remove.test | 10 | 0.000876s | 0.000913s | 0.000876s | byte equality observed |
| mp_remove_if.test | 10 | 0.000852s | 0.000912s | 0.000860s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.000872s | 0.000923s | 0.000874s | byte equality observed |
| mp_rename.test | 10 | 0.000873s | 0.000920s | 0.000883s | byte equality observed |
| mp_rename_2.test | 10 | 0.000407s | 0.000422s | 0.000853s | byte equality observed |
| mp_rename_v.test | 10 | 0.000413s | 0.000424s | 0.000851s | byte equality observed |
| mp_repeat.test | 10 | 0.000874s | 0.000925s | 0.000857s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000407s | 0.000419s | 0.000849s | byte equality observed |
| mp_repeat_3.test | 10 | 0.000858s | 0.000891s | 0.000855s | byte equality observed |
| mp_replace.test | 10 | 0.000846s | 0.000919s | 0.000859s | byte equality observed |
| mp_replace_at.test | 10 | 0.000855s | 0.000923s | 0.000861s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.000853s | 0.000917s | 0.000847s | byte equality observed |
| mp_replace_front.test | 10 | 0.000855s | 0.000937s | 0.000861s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000400s | 0.000430s | 0.000846s | byte equality observed |
| mp_replace_if.test | 10 | 0.000840s | 0.000920s | 0.000865s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.000859s | 0.000908s | 0.000881s | byte equality observed |
| mp_replace_second.test | 10 | 0.000845s | 0.000931s | 0.000860s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000405s | 0.000423s | 0.000849s | byte equality observed |
| mp_replace_third.test | 10 | 0.000847s | 0.000915s | 0.000881s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000404s | 0.000428s | 0.000870s | byte equality observed |
| mp_reverse.test | 10 | 0.000872s | 0.000913s | 0.000880s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.000857s | 0.000925s | 0.000883s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.000834s | 0.000932s | 0.000871s | byte equality observed |
| mp_rotate_left.test | 10 | 0.000859s | 0.000920s | 0.000887s | byte equality observed |
| mp_rotate_right.test | 10 | 0.000855s | 0.000937s | 0.000883s | byte equality observed |
| mp_same.test | 10 | 0.000848s | 0.000900s | 0.000905s | byte equality observed |
| mp_second.test | 10 | 0.000853s | 0.000913s | 0.000894s | byte equality observed |
| mp_second_2.test | 10 | 0.000404s | 0.000432s | 0.000866s | byte equality observed |
| mp_set_contains.test | 10 | 0.000873s | 0.000922s | 0.000879s | byte equality observed |
| mp_set_difference.test | 10 | 0.000846s | 0.000919s | 0.000878s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.000859s | 0.000891s | 0.000883s | byte equality observed |
| mp_set_intersection.test | 10 | 0.000849s | 0.000903s | 0.000914s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.000839s | 0.000894s | 0.000882s | byte equality observed |
| mp_set_push_back.test | 10 | 0.000837s | 0.000892s | 0.000886s | byte equality observed |
| mp_set_push_front.test | 10 | 0.000861s | 0.000916s | 0.000938s | byte equality observed |
| mp_set_union.test | 10 | 0.000843s | 0.000925s | 0.000880s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.000840s | 0.000908s | 0.000898s | byte equality observed |
| mp_similar.test | 10 | 0.000842s | 0.000917s | 0.000913s | byte equality observed |
| mp_size.test | 10 | 0.000844s | 0.000907s | 0.000925s | byte equality observed |
| mp_size_2.test | 10 | 0.000401s | 0.000432s | 0.000864s | byte equality observed |
| mp_slice.test | 10 | 0.000872s | 0.000943s | 0.000903s | byte equality observed |
| mp_slice_2.test | 10 | 0.000398s | 0.000426s | 0.000850s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.000887s | 0.000927s | 0.000868s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.000864s | 0.000925s | 0.000891s | byte equality observed |
| mp_sort.test | 10 | 0.000853s | 0.000906s | 0.000887s | byte equality observed |
| mp_sort_q.test | 10 | 0.000841s | 0.000914s | 0.000893s | byte equality observed |
| mp_split.test | 10 | 0.000865s | 0.000914s | 0.000872s | byte equality observed |
| mp_starts_with.test | 10 | 0.000856s | 0.000939s | 0.000895s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.000855s | 0.000921s | 0.000887s | byte equality observed |
| mp_take.test | 10 | 0.000847s | 0.000931s | 0.000889s | byte equality observed |
| mp_take_2.test | 10 | 0.000399s | 0.000432s | 0.000850s | byte equality observed |
| mp_third.test | 10 | 0.000848s | 0.000911s | 0.000881s | byte equality observed |
| mp_third_2.test | 10 | 0.000400s | 0.000434s | 0.000853s | byte equality observed |
| mp_transform.test | 10 | 0.000867s | 0.000920s | 0.000882s | byte equality observed |
| mp_transform_2.test | 10 | 0.000819s | 0.000875s | 0.000863s | byte equality observed |
| mp_transform_front.test | 10 | 0.000840s | 0.000953s | 0.000860s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000403s | 0.000426s | 0.000856s | byte equality observed |
| mp_transform_if.test | 10 | 0.000861s | 0.000911s | 0.000878s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.000845s | 0.000928s | 0.000888s | byte equality observed |
| mp_transform_q.test | 10 | 0.000869s | 0.000924s | 0.000865s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.000859s | 0.000907s | 0.000895s | byte equality observed |
| mp_transform_second.test | 10 | 0.000851s | 0.000940s | 0.000859s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000404s | 0.000435s | 0.000863s | byte equality observed |
| mp_transform_sf.test | 10 | 0.000836s | 0.000916s | 0.000875s | byte equality observed |
| mp_transform_third.test | 10 | 0.000847s | 0.000918s | 0.000868s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000399s | 0.000432s | 0.000847s | byte equality observed |
| mp_unique.test | 10 | 0.000852s | 0.000915s | 0.000855s | byte equality observed |
| mp_unique_if.test | 10 | 0.000860s | 0.000937s | 0.000879s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.000864s | 0.000930s | 0.000888s | byte equality observed |
| mp_valid.test | 10 | 0.000852s | 0.000884s | 0.000867s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.000850s | 0.000911s | 0.000857s | byte equality observed |
| mp_value.test | 10 | 0.000404s | 0.000428s | 0.000847s | byte equality observed |
| mp_with_index.test | 10 | 0.001215s | 0.001324s | 0.001154s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000393s | 0.000426s | 0.000859s | byte equality observed |
| mpl.test | 10 | 0.000852s | 0.000913s | 0.000876s | byte equality observed |
| mpl_list.test | 10 | 0.000856s | 0.000900s | 0.000887s | byte equality observed |
| mpl_tuple.test | 10 | 0.000843s | 0.000903s | 0.000861s | byte equality observed |
| mpl_version.test | 10 | 0.000856s | 0.000910s | 0.000879s | byte equality observed |
| set_version.test | 10 | 0.000846s | 0.000903s | 0.000874s | byte equality observed |
| tuple_apply.test | 10 | 0.000858s | 0.000913s | 0.000883s | byte equality observed |
| tuple_for_each.test | 10 | 0.000849s | 0.000899s | 0.000879s | byte equality observed |
| tuple_transform.test | 10 | 0.000858s | 0.000900s | 0.000880s | byte equality observed |
| tuple_transform_2.test | 10 | 0.000849s | 0.000895s | 0.000853s | byte equality observed |
| tuple_version.test | 10 | 0.000859s | 0.000914s | 0.000888s | byte equality observed |
| utility_version.test | 10 | 0.000857s | 0.000915s | 0.000864s | byte equality observed |
| version.test | 10 | 0.000856s | 0.000929s | 0.000854s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52977589836).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
