# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.100152 | 0.273857 | 0.372192 | 0.001218 | 0.001211 | 0.001272 |
| type_traits_test.test | RUN | 0.127545 | 0.272712 | 0.373524 | 0.000428 | 0.000456 | 0.001122 |
| type_identity_test.test | RUN | 0.271589 | 0.925471 | 1.945558 | 0.001276 | 0.001238 | 0.001235 |
| tricky_rvalue_test.test | RUN | 0.088886 | 0.213785 | 0.295208 | 0.001243 | 0.001314 | 0.001119 |
| tricky_partial_spec_test.test | RUN | 0.107831 | 0.294862 | 0.462519 | 0.001083 | 0.001240 | 0.001251 |
| tricky_is_enum_test.test | RUN | 0.085235 | 0.202035 | 0.268064 | 0.001322 | 0.001314 | 0.001195 |
| tricky_incomplete_type_test.test | RUN | 0.134705 | 0.311757 | 0.451101 | 0.001218 | 0.001160 | 0.001155 |
| tricky_function_type_test.test | RUN | 0.116303 | 0.322334 | 0.516897 | 0.001114 | 0.001165 | 0.001084 |
| tricky_add_pointer_test.test | RUN | 0.179536 | 0.557131 | 1.127836 | 0.001166 | 0.001210 | 0.001199 |
| tricky_abstract_type_test.test | RUN | 0.091282 | 0.210147 | 0.286498 | 0.001242 | 0.001123 | 0.001195 |
| remove_volatile_test.test | RUN | 0.244532 | 0.800221 | 1.737922 | 0.001258 | 0.001288 | 0.001155 |
| remove_reference_test.test | RUN | 0.251635 | 0.838208 | 1.794914 | 0.001066 | 0.001291 | 0.001138 |
| remove_pointer_test.test | RUN | 0.262042 | 0.890221 | 1.909948 | 0.001231 | 0.001229 | 0.001247 |
| remove_extent_test.test | RUN | 0.255068 | 0.850271 | 1.838447 | 0.001186 | 0.001144 | 0.001276 |
| remove_cv_test.test | RUN | 0.249365 | 0.847933 | 1.893789 | 0.001256 | 0.001229 | 0.001193 |
| remove_cv_ref_test.test | RUN | 0.530206 | 2.080783 | 4.391392 | 0.001062 | 0.001133 | 0.001180 |
| remove_const_test.test | RUN | 0.244226 | 0.797631 | 1.748180 | 0.001280 | 0.001327 | 0.001128 |
| remove_bounds_test.test | RUN | 0.253575 | 0.851319 | 1.877816 | 0.001273 | 0.001346 | 0.001098 |
| remove_all_extents_test.test | RUN | 0.249152 | 0.851539 | 1.723490 | 0.001145 | 0.001226 | 0.001127 |
| rank_test.test | RUN | 0.091253 | 0.208686 | 0.297445 | 0.001158 | 0.001169 | 0.001113 |
| promote_mpl_test.test | RUN | 0.073781 | 0.190506 | 0.215269 | 0.000460 | 0.000449 | 0.000923 |
| promote_enum_test.test | RUN | 0.015591 | 0.044550 | 0.052750 | 0.000430 | 0.000498 | 0.001141 |
| promote_enum_msvc_bug_test.test | RUN | 0.014733 | 0.039615 | 0.043093 | 0.000480 | 0.000434 | 0.001168 |
| promote_basic_test.test | RUN | 0.019061 | 0.051951 | 0.052496 | 0.000488 | 0.000486 | 0.001114 |
| negation_test.test | RUN | 0.082879 | 0.195891 | 0.269213 | 0.001203 | 0.001024 | 0.001167 |
| mpl_interop_test3.test | RUN | 0.069287 | 0.183983 | 0.199039 | 0.000491 | 0.000453 | 0.001242 |
| mpl_interop_test2.test | RUN | 0.024977 | 0.053132 | 0.055733 | 0.000516 | 0.000424 | 0.001246 |
| mpl_interop_test1.test | RUN | 0.013785 | 0.036996 | 0.038796 | 0.000434 | 0.000478 | 0.001088 |
| make_void_test.test | RUN | 0.088703 | 0.209999 | 0.288832 | 0.001213 | 0.001296 | 0.001142 |
| make_unsigned_test.test | RUN | 0.107753 | 0.281424 | 0.410715 | 0.001377 | 0.001229 | 0.001048 |
| make_signed_test.test | RUN | 0.104742 | 0.285298 | 0.392696 | 0.000967 | 0.001127 | 0.001185 |
| is_volatile_test.test | RUN | 0.093628 | 0.241048 | 0.336983 | 0.001058 | 0.001147 | 0.001151 |
| is_void_test.test | RUN | 0.089692 | 0.260031 | 0.306104 | 0.001310 | 0.001258 | 0.001091 |
| is_virtual_base_of_test.test | RUN | 0.105500 | 0.281748 | 0.430122 | 0.001261 | 0.001251 | 0.001067 |
| is_unsigned_test.test | RUN | 0.095817 | 0.234022 | 0.318554 | 0.001162 | 0.001099 | 0.001269 |
| is_unscoped_enum_test.test | RUN | 0.088787 | 0.246071 | 0.267802 | 0.001073 | 0.001057 | 0.001036 |
| is_union_test.test | RUN | 0.097908 | 0.267351 | 0.389160 | 0.001397 | 0.001199 | 0.001268 |
| is_unbounded_array_test.test | RUN | 0.090018 | 0.224319 | 0.304183 | 0.001480 | 0.001131 | 0.001190 |
| is_trivially_copyable_test.test | RUN | 0.148579 | 0.473141 | 0.778191 | 0.001207 | 0.001360 | 0.001040 |
| is_swappable_test.test | RUN | 0.120455 | 0.350343 | 0.586942 | 0.001227 | 0.001110 | 0.001261 |
| is_stateless_test.test | RUN | 0.136861 | 0.402436 | 0.657241 | 0.000913 | 0.001154 | 0.001270 |
| is_signed_test.test | RUN | 0.093338 | 0.231928 | 0.332802 | 0.001334 | 0.001120 | 0.001208 |
| is_scoped_enum_test.test | RUN | 0.091543 | 0.212648 | 0.266561 | 0.001144 | 0.001203 | 0.001172 |
| is_scalar_test.test | RUN | 0.118388 | 0.365216 | 0.574836 | 0.001148 | 0.001171 | 0.001058 |
| is_same_test.test | RUN | 0.087347 | 0.222588 | 0.306445 | 0.001236 | 0.001072 | 0.001100 |
| is_rvalue_reference_test.test | RUN | 0.092874 | 0.243391 | 0.352359 | 0.001377 | 0.001180 | 0.001099 |
| is_reference_test.test | RUN | 0.095552 | 0.253344 | 0.353993 | 0.001125 | 0.001209 | 0.001065 |
| is_polymorphic_test.test | RUN | 0.098839 | 0.262156 | 0.375299 | 0.001233 | 0.001253 | 0.001045 |
| is_pointer_test.test | RUN | 0.098494 | 0.256177 | 0.371405 | 0.001165 | 0.000880 | 0.001013 |
| is_pod_test.test | RUN | 0.126324 | 0.411174 | 0.667947 | 0.001224 | 0.001291 | 0.001109 |
| is_object_test.test | RUN | 0.088056 | 0.218282 | 0.283772 | 0.001146 | 0.001221 | 0.001026 |
| is_nothrow_swappable_test.test | RUN | 0.129079 | 0.381454 | 0.617887 | 0.001244 | 0.001095 | 0.001086 |
| is_nothrow_move_constructible_test.test | RUN | 0.126071 | 0.393527 | 0.651764 | 0.001286 | 0.001072 | 0.000753 |
| is_nothrow_move_assignable_test.test | RUN | 0.126516 | 0.398491 | 0.656088 | 0.001191 | 0.001093 | 0.001081 |
| is_noncopyable_test.test | RUN | 0.088962 | 0.219272 | 0.283027 | 0.001227 | 0.001195 | 0.001074 |
| is_member_pointer_test.test | RUN | 0.091700 | 0.218008 | 0.296320 | 0.001187 | 0.001233 | 0.001094 |
| is_member_obj_test.test | RUN | 0.091668 | 0.221973 | 0.310509 | 0.001185 | 0.001149 | 0.001152 |
| is_member_func_test.test | RUN | 0.095560 | 0.236986 | 0.317850 | 0.001298 | 0.001264 | 0.001042 |
| is_lvalue_reference_test.test | RUN | 0.095305 | 0.244703 | 0.354162 | 0.001301 | 0.001182 | 0.001047 |
| is_list_constructible_test.test | RUN | 0.110988 | 0.289971 | 0.395463 | 0.001289 | 0.001157 | 0.001272 |
| is_integral_test.test | RUN | 0.114221 | 0.346990 | 0.550111 | 0.001135 | 0.001015 | 0.001075 |
| is_fundamental_test.test | RUN | 0.116671 | 0.357585 | 0.550915 | 0.001237 | 0.001072 | 0.001042 |
| is_function_test.test | RUN | 0.091804 | 0.237292 | 0.330651 | 0.001121 | 0.001233 | 0.000989 |
| is_floating_point_test.test | RUN | 0.097608 | 0.254774 | 0.356079 | 0.001146 | 0.001029 | 0.000983 |
| is_float_test.test | RUN | 0.092893 | 0.249988 | 0.361711 | 0.001402 | 0.001171 | 0.001090 |
| is_final_test.test | RUN | 0.096806 | 0.256401 | 0.365011 | 0.001245 | 0.001049 | 0.001000 |
| is_enum_test.test | RUN | 0.089754 | 0.214917 | 0.281366 | 0.001157 | 0.001133 | 0.000918 |
| is_empty_test.test | RUN | 0.094856 | 0.233328 | 0.320775 | 0.001126 | 0.001182 | 0.001073 |
| is_detected_test.test | RUN | 0.084809 | 0.198384 | 0.264155 | 0.001328 | 0.000880 | 0.001031 |
| is_detected_exact_test.test | RUN | 0.087291 | 0.203416 | 0.257660 | 0.001260 | 0.001221 | 0.000993 |
| is_destructible_test.test | RUN | 0.124647 | 0.384727 | 0.622156 | 0.000999 | 0.001119 | 0.001199 |
| is_default_constr_test.test | RUN | 0.128397 | 0.403951 | 0.645959 | 0.001306 | 0.001158 | 0.001188 |
| is_copy_constructible_test.test | RUN | 0.131947 | 0.418853 | 0.682584 | 0.001270 | 0.001091 | 0.001177 |
| is_copy_assignable_test.test | RUN | 0.133958 | 0.412314 | 0.678401 | 0.001139 | 0.001036 | 0.001143 |
| is_convertible_test.test | RUN | 0.124796 | 0.371216 | 0.548091 | 0.001076 | 0.001231 | 0.001020 |
| is_constructible_test.test | RUN | 0.103080 | 0.273480 | 0.385973 | 0.001146 | 0.001137 | 0.001112 |
| is_const_test.test | RUN | 0.093798 | 0.234666 | 0.322839 | 0.001326 | 0.001206 | 0.000980 |
| is_compound_test.test | RUN | 0.089050 | 0.210286 | 0.265777 | 0.001215 | 0.001196 | 0.001052 |
| is_complex_test.test | RUN | 0.113930 | 0.270597 | 0.363459 | 0.001196 | 0.001155 | 0.001043 |
| is_complete_test.test | RUN | 0.102858 | 0.278795 | 0.420371 | 0.001211 | 0.001131 | 0.000993 |
| is_class_test.test | RUN | 0.096323 | 0.245534 | 0.352001 | 0.001172 | 0.001171 | 0.001061 |
| is_bounded_array_test.test | RUN | 0.089622 | 0.225654 | 0.295166 | 0.001363 | 0.001134 | 0.001019 |
| is_base_of_test.test | RUN | 0.099422 | 0.239779 | 0.347863 | 0.001212 | 0.001188 | 0.001059 |
| is_base_and_derived_test.test | RUN | 0.094567 | 0.236736 | 0.340679 | 0.001202 | 0.001282 | 0.001128 |
| is_assignable_test.test | RUN | 0.117101 | 0.338409 | 0.505419 | 0.001250 | 0.001145 | 0.001103 |
| is_array_test.test | RUN | 0.092488 | 0.231074 | 0.329901 | 0.001387 | 0.001259 | 0.000974 |
| is_arithmetic_test.test | RUN | 0.114206 | 0.326782 | 0.561318 | 0.001176 | 0.001253 | 0.001081 |
| is_abstract_test.test | RUN | 0.212951 | 0.925785 | 1.955012 | 0.001176 | 0.001207 | 0.001039 |
| integral_constant_test.test | RUN | 0.013855 | 0.034402 | 0.036764 | 0.000479 | 0.000483 | 0.000990 |
| has_virtual_destructor_test.test | RUN | 0.097623 | 0.265692 | 0.402427 | 0.001245 | 0.001198 | 0.001105 |
| has_unary_plus_test.test | RUN | 0.194172 | 0.956291 | 1.441351 | 0.001255 | 0.001365 | 0.001053 |
| has_unary_minus_test.test | RUN | 0.190591 | 0.957342 | 1.397804 | 0.001241 | 0.001206 | 0.001162 |
| has_trivial_move_constructor_test.test | RUN | 0.123393 | 0.412305 | 0.661573 | 0.001330 | 0.001098 | 0.001185 |
| has_trivial_move_assign_test.test | RUN | 0.128142 | 0.399728 | 0.644337 | 0.001161 | 0.001152 | 0.001044 |
| has_trivial_destructor_test.test | RUN | 0.128749 | 0.401632 | 0.647093 | 0.001253 | 0.001118 | 0.001032 |
| has_trivial_copy_test.test | RUN | 0.133699 | 0.440188 | 0.679215 | 0.001475 | 0.001284 | 0.001101 |
| has_trivial_constr_test.test | RUN | 0.134149 | 0.436033 | 0.684028 | 0.001127 | 0.001264 | 0.001123 |
| has_trivial_assign_test.test | RUN | 0.134568 | 0.437643 | 0.672829 | 0.001324 | 0.001250 | 0.001133 |
| has_right_shift_test.test | RUN | 0.202909 | 0.773906 | 1.538416 | 0.001250 | 0.001210 | 0.001036 |
| has_right_shift_assign_test.test | RUN | 0.193156 | 0.736359 | 1.409927 | 0.001023 | 0.001349 | 0.001019 |
| has_prefix_classes3_test.test | RUN | 0.139519 | 0.442421 | 0.752764 | 0.001035 | 0.001091 | 0.001081 |
| has_prefix_classes2_test.test | RUN | 0.142312 | 0.432710 | 0.727390 | 0.001207 | 0.001170 | 0.001136 |
| has_prefix_classes1_test.test | RUN | 0.139333 | 0.441541 | 0.705738 | 0.001097 | 0.001274 | 0.001071 |
| has_prefix_classes0_test.test | RUN | 0.137683 | 0.443184 | 0.718915 | 0.001100 | 0.001071 | 0.001025 |
| has_pre_increment_test.test | RUN | 0.192538 | 0.985983 | 1.412771 | 0.001104 | 0.001254 | 0.001111 |
| has_pre_decrement_test.test | RUN | 0.193912 | 0.984043 | 1.401934 | 0.001288 | 0.001177 | 0.000977 |
| has_postfix_classes3_test.test | RUN | 0.138155 | 0.440403 | 0.723892 | 0.001335 | 0.001323 | 0.001023 |
| has_postfix_classes2_test.test | RUN | 0.138103 | 0.440297 | 0.703423 | 0.001246 | 0.001090 | 0.001032 |
| has_postfix_classes1_test.test | RUN | 0.140330 | 0.446728 | 0.710923 | 0.001166 | 0.001232 | 0.001072 |
| has_postfix_classes0_test.test | RUN | 0.142755 | 0.438457 | 0.733356 | 0.001312 | 0.001159 | 0.001060 |
| has_post_increment_test.test | RUN | 0.194679 | 0.982213 | 1.429264 | 0.001391 | 0.001320 | 0.001142 |
| has_post_decrement_test.test | RUN | 0.193172 | 0.991878 | 1.427335 | 0.001134 | 0.001063 | 0.001099 |
| has_plus_test.test | RUN | 0.194635 | 0.739554 | 1.396516 | 0.001184 | 0.001063 | 0.001179 |
| has_plus_assign_test.test | RUN | 0.198503 | 0.749775 | 1.420104 | 0.001239 | 0.001083 | 0.001022 |
| has_operator_new_test.test | RUN | 0.128468 | 0.392766 | 0.640449 | 0.001165 | 0.001198 | 0.001045 |
| has_nothrow_destructor_test.test | RUN | 0.131104 | 0.433633 | 0.662785 | 0.001240 | 0.001140 | 0.000994 |
| has_nothrow_copy_test.test | RUN | 0.131236 | 0.404741 | 0.663557 | 0.001107 | 0.001096 | 0.001078 |
| has_nothrow_constr_test.test | RUN | 0.124462 | 0.398811 | 0.662861 | 0.001282 | 0.001085 | 0.001074 |
| has_nothrow_assign_test.test | RUN | 0.127974 | 0.405663 | 0.654515 | 0.001192 | 0.001149 | 0.000982 |
| has_not_equal_to_test.test | RUN | 0.195027 | 0.931649 | 1.439324 | 0.001346 | 0.001233 | 0.001095 |
| has_negate_test.test | RUN | 0.185699 | 0.707613 | 1.332807 | 0.001057 | 0.001155 | 0.001160 |
| has_multiplies_test.test | RUN | 0.193842 | 0.720566 | 1.473766 | 0.001148 | 0.001120 | 0.001018 |
| has_multiplies_assign_test.test | RUN | 0.196216 | 0.732969 | 1.469853 | 0.001233 | 0.001360 | 0.001028 |
| has_modulus_test.test | RUN | 0.193881 | 0.741849 | 1.409510 | 0.001200 | 0.001205 | 0.001122 |
| has_modulus_assign_test.test | RUN | 0.194272 | 0.738060 | 1.391347 | 0.001137 | 0.001239 | 0.001108 |
| has_minus_test.test | RUN | 0.200355 | 0.747913 | 1.468964 | 0.001146 | 0.001030 | 0.001133 |
| has_minus_assign_test.test | RUN | 0.201604 | 0.748108 | 1.474503 | 0.001123 | 0.001166 | 0.000992 |
| has_logical_or_test.test | RUN | 0.195015 | 0.739839 | 1.412794 | 0.001357 | 0.001201 | 0.001061 |
| has_logical_not_test.test | RUN | 0.187572 | 0.715372 | 1.353876 | 0.001220 | 0.001213 | 0.001150 |
| has_logical_and_test.test | RUN | 0.190705 | 0.736475 | 1.464207 | 0.001182 | 0.001044 | 0.001359 |
| has_less_test.test | RUN | 0.195947 | 0.923336 | 1.474397 | 0.001426 | 0.001258 | 0.001160 |
| has_less_equal_test.test | RUN | 0.193840 | 0.931843 | 1.429596 | 0.001414 | 0.001225 | 0.001090 |
| has_left_shift_test.test | RUN | 0.220053 | 0.927937 | 1.768280 | 0.001202 | 0.001254 | 0.001120 |
| has_left_shift_assign_test.test | RUN | 0.192869 | 0.720050 | 1.463489 | 0.001183 | 0.001252 | 0.001040 |
| has_greater_test.test | RUN | 0.197690 | 0.937862 | 1.478284 | 0.001184 | 0.001293 | 0.000969 |
| has_greater_equal_test.test | RUN | 0.196084 | 0.937839 | 1.397572 | 0.001148 | 0.001172 | 0.001190 |
| has_equal_to_test.test | RUN | 0.196417 | 0.926271 | 1.401490 | 0.001206 | 0.001174 | 0.001169 |
| has_divides_test.test | RUN | 0.191075 | 0.726288 | 1.511774 | 0.001148 | 0.001145 | 0.001199 |
| has_divides_assign_test.test | RUN | 0.197380 | 0.739312 | 1.493545 | 0.001140 | 0.001302 | 0.001037 |
| has_dereference_test.test | RUN | 0.185631 | 0.709263 | 1.335186 | 0.001057 | 0.001226 | 0.001093 |
| has_complement_test.test | RUN | 0.192464 | 0.966990 | 1.385042 | 0.001228 | 0.001184 | 0.001117 |
| has_bit_xor_test.test | RUN | 0.194314 | 0.732160 | 1.457189 | 0.001377 | 0.001199 | 0.001060 |
| has_bit_xor_assign_test.test | RUN | 0.197311 | 0.739225 | 1.448725 | 0.001205 | 0.001222 | 0.001045 |
| has_bit_or_test.test | RUN | 0.194280 | 0.724531 | 1.397057 | 0.001231 | 0.001282 | 0.001073 |
| has_bit_or_assign_test.test | RUN | 0.194997 | 0.744009 | 1.394463 | 0.001134 | 0.001060 | 0.001065 |
| has_bit_and_test.test | RUN | 0.193834 | 0.729172 | 1.509800 | 0.001294 | 0.001041 | 0.001012 |
| has_bit_and_assign_test.test | RUN | 0.195376 | 0.736361 | 1.503767 | 0.001216 | 0.001259 | 0.001002 |
| has_binary_classes9_test.test | RUN | 0.210360 | 0.870168 | 1.597790 | 0.001360 | 0.001333 | 0.001106 |
| has_binary_classes8_test.test | RUN | 0.211330 | 0.883050 | 1.597710 | 0.001260 | 0.001305 | 0.001127 |
| has_binary_classes7_test.test | RUN | 0.208430 | 0.861356 | 1.672317 | 0.001434 | 0.001214 | 0.001022 |
| has_binary_classes6_test.test | RUN | 0.208231 | 0.854137 | 1.667572 | 0.001249 | 0.001256 | 0.001133 |
| has_binary_classes5_test.test | RUN | 0.207491 | 0.844732 | 1.589594 | 0.001386 | 0.001249 | 0.001066 |
| has_binary_classes4_test.test | RUN | 0.210059 | 0.870637 | 1.656259 | 0.001358 | 0.001255 | 0.001223 |
| has_binary_classes3_test.test | RUN | 0.211685 | 0.863888 | 1.623225 | 0.001186 | 0.001125 | 0.001043 |
| has_binary_classes2_test.test | RUN | 0.211044 | 0.893803 | 1.628462 | 0.001409 | 0.001303 | 0.001014 |
| has_binary_classes1_test.test | RUN | 0.209013 | 0.866784 | 1.651954 | 0.001252 | 0.001340 | 0.001151 |
| has_binary_classes0_test.test | RUN | 0.210923 | 0.888864 | 1.605093 | 0.000976 | 0.001136 | 0.001106 |
| function_traits_test.test | RUN | 0.093791 | 0.236164 | 0.327594 | 0.001163 | 0.001232 | 0.001026 |
| floating_point_promotion_test.test | RUN | 0.089052 | 0.228517 | 0.316360 | 0.001119 | 0.001132 | 0.000966 |
| extent_test.test | RUN | 0.095388 | 0.229937 | 0.336399 | 0.001176 | 0.001028 | 0.001132 |
| enable_if_test.test | RUN | 0.085090 | 0.199334 | 0.259777 | 0.001266 | 0.001340 | 0.001055 |
| disjunction_test.test | RUN | 0.088000 | 0.207555 | 0.275937 | 0.001164 | 0.001173 | 0.000953 |
| detected_test.test | RUN | 0.086835 | 0.196237 | 0.249828 | 0.000924 | 0.001188 | 0.001031 |
| detected_or_test.test | RUN | 0.092502 | 0.206526 | 0.279885 | 0.001419 | 0.001151 | 0.001014 |
| decay_test.test | RUN | 0.241844 | 0.799928 | 1.529534 | 0.001243 | 0.001313 | 0.001166 |
| cxx14_aliases_test.test | RUN | 0.138793 | 0.302627 | 0.420025 | 0.001291 | 0.001261 | 0.001078 |
| copy_reference_test.test | RUN | 0.088258 | 0.203797 | 0.276885 | 0.001200 | 0.001279 | 0.001075 |
| copy_cv_test.test | RUN | 0.096054 | 0.210849 | 0.297531 | 0.001345 | 0.001100 | 0.001027 |
| copy_cv_ref_test.test | RUN | 0.130342 | 0.367898 | 0.634024 | 0.001232 | 0.001225 | 0.001148 |
| conjunction_test.test | RUN | 0.089716 | 0.208898 | 0.280232 | 0.001251 | 0.001374 | 0.001062 |
| conditional_test.test | RUN | 0.089878 | 0.206722 | 0.268502 | 0.001128 | 0.001102 | 0.001041 |
| common_type_test.test | RUN | 0.121389 | 0.312920 | 0.525153 | 0.001309 | 0.001004 | 0.001086 |
| common_type_sfinae_test.test | RUN | 0.087397 | 0.199736 | 0.248965 | 0.001086 | 0.001302 | 0.001052 |
| common_type_sfinae2_test.test | RUN | 0.090577 | 0.205202 | 0.275226 | 0.001239 | 0.001240 | 0.001008 |
| common_type_6_test.test | RUN | 0.091278 | 0.212441 | 0.285008 | 0.001181 | 0.001053 | 0.000917 |
| common_type_5_test.test | RUN | 0.092331 | 0.208631 | 0.282053 | 0.001234 | 0.001233 | 0.001019 |
| common_type_4_test.test | RUN | 0.097087 | 0.225254 | 0.328756 | 0.001285 | 0.001071 | 0.000818 |
| common_type_3_test.test | RUN | 0.086085 | 0.192592 | 0.249711 | 0.001157 | 0.001071 | 0.001100 |
| common_type_2_test.test | RUN | 0.118411 | 0.310256 | 0.496934 | 0.001411 | 0.001177 | 0.001047 |
| alignment_of_test.test | RUN | 0.097388 | 0.247340 | 0.332721 | 0.001263 | 0.001326 | 0.001014 |
| alignment_of_a2_test.test | RUN | 0.095651 | 0.248272 | 0.328307 | 0.001475 | 0.001212 | 0.001009 |
| aligned_storage_test.test | RUN | 0.098930 | 0.243340 | 0.305527 | 0.001176 | 0.001147 | 0.001170 |
| aligned_storage_empy_test.test | RUN | 0.110383 | 0.271742 | 0.408468 | 0.001144 | 0.001241 | 0.001040 |
| aligned_storage_a2_test.test | RUN | 0.095380 | 0.241483 | 0.305267 | 0.001260 | 0.001417 | 0.001132 |
| add_volatile_test.test | RUN | 0.221370 | 0.700196 | 1.463562 | 0.001066 | 0.001315 | 0.001128 |
| add_rvalue_reference_test.test | RUN | 0.244723 | 0.773585 | 1.673273 | 0.001180 | 0.001085 | 0.001155 |
| add_reference_test.test | RUN | 0.239324 | 0.769043 | 1.639788 | 0.001209 | 0.001063 | 0.001096 |
| add_pointer_test.test | RUN | 0.153632 | 0.447918 | 0.871210 | 0.001156 | 0.001312 | 0.001146 |
| add_lvalue_reference_test.test | RUN | 0.239467 | 0.770725 | 1.638778 | 0.001307 | 0.001139 | 0.001060 |
| add_cv_test.test | RUN | 0.228144 | 0.718011 | 1.498372 | 0.001356 | 0.001136 | 0.001018 |
| add_const_test.test | RUN | 0.228323 | 0.738244 | 1.535587 | 0.001209 | 0.001129 | 0.001049 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.081783 | 0.189719 | 0.247914 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.085229 | 0.196730 | 0.256760 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.080632 | 0.184267 | 0.246189 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.081946 | 0.190956 | 0.236016 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.082354 | 0.188718 | 0.243720 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.081190 | 0.187391 | 0.247357 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.082464 | 0.188604 | 0.246436 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.081470 | 0.187140 | 0.241205 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.081692 | 0.185340 | 0.242406 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.081604 | 0.188440 | 0.246376 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.081390 | 0.187185 | 0.243122 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.081228 | 0.190227 | 0.242398 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.080981 | 0.188268 | 0.243103 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.082102 | 0.185848 | 0.243672 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.080512 | 0.187138 | 0.242310 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.080928 | 0.186934 | 0.239130 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.081246 | 0.186044 | 0.242118 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.082165 | 0.187012 | 0.246238 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.081814 | 0.187387 | 0.241921 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.081102 | 0.185496 | 0.244737 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.081746 | 0.186867 | 0.242855 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.082418 | 0.186041 | 0.249240 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.130232 | 0.402321 | 0.656799 | 0.001108 | 0.001104 | 0.001114 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.124963 | 0.395483 | 0.659002 | 0.001274 | 0.001253 | 0.001091 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.125507 | 0.402329 | 0.643729 | 0.000931 | 0.001063 | 0.000741 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.129257 | 0.401679 | 0.647863 | 0.000855 | 0.000748 | 0.000701 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.082378 | 0.277339 | 0.451163 | 0.000927 | 0.000821 | 0.000814 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.996× | 0.994×, 0.998× | 0.998× |
| clang | 1.023× | 1.018×, 1.028× | 0.992× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52910826791).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.000767s | 0.000762s | 0.000774s | byte equality observed |
| add_cv_test.test | 10 | 0.000766s | 0.000774s | 0.000766s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.000772s | 0.000745s | 0.000763s | byte equality observed |
| add_pointer_test.test | 10 | 0.000761s | 0.000746s | 0.000779s | byte equality observed |
| add_reference_test.test | 10 | 0.000786s | 0.000769s | 0.000761s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.000793s | 0.000783s | 0.000757s | byte equality observed |
| add_volatile_test.test | 10 | 0.000796s | 0.000791s | 0.000775s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.000805s | 0.000809s | 0.000816s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.000753s | 0.000777s | 0.000789s | byte equality observed |
| aligned_storage_test.test | 10 | 0.000793s | 0.000811s | 0.000832s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.000763s | 0.000749s | 0.000794s | byte equality observed |
| alignment_of_test.test | 10 | 0.000777s | 0.000749s | 0.000778s | byte equality observed |
| common_type_2_test.test | 10 | 0.000752s | 0.000759s | 0.000747s | byte equality observed |
| common_type_3_test.test | 10 | 0.000765s | 0.000764s | 0.000771s | byte equality observed |
| common_type_4_test.test | 10 | 0.000744s | 0.000765s | 0.000774s | byte equality observed |
| common_type_5_test.test | 10 | 0.000752s | 0.000773s | 0.000753s | byte equality observed |
| common_type_6_test.test | 10 | 0.000755s | 0.000751s | 0.000784s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.000768s | 0.000762s | 0.000753s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.000789s | 0.000732s | 0.000765s | byte equality observed |
| common_type_test.test | 10 | 0.000771s | 0.000754s | 0.000767s | byte equality observed |
| conditional_test.test | 10 | 0.000762s | 0.000762s | 0.000764s | byte equality observed |
| conjunction_test.test | 10 | 0.000770s | 0.000777s | 0.000761s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.000766s | 0.000806s | 0.000764s | byte equality observed |
| copy_cv_test.test | 10 | 0.000771s | 0.000754s | 0.000763s | byte equality observed |
| copy_reference_test.test | 10 | 0.000758s | 0.000780s | 0.000785s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.000772s | 0.000760s | 0.000794s | byte equality observed |
| decay_test.test | 10 | 0.000780s | 0.000784s | 0.000764s | byte equality observed |
| detected_or_test.test | 10 | 0.000768s | 0.000781s | 0.000764s | byte equality observed |
| detected_test.test | 10 | 0.000774s | 0.000774s | 0.000769s | byte equality observed |
| disjunction_test.test | 10 | 0.000764s | 0.000781s | 0.000747s | byte equality observed |
| enable_if_test.test | 10 | 0.000774s | 0.000787s | 0.000751s | byte equality observed |
| extent_test.test | 10 | 0.000766s | 0.000762s | 0.000753s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.000764s | 0.000760s | 0.000756s | byte equality observed |
| function_traits_test.test | 10 | 0.000786s | 0.000750s | 0.000763s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.000783s | 0.000757s | 0.000730s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.000786s | 0.000764s | 0.000768s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.000770s | 0.000775s | 0.000769s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.000778s | 0.000768s | 0.000778s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.000785s | 0.000784s | 0.000764s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.000775s | 0.000759s | 0.000786s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.000793s | 0.000751s | 0.000777s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.000759s | 0.000765s | 0.000781s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.000780s | 0.000790s | 0.000803s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.000770s | 0.000796s | 0.000782s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.000773s | 0.000783s | 0.000740s | byte equality observed |
| has_bit_and_test.test | 10 | 0.000759s | 0.000780s | 0.000739s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.000760s | 0.000745s | 0.000762s | byte equality observed |
| has_bit_or_test.test | 10 | 0.000772s | 0.000772s | 0.000764s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.000763s | 0.000761s | 0.000772s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.000781s | 0.000753s | 0.000745s | byte equality observed |
| has_complement_test.test | 10 | 0.000741s | 0.000781s | 0.000776s | byte equality observed |
| has_dereference_test.test | 10 | 0.000771s | 0.000772s | 0.000789s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.000770s | 0.000789s | 0.000792s | byte equality observed |
| has_divides_test.test | 10 | 0.000757s | 0.000782s | 0.000791s | byte equality observed |
| has_equal_to_test.test | 10 | 0.000746s | 0.000780s | 0.000786s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.000743s | 0.000768s | 0.000788s | byte equality observed |
| has_greater_test.test | 10 | 0.000754s | 0.000770s | 0.000792s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.000746s | 0.000762s | 0.000748s | byte equality observed |
| has_left_shift_test.test | 10 | 0.000749s | 0.000780s | 0.000730s | byte equality observed |
| has_less_equal_test.test | 10 | 0.000752s | 0.000793s | 0.000754s | byte equality observed |
| has_less_test.test | 10 | 0.000752s | 0.000776s | 0.000749s | byte equality observed |
| has_logical_and_test.test | 10 | 0.000764s | 0.000779s | 0.000795s | byte equality observed |
| has_logical_not_test.test | 10 | 0.000763s | 0.000785s | 0.000795s | byte equality observed |
| has_logical_or_test.test | 10 | 0.000753s | 0.000777s | 0.000783s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.000776s | 0.000772s | 0.000757s | byte equality observed |
| has_minus_test.test | 10 | 0.000767s | 0.000775s | 0.000761s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.000764s | 0.000788s | 0.000770s | byte equality observed |
| has_modulus_test.test | 10 | 0.000761s | 0.000754s | 0.000756s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.000767s | 0.000779s | 0.000787s | byte equality observed |
| has_multiplies_test.test | 10 | 0.000757s | 0.000788s | 0.000758s | byte equality observed |
| has_negate_test.test | 10 | 0.000752s | 0.000790s | 0.000762s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.000773s | 0.000820s | 0.000759s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.000788s | 0.000785s | 0.000768s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.000781s | 0.000749s | 0.000767s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.000746s | 0.000738s | 0.000729s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.000745s | 0.000755s | 0.000746s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.000754s | 0.000768s | 0.000749s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.000777s | 0.000767s | 0.000765s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.000754s | 0.000762s | 0.000751s | byte equality observed |
| has_operator_new_test.test | 10 | 0.000773s | 0.000739s | 0.000770s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.000765s | 0.000756s | 0.000754s | byte equality observed |
| has_plus_test.test | 10 | 0.000770s | 0.000745s | 0.000765s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.000767s | 0.000792s | 0.000750s | byte equality observed |
| has_post_increment_test.test | 10 | 0.000772s | 0.000774s | 0.000760s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.000784s | 0.000760s | 0.000749s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.000775s | 0.000780s | 0.000771s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.000767s | 0.000789s | 0.000757s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.000760s | 0.000774s | 0.000785s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.000778s | 0.000774s | 0.000771s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.000770s | 0.000781s | 0.000762s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.000772s | 0.000770s | 0.000761s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.000772s | 0.000750s | 0.000779s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.000775s | 0.000772s | 0.000754s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.000774s | 0.000808s | 0.000764s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.000778s | 0.000795s | 0.000745s | byte equality observed |
| has_right_shift_test.test | 10 | 0.000744s | 0.000793s | 0.000758s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.000780s | 0.000796s | 0.000804s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.000812s | 0.000787s | 0.000828s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.000791s | 0.000813s | 0.000790s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.000780s | 0.000762s | 0.000780s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.000758s | 0.000743s | 0.000759s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.000751s | 0.000757s | 0.000781s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.000738s | 0.000739s | 0.000759s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.000756s | 0.000740s | 0.000755s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.000752s | 0.000759s | 0.000757s | byte equality observed |
| integral_constant_test.test | 10 | 0.000361s | 0.000362s | 0.000755s | byte equality observed |
| is_abstract_test.test | 10 | 0.000763s | 0.000749s | 0.000773s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.000778s | 0.000771s | 0.000753s | byte equality observed |
| is_array_test.test | 10 | 0.000740s | 0.000750s | 0.000735s | byte equality observed |
| is_assignable_test.test | 10 | 0.000781s | 0.000755s | 0.000753s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.000768s | 0.000768s | 0.000747s | byte equality observed |
| is_base_of_test.test | 10 | 0.000774s | 0.000772s | 0.000733s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.000756s | 0.000771s | 0.000759s | byte equality observed |
| is_class_test.test | 10 | 0.000775s | 0.000808s | 0.000774s | byte equality observed |
| is_complete_test.test | 10 | 0.000783s | 0.000752s | 0.000758s | byte equality observed |
| is_complex_test.test | 10 | 0.000797s | 0.000748s | 0.000737s | byte equality observed |
| is_compound_test.test | 10 | 0.000754s | 0.000781s | 0.000776s | byte equality observed |
| is_const_test.test | 10 | 0.000744s | 0.000764s | 0.000750s | byte equality observed |
| is_constructible_test.test | 10 | 0.000764s | 0.000764s | 0.000765s | byte equality observed |
| is_convertible_test.test | 10 | 0.000781s | 0.000753s | 0.000795s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.000758s | 0.000760s | 0.000754s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.000775s | 0.000768s | 0.000766s | byte equality observed |
| is_default_constr_test.test | 10 | 0.000763s | 0.000770s | 0.000787s | byte equality observed |
| is_destructible_test.test | 10 | 0.000769s | 0.000750s | 0.000745s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.000763s | 0.000760s | 0.000746s | byte equality observed |
| is_detected_test.test | 10 | 0.000786s | 0.000768s | 0.000777s | byte equality observed |
| is_empty_test.test | 10 | 0.000762s | 0.000796s | 0.000754s | byte equality observed |
| is_enum_test.test | 10 | 0.000776s | 0.000778s | 0.000779s | byte equality observed |
| is_final_test.test | 10 | 0.000775s | 0.000776s | 0.000743s | byte equality observed |
| is_float_test.test | 10 | 0.000774s | 0.000746s | 0.000746s | byte equality observed |
| is_floating_point_test.test | 10 | 0.000781s | 0.000741s | 0.000752s | byte equality observed |
| is_function_test.test | 10 | 0.000774s | 0.000744s | 0.000758s | byte equality observed |
| is_fundamental_test.test | 10 | 0.000764s | 0.000748s | 0.000766s | byte equality observed |
| is_integral_test.test | 10 | 0.000773s | 0.000763s | 0.000755s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.000752s | 0.000770s | 0.000732s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.000768s | 0.000747s | 0.000751s | byte equality observed |
| is_member_func_test.test | 10 | 0.000760s | 0.000770s | 0.000752s | byte equality observed |
| is_member_obj_test.test | 10 | 0.000763s | 0.000773s | 0.000739s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.000779s | 0.000767s | 0.000732s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.000763s | 0.000757s | 0.000781s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.000784s | 0.000752s | 0.000757s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.000763s | 0.000750s | 0.000785s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.000776s | 0.000759s | 0.000775s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.000759s | 0.000781s | 0.000766s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.000767s | 0.000765s | 0.000772s | byte equality observed |
| is_object_test.test | 10 | 0.000781s | 0.000770s | 0.000778s | byte equality observed |
| is_pod_test.test | 10 | 0.000771s | 0.000755s | 0.000771s | byte equality observed |
| is_pointer_test.test | 10 | 0.000777s | 0.000776s | 0.000763s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.000783s | 0.000764s | 0.000777s | byte equality observed |
| is_reference_test.test | 10 | 0.000779s | 0.000754s | 0.000791s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.000775s | 0.000741s | 0.000760s | byte equality observed |
| is_same_test.test | 10 | 0.000772s | 0.000743s | 0.000765s | byte equality observed |
| is_scalar_test.test | 10 | 0.000785s | 0.000745s | 0.000767s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.000757s | 0.000756s | 0.000760s | byte equality observed |
| is_signed_test.test | 10 | 0.000763s | 0.000774s | 0.000763s | byte equality observed |
| is_stateless_test.test | 10 | 0.000769s | 0.000758s | 0.000794s | byte equality observed |
| is_swappable_test.test | 10 | 0.000758s | 0.000765s | 0.000797s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.000789s | 0.000787s | 0.000787s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.000751s | 0.000778s | 0.000754s | byte equality observed |
| is_union_test.test | 10 | 0.000787s | 0.000754s | 0.000753s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.000751s | 0.000757s | 0.000736s | byte equality observed |
| is_unsigned_test.test | 10 | 0.000781s | 0.000747s | 0.000755s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.000762s | 0.000750s | 0.000751s | byte equality observed |
| is_void_test.test | 10 | 0.000789s | 0.000758s | 0.000762s | byte equality observed |
| is_volatile_test.test | 10 | 0.000780s | 0.000760s | 0.000742s | byte equality observed |
| make_signed_test.test | 10 | 0.000770s | 0.000769s | 0.000770s | byte equality observed |
| make_unsigned_test.test | 10 | 0.000760s | 0.000797s | 0.000788s | byte equality observed |
| make_void_test.test | 10 | 0.000765s | 0.000784s | 0.000761s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000358s | 0.000361s | 0.000751s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000362s | 0.000361s | 0.000750s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000360s | 0.000366s | 0.000746s | byte equality observed |
| negation_test.test | 10 | 0.000755s | 0.000773s | 0.000744s | byte equality observed |
| promote_basic_test.test | 10 | 0.000360s | 0.000360s | 0.000765s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000364s | 0.000373s | 0.000769s | byte equality observed |
| promote_enum_test.test | 10 | 0.000357s | 0.000368s | 0.000782s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000353s | 0.000361s | 0.000767s | byte equality observed |
| rank_test.test | 10 | 0.000766s | 0.000770s | 0.000733s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.000763s | 0.000753s | 0.000739s | byte equality observed |
| remove_bounds_test.test | 10 | 0.000774s | 0.000776s | 0.000755s | byte equality observed |
| remove_const_test.test | 10 | 0.000777s | 0.000774s | 0.000748s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.000780s | 0.000775s | 0.000765s | byte equality observed |
| remove_cv_test.test | 10 | 0.000796s | 0.000774s | 0.000791s | byte equality observed |
| remove_extent_test.test | 10 | 0.000767s | 0.000744s | 0.000746s | byte equality observed |
| remove_pointer_test.test | 10 | 0.000789s | 0.000775s | 0.000744s | byte equality observed |
| remove_reference_test.test | 10 | 0.000761s | 0.000779s | 0.000767s | byte equality observed |
| remove_volatile_test.test | 10 | 0.000780s | 0.000762s | 0.000770s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.000777s | 0.000764s | 0.000774s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.000762s | 0.000763s | 0.000746s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.000777s | 0.000759s | 0.000777s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.000786s | 0.000767s | 0.000763s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.000783s | 0.000758s | 0.000755s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.000764s | 0.000777s | 0.000774s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.000782s | 0.000763s | 0.000764s | byte equality observed |
| type_identity_test.test | 10 | 0.000776s | 0.000786s | 0.000775s | byte equality observed |
| type_traits_test.test | 10 | 0.000356s | 0.000357s | 0.000773s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.000835s | 0.000807s | 0.000815s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52910826791).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
