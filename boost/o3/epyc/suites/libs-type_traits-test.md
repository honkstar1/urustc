# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.170708 | 0.447532 | 0.771347 | 0.001844 | 0.002104 | 0.001966 |
| type_traits_test.test | RUN | 0.220997 | 0.459593 | 0.767692 | 0.000689 | 0.000723 | 0.001784 |
| type_identity_test.test | RUN | 0.483242 | 1.709558 | 4.435156 | 0.001676 | 0.001912 | 0.002062 |
| tricky_rvalue_test.test | RUN | 0.152002 | 0.356604 | 0.598383 | 0.001813 | 0.001802 | 0.001885 |
| tricky_partial_spec_test.test | RUN | 0.186586 | 0.517008 | 1.006850 | 0.001651 | 0.001800 | 0.002039 |
| tricky_is_enum_test.test | RUN | 0.143895 | 0.336724 | 0.539913 | 0.001845 | 0.001909 | 0.001904 |
| tricky_incomplete_type_test.test | RUN | 0.234416 | 0.532207 | 0.904655 | 0.001748 | 0.001951 | 0.001844 |
| tricky_function_type_test.test | RUN | 0.202415 | 0.533928 | 1.059431 | 0.001682 | 0.001842 | 0.001796 |
| tricky_add_pointer_test.test | RUN | 0.311881 | 1.033057 | 2.505762 | 0.001802 | 0.001962 | 0.002074 |
| tricky_abstract_type_test.test | RUN | 0.151971 | 0.358237 | 0.580888 | 0.001849 | 0.001885 | 0.002038 |
| remove_volatile_test.test | RUN | 0.434430 | 1.424951 | 3.877118 | 0.001923 | 0.001911 | 0.002008 |
| remove_reference_test.test | RUN | 0.446695 | 1.531294 | 4.019737 | 0.001984 | 0.001740 | 0.001932 |
| remove_pointer_test.test | RUN | 0.480550 | 1.576831 | 4.292184 | 0.001792 | 0.001772 | 0.001949 |
| remove_extent_test.test | RUN | 0.454513 | 1.549660 | 4.048532 | 0.001867 | 0.002023 | 0.001809 |
| remove_cv_test.test | RUN | 0.435888 | 1.543307 | 4.128820 | 0.001884 | 0.002040 | 0.001973 |
| remove_cv_ref_test.test | RUN | 0.946823 | 3.671310 | 9.934630 | 0.001496 | 0.002046 | 0.001941 |
| remove_const_test.test | RUN | 0.429744 | 1.408800 | 3.826833 | 0.001908 | 0.002031 | 0.001982 |
| remove_bounds_test.test | RUN | 0.455183 | 1.552262 | 4.071775 | 0.002014 | 0.001834 | 0.002003 |
| remove_all_extents_test.test | RUN | 0.455656 | 1.544468 | 4.034329 | 0.001871 | 0.001955 | 0.001590 |
| rank_test.test | RUN | 0.149912 | 0.361697 | 0.588003 | 0.001745 | 0.002005 | 0.002018 |
| promote_mpl_test.test | RUN | 0.121740 | 0.325772 | 0.410352 | 0.000728 | 0.000789 | 0.002220 |
| promote_enum_test.test | RUN | 0.027186 | 0.080424 | 0.102518 | 0.000723 | 0.000883 | 0.001964 |
| promote_enum_msvc_bug_test.test | RUN | 0.026176 | 0.070083 | 0.078159 | 0.000766 | 0.000775 | 0.002073 |
| promote_basic_test.test | RUN | 0.032989 | 0.087001 | 0.110407 | 0.000685 | 0.000918 | 0.002113 |
| negation_test.test | RUN | 0.140625 | 0.331945 | 0.559213 | 0.001808 | 0.001585 | 0.002024 |
| mpl_interop_test3.test | RUN | 0.115141 | 0.284681 | 0.378220 | 0.000670 | 0.000779 | 0.001851 |
| mpl_interop_test2.test | RUN | 0.042515 | 0.088115 | 0.101920 | 0.000731 | 0.000655 | 0.002017 |
| mpl_interop_test1.test | RUN | 0.021673 | 0.059615 | 0.067366 | 0.000714 | 0.000846 | 0.001555 |
| make_void_test.test | RUN | 0.153374 | 0.349659 | 0.628123 | 0.001899 | 0.002151 | 0.002040 |
| make_unsigned_test.test | RUN | 0.180517 | 0.483582 | 0.871374 | 0.001716 | 0.001875 | 0.001888 |
| make_signed_test.test | RUN | 0.179612 | 0.489283 | 0.842974 | 0.001520 | 0.001815 | 0.001937 |
| is_volatile_test.test | RUN | 0.159086 | 0.401184 | 0.686349 | 0.001736 | 0.001844 | 0.001731 |
| is_void_test.test | RUN | 0.154142 | 0.376567 | 0.623019 | 0.001883 | 0.001514 | 0.002019 |
| is_virtual_base_of_test.test | RUN | 0.179006 | 0.476397 | 0.895434 | 0.001578 | 0.001870 | 0.001814 |
| is_unsigned_test.test | RUN | 0.157767 | 0.382753 | 0.660203 | 0.001557 | 0.001854 | 0.002026 |
| is_unscoped_enum_test.test | RUN | 0.150057 | 0.353754 | 0.537532 | 0.001556 | 0.001668 | 0.001835 |
| is_union_test.test | RUN | 0.168477 | 0.436556 | 0.796386 | 0.001797 | 0.002074 | 0.002110 |
| is_unbounded_array_test.test | RUN | 0.151570 | 0.375280 | 0.615328 | 0.001760 | 0.001854 | 0.002054 |
| is_trivially_copyable_test.test | RUN | 0.246939 | 0.780778 | 1.626509 | 0.001688 | 0.001990 | 0.001902 |
| is_swappable_test.test | RUN | 0.209590 | 0.606611 | 1.190160 | 0.001756 | 0.002024 | 0.002068 |
| is_stateless_test.test | RUN | 0.232946 | 0.678291 | 1.365803 | 0.001653 | 0.001708 | 0.002092 |
| is_signed_test.test | RUN | 0.162286 | 0.379125 | 0.694670 | 0.001806 | 0.002004 | 0.001790 |
| is_scoped_enum_test.test | RUN | 0.151423 | 0.339637 | 0.570111 | 0.001684 | 0.002010 | 0.002080 |
| is_scalar_test.test | RUN | 0.206222 | 0.637116 | 1.258895 | 0.001851 | 0.001768 | 0.001876 |
| is_same_test.test | RUN | 0.153385 | 0.360172 | 0.600488 | 0.001868 | 0.001977 | 0.002042 |
| is_rvalue_reference_test.test | RUN | 0.161748 | 0.419248 | 0.715505 | 0.001780 | 0.001949 | 0.002013 |
| is_reference_test.test | RUN | 0.160629 | 0.420116 | 0.711843 | 0.001676 | 0.001966 | 0.002073 |
| is_polymorphic_test.test | RUN | 0.161390 | 0.433359 | 0.787360 | 0.001626 | 0.001894 | 0.001990 |
| is_pointer_test.test | RUN | 0.166196 | 0.431121 | 0.744850 | 0.001817 | 0.001852 | 0.001976 |
| is_pod_test.test | RUN | 0.219354 | 0.708320 | 1.393367 | 0.001738 | 0.001965 | 0.002084 |
| is_object_test.test | RUN | 0.150318 | 0.354115 | 0.612138 | 0.001726 | 0.001937 | 0.002086 |
| is_nothrow_swappable_test.test | RUN | 0.218548 | 0.667023 | 1.324746 | 0.001818 | 0.001958 | 0.001863 |
| is_nothrow_move_constructible_test.test | RUN | 0.221030 | 0.681158 | 1.337858 | 0.001767 | 0.001673 | 0.001814 |
| is_nothrow_move_assignable_test.test | RUN | 0.223966 | 0.697448 | 1.321219 | 0.001612 | 0.002064 | 0.002079 |
| is_noncopyable_test.test | RUN | 0.159619 | 0.369445 | 0.627651 | 0.001646 | 0.001742 | 0.001994 |
| is_member_pointer_test.test | RUN | 0.151466 | 0.365895 | 0.570377 | 0.001819 | 0.001921 | 0.002072 |
| is_member_obj_test.test | RUN | 0.150358 | 0.375131 | 0.636173 | 0.001816 | 0.001864 | 0.001784 |
| is_member_func_test.test | RUN | 0.155043 | 0.406943 | 0.658442 | 0.001715 | 0.001545 | 0.002092 |
| is_lvalue_reference_test.test | RUN | 0.162788 | 0.422133 | 0.718300 | 0.001603 | 0.001876 | 0.002083 |
| is_list_constructible_test.test | RUN | 0.187221 | 0.484173 | 0.778832 | 0.001822 | 0.001817 | 0.002105 |
| is_integral_test.test | RUN | 0.196516 | 0.586125 | 1.194275 | 0.001658 | 0.001775 | 0.001902 |
| is_fundamental_test.test | RUN | 0.202623 | 0.629020 | 1.223577 | 0.001541 | 0.001751 | 0.001844 |
| is_function_test.test | RUN | 0.159537 | 0.409446 | 0.638164 | 0.001822 | 0.001932 | 0.002170 |
| is_floating_point_test.test | RUN | 0.164515 | 0.440973 | 0.728472 | 0.001677 | 0.001903 | 0.002001 |
| is_float_test.test | RUN | 0.166059 | 0.443228 | 0.771920 | 0.001819 | 0.001695 | 0.001747 |
| is_final_test.test | RUN | 0.166089 | 0.441005 | 0.767095 | 0.001645 | 0.001602 | 0.002028 |
| is_enum_test.test | RUN | 0.149957 | 0.367252 | 0.580710 | 0.001571 | 0.001710 | 0.001986 |
| is_empty_test.test | RUN | 0.161314 | 0.401660 | 0.677640 | 0.001840 | 0.001908 | 0.001927 |
| is_detected_test.test | RUN | 0.144546 | 0.345851 | 0.514261 | 0.001763 | 0.001723 | 0.001878 |
| is_detected_exact_test.test | RUN | 0.142472 | 0.347369 | 0.518948 | 0.001710 | 0.002007 | 0.002024 |
| is_destructible_test.test | RUN | 0.220003 | 0.706393 | 1.337561 | 0.001769 | 0.002128 | 0.001735 |
| is_default_constr_test.test | RUN | 0.225756 | 0.711859 | 1.419157 | 0.001828 | 0.001895 | 0.002092 |
| is_copy_constructible_test.test | RUN | 0.228425 | 0.724985 | 1.521025 | 0.001512 | 0.001858 | 0.002089 |
| is_copy_assignable_test.test | RUN | 0.226564 | 0.699288 | 1.407952 | 0.001446 | 0.001907 | 0.001958 |
| is_convertible_test.test | RUN | 0.221841 | 0.628954 | 1.182719 | 0.001767 | 0.002112 | 0.001970 |
| is_constructible_test.test | RUN | 0.183534 | 0.466962 | 0.821486 | 0.001769 | 0.001954 | 0.001939 |
| is_const_test.test | RUN | 0.156307 | 0.389380 | 0.699247 | 0.001938 | 0.001534 | 0.002044 |
| is_compound_test.test | RUN | 0.145179 | 0.358345 | 0.529318 | 0.001556 | 0.001802 | 0.002068 |
| is_complex_test.test | RUN | 0.191368 | 0.457312 | 0.783201 | 0.001766 | 0.001934 | 0.002094 |
| is_complete_test.test | RUN | 0.177420 | 0.469710 | 0.896274 | 0.001663 | 0.001777 | 0.001875 |
| is_class_test.test | RUN | 0.162642 | 0.405568 | 0.762771 | 0.001690 | 0.001889 | 0.001806 |
| is_bounded_array_test.test | RUN | 0.149693 | 0.359515 | 0.611492 | 0.001857 | 0.001948 | 0.001644 |
| is_base_of_test.test | RUN | 0.157667 | 0.409620 | 0.713172 | 0.001878 | 0.002046 | 0.002070 |
| is_base_and_derived_test.test | RUN | 0.159244 | 0.404875 | 0.726829 | 0.001797 | 0.002067 | 0.001940 |
| is_assignable_test.test | RUN | 0.201262 | 0.579134 | 1.136021 | 0.001702 | 0.001798 | 0.001956 |
| is_array_test.test | RUN | 0.152718 | 0.405439 | 0.695024 | 0.001997 | 0.001780 | 0.001649 |
| is_arithmetic_test.test | RUN | 0.197163 | 0.604784 | 1.179822 | 0.001798 | 0.002168 | 0.002006 |
| is_abstract_test.test | RUN | 0.360495 | 1.642445 | 3.743142 | 0.001724 | 0.001792 | 0.001847 |
| integral_constant_test.test | RUN | 0.022741 | 0.061620 | 0.070872 | 0.000752 | 0.000795 | 0.002100 |
| has_virtual_destructor_test.test | RUN | 0.167850 | 0.461389 | 0.852597 | 0.001804 | 0.002060 | 0.002050 |
| has_unary_plus_test.test | RUN | 0.349504 | 1.859840 | 2.910993 | 0.001923 | 0.002080 | 0.002131 |
| has_unary_minus_test.test | RUN | 0.342277 | 1.814267 | 2.820118 | 0.001809 | 0.001887 | 0.002049 |
| has_trivial_move_constructor_test.test | RUN | 0.224081 | 0.711791 | 1.451043 | 0.001718 | 0.001766 | 0.002108 |
| has_trivial_move_assign_test.test | RUN | 0.220114 | 0.659086 | 1.342879 | 0.001784 | 0.002006 | 0.002072 |
| has_trivial_destructor_test.test | RUN | 0.223718 | 0.637124 | 1.474592 | 0.001694 | 0.001970 | 0.001842 |
| has_trivial_copy_test.test | RUN | 0.227777 | 0.749772 | 1.456642 | 0.001780 | 0.002172 | 0.002112 |
| has_trivial_constr_test.test | RUN | 0.228745 | 0.745915 | 1.498469 | 0.001676 | 0.001917 | 0.002191 |
| has_trivial_assign_test.test | RUN | 0.224793 | 0.736021 | 1.459278 | 0.001863 | 0.001839 | 0.002156 |
| has_right_shift_test.test | RUN | 0.360699 | 1.417884 | 3.124577 | 0.001772 | 0.002096 | 0.001693 |
| has_right_shift_assign_test.test | RUN | 0.342518 | 1.274910 | 2.925996 | 0.001725 | 0.001916 | 0.001404 |
| has_prefix_classes3_test.test | RUN | 0.248989 | 0.761708 | 1.504994 | 0.001792 | 0.001893 | 0.001974 |
| has_prefix_classes2_test.test | RUN | 0.249470 | 0.746665 | 1.503278 | 0.001662 | 0.001897 | 0.002082 |
| has_prefix_classes1_test.test | RUN | 0.246317 | 0.769652 | 1.526438 | 0.002048 | 0.002130 | 0.002075 |
| has_prefix_classes0_test.test | RUN | 0.246219 | 0.778362 | 1.516755 | 0.001792 | 0.002110 | 0.002032 |
| has_pre_increment_test.test | RUN | 0.338739 | 1.822922 | 2.938442 | 0.001816 | 0.001738 | 0.001748 |
| has_pre_decrement_test.test | RUN | 0.339105 | 1.822306 | 2.945077 | 0.001684 | 0.002138 | 0.001793 |
| has_postfix_classes3_test.test | RUN | 0.246173 | 0.776552 | 1.497127 | 0.001796 | 0.001772 | 0.002086 |
| has_postfix_classes2_test.test | RUN | 0.244870 | 0.763971 | 1.489495 | 0.001812 | 0.001964 | 0.002138 |
| has_postfix_classes1_test.test | RUN | 0.253327 | 0.765220 | 1.500415 | 0.001818 | 0.002118 | 0.002040 |
| has_postfix_classes0_test.test | RUN | 0.249651 | 0.770598 | 1.558880 | 0.001726 | 0.002144 | 0.002082 |
| has_post_increment_test.test | RUN | 0.347808 | 1.876883 | 2.993691 | 0.001859 | 0.001789 | 0.001892 |
| has_post_decrement_test.test | RUN | 0.349617 | 1.888998 | 3.022668 | 0.001770 | 0.002152 | 0.001954 |
| has_plus_test.test | RUN | 0.348278 | 1.247902 | 2.927591 | 0.001813 | 0.001825 | 0.002007 |
| has_plus_assign_test.test | RUN | 0.352745 | 1.281379 | 2.959495 | 0.001665 | 0.002084 | 0.001900 |
| has_operator_new_test.test | RUN | 0.227429 | 0.675164 | 1.308019 | 0.001878 | 0.001662 | 0.002024 |
| has_nothrow_destructor_test.test | RUN | 0.230377 | 0.758046 | 1.479131 | 0.001724 | 0.001910 | 0.001888 |
| has_nothrow_copy_test.test | RUN | 0.221063 | 0.714027 | 1.416761 | 0.001819 | 0.001752 | 0.001965 |
| has_nothrow_constr_test.test | RUN | 0.216884 | 0.709591 | 1.375292 | 0.001716 | 0.002128 | 0.002124 |
| has_nothrow_assign_test.test | RUN | 0.223253 | 0.689239 | 1.400116 | 0.001990 | 0.002110 | 0.002214 |
| has_not_equal_to_test.test | RUN | 0.351634 | 1.764300 | 3.044375 | 0.001347 | 0.001938 | 0.002022 |
| has_negate_test.test | RUN | 0.334790 | 1.205184 | 2.826747 | 0.001892 | 0.001872 | 0.001871 |
| has_multiplies_test.test | RUN | 0.342093 | 1.347529 | 2.949406 | 0.001670 | 0.002114 | 0.001875 |
| has_multiplies_assign_test.test | RUN | 0.350425 | 1.311509 | 2.933628 | 0.001788 | 0.001991 | 0.001970 |
| has_modulus_test.test | RUN | 0.341922 | 1.315427 | 2.907385 | 0.001796 | 0.001966 | 0.001966 |
| has_modulus_assign_test.test | RUN | 0.339756 | 1.328789 | 2.932586 | 0.001866 | 0.002038 | 0.002101 |
| has_minus_test.test | RUN | 0.345486 | 1.339731 | 2.930814 | 0.001690 | 0.001887 | 0.001894 |
| has_minus_assign_test.test | RUN | 0.364872 | 1.331112 | 2.940525 | 0.001814 | 0.002132 | 0.002057 |
| has_logical_or_test.test | RUN | 0.350525 | 1.312971 | 2.893298 | 0.001933 | 0.001919 | 0.002100 |
| has_logical_not_test.test | RUN | 0.330808 | 1.252745 | 2.771823 | 0.001806 | 0.001784 | 0.001904 |
| has_logical_and_test.test | RUN | 0.340941 | 1.311116 | 3.014367 | 0.001756 | 0.001915 | 0.001972 |
| has_less_test.test | RUN | 0.346647 | 1.847317 | 2.938506 | 0.001661 | 0.001770 | 0.002064 |
| has_less_equal_test.test | RUN | 0.350935 | 1.728358 | 2.939731 | 0.001766 | 0.001976 | 0.002019 |
| has_left_shift_test.test | RUN | 0.378195 | 1.616728 | 3.665629 | 0.001912 | 0.002024 | 0.001509 |
| has_left_shift_assign_test.test | RUN | 0.348802 | 1.264243 | 2.964750 | 0.001634 | 0.001978 | 0.001708 |
| has_greater_test.test | RUN | 0.346971 | 1.811781 | 2.918609 | 0.001761 | 0.001742 | 0.001755 |
| has_greater_equal_test.test | RUN | 0.345266 | 1.806997 | 2.964730 | 0.002062 | 0.001956 | 0.002065 |
| has_equal_to_test.test | RUN | 0.335972 | 1.762019 | 2.935015 | 0.001845 | 0.001918 | 0.001835 |
| has_divides_test.test | RUN | 0.333876 | 1.248379 | 2.906256 | 0.001677 | 0.001758 | 0.001708 |
| has_divides_assign_test.test | RUN | 0.349333 | 1.293105 | 2.930663 | 0.001735 | 0.001933 | 0.001768 |
| has_dereference_test.test | RUN | 0.343533 | 1.278878 | 2.843221 | 0.001824 | 0.001978 | 0.002003 |
| has_complement_test.test | RUN | 0.336934 | 1.822976 | 2.947534 | 0.001470 | 0.002034 | 0.001742 |
| has_bit_xor_test.test | RUN | 0.348817 | 1.311580 | 2.889653 | 0.001686 | 0.002062 | 0.001884 |
| has_bit_xor_assign_test.test | RUN | 0.345412 | 1.323844 | 2.934423 | 0.001772 | 0.002040 | 0.001960 |
| has_bit_or_test.test | RUN | 0.338367 | 1.250935 | 2.941694 | 0.001960 | 0.002081 | 0.002156 |
| has_bit_or_assign_test.test | RUN | 0.342488 | 1.298634 | 2.973673 | 0.001818 | 0.002089 | 0.001605 |
| has_bit_and_test.test | RUN | 0.343651 | 1.301385 | 2.907942 | 0.001776 | 0.002246 | 0.002052 |
| has_bit_and_assign_test.test | RUN | 0.340299 | 1.313823 | 2.929336 | 0.001963 | 0.002096 | 0.001962 |
| has_binary_classes9_test.test | RUN | 0.374423 | 1.481834 | 3.190345 | 0.001822 | 0.002096 | 0.002000 |
| has_binary_classes8_test.test | RUN | 0.372937 | 1.541638 | 3.196561 | 0.001694 | 0.002108 | 0.001975 |
| has_binary_classes7_test.test | RUN | 0.369064 | 1.518092 | 3.245463 | 0.001588 | 0.002096 | 0.001993 |
| has_binary_classes6_test.test | RUN | 0.369122 | 1.447545 | 3.224597 | 0.001739 | 0.002096 | 0.002060 |
| has_binary_classes5_test.test | RUN | 0.371094 | 1.481887 | 3.183820 | 0.001766 | 0.001987 | 0.002032 |
| has_binary_classes4_test.test | RUN | 0.363410 | 1.517587 | 3.172246 | 0.001700 | 0.002006 | 0.002022 |
| has_binary_classes3_test.test | RUN | 0.366297 | 1.524759 | 3.261169 | 0.001625 | 0.001996 | 0.001902 |
| has_binary_classes2_test.test | RUN | 0.378541 | 1.517792 | 3.247995 | 0.001628 | 0.002040 | 0.002052 |
| has_binary_classes1_test.test | RUN | 0.366331 | 1.516475 | 3.163515 | 0.001934 | 0.002165 | 0.001852 |
| has_binary_classes0_test.test | RUN | 0.376611 | 1.528253 | 3.212474 | 0.001731 | 0.001980 | 0.002018 |
| function_traits_test.test | RUN | 0.164998 | 0.392519 | 0.720979 | 0.001782 | 0.001958 | 0.002049 |
| floating_point_promotion_test.test | RUN | 0.156527 | 0.376634 | 0.669921 | 0.001731 | 0.002076 | 0.001810 |
| extent_test.test | RUN | 0.154898 | 0.382444 | 0.719492 | 0.001839 | 0.001661 | 0.002066 |
| enable_if_test.test | RUN | 0.149751 | 0.328484 | 0.454928 | 0.001698 | 0.001810 | 0.001914 |
| disjunction_test.test | RUN | 0.141183 | 0.339924 | 0.563903 | 0.001391 | 0.002160 | 0.001872 |
| detected_test.test | RUN | 0.147894 | 0.332478 | 0.530809 | 0.001833 | 0.002030 | 0.001644 |
| detected_or_test.test | RUN | 0.149059 | 0.346218 | 0.597046 | 0.001777 | 0.001771 | 0.001788 |
| decay_test.test | RUN | 0.425215 | 1.454301 | 3.509176 | 0.002012 | 0.001798 | 0.001704 |
| cxx14_aliases_test.test | RUN | 0.229386 | 0.511152 | 0.967946 | 0.001791 | 0.001810 | 0.002004 |
| copy_reference_test.test | RUN | 0.142738 | 0.344950 | 0.517697 | 0.001590 | 0.001588 | 0.001898 |
| copy_cv_test.test | RUN | 0.154186 | 0.366265 | 0.602566 | 0.001784 | 0.001724 | 0.002020 |
| copy_cv_ref_test.test | RUN | 0.223310 | 0.631824 | 1.399735 | 0.002137 | 0.001830 | 0.002099 |
| conjunction_test.test | RUN | 0.147271 | 0.354604 | 0.591129 | 0.001826 | 0.001780 | 0.001978 |
| conditional_test.test | RUN | 0.145086 | 0.332449 | 0.562451 | 0.001714 | 0.001635 | 0.002019 |
| common_type_test.test | RUN | 0.198377 | 0.536842 | 1.134773 | 0.001767 | 0.001648 | 0.002071 |
| common_type_sfinae_test.test | RUN | 0.148534 | 0.324808 | 0.538330 | 0.001803 | 0.001746 | 0.002018 |
| common_type_sfinae2_test.test | RUN | 0.156665 | 0.340083 | 0.575557 | 0.001672 | 0.001753 | 0.001686 |
| common_type_6_test.test | RUN | 0.155454 | 0.354841 | 0.568039 | 0.001648 | 0.001782 | 0.002098 |
| common_type_5_test.test | RUN | 0.155319 | 0.354902 | 0.597178 | 0.001744 | 0.001812 | 0.001816 |
| common_type_4_test.test | RUN | 0.169364 | 0.390664 | 0.695751 | 0.001803 | 0.001745 | 0.002063 |
| common_type_3_test.test | RUN | 0.146590 | 0.320738 | 0.475582 | 0.001785 | 0.001790 | 0.001829 |
| common_type_2_test.test | RUN | 0.207083 | 0.535109 | 1.074278 | 0.001878 | 0.002055 | 0.001796 |
| alignment_of_test.test | RUN | 0.164939 | 0.417380 | 0.693069 | 0.001814 | 0.002256 | 0.001854 |
| alignment_of_a2_test.test | RUN | 0.158076 | 0.428640 | 0.715508 | 0.001620 | 0.001743 | 0.001664 |
| aligned_storage_test.test | RUN | 0.168048 | 0.418700 | 0.638300 | 0.001938 | 0.002041 | 0.002260 |
| aligned_storage_empy_test.test | RUN | 0.187146 | 0.469141 | 0.863802 | 0.001822 | 0.002060 | 0.002076 |
| aligned_storage_a2_test.test | RUN | 0.160183 | 0.405053 | 0.649053 | 0.001818 | 0.002290 | 0.002226 |
| add_volatile_test.test | RUN | 0.397390 | 1.293798 | 3.284109 | 0.001958 | 0.001822 | 0.002039 |
| add_rvalue_reference_test.test | RUN | 0.435055 | 1.414042 | 3.744830 | 0.001760 | 0.001840 | 0.002088 |
| add_reference_test.test | RUN | 0.427215 | 1.373226 | 3.658232 | 0.001800 | 0.002008 | 0.002092 |
| add_pointer_test.test | RUN | 0.274171 | 0.778548 | 1.883816 | 0.001516 | 0.001762 | 0.002076 |
| add_lvalue_reference_test.test | RUN | 0.416544 | 1.401217 | 3.773495 | 0.001778 | 0.001996 | 0.001846 |
| add_cv_test.test | RUN | 0.395119 | 1.326101 | 3.413489 | 0.001762 | 0.001952 | 0.002098 |
| add_const_test.test | RUN | 0.396463 | 1.293208 | 3.505951 | 0.001685 | 0.001734 | 0.001674 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.146927 | 0.327843 | 0.509809 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.140359 | 0.332416 | 0.551193 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.135965 | 0.305583 | 0.508108 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.136996 | 0.313784 | 0.513757 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.138143 | 0.312423 | 0.493901 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.137184 | 0.311361 | 0.517277 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.142418 | 0.323744 | 0.499046 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.138372 | 0.315022 | 0.494907 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.139705 | 0.312239 | 0.511731 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.136533 | 0.316924 | 0.518257 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.138628 | 0.321908 | 0.494545 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.140171 | 0.319530 | 0.490651 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.138478 | 0.315654 | 0.513154 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.138330 | 0.321144 | 0.511790 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.137964 | 0.326936 | 0.497607 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.138995 | 0.312955 | 0.495917 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.137797 | 0.317670 | 0.513934 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.140366 | 0.321795 | 0.521909 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.136753 | 0.325644 | 0.506872 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.136591 | 0.313771 | 0.509738 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.138047 | 0.310901 | 0.516469 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.137661 | 0.314803 | 0.493621 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.228784 | 0.725414 | 1.425285 | 0.001900 | 0.001919 | 0.002032 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.220187 | 0.648635 | 1.385422 | 0.001717 | 0.001884 | 0.001651 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.224872 | 0.655359 | 1.407376 | 0.001819 | 0.001972 | 0.001376 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.225033 | 0.706230 | 1.397187 | 0.001194 | 0.001496 | 0.001388 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.123374 | 0.462456 | 0.925812 | 0.001419 | 0.001660 | 0.001406 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.996× | 0.998×, 0.995× | 1.000× |
| clang | 1.024× | 1.027×, 1.021× | 0.996× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52942221194).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.001402s | 0.001374s | 0.001394s | byte equality observed |
| add_cv_test.test | 10 | 0.001410s | 0.001387s | 0.001371s | byte equality observed |
| add_lvalue_reference_test.test | 8 | 0.001401s | 0.001403s | 0.001352s | byte equality observed |
| add_pointer_test.test | 10 | 0.001388s | 0.001368s | 0.001385s | byte equality observed |
| add_reference_test.test | 10 | 0.001383s | 0.001392s | 0.001388s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.001395s | 0.001393s | 0.001383s | byte equality observed |
| add_volatile_test.test | 10 | 0.001406s | 0.001404s | 0.001418s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.001524s | 0.001514s | 0.001520s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.001417s | 0.001388s | 0.001382s | byte equality observed |
| aligned_storage_test.test | 10 | 0.001511s | 0.001527s | 0.001531s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.001403s | 0.001444s | 0.001365s | byte equality observed |
| alignment_of_test.test | 10 | 0.001390s | 0.001400s | 0.001408s | byte equality observed |
| common_type_2_test.test | 10 | 0.001413s | 0.001399s | 0.001423s | byte equality observed |
| common_type_3_test.test | 10 | 0.001392s | 0.001409s | 0.001400s | byte equality observed |
| common_type_4_test.test | 10 | 0.001373s | 0.001385s | 0.001363s | byte equality observed |
| common_type_5_test.test | 10 | 0.001402s | 0.001373s | 0.001368s | byte equality observed |
| common_type_6_test.test | 10 | 0.001384s | 0.001394s | 0.001360s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.001380s | 0.001338s | 0.001416s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.001399s | 0.001410s | 0.001374s | byte equality observed |
| common_type_test.test | 10 | 0.001407s | 0.001371s | 0.001392s | byte equality observed |
| conditional_test.test | 10 | 0.001396s | 0.001364s | 0.001395s | byte equality observed |
| conjunction_test.test | 10 | 0.001421s | 0.001411s | 0.001385s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.001389s | 0.001400s | 0.001370s | byte equality observed |
| copy_cv_test.test | 10 | 0.001368s | 0.001392s | 0.001430s | byte equality observed |
| copy_reference_test.test | 10 | 0.001401s | 0.001342s | 0.001410s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.001370s | 0.001374s | 0.001397s | byte equality observed |
| decay_test.test | 10 | 0.001410s | 0.001399s | 0.001411s | byte equality observed |
| detected_or_test.test | 10 | 0.001396s | 0.001375s | 0.001405s | byte equality observed |
| detected_test.test | 10 | 0.001391s | 0.001368s | 0.001401s | byte equality observed |
| disjunction_test.test | 10 | 0.001382s | 0.001388s | 0.001390s | byte equality observed |
| enable_if_test.test | 10 | 0.001391s | 0.001394s | 0.001369s | byte equality observed |
| extent_test.test | 10 | 0.001396s | 0.001377s | 0.001400s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.001382s | 0.001425s | 0.001392s | byte equality observed |
| function_traits_test.test | 10 | 0.001385s | 0.001397s | 0.001396s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.001399s | 0.001368s | 0.001403s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.001376s | 0.001361s | 0.001399s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.001387s | 0.001362s | 0.001409s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.001384s | 0.001382s | 0.001393s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.001377s | 0.001397s | 0.001404s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.001388s | 0.001379s | 0.001375s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.001371s | 0.001358s | 0.001393s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.001384s | 0.001396s | 0.001403s | byte equality observed |
| has_binary_classes8_test.test | 9 | 0.001402s | 0.001361s | 0.001416s | byte equality observed |
| has_binary_classes9_test.test | 9 | 0.001413s | 0.001389s | 0.001403s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.001396s | 0.001377s | 0.001409s | byte equality observed |
| has_bit_and_test.test | 10 | 0.001389s | 0.001392s | 0.001400s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.001397s | 0.001368s | 0.001382s | byte equality observed |
| has_bit_or_test.test | 10 | 0.001391s | 0.001373s | 0.001371s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.001425s | 0.001402s | 0.001388s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.001389s | 0.001369s | 0.001391s | byte equality observed |
| has_complement_test.test | 10 | 0.001397s | 0.001395s | 0.001382s | byte equality observed |
| has_dereference_test.test | 10 | 0.001403s | 0.001386s | 0.001411s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.001381s | 0.001389s | 0.001398s | byte equality observed |
| has_divides_test.test | 10 | 0.001403s | 0.001399s | 0.001419s | byte equality observed |
| has_equal_to_test.test | 10 | 0.001387s | 0.001377s | 0.001395s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.001385s | 0.001402s | 0.001406s | byte equality observed |
| has_greater_test.test | 10 | 0.001396s | 0.001404s | 0.001384s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.001366s | 0.001404s | 0.001429s | byte equality observed |
| has_left_shift_test.test | 10 | 0.001383s | 0.001369s | 0.001375s | byte equality observed |
| has_less_equal_test.test | 10 | 0.001377s | 0.001352s | 0.001415s | byte equality observed |
| has_less_test.test | 9 | 0.001385s | 0.001355s | 0.001388s | byte equality observed |
| has_logical_and_test.test | 10 | 0.001381s | 0.001398s | 0.001427s | byte equality observed |
| has_logical_not_test.test | 10 | 0.001387s | 0.001387s | 0.001388s | byte equality observed |
| has_logical_or_test.test | 10 | 0.001411s | 0.001370s | 0.001400s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.001411s | 0.001403s | 0.001365s | byte equality observed |
| has_minus_test.test | 10 | 0.001402s | 0.001369s | 0.001397s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.001389s | 0.001363s | 0.001380s | byte equality observed |
| has_modulus_test.test | 10 | 0.001408s | 0.001374s | 0.001399s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.001362s | 0.001395s | 0.001396s | byte equality observed |
| has_multiplies_test.test | 10 | 0.001389s | 0.001369s | 0.001383s | byte equality observed |
| has_negate_test.test | 10 | 0.001392s | 0.001396s | 0.001397s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.001368s | 0.001369s | 0.001404s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.001390s | 0.001371s | 0.001347s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.001391s | 0.001379s | 0.001355s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.001397s | 0.001366s | 0.001361s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.001417s | 0.001370s | 0.001372s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.001391s | 0.001364s | 0.001383s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.001375s | 0.001385s | 0.001387s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.001390s | 0.001377s | 0.001377s | byte equality observed |
| has_operator_new_test.test | 10 | 0.001401s | 0.001411s | 0.001392s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.001398s | 0.001393s | 0.001372s | byte equality observed |
| has_plus_test.test | 10 | 0.001384s | 0.001401s | 0.001375s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.001385s | 0.001372s | 0.001367s | byte equality observed |
| has_post_increment_test.test | 10 | 0.001404s | 0.001356s | 0.001417s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.001382s | 0.001422s | 0.001399s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.001388s | 0.001388s | 0.001388s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.001380s | 0.001394s | 0.001374s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.001389s | 0.001357s | 0.001369s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.001400s | 0.001396s | 0.001396s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.001396s | 0.001396s | 0.001366s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.001397s | 0.001391s | 0.001382s | byte equality observed |
| has_prefix_classes1_test.test | 9 | 0.001381s | 0.001401s | 0.001417s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.001400s | 0.001389s | 0.001393s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.001401s | 0.001398s | 0.001419s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.001393s | 0.001350s | 0.001400s | byte equality observed |
| has_right_shift_test.test | 10 | 0.001382s | 0.001403s | 0.001407s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.001495s | 0.001459s | 0.001488s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.001456s | 0.001440s | 0.001472s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.001486s | 0.001475s | 0.001494s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.001403s | 0.001387s | 0.001385s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.001375s | 0.001398s | 0.001388s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.001398s | 0.001396s | 0.001413s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.001367s | 0.001371s | 0.001387s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.001392s | 0.001394s | 0.001360s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.001404s | 0.001385s | 0.001382s | byte equality observed |
| integral_constant_test.test | 10 | 0.000633s | 0.000645s | 0.001390s | byte equality observed |
| is_abstract_test.test | 10 | 0.001394s | 0.001386s | 0.001367s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.001389s | 0.001407s | 0.001413s | byte equality observed |
| is_array_test.test | 10 | 0.001408s | 0.001381s | 0.001408s | byte equality observed |
| is_assignable_test.test | 10 | 0.001398s | 0.001394s | 0.001391s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.001397s | 0.001397s | 0.001380s | byte equality observed |
| is_base_of_test.test | 10 | 0.001384s | 0.001405s | 0.001416s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.001405s | 0.001392s | 0.001348s | byte equality observed |
| is_class_test.test | 10 | 0.001378s | 0.001405s | 0.001405s | byte equality observed |
| is_complete_test.test | 10 | 0.001389s | 0.001388s | 0.001371s | byte equality observed |
| is_complex_test.test | 10 | 0.001371s | 0.001421s | 0.001395s | byte equality observed |
| is_compound_test.test | 10 | 0.001362s | 0.001390s | 0.001388s | byte equality observed |
| is_const_test.test | 10 | 0.001395s | 0.001381s | 0.001389s | byte equality observed |
| is_constructible_test.test | 10 | 0.001409s | 0.001369s | 0.001381s | byte equality observed |
| is_convertible_test.test | 10 | 0.001402s | 0.001360s | 0.001386s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.001382s | 0.001374s | 0.001381s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.001390s | 0.001377s | 0.001378s | byte equality observed |
| is_default_constr_test.test | 10 | 0.001378s | 0.001385s | 0.001390s | byte equality observed |
| is_destructible_test.test | 10 | 0.001391s | 0.001390s | 0.001409s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.001394s | 0.001381s | 0.001377s | byte equality observed |
| is_detected_test.test | 10 | 0.001397s | 0.001401s | 0.001396s | byte equality observed |
| is_empty_test.test | 10 | 0.001385s | 0.001371s | 0.001391s | byte equality observed |
| is_enum_test.test | 10 | 0.001405s | 0.001373s | 0.001391s | byte equality observed |
| is_final_test.test | 10 | 0.001410s | 0.001393s | 0.001393s | byte equality observed |
| is_float_test.test | 10 | 0.001381s | 0.001358s | 0.001355s | byte equality observed |
| is_floating_point_test.test | 10 | 0.001401s | 0.001371s | 0.001395s | byte equality observed |
| is_function_test.test | 10 | 0.001381s | 0.001360s | 0.001379s | byte equality observed |
| is_fundamental_test.test | 10 | 0.001393s | 0.001378s | 0.001399s | byte equality observed |
| is_integral_test.test | 10 | 0.001389s | 0.001388s | 0.001365s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.001395s | 0.001365s | 0.001423s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.001387s | 0.001388s | 0.001392s | byte equality observed |
| is_member_func_test.test | 10 | 0.001411s | 0.001385s | 0.001405s | byte equality observed |
| is_member_obj_test.test | 10 | 0.001391s | 0.001399s | 0.001363s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.001409s | 0.001396s | 0.001409s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.001385s | 0.001412s | 0.001405s | byte equality observed |
| is_nothrow_move_assignable_test.test | 9 | 0.001402s | 0.001380s | 0.001360s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.001395s | 0.001369s | 0.001369s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.001378s | 0.001395s | 0.001382s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.001390s | 0.001382s | 0.001359s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.001369s | 0.001368s | 0.001388s | byte equality observed |
| is_object_test.test | 10 | 0.001392s | 0.001354s | 0.001412s | byte equality observed |
| is_pod_test.test | 10 | 0.001411s | 0.001378s | 0.001382s | byte equality observed |
| is_pointer_test.test | 10 | 0.001373s | 0.001383s | 0.001391s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.001406s | 0.001408s | 0.001405s | byte equality observed |
| is_reference_test.test | 10 | 0.001398s | 0.001365s | 0.001384s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.001386s | 0.001373s | 0.001367s | byte equality observed |
| is_same_test.test | 10 | 0.001385s | 0.001374s | 0.001386s | byte equality observed |
| is_scalar_test.test | 10 | 0.001404s | 0.001369s | 0.001364s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.001394s | 0.001387s | 0.001351s | byte equality observed |
| is_signed_test.test | 10 | 0.001385s | 0.001348s | 0.001426s | byte equality observed |
| is_stateless_test.test | 10 | 0.001394s | 0.001398s | 0.001395s | byte equality observed |
| is_swappable_test.test | 10 | 0.001384s | 0.001368s | 0.001400s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.001412s | 0.001409s | 0.001434s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.001383s | 0.001399s | 0.001397s | byte equality observed |
| is_union_test.test | 10 | 0.001392s | 0.001386s | 0.001379s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.001382s | 0.001374s | 0.001410s | byte equality observed |
| is_unsigned_test.test | 10 | 0.001392s | 0.001417s | 0.001384s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.001362s | 0.001376s | 0.001384s | byte equality observed |
| is_void_test.test | 10 | 0.001406s | 0.001378s | 0.001356s | byte equality observed |
| is_volatile_test.test | 9 | 0.001389s | 0.001365s | 0.001411s | byte equality observed |
| make_signed_test.test | 10 | 0.001397s | 0.001394s | 0.001354s | byte equality observed |
| make_unsigned_test.test | 10 | 0.001419s | 0.001396s | 0.001382s | byte equality observed |
| make_void_test.test | 10 | 0.001430s | 0.001403s | 0.001384s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000643s | 0.000638s | 0.001373s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000646s | 0.000654s | 0.001366s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000660s | 0.000644s | 0.001406s | byte equality observed |
| negation_test.test | 10 | 0.001429s | 0.001437s | 0.001391s | byte equality observed |
| promote_basic_test.test | 10 | 0.000660s | 0.000642s | 0.001386s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000655s | 0.000660s | 0.001362s | byte equality observed |
| promote_enum_test.test | 10 | 0.000650s | 0.000657s | 0.001407s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000645s | 0.000666s | 0.001388s | byte equality observed |
| rank_test.test | 10 | 0.001381s | 0.001404s | 0.001396s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.001413s | 0.001404s | 0.001382s | byte equality observed |
| remove_bounds_test.test | 10 | 0.001406s | 0.001394s | 0.001403s | byte equality observed |
| remove_const_test.test | 10 | 0.001401s | 0.001413s | 0.001375s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.001406s | 0.001365s | 0.001364s | byte equality observed |
| remove_cv_test.test | 10 | 0.001377s | 0.001403s | 0.001394s | byte equality observed |
| remove_extent_test.test | 10 | 0.001398s | 0.001383s | 0.001371s | byte equality observed |
| remove_pointer_test.test | 10 | 0.001404s | 0.001375s | 0.001403s | byte equality observed |
| remove_reference_test.test | 10 | 0.001397s | 0.001402s | 0.001407s | byte equality observed |
| remove_volatile_test.test | 10 | 0.001392s | 0.001386s | 0.001393s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.001370s | 0.001404s | 0.001379s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.001388s | 0.001362s | 0.001376s | byte equality observed |
| tricky_function_type_test.test | 9 | 0.001381s | 0.001412s | 0.001385s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.001376s | 0.001367s | 0.001391s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.001382s | 0.001382s | 0.001364s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.001390s | 0.001365s | 0.001371s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.001385s | 0.001393s | 0.001374s | byte equality observed |
| type_identity_test.test | 8 | 0.001392s | 0.001397s | 0.001383s | byte equality observed |
| type_traits_test.test | 10 | 0.000644s | 0.000630s | 0.001374s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.001548s | 0.001545s | 0.001550s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52942221194).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
