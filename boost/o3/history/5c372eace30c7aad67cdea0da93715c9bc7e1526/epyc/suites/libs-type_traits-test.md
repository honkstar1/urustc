# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.125232 | 0.334423 | 0.497662 | 0.001640 | 0.001653 | 0.001741 |
| type_traits_test.test | RUN | 0.169817 | 0.348876 | 0.525068 | 0.000600 | 0.000630 | 0.001599 |
| type_identity_test.test | RUN | 0.346197 | 1.198396 | 3.018696 | 0.001535 | 0.001890 | 0.001722 |
| tricky_rvalue_test.test | RUN | 0.114608 | 0.273924 | 0.403892 | 0.001594 | 0.001800 | 0.001540 |
| tricky_partial_spec_test.test | RUN | 0.136086 | 0.400497 | 0.621329 | 0.001523 | 0.001619 | 0.001681 |
| tricky_is_enum_test.test | RUN | 0.106502 | 0.251718 | 0.367971 | 0.001468 | 0.001600 | 0.001654 |
| tricky_incomplete_type_test.test | RUN | 0.173009 | 0.391021 | 0.638580 | 0.001525 | 0.001654 | 0.001830 |
| tricky_function_type_test.test | RUN | 0.145493 | 0.428732 | 0.688240 | 0.001752 | 0.001663 | 0.001436 |
| tricky_add_pointer_test.test | RUN | 0.227179 | 0.711963 | 1.669558 | 0.001734 | 0.001900 | 0.001722 |
| tricky_abstract_type_test.test | RUN | 0.112653 | 0.253700 | 0.376541 | 0.001431 | 0.001820 | 0.001468 |
| remove_volatile_test.test | RUN | 0.306847 | 1.036349 | 2.630345 | 0.001670 | 0.001942 | 0.001494 |
| remove_reference_test.test | RUN | 0.314232 | 1.075892 | 2.755202 | 0.001564 | 0.001889 | 0.001706 |
| remove_pointer_test.test | RUN | 0.327719 | 1.120923 | 2.862387 | 0.001682 | 0.001771 | 0.001429 |
| remove_extent_test.test | RUN | 0.318102 | 1.083300 | 2.772277 | 0.001717 | 0.001820 | 0.001562 |
| remove_cv_test.test | RUN | 0.316042 | 1.083773 | 2.718696 | 0.001792 | 0.001682 | 0.001873 |
| remove_cv_ref_test.test | RUN | 0.655225 | 2.594432 | 6.679419 | 0.001515 | 0.001608 | 0.001737 |
| remove_const_test.test | RUN | 0.302746 | 1.011721 | 2.629686 | 0.001685 | 0.001854 | 0.001764 |
| remove_bounds_test.test | RUN | 0.319659 | 1.083585 | 2.746138 | 0.001590 | 0.001463 | 0.001802 |
| remove_all_extents_test.test | RUN | 0.311008 | 1.083326 | 2.612089 | 0.001490 | 0.001728 | 0.001365 |
| rank_test.test | RUN | 0.111390 | 0.260514 | 0.420247 | 0.001352 | 0.001420 | 0.001696 |
| promote_mpl_test.test | RUN | 0.091251 | 0.232430 | 0.293472 | 0.000685 | 0.000719 | 0.001620 |
| promote_enum_test.test | RUN | 0.022463 | 0.056097 | 0.071494 | 0.000633 | 0.000802 | 0.001787 |
| promote_enum_msvc_bug_test.test | RUN | 0.018539 | 0.050868 | 0.058845 | 0.000564 | 0.000770 | 0.001715 |
| promote_basic_test.test | RUN | 0.024140 | 0.067763 | 0.075387 | 0.000642 | 0.000698 | 0.001722 |
| negation_test.test | RUN | 0.106799 | 0.236350 | 0.368176 | 0.001414 | 0.001546 | 0.001602 |
| mpl_interop_test3.test | RUN | 0.084671 | 0.223031 | 0.242917 | 0.000607 | 0.000590 | 0.001467 |
| mpl_interop_test2.test | RUN | 0.031232 | 0.065851 | 0.073952 | 0.000590 | 0.000753 | 0.001558 |
| mpl_interop_test1.test | RUN | 0.016832 | 0.047284 | 0.047588 | 0.000579 | 0.000947 | 0.001730 |
| make_void_test.test | RUN | 0.112866 | 0.270923 | 0.387200 | 0.001719 | 0.001611 | 0.001879 |
| make_unsigned_test.test | RUN | 0.136635 | 0.349166 | 0.596043 | 0.001335 | 0.001580 | 0.001426 |
| make_signed_test.test | RUN | 0.131597 | 0.342904 | 0.546344 | 0.001685 | 0.001451 | 0.001519 |
| is_volatile_test.test | RUN | 0.119215 | 0.294660 | 0.443633 | 0.001288 | 0.001846 | 0.001722 |
| is_void_test.test | RUN | 0.112543 | 0.276575 | 0.391759 | 0.001744 | 0.001555 | 0.001719 |
| is_virtual_base_of_test.test | RUN | 0.129909 | 0.350760 | 0.598010 | 0.001524 | 0.004316 | 0.001358 |
| is_unsigned_test.test | RUN | 0.113942 | 0.258042 | 0.454803 | 0.001585 | 0.001692 | 0.001273 |
| is_unscoped_enum_test.test | RUN | 0.109518 | 0.269967 | 0.337915 | 0.001289 | 0.001850 | 0.001455 |
| is_union_test.test | RUN | 0.123238 | 0.335141 | 0.535990 | 0.001664 | 0.001627 | 0.001542 |
| is_unbounded_array_test.test | RUN | 0.111929 | 0.280806 | 0.421777 | 0.001627 | 0.001851 | 0.001645 |
| is_trivially_copyable_test.test | RUN | 0.180983 | 0.595831 | 1.087737 | 0.001345 | 0.001631 | 0.001692 |
| is_swappable_test.test | RUN | 0.151341 | 0.443233 | 0.836627 | 0.001590 | 0.001727 | 0.001742 |
| is_stateless_test.test | RUN | 0.172845 | 0.497273 | 0.903349 | 0.001492 | 0.001784 | 0.001531 |
| is_signed_test.test | RUN | 0.115227 | 0.289343 | 0.456643 | 0.001593 | 0.001736 | 0.001585 |
| is_scoped_enum_test.test | RUN | 0.113375 | 0.287874 | 0.350964 | 0.001591 | 0.001753 | 0.001541 |
| is_scalar_test.test | RUN | 0.148779 | 0.489788 | 0.819780 | 0.001585 | 0.001632 | 0.001630 |
| is_same_test.test | RUN | 0.112448 | 0.295401 | 0.379419 | 0.001521 | 0.001836 | 0.001776 |
| is_rvalue_reference_test.test | RUN | 0.117993 | 0.310459 | 0.457203 | 0.001528 | 0.001870 | 0.001456 |
| is_reference_test.test | RUN | 0.119667 | 0.318149 | 0.496114 | 0.001476 | 0.001684 | 0.001627 |
| is_polymorphic_test.test | RUN | 0.121196 | 0.344458 | 0.498743 | 0.001459 | 0.001682 | 0.001751 |
| is_pointer_test.test | RUN | 0.120486 | 0.313414 | 0.514581 | 0.001487 | 0.001690 | 0.001514 |
| is_pod_test.test | RUN | 0.156951 | 0.541544 | 0.947038 | 0.001460 | 0.001871 | 0.001723 |
| is_object_test.test | RUN | 0.110233 | 0.259964 | 0.398167 | 0.001567 | 0.001888 | 0.001582 |
| is_nothrow_swappable_test.test | RUN | 0.161278 | 0.488492 | 0.868231 | 0.001545 | 0.001759 | 0.001793 |
| is_nothrow_move_constructible_test.test | RUN | 0.152989 | 0.502577 | 0.930766 | 0.001681 | 0.001552 | 0.001379 |
| is_nothrow_move_assignable_test.test | RUN | 0.156560 | 0.504578 | 0.936213 | 0.001463 | 0.001585 | 0.001313 |
| is_noncopyable_test.test | RUN | 0.110137 | 0.263000 | 0.375905 | 0.001436 | 0.001690 | 0.001584 |
| is_member_pointer_test.test | RUN | 0.110842 | 0.271702 | 0.387177 | 0.001510 | 0.001780 | 0.001866 |
| is_member_obj_test.test | RUN | 0.112188 | 0.285859 | 0.432196 | 0.001630 | 0.001721 | 0.001559 |
| is_member_func_test.test | RUN | 0.118184 | 0.304169 | 0.443005 | 0.001485 | 0.001840 | 0.001363 |
| is_lvalue_reference_test.test | RUN | 0.121326 | 0.312200 | 0.498528 | 0.001519 | 0.001878 | 0.001541 |
| is_list_constructible_test.test | RUN | 0.134753 | 0.358319 | 0.530872 | 0.001490 | 0.001922 | 0.001793 |
| is_integral_test.test | RUN | 0.144396 | 0.456026 | 0.795123 | 0.001557 | 0.001787 | 0.001594 |
| is_fundamental_test.test | RUN | 0.145713 | 0.455270 | 0.821488 | 0.001472 | 0.001931 | 0.001630 |
| is_function_test.test | RUN | 0.115754 | 0.294598 | 0.419378 | 0.001466 | 0.001754 | 0.001789 |
| is_floating_point_test.test | RUN | 0.121101 | 0.320717 | 0.477263 | 0.001517 | 0.001908 | 0.001493 |
| is_float_test.test | RUN | 0.120430 | 0.323963 | 0.494702 | 0.001644 | 0.001628 | 0.001410 |
| is_final_test.test | RUN | 0.119179 | 0.315509 | 0.520146 | 0.001456 | 0.001456 | 0.001715 |
| is_enum_test.test | RUN | 0.109680 | 0.274202 | 0.374284 | 0.001472 | 0.001750 | 0.001779 |
| is_empty_test.test | RUN | 0.118918 | 0.301473 | 0.467030 | 0.001600 | 0.001958 | 0.001550 |
| is_detected_test.test | RUN | 0.106278 | 0.258534 | 0.327882 | 0.001244 | 0.001825 | 0.001782 |
| is_detected_exact_test.test | RUN | 0.105523 | 0.251851 | 0.353920 | 0.001769 | 0.001955 | 0.001705 |
| is_destructible_test.test | RUN | 0.155252 | 0.516265 | 0.890399 | 0.001570 | 0.001838 | 0.001411 |
| is_default_constr_test.test | RUN | 0.156759 | 0.549271 | 0.913886 | 0.001485 | 0.001823 | 0.001624 |
| is_copy_constructible_test.test | RUN | 0.166806 | 0.554796 | 0.958172 | 0.001581 | 0.001705 | 0.001623 |
| is_copy_assignable_test.test | RUN | 0.166430 | 0.560710 | 0.953188 | 0.001614 | 0.001415 | 0.001821 |
| is_convertible_test.test | RUN | 0.160822 | 0.487729 | 0.781097 | 0.001574 | 0.001758 | 0.001543 |
| is_constructible_test.test | RUN | 0.131442 | 0.330075 | 0.511099 | 0.001540 | 0.001596 | 0.001789 |
| is_const_test.test | RUN | 0.111372 | 0.294785 | 0.432156 | 0.001523 | 0.001825 | 0.001638 |
| is_compound_test.test | RUN | 0.107800 | 0.267574 | 0.377156 | 0.001563 | 0.001852 | 0.001588 |
| is_complex_test.test | RUN | 0.143957 | 0.341323 | 0.512527 | 0.001466 | 0.001806 | 0.001808 |
| is_complete_test.test | RUN | 0.131429 | 0.350477 | 0.556017 | 0.001594 | 0.001852 | 0.001405 |
| is_class_test.test | RUN | 0.119912 | 0.313669 | 0.496404 | 0.001391 | 0.001737 | 0.001554 |
| is_bounded_array_test.test | RUN | 0.111317 | 0.274453 | 0.435867 | 0.001528 | 0.001925 | 0.001300 |
| is_base_of_test.test | RUN | 0.120628 | 0.309916 | 0.468887 | 0.001762 | 0.001733 | 0.001760 |
| is_base_and_derived_test.test | RUN | 0.116598 | 0.304653 | 0.476387 | 0.001396 | 0.001731 | 0.001595 |
| is_assignable_test.test | RUN | 0.141587 | 0.423865 | 0.720799 | 0.001614 | 0.001879 | 0.001836 |
| is_array_test.test | RUN | 0.114208 | 0.299744 | 0.435017 | 0.001470 | 0.001511 | 0.001620 |
| is_arithmetic_test.test | RUN | 0.144225 | 0.436208 | 0.719903 | 0.001559 | 0.001970 | 0.001749 |
| is_abstract_test.test | RUN | 0.267423 | 1.273350 | 2.562957 | 0.001580 | 0.001608 | 0.001734 |
| integral_constant_test.test | RUN | 0.017081 | 0.051449 | 0.053593 | 0.000758 | 0.000592 | 0.002466 |
| has_virtual_destructor_test.test | RUN | 0.127959 | 0.356452 | 0.523840 | 0.001707 | 0.002006 | 0.001723 |
| has_unary_plus_test.test | RUN | 0.239059 | 1.331289 | 2.014132 | 0.001811 | 0.001706 | 0.001842 |
| has_unary_minus_test.test | RUN | 0.236815 | 1.285668 | 1.927663 | 0.001406 | 0.001770 | 0.001812 |
| has_trivial_move_constructor_test.test | RUN | 0.166332 | 0.534101 | 0.980612 | 0.001520 | 0.001787 | 0.001846 |
| has_trivial_move_assign_test.test | RUN | 0.164185 | 0.491124 | 0.884110 | 0.001721 | 0.001578 | 0.001894 |
| has_trivial_destructor_test.test | RUN | 0.162526 | 0.499555 | 0.959390 | 0.001860 | 0.001723 | 0.001718 |
| has_trivial_copy_test.test | RUN | 0.165614 | 0.590939 | 0.979376 | 0.001551 | 0.001780 | 0.001756 |
| has_trivial_constr_test.test | RUN | 0.168269 | 0.566167 | 0.989561 | 0.001490 | 0.001985 | 0.001878 |
| has_trivial_assign_test.test | RUN | 0.166556 | 0.574324 | 0.968879 | 0.001542 | 0.001984 | 0.001913 |
| has_right_shift_test.test | RUN | 0.256249 | 1.037890 | 2.140894 | 0.001412 | 0.001477 | 0.001760 |
| has_right_shift_assign_test.test | RUN | 0.240792 | 0.950450 | 2.000860 | 0.001578 | 0.001935 | 0.001705 |
| has_prefix_classes3_test.test | RUN | 0.174381 | 0.568707 | 1.001751 | 0.001713 | 0.001641 | 0.001852 |
| has_prefix_classes2_test.test | RUN | 0.172669 | 0.514062 | 0.983742 | 0.001586 | 0.001522 | 0.001861 |
| has_prefix_classes1_test.test | RUN | 0.177087 | 0.521554 | 0.942284 | 0.001665 | 0.001888 | 0.001861 |
| has_prefix_classes0_test.test | RUN | 0.176522 | 0.559295 | 1.029112 | 0.001337 | 0.001712 | 0.001595 |
| has_pre_increment_test.test | RUN | 0.237992 | 1.276398 | 1.961745 | 0.001651 | 0.001718 | 0.001534 |
| has_pre_decrement_test.test | RUN | 0.238155 | 1.273279 | 1.947168 | 0.001474 | 0.001938 | 0.001881 |
| has_postfix_classes3_test.test | RUN | 0.181049 | 0.558879 | 1.078297 | 0.001482 | 0.001703 | 0.002024 |
| has_postfix_classes2_test.test | RUN | 0.180852 | 0.519211 | 1.019217 | 0.001502 | 0.001495 | 0.001485 |
| has_postfix_classes1_test.test | RUN | 0.178876 | 0.568737 | 1.028374 | 0.001713 | 0.001764 | 0.001802 |
| has_postfix_classes0_test.test | RUN | 0.177897 | 0.567004 | 1.079001 | 0.001586 | 0.001953 | 0.001776 |
| has_post_increment_test.test | RUN | 0.246324 | 1.352573 | 2.008435 | 0.001488 | 0.001788 | 0.001903 |
| has_post_decrement_test.test | RUN | 0.244910 | 1.346055 | 2.015442 | 0.001441 | 0.001465 | 0.001812 |
| has_plus_test.test | RUN | 0.250088 | 0.917287 | 1.972599 | 0.001724 | 0.001727 | 0.001906 |
| has_plus_assign_test.test | RUN | 0.254866 | 0.955119 | 2.007296 | 0.001577 | 0.001730 | 0.001749 |
| has_operator_new_test.test | RUN | 0.161716 | 0.501781 | 0.891976 | 0.001790 | 0.001858 | 0.001538 |
| has_nothrow_destructor_test.test | RUN | 0.167547 | 0.566875 | 0.965415 | 0.001549 | 0.001559 | 0.001624 |
| has_nothrow_copy_test.test | RUN | 0.161040 | 0.510832 | 0.913871 | 0.001637 | 0.001354 | 0.001840 |
| has_nothrow_constr_test.test | RUN | 0.156329 | 0.514830 | 0.947587 | 0.001560 | 0.001738 | 0.001524 |
| has_nothrow_assign_test.test | RUN | 0.158967 | 0.499213 | 0.929387 | 0.001820 | 0.001909 | 0.001902 |
| has_not_equal_to_test.test | RUN | 0.251165 | 1.255910 | 1.996812 | 0.001771 | 0.001561 | 0.001831 |
| has_negate_test.test | RUN | 0.234020 | 0.931737 | 1.979453 | 0.001728 | 0.001768 | 0.001840 |
| has_multiplies_test.test | RUN | 0.243933 | 0.990708 | 2.007853 | 0.001511 | 0.001786 | 0.001574 |
| has_multiplies_assign_test.test | RUN | 0.241011 | 0.971993 | 1.962150 | 0.001816 | 0.001923 | 0.001528 |
| has_modulus_test.test | RUN | 0.243804 | 0.955770 | 1.952994 | 0.001743 | 0.001652 | 0.001799 |
| has_modulus_assign_test.test | RUN | 0.244175 | 0.993288 | 1.949990 | 0.001607 | 0.001791 | 0.001752 |
| has_minus_test.test | RUN | 0.250147 | 0.973547 | 2.018949 | 0.001596 | 0.001763 | 0.001755 |
| has_minus_assign_test.test | RUN | 0.251003 | 0.953378 | 2.055797 | 0.001770 | 0.001850 | 0.001888 |
| has_logical_or_test.test | RUN | 0.246358 | 0.977471 | 1.940656 | 0.001710 | 0.001709 | 0.001856 |
| has_logical_not_test.test | RUN | 0.237473 | 0.962882 | 1.900071 | 0.001634 | 0.001658 | 0.001672 |
| has_logical_and_test.test | RUN | 0.247848 | 0.957420 | 1.963030 | 0.001474 | 0.001883 | 0.001795 |
| has_less_test.test | RUN | 0.253293 | 1.225282 | 1.963190 | 0.001573 | 0.001797 | 0.001875 |
| has_less_equal_test.test | RUN | 0.242253 | 1.348915 | 1.966966 | 0.001561 | 0.001584 | 0.001782 |
| has_left_shift_test.test | RUN | 0.270811 | 1.256746 | 2.461983 | 0.001549 | 0.001629 | 0.001590 |
| has_left_shift_assign_test.test | RUN | 0.243922 | 0.983593 | 1.937569 | 0.001320 | 0.001706 | 0.001574 |
| has_greater_test.test | RUN | 0.250585 | 1.296508 | 1.990037 | 0.001585 | 0.001934 | 0.001883 |
| has_greater_equal_test.test | RUN | 0.245125 | 1.306719 | 2.002408 | 0.001598 | 0.001734 | 0.001697 |
| has_equal_to_test.test | RUN | 0.245381 | 1.318603 | 1.974408 | 0.001609 | 0.001546 | 0.001789 |
| has_divides_test.test | RUN | 0.241298 | 0.951060 | 2.006535 | 0.001402 | 0.001836 | 0.001492 |
| has_divides_assign_test.test | RUN | 0.247540 | 0.968390 | 1.977526 | 0.001662 | 0.001831 | 0.001633 |
| has_dereference_test.test | RUN | 0.238459 | 0.937284 | 1.887653 | 0.001580 | 0.001847 | 0.001902 |
| has_complement_test.test | RUN | 0.239476 | 1.296984 | 1.937345 | 0.001637 | 0.001826 | 0.001707 |
| has_bit_xor_test.test | RUN | 0.238943 | 0.950842 | 2.009173 | 0.001296 | 0.001840 | 0.001369 |
| has_bit_xor_assign_test.test | RUN | 0.249871 | 0.979443 | 2.000117 | 0.001722 | 0.001631 | 0.001801 |
| has_bit_or_test.test | RUN | 0.245807 | 0.952144 | 1.963023 | 0.001759 | 0.001836 | 0.001868 |
| has_bit_or_assign_test.test | RUN | 0.244118 | 0.982024 | 2.042479 | 0.001698 | 0.001745 | 0.001603 |
| has_bit_and_test.test | RUN | 0.242489 | 0.967144 | 1.971326 | 0.001366 | 0.001914 | 0.001295 |
| has_bit_and_assign_test.test | RUN | 0.248560 | 0.932832 | 1.950889 | 0.001544 | 0.001662 | 0.001855 |
| has_binary_classes9_test.test | RUN | 0.263466 | 1.113726 | 2.167639 | 0.001722 | 0.001668 | 0.001793 |
| has_binary_classes8_test.test | RUN | 0.262047 | 1.138300 | 2.139512 | 0.001421 | 0.001872 | 0.001596 |
| has_binary_classes7_test.test | RUN | 0.263308 | 1.068836 | 2.192399 | 0.001666 | 0.001608 | 0.001262 |
| has_binary_classes6_test.test | RUN | 0.263080 | 1.067946 | 2.195290 | 0.001742 | 0.001667 | 0.001778 |
| has_binary_classes5_test.test | RUN | 0.263256 | 1.127605 | 2.152841 | 0.001677 | 0.001650 | 0.001806 |
| has_binary_classes4_test.test | RUN | 0.260254 | 1.131060 | 2.222950 | 0.001652 | 0.001896 | 0.001693 |
| has_binary_classes3_test.test | RUN | 0.265122 | 1.147485 | 2.222498 | 0.001328 | 0.001728 | 0.001385 |
| has_binary_classes2_test.test | RUN | 0.266917 | 1.133553 | 2.135466 | 0.001679 | 0.001867 | 0.001535 |
| has_binary_classes1_test.test | RUN | 0.267160 | 1.122123 | 2.203994 | 0.001747 | 0.001861 | 0.001579 |
| has_binary_classes0_test.test | RUN | 0.259281 | 1.164167 | 2.193663 | 0.001596 | 0.001454 | 0.001734 |
| function_traits_test.test | RUN | 0.123604 | 0.292605 | 0.473462 | 0.001512 | 0.001564 | 0.001786 |
| floating_point_promotion_test.test | RUN | 0.115228 | 0.300547 | 0.441382 | 0.001614 | 0.001599 | 0.001643 |
| extent_test.test | RUN | 0.120774 | 0.293453 | 0.406216 | 0.001596 | 0.001500 | 0.001668 |
| enable_if_test.test | RUN | 0.108691 | 0.234331 | 0.363424 | 0.001511 | 0.001505 | 0.001572 |
| disjunction_test.test | RUN | 0.110563 | 0.257014 | 0.365263 | 0.001629 | 0.001790 | 0.001680 |
| detected_test.test | RUN | 0.106939 | 0.242190 | 0.335930 | 0.001740 | 0.001951 | 0.001794 |
| detected_or_test.test | RUN | 0.112049 | 0.264000 | 0.396164 | 0.001673 | 0.001643 | 0.001650 |
| decay_test.test | RUN | 0.298258 | 1.018949 | 2.292879 | 0.001501 | 0.001721 | 0.001516 |
| cxx14_aliases_test.test | RUN | 0.173586 | 0.372845 | 0.628292 | 0.001808 | 0.001726 | 0.001722 |
| copy_reference_test.test | RUN | 0.113510 | 0.251654 | 0.352569 | 0.001596 | 0.001754 | 0.001724 |
| copy_cv_test.test | RUN | 0.114589 | 0.276876 | 0.372935 | 0.001727 | 0.001704 | 0.001632 |
| copy_cv_ref_test.test | RUN | 0.161343 | 0.454065 | 0.922800 | 0.001668 | 0.001586 | 0.001723 |
| conjunction_test.test | RUN | 0.112554 | 0.266430 | 0.386605 | 0.001672 | 0.001718 | 0.001611 |
| conditional_test.test | RUN | 0.111220 | 0.263321 | 0.377294 | 0.001338 | 0.001628 | 0.001691 |
| common_type_test.test | RUN | 0.158316 | 0.394718 | 0.735530 | 0.001724 | 0.001482 | 0.001570 |
| common_type_sfinae_test.test | RUN | 0.107381 | 0.243693 | 0.356617 | 0.001742 | 0.001608 | 0.001556 |
| common_type_sfinae2_test.test | RUN | 0.109425 | 0.264461 | 0.388939 | 0.001311 | 0.001853 | 0.001216 |
| common_type_6_test.test | RUN | 0.113951 | 0.265328 | 0.386467 | 0.001472 | 0.001523 | 0.001493 |
| common_type_5_test.test | RUN | 0.116136 | 0.264742 | 0.372084 | 0.001614 | 0.001811 | 0.001415 |
| common_type_4_test.test | RUN | 0.121786 | 0.290912 | 0.443316 | 0.001467 | 0.001592 | 0.001640 |
| common_type_3_test.test | RUN | 0.105168 | 0.251418 | 0.332289 | 0.001519 | 0.001517 | 0.001227 |
| common_type_2_test.test | RUN | 0.145267 | 0.393732 | 0.708969 | 0.001488 | 0.001848 | 0.001512 |
| alignment_of_test.test | RUN | 0.117045 | 0.313350 | 0.465651 | 0.001740 | 0.001791 | 0.001549 |
| alignment_of_a2_test.test | RUN | 0.120343 | 0.311650 | 0.466252 | 0.001620 | 0.001483 | 0.001466 |
| aligned_storage_test.test | RUN | 0.121821 | 0.311384 | 0.429074 | 0.001600 | 0.001652 | 0.001528 |
| aligned_storage_empy_test.test | RUN | 0.140153 | 0.355988 | 0.546888 | 0.001576 | 0.001826 | 0.001549 |
| aligned_storage_a2_test.test | RUN | 0.122042 | 0.304577 | 0.422507 | 0.002029 | 0.002100 | 0.001686 |
| add_volatile_test.test | RUN | 0.282179 | 0.911086 | 2.206634 | 0.001777 | 0.001693 | 0.001602 |
| add_rvalue_reference_test.test | RUN | 0.314601 | 1.004755 | 2.476298 | 0.001641 | 0.001662 | 0.001595 |
| add_reference_test.test | RUN | 0.302643 | 0.988945 | 2.445221 | 0.001536 | 0.001928 | 0.001930 |
| add_pointer_test.test | RUN | 0.197222 | 0.571560 | 1.269473 | 0.001579 | 0.001866 | 0.001657 |
| add_lvalue_reference_test.test | RUN | 0.299935 | 0.992509 | 2.431163 | 0.001752 | 0.001672 | 0.001857 |
| add_cv_test.test | RUN | 0.288344 | 0.966609 | 2.312520 | 0.001533 | 0.001802 | 0.001537 |
| add_const_test.test | RUN | 0.285186 | 0.927468 | 2.322750 | 0.001577 | 0.001538 | 0.001740 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.107706 | 0.252502 | 0.339659 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.109680 | 0.251915 | 0.356818 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.110436 | 0.235100 | 0.337578 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.130740 | 0.234709 | 0.292752 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.112742 | 0.242004 | 0.325754 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.109390 | 0.231854 | 0.294098 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.107811 | 0.237193 | 0.329238 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.109346 | 0.228829 | 0.332359 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.105627 | 0.234874 | 0.334117 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.108073 | 0.229971 | 0.325204 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.106939 | 0.236126 | 0.332127 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.108541 | 0.236353 | 0.326648 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.107314 | 0.235685 | 0.318192 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.104990 | 0.242249 | 0.330871 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.104211 | 0.238786 | 0.323524 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.106918 | 0.236503 | 0.318901 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.106556 | 0.235982 | 0.331014 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.104810 | 0.245987 | 0.339011 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.105619 | 0.243823 | 0.322844 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.105809 | 0.240797 | 0.323144 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.103841 | 0.242474 | 0.337257 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.103994 | 0.239991 | 0.337452 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.168050 | 0.518501 | 0.956190 | 0.001538 | 0.001810 | 0.001646 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.167736 | 0.515320 | 0.901153 | 0.001806 | 0.001714 | 0.001604 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.163400 | 0.509495 | 0.946132 | 0.001585 | 0.001342 | 0.001196 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.160964 | 0.502212 | 0.941074 | 0.001343 | 0.001629 | 0.001164 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.121420 | 0.366065 | 0.589203 | 0.001350 | 0.001280 | 0.001239 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.979× | 0.987×, 0.971× | 1.004× |
| clang | 1.024× | 1.028×, 1.020× | 0.990× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53202787784).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.001153s | 0.001096s | 0.001108s | byte equality observed |
| add_cv_test.test | 10 | 0.001148s | 0.001093s | 0.001070s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.001141s | 0.001122s | 0.001114s | byte equality observed |
| add_pointer_test.test | 10 | 0.001138s | 0.001148s | 0.001106s | byte equality observed |
| add_reference_test.test | 10 | 0.001161s | 0.001120s | 0.001115s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.001143s | 0.001114s | 0.001125s | byte equality observed |
| add_volatile_test.test | 10 | 0.001137s | 0.001130s | 0.001127s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.001244s | 0.001228s | 0.001225s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.001111s | 0.001108s | 0.001130s | byte equality observed |
| aligned_storage_test.test | 10 | 0.001226s | 0.001237s | 0.001247s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.001120s | 0.001057s | 0.001118s | byte equality observed |
| alignment_of_test.test | 10 | 0.001113s | 0.001122s | 0.001140s | byte equality observed |
| common_type_2_test.test | 10 | 0.001129s | 0.001093s | 0.001132s | byte equality observed |
| common_type_3_test.test | 10 | 0.001109s | 0.001119s | 0.001138s | byte equality observed |
| common_type_4_test.test | 10 | 0.001112s | 0.001059s | 0.001126s | byte equality observed |
| common_type_5_test.test | 10 | 0.001127s | 0.001095s | 0.001113s | byte equality observed |
| common_type_6_test.test | 10 | 0.001142s | 0.001087s | 0.001138s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.001111s | 0.001109s | 0.001140s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.001141s | 0.001122s | 0.001104s | byte equality observed |
| common_type_test.test | 10 | 0.001121s | 0.001129s | 0.001135s | byte equality observed |
| conditional_test.test | 10 | 0.001139s | 0.001107s | 0.001107s | byte equality observed |
| conjunction_test.test | 10 | 0.001120s | 0.001129s | 0.001136s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.001135s | 0.001135s | 0.001131s | byte equality observed |
| copy_cv_test.test | 10 | 0.001115s | 0.001128s | 0.001134s | byte equality observed |
| copy_reference_test.test | 10 | 0.001123s | 0.001138s | 0.001119s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.001109s | 0.001118s | 0.001109s | byte equality observed |
| decay_test.test | 10 | 0.001130s | 0.001137s | 0.001130s | byte equality observed |
| detected_or_test.test | 10 | 0.001124s | 0.001140s | 0.001121s | byte equality observed |
| detected_test.test | 10 | 0.001126s | 0.001101s | 0.001129s | byte equality observed |
| disjunction_test.test | 10 | 0.001108s | 0.001112s | 0.001115s | byte equality observed |
| enable_if_test.test | 10 | 0.001126s | 0.001112s | 0.001129s | byte equality observed |
| extent_test.test | 10 | 0.001102s | 0.001127s | 0.001127s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.001115s | 0.001124s | 0.001134s | byte equality observed |
| function_traits_test.test | 10 | 0.001120s | 0.001126s | 0.001117s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.001120s | 0.001105s | 0.001105s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.001115s | 0.001108s | 0.001120s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.001136s | 0.001142s | 0.001120s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.001111s | 0.001091s | 0.001123s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.001119s | 0.001129s | 0.001117s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.001129s | 0.001122s | 0.001142s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.001143s | 0.001103s | 0.001129s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.001133s | 0.001092s | 0.001125s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.001127s | 0.001113s | 0.001129s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.001123s | 0.001110s | 0.001121s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.001130s | 0.001115s | 0.001132s | byte equality observed |
| has_bit_and_test.test | 10 | 0.001129s | 0.001113s | 0.001119s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.001128s | 0.001117s | 0.001144s | byte equality observed |
| has_bit_or_test.test | 10 | 0.001138s | 0.001117s | 0.001139s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.001130s | 0.001115s | 0.001094s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.001135s | 0.001125s | 0.001107s | byte equality observed |
| has_complement_test.test | 10 | 0.001130s | 0.001117s | 0.001113s | byte equality observed |
| has_dereference_test.test | 10 | 0.001125s | 0.001118s | 0.001143s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.001130s | 0.001105s | 0.001139s | byte equality observed |
| has_divides_test.test | 10 | 0.001141s | 0.001109s | 0.001142s | byte equality observed |
| has_equal_to_test.test | 10 | 0.001113s | 0.001083s | 0.001144s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.001115s | 0.001118s | 0.001129s | byte equality observed |
| has_greater_test.test | 10 | 0.001135s | 0.001154s | 0.001120s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.001130s | 0.001121s | 0.001151s | byte equality observed |
| has_left_shift_test.test | 10 | 0.001116s | 0.001121s | 0.001124s | byte equality observed |
| has_less_equal_test.test | 10 | 0.001122s | 0.001129s | 0.001108s | byte equality observed |
| has_less_test.test | 10 | 0.001120s | 0.001143s | 0.001107s | byte equality observed |
| has_logical_and_test.test | 10 | 0.001120s | 0.001127s | 0.001130s | byte equality observed |
| has_logical_not_test.test | 10 | 0.001123s | 0.001146s | 0.001128s | byte equality observed |
| has_logical_or_test.test | 10 | 0.001129s | 0.001132s | 0.001134s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.001127s | 0.001135s | 0.001092s | byte equality observed |
| has_minus_test.test | 10 | 0.001137s | 0.001126s | 0.001130s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.001128s | 0.001126s | 0.001131s | byte equality observed |
| has_modulus_test.test | 10 | 0.001124s | 0.001108s | 0.001126s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.001131s | 0.001123s | 0.001110s | byte equality observed |
| has_multiplies_test.test | 10 | 0.001124s | 0.001102s | 0.001131s | byte equality observed |
| has_negate_test.test | 10 | 0.001139s | 0.001108s | 0.001126s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.001118s | 0.001119s | 0.001119s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.001125s | 0.001130s | 0.001146s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.001129s | 0.001102s | 0.001131s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.001134s | 0.001098s | 0.001134s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.001146s | 0.001129s | 0.001122s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.001132s | 0.001108s | 0.001109s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.001131s | 0.001128s | 0.001123s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.001133s | 0.001134s | 0.001113s | byte equality observed |
| has_operator_new_test.test | 10 | 0.001127s | 0.001142s | 0.001134s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.001136s | 0.001129s | 0.001135s | byte equality observed |
| has_plus_test.test | 10 | 0.001107s | 0.001111s | 0.001098s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.001133s | 0.001103s | 0.001124s | byte equality observed |
| has_post_increment_test.test | 10 | 0.001112s | 0.001103s | 0.001122s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.001118s | 0.001119s | 0.001117s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.001132s | 0.001130s | 0.001132s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.001138s | 0.001143s | 0.001135s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.001130s | 0.001120s | 0.001133s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.001131s | 0.001124s | 0.001149s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.001130s | 0.001137s | 0.001133s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.001130s | 0.001122s | 0.001161s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.001112s | 0.001112s | 0.001125s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.001130s | 0.001132s | 0.001131s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.001127s | 0.001138s | 0.001132s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.001128s | 0.001126s | 0.001120s | byte equality observed |
| has_right_shift_test.test | 10 | 0.001131s | 0.001101s | 0.001130s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.001174s | 0.001186s | 0.001211s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.001189s | 0.001145s | 0.001191s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.001183s | 0.001161s | 0.001234s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.001114s | 0.001025s | 0.001094s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.001111s | 0.000995s | 0.001128s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.001113s | 0.001042s | 0.001111s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.001115s | 0.000985s | 0.001104s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.001125s | 0.000973s | 0.001135s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.001133s | 0.000986s | 0.001112s | byte equality observed |
| integral_constant_test.test | 10 | 0.000527s | 0.000475s | 0.001120s | byte equality observed |
| is_abstract_test.test | 10 | 0.001136s | 0.001004s | 0.001105s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.001124s | 0.001027s | 0.001115s | byte equality observed |
| is_array_test.test | 10 | 0.001132s | 0.001026s | 0.001135s | byte equality observed |
| is_assignable_test.test | 10 | 0.001128s | 0.001048s | 0.001137s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.001118s | 0.001117s | 0.001115s | byte equality observed |
| is_base_of_test.test | 10 | 0.001135s | 0.001119s | 0.001118s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.001115s | 0.001134s | 0.001095s | byte equality observed |
| is_class_test.test | 10 | 0.001124s | 0.001138s | 0.001127s | byte equality observed |
| is_complete_test.test | 10 | 0.001127s | 0.001126s | 0.001112s | byte equality observed |
| is_complex_test.test | 10 | 0.001121s | 0.001140s | 0.001136s | byte equality observed |
| is_compound_test.test | 10 | 0.001120s | 0.001107s | 0.001128s | byte equality observed |
| is_const_test.test | 10 | 0.001114s | 0.001094s | 0.001128s | byte equality observed |
| is_constructible_test.test | 10 | 0.001122s | 0.001130s | 0.001149s | byte equality observed |
| is_convertible_test.test | 10 | 0.001120s | 0.001131s | 0.001134s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.001115s | 0.001129s | 0.001141s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.001115s | 0.001141s | 0.001138s | byte equality observed |
| is_default_constr_test.test | 10 | 0.001115s | 0.001127s | 0.001130s | byte equality observed |
| is_destructible_test.test | 10 | 0.001112s | 0.001148s | 0.001156s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.001124s | 0.001120s | 0.001151s | byte equality observed |
| is_detected_test.test | 10 | 0.001127s | 0.001132s | 0.001114s | byte equality observed |
| is_empty_test.test | 10 | 0.001130s | 0.001145s | 0.001128s | byte equality observed |
| is_enum_test.test | 10 | 0.001120s | 0.001129s | 0.001109s | byte equality observed |
| is_final_test.test | 10 | 0.001128s | 0.001153s | 0.001131s | byte equality observed |
| is_float_test.test | 10 | 0.001110s | 0.001118s | 0.001107s | byte equality observed |
| is_floating_point_test.test | 10 | 0.001136s | 0.001125s | 0.001126s | byte equality observed |
| is_function_test.test | 10 | 0.001140s | 0.001140s | 0.001115s | byte equality observed |
| is_fundamental_test.test | 10 | 0.001128s | 0.001143s | 0.001146s | byte equality observed |
| is_integral_test.test | 10 | 0.001129s | 0.001134s | 0.001123s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.001124s | 0.001137s | 0.001115s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.001115s | 0.001166s | 0.001103s | byte equality observed |
| is_member_func_test.test | 10 | 0.001133s | 0.001144s | 0.001124s | byte equality observed |
| is_member_obj_test.test | 10 | 0.001128s | 0.001120s | 0.001120s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.001125s | 0.001125s | 0.001106s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.001133s | 0.001120s | 0.001099s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.001123s | 0.001119s | 0.001107s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.001135s | 0.001137s | 0.001116s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.001123s | 0.001137s | 0.001110s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.001123s | 0.001105s | 0.001110s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.001132s | 0.001126s | 0.001115s | byte equality observed |
| is_object_test.test | 10 | 0.001128s | 0.001111s | 0.001117s | byte equality observed |
| is_pod_test.test | 10 | 0.001100s | 0.001144s | 0.001114s | byte equality observed |
| is_pointer_test.test | 10 | 0.001124s | 0.001137s | 0.001122s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.001119s | 0.001128s | 0.001099s | byte equality observed |
| is_reference_test.test | 10 | 0.001125s | 0.001134s | 0.001115s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.001119s | 0.001123s | 0.001106s | byte equality observed |
| is_same_test.test | 10 | 0.001111s | 0.001119s | 0.001113s | byte equality observed |
| is_scalar_test.test | 10 | 0.001122s | 0.001129s | 0.001121s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.001132s | 0.001134s | 0.001120s | byte equality observed |
| is_signed_test.test | 10 | 0.001140s | 0.001120s | 0.001113s | byte equality observed |
| is_stateless_test.test | 10 | 0.001136s | 0.001128s | 0.001106s | byte equality observed |
| is_swappable_test.test | 10 | 0.001130s | 0.001126s | 0.001094s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.001182s | 0.001180s | 0.001139s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.001105s | 0.001106s | 0.001088s | byte equality observed |
| is_union_test.test | 10 | 0.001137s | 0.001133s | 0.001095s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.001113s | 0.001094s | 0.001110s | byte equality observed |
| is_unsigned_test.test | 10 | 0.001109s | 0.001079s | 0.001128s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.001105s | 0.001101s | 0.001133s | byte equality observed |
| is_void_test.test | 10 | 0.001114s | 0.001072s | 0.001116s | byte equality observed |
| is_volatile_test.test | 10 | 0.001113s | 0.001103s | 0.001108s | byte equality observed |
| make_signed_test.test | 10 | 0.001115s | 0.001111s | 0.001115s | byte equality observed |
| make_unsigned_test.test | 10 | 0.001136s | 0.001137s | 0.001116s | byte equality observed |
| make_void_test.test | 10 | 0.001144s | 0.001156s | 0.001127s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000522s | 0.000535s | 0.001111s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000520s | 0.000520s | 0.001109s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000520s | 0.000531s | 0.001100s | byte equality observed |
| negation_test.test | 10 | 0.001180s | 0.001184s | 0.001109s | byte equality observed |
| promote_basic_test.test | 10 | 0.000522s | 0.000525s | 0.001100s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000533s | 0.000536s | 0.001096s | byte equality observed |
| promote_enum_test.test | 10 | 0.000520s | 0.000539s | 0.001130s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000525s | 0.000535s | 0.001118s | byte equality observed |
| rank_test.test | 10 | 0.001151s | 0.001169s | 0.001109s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.001150s | 0.001115s | 0.001103s | byte equality observed |
| remove_bounds_test.test | 10 | 0.001155s | 0.001135s | 0.001085s | byte equality observed |
| remove_const_test.test | 10 | 0.001127s | 0.001107s | 0.001102s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.001146s | 0.001114s | 0.001093s | byte equality observed |
| remove_cv_test.test | 10 | 0.001128s | 0.001110s | 0.001108s | byte equality observed |
| remove_extent_test.test | 10 | 0.001141s | 0.001102s | 0.001098s | byte equality observed |
| remove_pointer_test.test | 10 | 0.001134s | 0.001121s | 0.001109s | byte equality observed |
| remove_reference_test.test | 10 | 0.001124s | 0.001129s | 0.001112s | byte equality observed |
| remove_volatile_test.test | 10 | 0.001145s | 0.001109s | 0.001109s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.001133s | 0.001119s | 0.001093s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.001113s | 0.001126s | 0.001112s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.001124s | 0.001122s | 0.001111s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.001139s | 0.001137s | 0.001123s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.001137s | 0.001122s | 0.001106s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.001133s | 0.001140s | 0.001109s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.001126s | 0.001135s | 0.001103s | byte equality observed |
| type_identity_test.test | 10 | 0.001143s | 0.001130s | 0.001096s | byte equality observed |
| type_traits_test.test | 10 | 0.000522s | 0.000523s | 0.001121s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.001258s | 0.001273s | 0.001254s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53202787784).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
