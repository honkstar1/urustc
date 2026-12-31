# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.099928 | 0.254662 | 0.314096 | 0.001372 | 0.001600 | 0.001442 |
| type_traits_test.test | RUN | 0.135680 | 0.281210 | 0.305431 | 0.000572 | 0.000597 | 0.001137 |
| type_identity_test.test | RUN | 0.249086 | 0.873033 | 1.642251 | 0.001684 | 0.001490 | 0.001386 |
| tricky_rvalue_test.test | RUN | 0.088746 | 0.204442 | 0.244194 | 0.001550 | 0.001714 | 0.001427 |
| tricky_partial_spec_test.test | RUN | 0.102495 | 0.318468 | 0.381310 | 0.001274 | 0.001317 | 0.001343 |
| tricky_is_enum_test.test | RUN | 0.080794 | 0.208437 | 0.226568 | 0.001284 | 0.001494 | 0.001346 |
| tricky_incomplete_type_test.test | RUN | 0.130161 | 0.326451 | 0.374021 | 0.001258 | 0.001734 | 0.001145 |
| tricky_function_type_test.test | RUN | 0.108200 | 0.336309 | 0.448714 | 0.001624 | 0.001670 | 0.001196 |
| tricky_add_pointer_test.test | RUN | 0.159207 | 0.539809 | 0.889988 | 0.001361 | 0.001813 | 0.001427 |
| tricky_abstract_type_test.test | RUN | 0.086045 | 0.218089 | 0.234160 | 0.001584 | 0.001589 | 0.001305 |
| remove_volatile_test.test | RUN | 0.212577 | 0.779053 | 1.450396 | 0.001582 | 0.001728 | 0.001356 |
| remove_reference_test.test | RUN | 0.223566 | 0.826469 | 1.489518 | 0.001670 | 0.001701 | 0.001319 |
| remove_pointer_test.test | RUN | 0.238916 | 0.855197 | 1.556781 | 0.001526 | 0.001760 | 0.001237 |
| remove_extent_test.test | RUN | 0.234254 | 0.820012 | 1.467635 | 0.001377 | 0.001724 | 0.001399 |
| remove_cv_test.test | RUN | 0.227871 | 0.810659 | 1.505941 | 0.001592 | 0.001716 | 0.001348 |
| remove_cv_ref_test.test | RUN | 0.471269 | 2.017572 | 3.583039 | 0.001528 | 0.001399 | 0.001271 |
| remove_const_test.test | RUN | 0.218129 | 0.757290 | 1.413950 | 0.001520 | 0.001588 | 0.001556 |
| remove_bounds_test.test | RUN | 0.223592 | 0.876374 | 1.519252 | 0.001304 | 0.001753 | 0.001322 |
| remove_all_extents_test.test | RUN | 0.229607 | 0.850410 | 1.453464 | 0.001378 | 0.001638 | 0.001287 |
| rank_test.test | RUN | 0.084988 | 0.209536 | 0.240874 | 0.001366 | 0.001786 | 0.001394 |
| promote_mpl_test.test | RUN | 0.065442 | 0.186383 | 0.182075 | 0.000623 | 0.000573 | 0.001172 |
| promote_enum_test.test | RUN | 0.018057 | 0.047721 | 0.048432 | 0.000512 | 0.000769 | 0.001344 |
| promote_enum_msvc_bug_test.test | RUN | 0.015861 | 0.042684 | 0.042589 | 0.000545 | 0.000569 | 0.001324 |
| promote_basic_test.test | RUN | 0.019767 | 0.058249 | 0.050262 | 0.000574 | 0.000753 | 0.001196 |
| negation_test.test | RUN | 0.080977 | 0.199503 | 0.211312 | 0.001289 | 0.001397 | 0.001086 |
| mpl_interop_test3.test | RUN | 0.059867 | 0.177895 | 0.171353 | 0.000617 | 0.000597 | 0.001227 |
| mpl_interop_test2.test | RUN | 0.024921 | 0.055734 | 0.047034 | 0.000544 | 0.000628 | 0.001314 |
| mpl_interop_test1.test | RUN | 0.013486 | 0.041710 | 0.038231 | 0.000721 | 0.000838 | 0.001474 |
| make_void_test.test | RUN | 0.085044 | 0.220059 | 0.244057 | 0.001462 | 0.001775 | 0.001280 |
| make_unsigned_test.test | RUN | 0.101364 | 0.283262 | 0.347720 | 0.001347 | 0.001690 | 0.001306 |
| make_signed_test.test | RUN | 0.102522 | 0.276951 | 0.339776 | 0.001300 | 0.001340 | 0.001107 |
| is_volatile_test.test | RUN | 0.093207 | 0.241035 | 0.287184 | 0.001522 | 0.001710 | 0.001459 |
| is_void_test.test | RUN | 0.087499 | 0.222403 | 0.269628 | 0.001557 | 0.001363 | 0.001469 |
| is_virtual_base_of_test.test | RUN | 0.100691 | 0.277247 | 0.366965 | 0.001497 | 0.001522 | 0.001318 |
| is_unsigned_test.test | RUN | 0.088964 | 0.225796 | 0.266178 | 0.001393 | 0.001723 | 0.001226 |
| is_unscoped_enum_test.test | RUN | 0.087745 | 0.206923 | 0.239799 | 0.001620 | 0.001593 | 0.001142 |
| is_union_test.test | RUN | 0.095136 | 0.260211 | 0.307803 | 0.001564 | 0.001685 | 0.001461 |
| is_unbounded_array_test.test | RUN | 0.085599 | 0.219806 | 0.252460 | 0.001321 | 0.001540 | 0.001424 |
| is_trivially_copyable_test.test | RUN | 0.135587 | 0.459657 | 0.648526 | 0.001556 | 0.001454 | 0.001232 |
| is_swappable_test.test | RUN | 0.113461 | 0.353388 | 0.492317 | 0.001372 | 0.001536 | 0.001471 |
| is_stateless_test.test | RUN | 0.124515 | 0.411702 | 0.538859 | 0.001185 | 0.001601 | 0.001361 |
| is_signed_test.test | RUN | 0.086675 | 0.245565 | 0.281005 | 0.001147 | 0.001695 | 0.001356 |
| is_scoped_enum_test.test | RUN | 0.085288 | 0.208446 | 0.228098 | 0.001547 | 0.001628 | 0.001354 |
| is_scalar_test.test | RUN | 0.109531 | 0.355544 | 0.474584 | 0.001368 | 0.001692 | 0.001438 |
| is_same_test.test | RUN | 0.080099 | 0.220629 | 0.262491 | 0.001306 | 0.001554 | 0.001559 |
| is_rvalue_reference_test.test | RUN | 0.088714 | 0.243535 | 0.294219 | 0.001482 | 0.001632 | 0.001228 |
| is_reference_test.test | RUN | 0.090831 | 0.239193 | 0.313159 | 0.001456 | 0.001740 | 0.001370 |
| is_polymorphic_test.test | RUN | 0.092619 | 0.251147 | 0.336181 | 0.001567 | 0.001730 | 0.001460 |
| is_pointer_test.test | RUN | 0.089471 | 0.247252 | 0.292854 | 0.001482 | 0.001775 | 0.001286 |
| is_pod_test.test | RUN | 0.116478 | 0.393482 | 0.560187 | 0.001324 | 0.001752 | 0.001483 |
| is_object_test.test | RUN | 0.086511 | 0.209617 | 0.226316 | 0.001307 | 0.001684 | 0.001502 |
| is_nothrow_swappable_test.test | RUN | 0.117893 | 0.392306 | 0.532927 | 0.001575 | 0.001673 | 0.001396 |
| is_nothrow_move_constructible_test.test | RUN | 0.113803 | 0.405310 | 0.558596 | 0.001637 | 0.001572 | 0.001281 |
| is_nothrow_move_assignable_test.test | RUN | 0.118710 | 0.396840 | 0.540026 | 0.001245 | 0.001739 | 0.001415 |
| is_noncopyable_test.test | RUN | 0.089380 | 0.219526 | 0.246616 | 0.001250 | 0.001704 | 0.001235 |
| is_member_pointer_test.test | RUN | 0.088361 | 0.219100 | 0.259968 | 0.001572 | 0.001648 | 0.001492 |
| is_member_obj_test.test | RUN | 0.087314 | 0.224008 | 0.250254 | 0.001569 | 0.001605 | 0.001309 |
| is_member_func_test.test | RUN | 0.091056 | 0.233472 | 0.278078 | 0.001292 | 0.001513 | 0.001470 |
| is_lvalue_reference_test.test | RUN | 0.092504 | 0.250216 | 0.293837 | 0.001329 | 0.001758 | 0.001408 |
| is_list_constructible_test.test | RUN | 0.104955 | 0.290496 | 0.318424 | 0.001680 | 0.001622 | 0.001357 |
| is_integral_test.test | RUN | 0.107831 | 0.359616 | 0.468307 | 0.001641 | 0.001774 | 0.001278 |
| is_fundamental_test.test | RUN | 0.112518 | 0.350799 | 0.472140 | 0.001423 | 0.001537 | 0.001544 |
| is_function_test.test | RUN | 0.091456 | 0.239733 | 0.261771 | 0.001376 | 0.001397 | 0.001306 |
| is_floating_point_test.test | RUN | 0.094630 | 0.254757 | 0.309769 | 0.001531 | 0.001485 | 0.001450 |
| is_float_test.test | RUN | 0.093392 | 0.263199 | 0.320353 | 0.001498 | 0.001682 | 0.001346 |
| is_final_test.test | RUN | 0.093699 | 0.264358 | 0.304297 | 0.001282 | 0.001344 | 0.001128 |
| is_enum_test.test | RUN | 0.085739 | 0.216421 | 0.246484 | 0.001099 | 0.001548 | 0.000992 |
| is_empty_test.test | RUN | 0.094428 | 0.250363 | 0.273782 | 0.001596 | 0.001866 | 0.001438 |
| is_detected_test.test | RUN | 0.082734 | 0.215957 | 0.233866 | 0.001676 | 0.001565 | 0.001268 |
| is_detected_exact_test.test | RUN | 0.083344 | 0.215923 | 0.223467 | 0.001367 | 0.001426 | 0.001416 |
| is_destructible_test.test | RUN | 0.116071 | 0.401654 | 0.528380 | 0.001345 | 0.001773 | 0.001542 |
| is_default_constr_test.test | RUN | 0.120213 | 0.430686 | 0.563177 | 0.001588 | 0.001850 | 0.001536 |
| is_copy_constructible_test.test | RUN | 0.124905 | 0.443053 | 0.571253 | 0.001615 | 0.001732 | 0.001136 |
| is_copy_assignable_test.test | RUN | 0.124986 | 0.435857 | 0.573472 | 0.001316 | 0.001649 | 0.001470 |
| is_convertible_test.test | RUN | 0.119197 | 0.385110 | 0.475772 | 0.001346 | 0.001786 | 0.001168 |
| is_constructible_test.test | RUN | 0.101140 | 0.283555 | 0.339794 | 0.001563 | 0.001518 | 0.001348 |
| is_const_test.test | RUN | 0.090028 | 0.246770 | 0.267207 | 0.001428 | 0.001393 | 0.001335 |
| is_compound_test.test | RUN | 0.084873 | 0.208621 | 0.233673 | 0.001368 | 0.001628 | 0.001536 |
| is_complex_test.test | RUN | 0.110893 | 0.281935 | 0.317195 | 0.001383 | 0.001890 | 0.001538 |
| is_complete_test.test | RUN | 0.099161 | 0.287235 | 0.366483 | 0.001375 | 0.001794 | 0.001509 |
| is_class_test.test | RUN | 0.090896 | 0.251203 | 0.319128 | 0.001661 | 0.001486 | 0.001205 |
| is_bounded_array_test.test | RUN | 0.088264 | 0.230933 | 0.261111 | 0.001163 | 0.001522 | 0.001132 |
| is_base_of_test.test | RUN | 0.092438 | 0.253231 | 0.300854 | 0.001433 | 0.001774 | 0.001410 |
| is_base_and_derived_test.test | RUN | 0.091359 | 0.247149 | 0.277819 | 0.001400 | 0.001679 | 0.001500 |
| is_assignable_test.test | RUN | 0.110958 | 0.353198 | 0.437262 | 0.001511 | 0.001603 | 0.001104 |
| is_array_test.test | RUN | 0.090335 | 0.252701 | 0.290825 | 0.001328 | 0.001837 | 0.001401 |
| is_arithmetic_test.test | RUN | 0.111945 | 0.370005 | 0.468543 | 0.001557 | 0.001713 | 0.001376 |
| is_abstract_test.test | RUN | 0.187320 | 1.000178 | 1.488864 | 0.001336 | 0.001698 | 0.001378 |
| integral_constant_test.test | RUN | 0.014647 | 0.042236 | 0.036528 | 0.000541 | 0.000818 | 0.001439 |
| has_virtual_destructor_test.test | RUN | 0.093709 | 0.286239 | 0.344950 | 0.001603 | 0.001584 | 0.001393 |
| has_unary_plus_test.test | RUN | 0.175552 | 1.090638 | 1.170215 | 0.001482 | 0.001580 | 0.001347 |
| has_unary_minus_test.test | RUN | 0.171248 | 1.074683 | 1.182311 | 0.001355 | 0.001375 | 0.001464 |
| has_trivial_move_constructor_test.test | RUN | 0.116533 | 0.403774 | 0.558156 | 0.001324 | 0.001415 | 0.001465 |
| has_trivial_move_assign_test.test | RUN | 0.116123 | 0.399757 | 0.582348 | 0.001545 | 0.001642 | 0.001405 |
| has_trivial_destructor_test.test | RUN | 0.118393 | 0.400388 | 0.580156 | 0.001578 | 0.001350 | 0.001406 |
| has_trivial_copy_test.test | RUN | 0.124766 | 0.433661 | 0.569678 | 0.001417 | 0.001907 | 0.001472 |
| has_trivial_constr_test.test | RUN | 0.122843 | 0.426674 | 0.571107 | 0.001319 | 0.001615 | 0.001553 |
| has_trivial_assign_test.test | RUN | 0.124417 | 0.430934 | 0.591984 | 0.001680 | 0.001942 | 0.001551 |
| has_right_shift_test.test | RUN | 0.181887 | 0.837270 | 1.201435 | 0.001395 | 0.001671 | 0.001369 |
| has_right_shift_assign_test.test | RUN | 0.172112 | 0.732119 | 1.138991 | 0.001301 | 0.001595 | 0.001361 |
| has_prefix_classes3_test.test | RUN | 0.129894 | 0.453898 | 0.607335 | 0.001262 | 0.001614 | 0.001377 |
| has_prefix_classes2_test.test | RUN | 0.132973 | 0.446617 | 0.592553 | 0.001404 | 0.001631 | 0.001082 |
| has_prefix_classes1_test.test | RUN | 0.131367 | 0.448520 | 0.589205 | 0.001330 | 0.001915 | 0.001566 |
| has_prefix_classes0_test.test | RUN | 0.128992 | 0.463462 | 0.586470 | 0.001426 | 0.001733 | 0.001533 |
| has_pre_increment_test.test | RUN | 0.173559 | 1.060863 | 1.156538 | 0.001567 | 0.001522 | 0.001350 |
| has_pre_decrement_test.test | RUN | 0.174449 | 1.028293 | 1.190227 | 0.001614 | 0.001533 | 0.001182 |
| has_postfix_classes3_test.test | RUN | 0.128914 | 0.472637 | 0.623178 | 0.001511 | 0.001488 | 0.001549 |
| has_postfix_classes2_test.test | RUN | 0.129252 | 0.470137 | 0.604568 | 0.001467 | 0.001720 | 0.001420 |
| has_postfix_classes1_test.test | RUN | 0.132790 | 0.463890 | 0.635262 | 0.001451 | 0.001877 | 0.001400 |
| has_postfix_classes0_test.test | RUN | 0.134664 | 0.467346 | 0.628706 | 0.001495 | 0.001715 | 0.001436 |
| has_post_increment_test.test | RUN | 0.174880 | 1.141135 | 1.130483 | 0.001490 | 0.001688 | 0.001403 |
| has_post_decrement_test.test | RUN | 0.179810 | 1.146953 | 1.190402 | 0.001377 | 0.001513 | 0.001568 |
| has_plus_test.test | RUN | 0.177762 | 0.831365 | 1.127812 | 0.001444 | 0.001832 | 0.001519 |
| has_plus_assign_test.test | RUN | 0.183070 | 0.800532 | 1.175665 | 0.001536 | 0.001692 | 0.001338 |
| has_operator_new_test.test | RUN | 0.121257 | 0.387893 | 0.547135 | 0.001347 | 0.001780 | 0.001322 |
| has_nothrow_destructor_test.test | RUN | 0.124422 | 0.436078 | 0.568827 | 0.001335 | 0.001803 | 0.001506 |
| has_nothrow_copy_test.test | RUN | 0.121211 | 0.426396 | 0.550730 | 0.001399 | 0.001812 | 0.001366 |
| has_nothrow_constr_test.test | RUN | 0.119557 | 0.415801 | 0.558290 | 0.001522 | 0.001551 | 0.001361 |
| has_nothrow_assign_test.test | RUN | 0.117327 | 0.402087 | 0.552776 | 0.001686 | 0.001791 | 0.001355 |
| has_not_equal_to_test.test | RUN | 0.179580 | 1.040292 | 1.158636 | 0.001526 | 0.001770 | 0.001421 |
| has_negate_test.test | RUN | 0.171775 | 0.769888 | 1.079625 | 0.001551 | 0.001426 | 0.001364 |
| has_multiplies_test.test | RUN | 0.176837 | 0.818734 | 1.169750 | 0.001598 | 0.001485 | 0.001257 |
| has_multiplies_assign_test.test | RUN | 0.178075 | 0.795998 | 1.146281 | 0.001552 | 0.001772 | 0.001487 |
| has_modulus_test.test | RUN | 0.177724 | 0.754307 | 1.136976 | 0.001526 | 0.001469 | 0.001300 |
| has_modulus_assign_test.test | RUN | 0.179426 | 0.753672 | 1.112580 | 0.001486 | 0.001359 | 0.001422 |
| has_minus_test.test | RUN | 0.180540 | 0.801432 | 1.185236 | 0.001582 | 0.001735 | 0.001323 |
| has_minus_assign_test.test | RUN | 0.180168 | 0.793434 | 1.207735 | 0.001531 | 0.001912 | 0.001353 |
| has_logical_or_test.test | RUN | 0.180476 | 0.820134 | 1.168397 | 0.001461 | 0.001518 | 0.001304 |
| has_logical_not_test.test | RUN | 0.175272 | 0.799643 | 1.098072 | 0.001354 | 0.001453 | 0.001433 |
| has_logical_and_test.test | RUN | 0.176083 | 0.803012 | 1.191320 | 0.001575 | 0.001709 | 0.001259 |
| has_less_test.test | RUN | 0.177382 | 1.053196 | 1.170844 | 0.001519 | 0.001916 | 0.001372 |
| has_less_equal_test.test | RUN | 0.179229 | 1.048715 | 1.160275 | 0.001601 | 0.001418 | 0.001346 |
| has_left_shift_test.test | RUN | 0.194761 | 0.988348 | 1.439153 | 0.001585 | 0.001510 | 0.001394 |
| has_left_shift_assign_test.test | RUN | 0.178620 | 0.829898 | 1.160670 | 0.001518 | 0.001771 | 0.001162 |
| has_greater_test.test | RUN | 0.175459 | 1.035925 | 1.183367 | 0.001572 | 0.001708 | 0.001196 |
| has_greater_equal_test.test | RUN | 0.177988 | 1.022609 | 1.124206 | 0.001505 | 0.001757 | 0.001363 |
| has_equal_to_test.test | RUN | 0.178242 | 1.046599 | 1.128819 | 0.001555 | 0.001761 | 0.001348 |
| has_divides_test.test | RUN | 0.177228 | 0.814161 | 1.170706 | 0.001514 | 0.001410 | 0.001494 |
| has_divides_assign_test.test | RUN | 0.174003 | 0.781750 | 1.157415 | 0.001595 | 0.001808 | 0.001334 |
| has_dereference_test.test | RUN | 0.172893 | 0.824285 | 1.038672 | 0.001418 | 0.001726 | 0.001393 |
| has_complement_test.test | RUN | 0.174752 | 1.066919 | 1.170650 | 0.001533 | 0.001690 | 0.001400 |
| has_bit_xor_test.test | RUN | 0.173288 | 0.831484 | 1.143462 | 0.001309 | 0.001837 | 0.001382 |
| has_bit_xor_assign_test.test | RUN | 0.178272 | 0.810795 | 1.127272 | 0.001548 | 0.001819 | 0.001302 |
| has_bit_or_test.test | RUN | 0.175881 | 0.814283 | 1.134572 | 0.001394 | 0.001638 | 0.001497 |
| has_bit_or_assign_test.test | RUN | 0.179693 | 0.798860 | 1.184580 | 0.001621 | 0.001830 | 0.001385 |
| has_bit_and_test.test | RUN | 0.174596 | 0.826042 | 1.132085 | 0.001377 | 0.001713 | 0.001365 |
| has_bit_and_assign_test.test | RUN | 0.175889 | 0.808898 | 1.188391 | 0.001575 | 0.001808 | 0.001280 |
| has_binary_classes9_test.test | RUN | 0.189401 | 0.977422 | 1.292527 | 0.001458 | 0.001552 | 0.001329 |
| has_binary_classes8_test.test | RUN | 0.190528 | 0.933198 | 1.276181 | 0.001560 | 0.001678 | 0.001486 |
| has_binary_classes7_test.test | RUN | 0.189194 | 0.948205 | 1.288407 | 0.001381 | 0.001719 | 0.001388 |
| has_binary_classes6_test.test | RUN | 0.187377 | 0.908954 | 1.288266 | 0.001462 | 0.001820 | 0.001317 |
| has_binary_classes5_test.test | RUN | 0.193985 | 0.945866 | 1.272890 | 0.001411 | 0.001536 | 0.001332 |
| has_binary_classes4_test.test | RUN | 0.190235 | 0.925817 | 1.315374 | 0.001486 | 0.001755 | 0.001308 |
| has_binary_classes3_test.test | RUN | 0.188362 | 0.969270 | 1.262809 | 0.001398 | 0.001872 | 0.001157 |
| has_binary_classes2_test.test | RUN | 0.193392 | 0.955956 | 1.284029 | 0.001544 | 0.001822 | 0.001374 |
| has_binary_classes1_test.test | RUN | 0.191014 | 0.972989 | 1.238987 | 0.001516 | 0.001645 | 0.001308 |
| has_binary_classes0_test.test | RUN | 0.190331 | 0.946802 | 1.290883 | 0.001385 | 0.001797 | 0.001095 |
| function_traits_test.test | RUN | 0.091437 | 0.236583 | 0.286692 | 0.001406 | 0.001723 | 0.001260 |
| floating_point_promotion_test.test | RUN | 0.088975 | 0.228287 | 0.272501 | 0.001316 | 0.001820 | 0.001458 |
| extent_test.test | RUN | 0.087454 | 0.240254 | 0.280584 | 0.001324 | 0.001452 | 0.001327 |
| enable_if_test.test | RUN | 0.082743 | 0.212544 | 0.225388 | 0.001372 | 0.001612 | 0.001369 |
| disjunction_test.test | RUN | 0.086245 | 0.213608 | 0.231746 | 0.001463 | 0.001601 | 0.001260 |
| detected_test.test | RUN | 0.084579 | 0.204251 | 0.229446 | 0.001574 | 0.001532 | 0.001564 |
| detected_or_test.test | RUN | 0.088552 | 0.212988 | 0.234924 | 0.001486 | 0.001467 | 0.001239 |
| decay_test.test | RUN | 0.214495 | 0.782926 | 1.315544 | 0.001406 | 0.002024 | 0.001502 |
| cxx14_aliases_test.test | RUN | 0.133009 | 0.315496 | 0.379805 | 0.001337 | 0.001638 | 0.001316 |
| copy_reference_test.test | RUN | 0.085737 | 0.213901 | 0.237388 | 0.001266 | 0.001625 | 0.001470 |
| copy_cv_test.test | RUN | 0.086667 | 0.229187 | 0.256109 | 0.001687 | 0.001540 | 0.001540 |
| copy_cv_ref_test.test | RUN | 0.117625 | 0.363908 | 0.550568 | 0.001339 | 0.001746 | 0.001392 |
| conjunction_test.test | RUN | 0.084244 | 0.222297 | 0.252330 | 0.001592 | 0.001636 | 0.001478 |
| conditional_test.test | RUN | 0.082722 | 0.216557 | 0.240752 | 0.001264 | 0.001677 | 0.001215 |
| common_type_test.test | RUN | 0.112661 | 0.330122 | 0.462556 | 0.001378 | 0.001683 | 0.001184 |
| common_type_sfinae_test.test | RUN | 0.081404 | 0.213582 | 0.218318 | 0.001523 | 0.001634 | 0.001401 |
| common_type_sfinae2_test.test | RUN | 0.084029 | 0.222061 | 0.254739 | 0.001193 | 0.001564 | 0.001470 |
| common_type_6_test.test | RUN | 0.080450 | 0.223234 | 0.241223 | 0.001210 | 0.001655 | 0.001017 |
| common_type_5_test.test | RUN | 0.089487 | 0.214491 | 0.247391 | 0.001387 | 0.001620 | 0.001434 |
| common_type_4_test.test | RUN | 0.089616 | 0.230911 | 0.296811 | 0.001334 | 0.001423 | 0.001315 |
| common_type_3_test.test | RUN | 0.079434 | 0.201917 | 0.204577 | 0.001528 | 0.001732 | 0.002540 |
| common_type_2_test.test | RUN | 0.106124 | 0.303354 | 0.490250 | 0.001347 | 0.001804 | 0.001312 |
| alignment_of_test.test | RUN | 0.088991 | 0.259051 | 0.333212 | 0.001435 | 0.001712 | 0.001216 |
| alignment_of_a2_test.test | RUN | 0.089458 | 0.257272 | 0.302235 | 0.001636 | 0.001572 | 0.001404 |
| aligned_storage_test.test | RUN | 0.090365 | 0.251016 | 0.281908 | 0.001610 | 0.001809 | 0.001305 |
| aligned_storage_empy_test.test | RUN | 0.100966 | 0.294672 | 0.353777 | 0.001318 | 0.001760 | 0.001189 |
| aligned_storage_a2_test.test | RUN | 0.093328 | 0.251613 | 0.280074 | 0.001690 | 0.001913 | 0.001488 |
| add_volatile_test.test | RUN | 0.196478 | 0.692827 | 1.247575 | 0.001472 | 0.001726 | 0.001370 |
| add_rvalue_reference_test.test | RUN | 0.214146 | 0.767713 | 1.396765 | 0.001326 | 0.001696 | 0.001508 |
| add_reference_test.test | RUN | 0.216519 | 0.763794 | 1.352490 | 0.001478 | 0.001796 | 0.001511 |
| add_pointer_test.test | RUN | 0.142930 | 0.447553 | 0.710103 | 0.001556 | 0.001582 | 0.001364 |
| add_lvalue_reference_test.test | RUN | 0.219102 | 0.744102 | 1.355051 | 0.001595 | 0.001519 | 0.001408 |
| add_cv_test.test | RUN | 0.209689 | 0.696129 | 1.309694 | 0.001183 | 0.001235 | 0.001540 |
| add_const_test.test | RUN | 0.206757 | 0.710082 | 1.324555 | 0.001428 | 0.001712 | 0.001306 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.084586 | 0.196569 | 0.213882 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.083504 | 0.202262 | 0.224890 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.077789 | 0.195625 | 0.202833 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.079463 | 0.199807 | 0.218637 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.078693 | 0.197947 | 0.221040 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.079291 | 0.196976 | 0.196711 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.079537 | 0.192368 | 0.211414 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.078901 | 0.192485 | 0.207576 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.080244 | 0.192308 | 0.213635 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.083591 | 0.193281 | 0.212727 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.080978 | 0.189867 | 0.208892 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.082474 | 0.196788 | 0.209629 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.080308 | 0.197884 | 0.211668 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.082571 | 0.189508 | 0.214957 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.077080 | 0.185398 | 0.210551 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.076240 | 0.194312 | 0.217435 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.081271 | 0.194521 | 0.212377 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.082060 | 0.194440 | 0.221504 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.078873 | 0.193212 | 0.211679 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.077988 | 0.203343 | 0.211355 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.080302 | 0.201674 | 0.201973 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.083582 | 0.198481 | 0.209581 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.124905 | 0.417319 | 0.569935 | 0.001230 | 0.001415 | 0.001357 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.115704 | 0.424312 | 0.559531 | 0.001656 | 0.001640 | 0.001160 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.121986 | 0.427364 | 0.556318 | 0.001408 | 0.001405 | 0.001066 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.125676 | 0.411538 | 0.532938 | 0.001289 | 0.001433 | 0.001066 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.083423 | 0.294257 | 0.319236 | 0.001286 | 0.001324 | 0.001002 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.026× | 1.039×, 1.013× | 1.033× |
| clang | 1.023×† | 1.048×, 0.998× | 1.033× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52977589836).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.000839s | 0.000858s | 0.000836s | byte equality observed |
| add_cv_test.test | 10 | 0.000824s | 0.000864s | 0.000830s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.000838s | 0.000856s | 0.000835s | byte equality observed |
| add_pointer_test.test | 10 | 0.000844s | 0.000888s | 0.000835s | byte equality observed |
| add_reference_test.test | 10 | 0.000811s | 0.000873s | 0.000820s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.000852s | 0.000873s | 0.000846s | byte equality observed |
| add_volatile_test.test | 10 | 0.000831s | 0.000875s | 0.000856s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.000927s | 0.000960s | 0.000921s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.000838s | 0.000879s | 0.000846s | byte equality observed |
| aligned_storage_test.test | 10 | 0.000927s | 0.000947s | 0.000909s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.000838s | 0.000866s | 0.000835s | byte equality observed |
| alignment_of_test.test | 10 | 0.000855s | 0.000869s | 0.000862s | byte equality observed |
| common_type_2_test.test | 10 | 0.000860s | 0.000893s | 0.000878s | byte equality observed |
| common_type_3_test.test | 10 | 0.000835s | 0.000857s | 0.000881s | byte equality observed |
| common_type_4_test.test | 10 | 0.000839s | 0.000867s | 0.000843s | byte equality observed |
| common_type_5_test.test | 10 | 0.000829s | 0.000868s | 0.000838s | byte equality observed |
| common_type_6_test.test | 10 | 0.000838s | 0.000857s | 0.000871s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.000825s | 0.000876s | 0.000847s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.000854s | 0.000863s | 0.000846s | byte equality observed |
| common_type_test.test | 10 | 0.000832s | 0.000861s | 0.000848s | byte equality observed |
| conditional_test.test | 10 | 0.000830s | 0.000875s | 0.000835s | byte equality observed |
| conjunction_test.test | 10 | 0.000847s | 0.000875s | 0.000856s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.000832s | 0.000876s | 0.000841s | byte equality observed |
| copy_cv_test.test | 10 | 0.000824s | 0.000863s | 0.000852s | byte equality observed |
| copy_reference_test.test | 10 | 0.000853s | 0.000907s | 0.000861s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.000822s | 0.000873s | 0.000849s | byte equality observed |
| decay_test.test | 10 | 0.000845s | 0.000892s | 0.000837s | byte equality observed |
| detected_or_test.test | 10 | 0.000851s | 0.000871s | 0.000854s | byte equality observed |
| detected_test.test | 10 | 0.000826s | 0.000861s | 0.000862s | byte equality observed |
| disjunction_test.test | 10 | 0.000846s | 0.000884s | 0.000827s | byte equality observed |
| enable_if_test.test | 10 | 0.000825s | 0.000861s | 0.000856s | byte equality observed |
| extent_test.test | 10 | 0.000831s | 0.000865s | 0.000847s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.000844s | 0.000875s | 0.000861s | byte equality observed |
| function_traits_test.test | 10 | 0.000841s | 0.000879s | 0.000843s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.000835s | 0.000861s | 0.000847s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.000834s | 0.000849s | 0.000841s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.000827s | 0.000882s | 0.000846s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.000841s | 0.000873s | 0.000846s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.000829s | 0.000880s | 0.000831s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.000841s | 0.000873s | 0.000843s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.000822s | 0.000875s | 0.000851s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.000817s | 0.000858s | 0.000860s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.000835s | 0.000874s | 0.000848s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.000827s | 0.000851s | 0.000829s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.000853s | 0.000868s | 0.000868s | byte equality observed |
| has_bit_and_test.test | 10 | 0.000837s | 0.000880s | 0.000859s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.000850s | 0.000889s | 0.000847s | byte equality observed |
| has_bit_or_test.test | 10 | 0.000832s | 0.000899s | 0.000841s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.000841s | 0.000870s | 0.000869s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.000830s | 0.000856s | 0.000855s | byte equality observed |
| has_complement_test.test | 10 | 0.000829s | 0.000881s | 0.000857s | byte equality observed |
| has_dereference_test.test | 10 | 0.000816s | 0.000864s | 0.000816s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.000844s | 0.000858s | 0.000859s | byte equality observed |
| has_divides_test.test | 10 | 0.000838s | 0.000848s | 0.000856s | byte equality observed |
| has_equal_to_test.test | 10 | 0.000832s | 0.000883s | 0.000838s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.000854s | 0.000862s | 0.000835s | byte equality observed |
| has_greater_test.test | 10 | 0.000836s | 0.000869s | 0.000836s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.000827s | 0.000875s | 0.000845s | byte equality observed |
| has_left_shift_test.test | 10 | 0.000856s | 0.000860s | 0.000846s | byte equality observed |
| has_less_equal_test.test | 10 | 0.000835s | 0.000867s | 0.000856s | byte equality observed |
| has_less_test.test | 10 | 0.000844s | 0.000859s | 0.000841s | byte equality observed |
| has_logical_and_test.test | 10 | 0.000828s | 0.000858s | 0.000844s | byte equality observed |
| has_logical_not_test.test | 10 | 0.000845s | 0.000861s | 0.000827s | byte equality observed |
| has_logical_or_test.test | 10 | 0.000835s | 0.000862s | 0.000866s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.000855s | 0.000874s | 0.000866s | byte equality observed |
| has_minus_test.test | 10 | 0.000842s | 0.000876s | 0.000866s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.000848s | 0.000874s | 0.000856s | byte equality observed |
| has_modulus_test.test | 10 | 0.000839s | 0.000868s | 0.000829s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.000847s | 0.000885s | 0.000853s | byte equality observed |
| has_multiplies_test.test | 10 | 0.000843s | 0.000890s | 0.000834s | byte equality observed |
| has_negate_test.test | 10 | 0.000847s | 0.000849s | 0.000881s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.000850s | 0.000857s | 0.000837s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.000835s | 0.000880s | 0.000859s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.000834s | 0.000873s | 0.000837s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.000858s | 0.000860s | 0.000850s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.000836s | 0.000878s | 0.000857s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.000850s | 0.000861s | 0.000845s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.000850s | 0.000858s | 0.000838s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.000849s | 0.000887s | 0.000856s | byte equality observed |
| has_operator_new_test.test | 10 | 0.000842s | 0.000878s | 0.000850s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.000848s | 0.000867s | 0.000834s | byte equality observed |
| has_plus_test.test | 10 | 0.000819s | 0.000851s | 0.000863s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.000836s | 0.000866s | 0.000873s | byte equality observed |
| has_post_increment_test.test | 10 | 0.000837s | 0.000867s | 0.000874s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.000830s | 0.000887s | 0.000869s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.000842s | 0.000865s | 0.000857s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.000831s | 0.000869s | 0.000841s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.000837s | 0.000857s | 0.000839s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.000867s | 0.000880s | 0.000846s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.000837s | 0.000866s | 0.000860s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.000856s | 0.000857s | 0.000843s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.000865s | 0.000880s | 0.000836s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.000860s | 0.000872s | 0.000851s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.000861s | 0.000857s | 0.000847s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.000872s | 0.000867s | 0.000855s | byte equality observed |
| has_right_shift_test.test | 10 | 0.000848s | 0.000881s | 0.000835s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.000892s | 0.000946s | 0.000897s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.000880s | 0.000912s | 0.000900s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.000898s | 0.000937s | 0.000926s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.000866s | 0.000869s | 0.000841s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.000850s | 0.000873s | 0.000846s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.000859s | 0.000875s | 0.000825s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.000843s | 0.000877s | 0.000837s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.000846s | 0.000867s | 0.000839s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.000857s | 0.000874s | 0.000833s | byte equality observed |
| integral_constant_test.test | 10 | 0.000419s | 0.000425s | 0.000839s | byte equality observed |
| is_abstract_test.test | 10 | 0.000851s | 0.000886s | 0.000837s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.000849s | 0.000873s | 0.000821s | byte equality observed |
| is_array_test.test | 10 | 0.000853s | 0.000858s | 0.000829s | byte equality observed |
| is_assignable_test.test | 10 | 0.000862s | 0.000863s | 0.000840s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.000835s | 0.000855s | 0.000822s | byte equality observed |
| is_base_of_test.test | 10 | 0.000854s | 0.000858s | 0.000833s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.000865s | 0.000866s | 0.000819s | byte equality observed |
| is_class_test.test | 10 | 0.000857s | 0.000853s | 0.000844s | byte equality observed |
| is_complete_test.test | 10 | 0.000837s | 0.000841s | 0.000850s | byte equality observed |
| is_complex_test.test | 10 | 0.000880s | 0.000858s | 0.000826s | byte equality observed |
| is_compound_test.test | 10 | 0.000849s | 0.000881s | 0.000834s | byte equality observed |
| is_const_test.test | 10 | 0.000863s | 0.000864s | 0.000837s | byte equality observed |
| is_constructible_test.test | 10 | 0.000849s | 0.000862s | 0.000842s | byte equality observed |
| is_convertible_test.test | 10 | 0.000841s | 0.000863s | 0.000846s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.000848s | 0.000867s | 0.000846s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.000844s | 0.000881s | 0.000828s | byte equality observed |
| is_default_constr_test.test | 10 | 0.000869s | 0.000896s | 0.000848s | byte equality observed |
| is_destructible_test.test | 10 | 0.000842s | 0.000866s | 0.000849s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.000855s | 0.000876s | 0.000843s | byte equality observed |
| is_detected_test.test | 10 | 0.000815s | 0.000851s | 0.000846s | byte equality observed |
| is_empty_test.test | 10 | 0.000834s | 0.000887s | 0.000839s | byte equality observed |
| is_enum_test.test | 10 | 0.000826s | 0.000879s | 0.000862s | byte equality observed |
| is_final_test.test | 10 | 0.000843s | 0.000860s | 0.000857s | byte equality observed |
| is_float_test.test | 10 | 0.000834s | 0.000893s | 0.000829s | byte equality observed |
| is_floating_point_test.test | 10 | 0.000842s | 0.000851s | 0.000844s | byte equality observed |
| is_function_test.test | 10 | 0.000817s | 0.000868s | 0.000844s | byte equality observed |
| is_fundamental_test.test | 10 | 0.000815s | 0.000865s | 0.000835s | byte equality observed |
| is_integral_test.test | 10 | 0.000843s | 0.000872s | 0.000860s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.000840s | 0.000874s | 0.000842s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.000830s | 0.000872s | 0.000860s | byte equality observed |
| is_member_func_test.test | 10 | 0.000823s | 0.000852s | 0.000843s | byte equality observed |
| is_member_obj_test.test | 10 | 0.000840s | 0.000880s | 0.000843s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.000834s | 0.000873s | 0.000855s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.000846s | 0.000860s | 0.000865s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.000830s | 0.000871s | 0.000857s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.000836s | 0.000876s | 0.000841s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.000827s | 0.000892s | 0.000849s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.000836s | 0.000858s | 0.000858s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.000832s | 0.000867s | 0.000841s | byte equality observed |
| is_object_test.test | 10 | 0.000842s | 0.000885s | 0.000865s | byte equality observed |
| is_pod_test.test | 10 | 0.000844s | 0.000882s | 0.000836s | byte equality observed |
| is_pointer_test.test | 10 | 0.000830s | 0.000878s | 0.000848s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.000825s | 0.000882s | 0.000860s | byte equality observed |
| is_reference_test.test | 10 | 0.000830s | 0.000883s | 0.000831s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.000836s | 0.000883s | 0.000877s | byte equality observed |
| is_same_test.test | 10 | 0.000847s | 0.000857s | 0.000845s | byte equality observed |
| is_scalar_test.test | 10 | 0.000838s | 0.000869s | 0.000830s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.000836s | 0.000878s | 0.000847s | byte equality observed |
| is_signed_test.test | 10 | 0.000849s | 0.000877s | 0.000856s | byte equality observed |
| is_stateless_test.test | 10 | 0.000838s | 0.000873s | 0.000845s | byte equality observed |
| is_swappable_test.test | 10 | 0.000847s | 0.000850s | 0.000832s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.000862s | 0.000926s | 0.000888s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.000849s | 0.000866s | 0.000853s | byte equality observed |
| is_union_test.test | 10 | 0.000855s | 0.000899s | 0.000826s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.000848s | 0.000866s | 0.000863s | byte equality observed |
| is_unsigned_test.test | 10 | 0.000829s | 0.000873s | 0.000837s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.000850s | 0.000895s | 0.000850s | byte equality observed |
| is_void_test.test | 10 | 0.000827s | 0.000880s | 0.000840s | byte equality observed |
| is_volatile_test.test | 10 | 0.000834s | 0.000863s | 0.000831s | byte equality observed |
| make_signed_test.test | 10 | 0.000838s | 0.000872s | 0.000843s | byte equality observed |
| make_unsigned_test.test | 10 | 0.000847s | 0.000868s | 0.000838s | byte equality observed |
| make_void_test.test | 10 | 0.000850s | 0.000873s | 0.000839s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000411s | 0.000440s | 0.000850s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000408s | 0.000438s | 0.000828s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000406s | 0.000433s | 0.000871s | byte equality observed |
| negation_test.test | 10 | 0.000860s | 0.000941s | 0.000831s | byte equality observed |
| promote_basic_test.test | 10 | 0.000409s | 0.000417s | 0.000859s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000405s | 0.000443s | 0.000841s | byte equality observed |
| promote_enum_test.test | 10 | 0.000414s | 0.000442s | 0.000845s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000418s | 0.000425s | 0.000870s | byte equality observed |
| rank_test.test | 10 | 0.000879s | 0.000953s | 0.000857s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.000833s | 0.000882s | 0.000860s | byte equality observed |
| remove_bounds_test.test | 10 | 0.000841s | 0.000868s | 0.000830s | byte equality observed |
| remove_const_test.test | 10 | 0.000834s | 0.000875s | 0.000851s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.000847s | 0.000866s | 0.000845s | byte equality observed |
| remove_cv_test.test | 10 | 0.000834s | 0.000893s | 0.000841s | byte equality observed |
| remove_extent_test.test | 10 | 0.000851s | 0.000871s | 0.000856s | byte equality observed |
| remove_pointer_test.test | 10 | 0.000842s | 0.000882s | 0.000850s | byte equality observed |
| remove_reference_test.test | 10 | 0.000836s | 0.000901s | 0.000833s | byte equality observed |
| remove_volatile_test.test | 10 | 0.000834s | 0.000852s | 0.000821s | byte equality observed |
| tricky_abstract_type_test.test | 6 | 0.000822s | 0.000868s | 0.000857s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.000837s | 0.000873s | 0.000847s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.000834s | 0.000866s | 0.000830s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.000837s | 0.000865s | 0.000833s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.000814s | 0.000884s | 0.000842s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.000826s | 0.000880s | 0.000835s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.000837s | 0.000892s | 0.000839s | byte equality observed |
| type_identity_test.test | 10 | 0.000849s | 0.000890s | 0.000817s | byte equality observed |
| type_traits_test.test | 10 | 0.000410s | 0.000430s | 0.000865s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.000941s | 0.001002s | 0.000932s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52977589836).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
