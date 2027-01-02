# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.099593 | 0.279105 | 0.385249 | 0.001221 | 0.001378 | 0.001150 |
| type_traits_test.test | RUN | 0.129613 | 0.289324 | 0.384975 | 0.000546 | 0.000531 | 0.001239 |
| type_identity_test.test | RUN | 0.274107 | 0.966255 | 1.976376 | 0.001187 | 0.001325 | 0.001258 |
| tricky_rvalue_test.test | RUN | 0.087904 | 0.220584 | 0.299459 | 0.001241 | 0.001452 | 0.001238 |
| tricky_partial_spec_test.test | RUN | 0.108277 | 0.315825 | 0.466043 | 0.001067 | 0.001164 | 0.001136 |
| tricky_is_enum_test.test | RUN | 0.083525 | 0.210512 | 0.273354 | 0.001138 | 0.001282 | 0.001206 |
| tricky_incomplete_type_test.test | RUN | 0.133406 | 0.323711 | 0.453054 | 0.001188 | 0.001189 | 0.001106 |
| tricky_function_type_test.test | RUN | 0.111274 | 0.338766 | 0.520520 | 0.001138 | 0.001291 | 0.001121 |
| tricky_add_pointer_test.test | RUN | 0.176911 | 0.579875 | 1.127301 | 0.001265 | 0.001328 | 0.001120 |
| tricky_abstract_type_test.test | RUN | 0.088132 | 0.213011 | 0.284815 | 0.001236 | 0.001264 | 0.001194 |
| remove_volatile_test.test | RUN | 0.236204 | 0.849555 | 1.741626 | 0.001134 | 0.001294 | 0.001165 |
| remove_reference_test.test | RUN | 0.248786 | 0.886260 | 1.843183 | 0.001212 | 0.001228 | 0.001224 |
| remove_pointer_test.test | RUN | 0.264400 | 0.925874 | 1.953495 | 0.001362 | 0.001177 | 0.001165 |
| remove_extent_test.test | RUN | 0.248735 | 0.895868 | 1.810187 | 0.001130 | 0.001388 | 0.001162 |
| remove_cv_test.test | RUN | 0.251423 | 0.891019 | 1.840660 | 0.001180 | 0.001361 | 0.001259 |
| remove_cv_ref_test.test | RUN | 0.537360 | 2.189445 | 4.439822 | 0.001039 | 0.001433 | 0.001060 |
| remove_const_test.test | RUN | 0.242223 | 0.832625 | 1.745515 | 0.001195 | 0.001324 | 0.001161 |
| remove_bounds_test.test | RUN | 0.256685 | 0.875207 | 1.855656 | 0.001135 | 0.001312 | 0.001171 |
| remove_all_extents_test.test | RUN | 0.256254 | 0.895188 | 1.769459 | 0.001216 | 0.001103 | 0.001030 |
| rank_test.test | RUN | 0.084555 | 0.225930 | 0.303277 | 0.001249 | 0.001326 | 0.001185 |
| promote_mpl_test.test | RUN | 0.072466 | 0.193841 | 0.215880 | 0.000487 | 0.000558 | 0.001210 |
| promote_enum_test.test | RUN | 0.016973 | 0.048329 | 0.052951 | 0.000470 | 0.000611 | 0.001131 |
| promote_enum_msvc_bug_test.test | RUN | 0.014905 | 0.040023 | 0.046876 | 0.000491 | 0.000486 | 0.001197 |
| promote_basic_test.test | RUN | 0.017923 | 0.055820 | 0.054351 | 0.000504 | 0.000524 | 0.001154 |
| negation_test.test | RUN | 0.081762 | 0.213201 | 0.269909 | 0.001160 | 0.001271 | 0.001170 |
| mpl_interop_test3.test | RUN | 0.068613 | 0.186862 | 0.199265 | 0.000442 | 0.000464 | 0.001170 |
| mpl_interop_test2.test | RUN | 0.024775 | 0.051866 | 0.054588 | 0.000477 | 0.000491 | 0.001109 |
| mpl_interop_test1.test | RUN | 0.013622 | 0.039345 | 0.041825 | 0.000493 | 0.000543 | 0.001188 |
| make_void_test.test | RUN | 0.087630 | 0.222479 | 0.300052 | 0.001140 | 0.001302 | 0.001250 |
| make_unsigned_test.test | RUN | 0.105450 | 0.297797 | 0.413060 | 0.001066 | 0.001155 | 0.001102 |
| make_signed_test.test | RUN | 0.106244 | 0.287243 | 0.404903 | 0.001232 | 0.001187 | 0.001250 |
| is_volatile_test.test | RUN | 0.096117 | 0.251319 | 0.337051 | 0.001126 | 0.001295 | 0.001220 |
| is_void_test.test | RUN | 0.090008 | 0.236310 | 0.318407 | 0.001320 | 0.001248 | 0.001339 |
| is_virtual_base_of_test.test | RUN | 0.104624 | 0.295479 | 0.434647 | 0.001119 | 0.001235 | 0.001215 |
| is_unsigned_test.test | RUN | 0.092158 | 0.237764 | 0.320903 | 0.001288 | 0.001274 | 0.001234 |
| is_unscoped_enum_test.test | RUN | 0.088421 | 0.219294 | 0.279897 | 0.001179 | 0.001051 | 0.001232 |
| is_union_test.test | RUN | 0.096927 | 0.257641 | 0.393504 | 0.001196 | 0.001315 | 0.001134 |
| is_unbounded_array_test.test | RUN | 0.088735 | 0.231695 | 0.317237 | 0.001127 | 0.001343 | 0.001196 |
| is_trivially_copyable_test.test | RUN | 0.148757 | 0.480627 | 0.788825 | 0.001236 | 0.001468 | 0.001182 |
| is_swappable_test.test | RUN | 0.122211 | 0.362860 | 0.580655 | 0.001165 | 0.001138 | 0.001212 |
| is_stateless_test.test | RUN | 0.133137 | 0.415592 | 0.662846 | 0.001153 | 0.001332 | 0.001211 |
| is_signed_test.test | RUN | 0.091401 | 0.241607 | 0.335261 | 0.001051 | 0.001129 | 0.001139 |
| is_scoped_enum_test.test | RUN | 0.088284 | 0.219568 | 0.277505 | 0.001217 | 0.001450 | 0.001260 |
| is_scalar_test.test | RUN | 0.121239 | 0.378270 | 0.590915 | 0.001216 | 0.000956 | 0.001292 |
| is_same_test.test | RUN | 0.090649 | 0.229816 | 0.318972 | 0.001240 | 0.001367 | 0.001370 |
| is_rvalue_reference_test.test | RUN | 0.094849 | 0.259144 | 0.367033 | 0.001272 | 0.001181 | 0.001158 |
| is_reference_test.test | RUN | 0.095872 | 0.261209 | 0.364333 | 0.001149 | 0.001310 | 0.001113 |
| is_polymorphic_test.test | RUN | 0.097874 | 0.272217 | 0.396588 | 0.001118 | 0.001399 | 0.001210 |
| is_pointer_test.test | RUN | 0.094031 | 0.262083 | 0.377516 | 0.001173 | 0.001331 | 0.001230 |
| is_pod_test.test | RUN | 0.127239 | 0.431060 | 0.671547 | 0.001337 | 0.001375 | 0.001199 |
| is_object_test.test | RUN | 0.086976 | 0.219423 | 0.298735 | 0.001137 | 0.001270 | 0.001139 |
| is_nothrow_swappable_test.test | RUN | 0.130337 | 0.403681 | 0.644592 | 0.001254 | 0.001236 | 0.001344 |
| is_nothrow_move_constructible_test.test | RUN | 0.125870 | 0.414213 | 0.652586 | 0.001254 | 0.001395 | 0.001258 |
| is_nothrow_move_assignable_test.test | RUN | 0.126330 | 0.418991 | 0.650935 | 0.001136 | 0.001317 | 0.001204 |
| is_noncopyable_test.test | RUN | 0.090778 | 0.226588 | 0.306159 | 0.001214 | 0.001199 | 0.001105 |
| is_member_pointer_test.test | RUN | 0.092652 | 0.232547 | 0.306305 | 0.001207 | 0.001500 | 0.001213 |
| is_member_obj_test.test | RUN | 0.090590 | 0.232382 | 0.323845 | 0.001259 | 0.001308 | 0.001119 |
| is_member_func_test.test | RUN | 0.092770 | 0.250306 | 0.345506 | 0.001127 | 0.001315 | 0.001097 |
| is_lvalue_reference_test.test | RUN | 0.094433 | 0.262279 | 0.367267 | 0.001128 | 0.001345 | 0.001070 |
| is_list_constructible_test.test | RUN | 0.113952 | 0.300263 | 0.414610 | 0.001252 | 0.001143 | 0.001294 |
| is_integral_test.test | RUN | 0.113609 | 0.355400 | 0.543411 | 0.001270 | 0.001252 | 0.001146 |
| is_fundamental_test.test | RUN | 0.111057 | 0.375723 | 0.576168 | 0.001154 | 0.001170 | 0.001182 |
| is_function_test.test | RUN | 0.090467 | 0.241251 | 0.338698 | 0.001056 | 0.001234 | 0.001240 |
| is_floating_point_test.test | RUN | 0.098088 | 0.261062 | 0.365248 | 0.001258 | 0.001193 | 0.001201 |
| is_float_test.test | RUN | 0.096688 | 0.266367 | 0.375269 | 0.001154 | 0.001575 | 0.001251 |
| is_final_test.test | RUN | 0.093909 | 0.262711 | 0.375159 | 0.001046 | 0.001244 | 0.001229 |
| is_enum_test.test | RUN | 0.087976 | 0.224749 | 0.293107 | 0.001053 | 0.001150 | 0.001156 |
| is_empty_test.test | RUN | 0.097223 | 0.244844 | 0.337098 | 0.001252 | 0.001242 | 0.001376 |
| is_detected_test.test | RUN | 0.085025 | 0.208229 | 0.274067 | 0.001308 | 0.001422 | 0.001259 |
| is_detected_exact_test.test | RUN | 0.084773 | 0.212711 | 0.265937 | 0.001216 | 0.001191 | 0.001298 |
| is_destructible_test.test | RUN | 0.125579 | 0.398448 | 0.641184 | 0.001101 | 0.001502 | 0.001260 |
| is_default_constr_test.test | RUN | 0.127147 | 0.426755 | 0.661041 | 0.001227 | 0.001058 | 0.001179 |
| is_copy_constructible_test.test | RUN | 0.133563 | 0.443823 | 0.706550 | 0.001074 | 0.001333 | 0.001223 |
| is_copy_assignable_test.test | RUN | 0.131151 | 0.443664 | 0.696518 | 0.001024 | 0.001265 | 0.001174 |
| is_convertible_test.test | RUN | 0.127883 | 0.391882 | 0.562839 | 0.001180 | 0.001374 | 0.001263 |
| is_constructible_test.test | RUN | 0.103636 | 0.285651 | 0.402590 | 0.001207 | 0.001507 | 0.001322 |
| is_const_test.test | RUN | 0.091392 | 0.248328 | 0.329723 | 0.001215 | 0.001182 | 0.001144 |
| is_compound_test.test | RUN | 0.086940 | 0.216037 | 0.273781 | 0.001257 | 0.001167 | 0.001126 |
| is_complex_test.test | RUN | 0.114809 | 0.282268 | 0.384357 | 0.001209 | 0.001308 | 0.001169 |
| is_complete_test.test | RUN | 0.101386 | 0.289852 | 0.431515 | 0.001196 | 0.001055 | 0.001271 |
| is_class_test.test | RUN | 0.097713 | 0.252168 | 0.356090 | 0.001038 | 0.000868 | 0.001233 |
| is_bounded_array_test.test | RUN | 0.089795 | 0.232715 | 0.313541 | 0.001189 | 0.001171 | 0.001204 |
| is_base_of_test.test | RUN | 0.095490 | 0.253895 | 0.361522 | 0.001099 | 0.001323 | 0.001363 |
| is_base_and_derived_test.test | RUN | 0.095221 | 0.247401 | 0.350260 | 0.001171 | 0.001143 | 0.001273 |
| is_assignable_test.test | RUN | 0.115018 | 0.353722 | 0.539304 | 0.001332 | 0.001313 | 0.001343 |
| is_array_test.test | RUN | 0.090006 | 0.242559 | 0.339557 | 0.001341 | 0.001228 | 0.001161 |
| is_arithmetic_test.test | RUN | 0.115718 | 0.354845 | 0.573339 | 0.001193 | 0.001377 | 0.001196 |
| is_abstract_test.test | RUN | 0.216290 | 0.966935 | 2.017222 | 0.001218 | 0.001394 | 0.001180 |
| integral_constant_test.test | RUN | 0.013253 | 0.039284 | 0.040982 | 0.000615 | 0.000579 | 0.001135 |
| has_virtual_destructor_test.test | RUN | 0.099679 | 0.287424 | 0.414675 | 0.001245 | 0.001328 | 0.001224 |
| has_unary_plus_test.test | RUN | 0.196461 | 1.033763 | 1.471739 | 0.001177 | 0.001455 | 0.001214 |
| has_unary_minus_test.test | RUN | 0.193222 | 1.033664 | 1.429866 | 0.001182 | 0.001328 | 0.001110 |
| has_trivial_move_constructor_test.test | RUN | 0.129735 | 0.417039 | 0.696656 | 0.001193 | 0.001210 | 0.001285 |
| has_trivial_move_assign_test.test | RUN | 0.120317 | 0.415951 | 0.678136 | 0.001153 | 0.001464 | 0.001157 |
| has_trivial_destructor_test.test | RUN | 0.127998 | 0.426422 | 0.682520 | 0.001374 | 0.001264 | 0.001314 |
| has_trivial_copy_test.test | RUN | 0.132886 | 0.452304 | 0.723392 | 0.001373 | 0.001312 | 0.001227 |
| has_trivial_constr_test.test | RUN | 0.134488 | 0.460713 | 0.719387 | 0.001106 | 0.001424 | 0.001170 |
| has_trivial_assign_test.test | RUN | 0.130072 | 0.445419 | 0.717872 | 0.001119 | 0.001306 | 0.001339 |
| has_right_shift_test.test | RUN | 0.204863 | 0.808710 | 1.570750 | 0.001166 | 0.001406 | 0.001185 |
| has_right_shift_assign_test.test | RUN | 0.195055 | 0.771165 | 1.458897 | 0.001119 | 0.001202 | 0.001097 |
| has_prefix_classes3_test.test | RUN | 0.140604 | 0.450321 | 0.751999 | 0.001434 | 0.001189 | 0.001233 |
| has_prefix_classes2_test.test | RUN | 0.137735 | 0.449646 | 0.736099 | 0.001157 | 0.001153 | 0.001067 |
| has_prefix_classes1_test.test | RUN | 0.144134 | 0.460390 | 0.705293 | 0.001351 | 0.001392 | 0.001197 |
| has_prefix_classes0_test.test | RUN | 0.140301 | 0.450959 | 0.760402 | 0.000962 | 0.001248 | 0.001200 |
| has_pre_increment_test.test | RUN | 0.193834 | 1.018208 | 1.477529 | 0.001255 | 0.001218 | 0.001196 |
| has_pre_decrement_test.test | RUN | 0.193542 | 1.048133 | 1.451514 | 0.001114 | 0.001230 | 0.001245 |
| has_postfix_classes3_test.test | RUN | 0.140631 | 0.455761 | 0.760104 | 0.001187 | 0.001206 | 0.001222 |
| has_postfix_classes2_test.test | RUN | 0.140769 | 0.458192 | 0.721725 | 0.001129 | 0.001240 | 0.001179 |
| has_postfix_classes1_test.test | RUN | 0.141410 | 0.458469 | 0.733808 | 0.000891 | 0.001402 | 0.001165 |
| has_postfix_classes0_test.test | RUN | 0.140777 | 0.465185 | 0.751183 | 0.001055 | 0.001286 | 0.001162 |
| has_post_increment_test.test | RUN | 0.192739 | 0.998442 | 1.477192 | 0.001478 | 0.001302 | 0.001188 |
| has_post_decrement_test.test | RUN | 0.191907 | 0.994902 | 1.463125 | 0.001158 | 0.001311 | 0.001200 |
| has_plus_test.test | RUN | 0.193111 | 0.758729 | 1.442533 | 0.001236 | 0.001343 | 0.001267 |
| has_plus_assign_test.test | RUN | 0.197179 | 0.768373 | 1.480539 | 0.001153 | 0.001364 | 0.001223 |
| has_operator_new_test.test | RUN | 0.129127 | 0.404068 | 0.659948 | 0.001287 | 0.001251 | 0.001229 |
| has_nothrow_destructor_test.test | RUN | 0.131635 | 0.444205 | 0.693431 | 0.000952 | 0.001420 | 0.001152 |
| has_nothrow_copy_test.test | RUN | 0.131555 | 0.422218 | 0.678685 | 0.001155 | 0.001320 | 0.001256 |
| has_nothrow_constr_test.test | RUN | 0.126337 | 0.412303 | 0.682403 | 0.001183 | 0.001262 | 0.001196 |
| has_nothrow_assign_test.test | RUN | 0.126626 | 0.411071 | 0.675415 | 0.001335 | 0.001284 | 0.001066 |
| has_not_equal_to_test.test | RUN | 0.200011 | 0.988217 | 1.497415 | 0.001217 | 0.001290 | 0.001194 |
| has_negate_test.test | RUN | 0.190550 | 0.741083 | 1.385939 | 0.001141 | 0.001302 | 0.001192 |
| has_multiplies_test.test | RUN | 0.197676 | 0.786617 | 1.495443 | 0.001136 | 0.001148 | 0.001054 |
| has_multiplies_assign_test.test | RUN | 0.200235 | 0.761117 | 1.495948 | 0.001288 | 0.001448 | 0.001113 |
| has_modulus_test.test | RUN | 0.195097 | 0.770897 | 1.492377 | 0.001193 | 0.001391 | 0.001325 |
| has_modulus_assign_test.test | RUN | 0.195336 | 0.783681 | 1.477285 | 0.001217 | 0.001170 | 0.001188 |
| has_minus_test.test | RUN | 0.201109 | 0.788107 | 1.511281 | 0.001146 | 0.001370 | 0.001240 |
| has_minus_assign_test.test | RUN | 0.203798 | 0.784471 | 1.522314 | 0.001187 | 0.001465 | 0.001121 |
| has_logical_or_test.test | RUN | 0.197571 | 0.769982 | 1.484751 | 0.001250 | 0.001296 | 0.001342 |
| has_logical_not_test.test | RUN | 0.189584 | 0.751718 | 1.413230 | 0.001204 | 0.001114 | 0.001324 |
| has_logical_and_test.test | RUN | 0.198447 | 0.777960 | 1.524066 | 0.001069 | 0.001203 | 0.001278 |
| has_less_test.test | RUN | 0.196921 | 0.974395 | 1.515405 | 0.001191 | 0.001375 | 0.001222 |
| has_less_equal_test.test | RUN | 0.198154 | 0.999156 | 1.474049 | 0.001253 | 0.001068 | 0.001165 |
| has_left_shift_test.test | RUN | 0.214275 | 0.971810 | 1.819845 | 0.001248 | 0.001172 | 0.000823 |
| has_left_shift_assign_test.test | RUN | 0.194379 | 0.770051 | 1.500219 | 0.001141 | 0.001221 | 0.000983 |
| has_greater_test.test | RUN | 0.194341 | 0.969680 | 1.506463 | 0.001200 | 0.001443 | 0.001005 |
| has_greater_equal_test.test | RUN | 0.196688 | 0.974305 | 1.448906 | 0.001113 | 0.001333 | 0.001174 |
| has_equal_to_test.test | RUN | 0.201505 | 0.977686 | 1.452406 | 0.001145 | 0.001369 | 0.001305 |
| has_divides_test.test | RUN | 0.189082 | 0.764324 | 1.502274 | 0.001129 | 0.001309 | 0.001146 |
| has_divides_assign_test.test | RUN | 0.197543 | 0.765226 | 1.502039 | 0.001182 | 0.001266 | 0.001236 |
| has_dereference_test.test | RUN | 0.191655 | 0.750994 | 1.372419 | 0.001232 | 0.001420 | 0.001168 |
| has_complement_test.test | RUN | 0.192529 | 0.994587 | 1.500937 | 0.001141 | 0.001303 | 0.001426 |
| has_bit_xor_test.test | RUN | 0.195370 | 0.762510 | 1.493278 | 0.001157 | 0.001354 | 0.001255 |
| has_bit_xor_assign_test.test | RUN | 0.193562 | 0.762466 | 1.446850 | 0.001143 | 0.001277 | 0.001167 |
| has_bit_or_test.test | RUN | 0.190632 | 0.762972 | 1.438147 | 0.001136 | 0.001480 | 0.001291 |
| has_bit_or_assign_test.test | RUN | 0.197146 | 0.773073 | 1.489668 | 0.001159 | 0.001333 | 0.001286 |
| has_bit_and_test.test | RUN | 0.193889 | 0.774933 | 1.477180 | 0.001127 | 0.001341 | 0.001145 |
| has_bit_and_assign_test.test | RUN | 0.190875 | 0.769846 | 1.445051 | 0.001232 | 0.001410 | 0.001091 |
| has_binary_classes9_test.test | RUN | 0.210608 | 0.915585 | 1.669721 | 0.001141 | 0.001274 | 0.001215 |
| has_binary_classes8_test.test | RUN | 0.208481 | 0.921514 | 1.663930 | 0.001136 | 0.001192 | 0.001390 |
| has_binary_classes7_test.test | RUN | 0.213827 | 0.911717 | 1.672085 | 0.001131 | 0.001151 | 0.001171 |
| has_binary_classes6_test.test | RUN | 0.207303 | 0.897511 | 1.674684 | 0.001187 | 0.001325 | 0.001324 |
| has_binary_classes5_test.test | RUN | 0.210082 | 0.903648 | 1.665237 | 0.001298 | 0.001448 | 0.001204 |
| has_binary_classes4_test.test | RUN | 0.215108 | 0.948180 | 1.691964 | 0.001180 | 0.001536 | 0.001267 |
| has_binary_classes3_test.test | RUN | 0.205922 | 0.934737 | 1.673810 | 0.001175 | 0.001242 | 0.001210 |
| has_binary_classes2_test.test | RUN | 0.214849 | 0.955757 | 1.647516 | 0.001221 | 0.001445 | 0.001089 |
| has_binary_classes1_test.test | RUN | 0.209207 | 0.915157 | 1.656289 | 0.001137 | 0.001253 | 0.001181 |
| has_binary_classes0_test.test | RUN | 0.215326 | 0.966296 | 1.640071 | 0.001214 | 0.001298 | 0.001135 |
| function_traits_test.test | RUN | 0.094078 | 0.249291 | 0.338939 | 0.001260 | 0.001376 | 0.001036 |
| floating_point_promotion_test.test | RUN | 0.090907 | 0.238623 | 0.335037 | 0.001102 | 0.001318 | 0.001292 |
| extent_test.test | RUN | 0.094125 | 0.247102 | 0.336988 | 0.001415 | 0.001453 | 0.001116 |
| enable_if_test.test | RUN | 0.085741 | 0.210931 | 0.265981 | 0.001156 | 0.001363 | 0.001223 |
| disjunction_test.test | RUN | 0.088444 | 0.216893 | 0.286386 | 0.001203 | 0.001228 | 0.001142 |
| detected_test.test | RUN | 0.085997 | 0.206956 | 0.256511 | 0.001186 | 0.001387 | 0.001295 |
| detected_or_test.test | RUN | 0.090367 | 0.216617 | 0.278393 | 0.001268 | 0.001428 | 0.001195 |
| decay_test.test | RUN | 0.244622 | 0.820390 | 1.597051 | 0.001257 | 0.001423 | 0.001243 |
| cxx14_aliases_test.test | RUN | 0.139518 | 0.314081 | 0.436253 | 0.001205 | 0.001335 | 0.001168 |
| copy_reference_test.test | RUN | 0.089301 | 0.215636 | 0.283486 | 0.000814 | 0.001376 | 0.001438 |
| copy_cv_test.test | RUN | 0.093223 | 0.222219 | 0.315160 | 0.001177 | 0.001234 | 0.001132 |
| copy_cv_ref_test.test | RUN | 0.128864 | 0.372210 | 0.660846 | 0.001084 | 0.001131 | 0.001174 |
| conjunction_test.test | RUN | 0.088595 | 0.220050 | 0.291273 | 0.001272 | 0.001158 | 0.001159 |
| conditional_test.test | RUN | 0.086535 | 0.207929 | 0.278121 | 0.000962 | 0.001318 | 0.001260 |
| common_type_test.test | RUN | 0.121122 | 0.326661 | 0.531901 | 0.001156 | 0.001099 | 0.001300 |
| common_type_sfinae_test.test | RUN | 0.086443 | 0.203589 | 0.267847 | 0.001135 | 0.001284 | 0.001079 |
| common_type_sfinae2_test.test | RUN | 0.089646 | 0.217346 | 0.280873 | 0.001169 | 0.001220 | 0.001205 |
| common_type_6_test.test | RUN | 0.090964 | 0.219640 | 0.290831 | 0.001366 | 0.001182 | 0.001155 |
| common_type_5_test.test | RUN | 0.092572 | 0.212638 | 0.288485 | 0.001142 | 0.001366 | 0.001051 |
| common_type_4_test.test | RUN | 0.096918 | 0.237266 | 0.337131 | 0.001072 | 0.001137 | 0.001149 |
| common_type_3_test.test | RUN | 0.084932 | 0.200040 | 0.251591 | 0.001190 | 0.001187 | 0.001154 |
| common_type_2_test.test | RUN | 0.118494 | 0.323154 | 0.531078 | 0.001278 | 0.001454 | 0.001309 |
| alignment_of_test.test | RUN | 0.096240 | 0.262818 | 0.340998 | 0.001151 | 0.001324 | 0.001278 |
| alignment_of_a2_test.test | RUN | 0.093004 | 0.264590 | 0.351466 | 0.001248 | 0.001378 | 0.001100 |
| aligned_storage_test.test | RUN | 0.094877 | 0.256780 | 0.313110 | 0.001423 | 0.001332 | 0.001174 |
| aligned_storage_empy_test.test | RUN | 0.109239 | 0.288644 | 0.430942 | 0.001095 | 0.001379 | 0.001151 |
| aligned_storage_a2_test.test | RUN | 0.095070 | 0.250511 | 0.325526 | 0.001210 | 0.001430 | 0.001292 |
| add_volatile_test.test | RUN | 0.217305 | 0.729501 | 1.469835 | 0.001238 | 0.001205 | 0.001245 |
| add_rvalue_reference_test.test | RUN | 0.244998 | 0.825643 | 1.717631 | 0.001245 | 0.001058 | 0.001262 |
| add_reference_test.test | RUN | 0.239472 | 0.808398 | 1.673865 | 0.001177 | 0.001251 | 0.001144 |
| add_pointer_test.test | RUN | 0.150474 | 0.456842 | 0.890335 | 0.001115 | 0.001277 | 0.001214 |
| add_lvalue_reference_test.test | RUN | 0.238605 | 0.813657 | 1.694962 | 0.001119 | 0.001409 | 0.001239 |
| add_cv_test.test | RUN | 0.227923 | 0.748740 | 1.592396 | 0.001186 | 0.001299 | 0.001318 |
| add_const_test.test | RUN | 0.224283 | 0.751629 | 1.548097 | 0.001045 | 0.001099 | 0.001119 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.080025 | 0.198857 | 0.258847 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.088058 | 0.201344 | 0.267020 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.080931 | 0.193326 | 0.252979 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.081495 | 0.191990 | 0.256946 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.081205 | 0.195597 | 0.252492 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.080512 | 0.188940 | 0.249489 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.082541 | 0.194801 | 0.253544 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.081169 | 0.192680 | 0.250446 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.080114 | 0.192104 | 0.253314 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.081415 | 0.195255 | 0.248106 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.081800 | 0.193412 | 0.248565 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.082740 | 0.191715 | 0.246534 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.082813 | 0.193110 | 0.250755 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.081605 | 0.195239 | 0.249362 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.081944 | 0.191844 | 0.247771 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.079980 | 0.193085 | 0.246915 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.079920 | 0.193499 | 0.247211 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.081945 | 0.193495 | 0.251969 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.082690 | 0.194066 | 0.249630 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.080204 | 0.195544 | 0.247266 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.080485 | 0.191933 | 0.251947 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.081951 | 0.192957 | 0.251707 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.131227 | 0.412143 | 0.693068 | 0.001258 | 0.001450 | 0.001383 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.125057 | 0.418092 | 0.676479 | 0.001180 | 0.001336 | 0.001133 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.127191 | 0.415434 | 0.696770 | 0.001043 | 0.001264 | 0.000789 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.125803 | 0.411962 | 0.684737 | 0.000960 | 0.000888 | 0.000815 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.081608 | 0.299386 | 0.399005 | 0.000877 | 0.000889 | 0.000813 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.994× | 0.999×, 0.990× | 0.995× |
| clang | 1.026× | 1.027×, 1.026× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53260633985).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.000780s | 0.000761s | 0.000790s | byte equality observed |
| add_cv_test.test | 10 | 0.000794s | 0.000777s | 0.000762s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.000784s | 0.000784s | 0.000795s | byte equality observed |
| add_pointer_test.test | 10 | 0.000793s | 0.000765s | 0.000793s | byte equality observed |
| add_reference_test.test | 10 | 0.000790s | 0.000788s | 0.000780s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.000771s | 0.000754s | 0.000790s | byte equality observed |
| add_volatile_test.test | 10 | 0.000754s | 0.000764s | 0.000802s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.000817s | 0.000839s | 0.000832s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.000790s | 0.000812s | 0.000798s | byte equality observed |
| aligned_storage_test.test | 10 | 0.000833s | 0.000811s | 0.000832s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.000811s | 0.000768s | 0.000789s | byte equality observed |
| alignment_of_test.test | 10 | 0.000776s | 0.000782s | 0.000777s | byte equality observed |
| common_type_2_test.test | 10 | 0.000769s | 0.000782s | 0.000778s | byte equality observed |
| common_type_3_test.test | 10 | 0.000786s | 0.000802s | 0.000802s | byte equality observed |
| common_type_4_test.test | 10 | 0.000799s | 0.000801s | 0.000813s | byte equality observed |
| common_type_5_test.test | 10 | 0.000806s | 0.000788s | 0.000802s | byte equality observed |
| common_type_6_test.test | 10 | 0.000795s | 0.000778s | 0.000790s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.000802s | 0.000806s | 0.000788s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.000794s | 0.000805s | 0.000794s | byte equality observed |
| common_type_test.test | 10 | 0.000780s | 0.000778s | 0.000789s | byte equality observed |
| conditional_test.test | 10 | 0.000788s | 0.000793s | 0.000789s | byte equality observed |
| conjunction_test.test | 10 | 0.000789s | 0.000782s | 0.000764s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.000800s | 0.000775s | 0.000795s | byte equality observed |
| copy_cv_test.test | 10 | 0.000808s | 0.000783s | 0.000806s | byte equality observed |
| copy_reference_test.test | 10 | 0.000800s | 0.000789s | 0.000808s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.000794s | 0.000791s | 0.000791s | byte equality observed |
| decay_test.test | 10 | 0.000806s | 0.000784s | 0.000795s | byte equality observed |
| detected_or_test.test | 10 | 0.000772s | 0.000776s | 0.000797s | byte equality observed |
| detected_test.test | 10 | 0.000780s | 0.000790s | 0.000782s | byte equality observed |
| disjunction_test.test | 10 | 0.000774s | 0.000768s | 0.000779s | byte equality observed |
| enable_if_test.test | 10 | 0.000790s | 0.000798s | 0.000768s | byte equality observed |
| extent_test.test | 10 | 0.000800s | 0.000771s | 0.000759s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.000797s | 0.000775s | 0.000770s | byte equality observed |
| function_traits_test.test | 10 | 0.000767s | 0.000786s | 0.000784s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.000789s | 0.000774s | 0.000797s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.000790s | 0.000779s | 0.000792s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.000785s | 0.000791s | 0.000817s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.000797s | 0.000775s | 0.000787s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.000783s | 0.000751s | 0.000775s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.000809s | 0.000773s | 0.000757s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.000792s | 0.000779s | 0.000771s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.000806s | 0.000793s | 0.000765s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.000798s | 0.000803s | 0.000763s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.000752s | 0.000798s | 0.000766s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.000780s | 0.000779s | 0.000787s | byte equality observed |
| has_bit_and_test.test | 10 | 0.000796s | 0.000794s | 0.000769s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.000791s | 0.000801s | 0.000776s | byte equality observed |
| has_bit_or_test.test | 10 | 0.000768s | 0.000800s | 0.000777s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.000788s | 0.000779s | 0.000786s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.000772s | 0.000784s | 0.000781s | byte equality observed |
| has_complement_test.test | 10 | 0.000791s | 0.000786s | 0.000790s | byte equality observed |
| has_dereference_test.test | 10 | 0.000801s | 0.000807s | 0.000776s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.000794s | 0.000785s | 0.000764s | byte equality observed |
| has_divides_test.test | 10 | 0.000774s | 0.000776s | 0.000778s | byte equality observed |
| has_equal_to_test.test | 10 | 0.000778s | 0.000755s | 0.000795s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.000776s | 0.000773s | 0.000780s | byte equality observed |
| has_greater_test.test | 10 | 0.000784s | 0.000769s | 0.000788s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.000796s | 0.000782s | 0.000816s | byte equality observed |
| has_left_shift_test.test | 10 | 0.000779s | 0.000799s | 0.000793s | byte equality observed |
| has_less_equal_test.test | 10 | 0.000774s | 0.000794s | 0.000803s | byte equality observed |
| has_less_test.test | 10 | 0.000773s | 0.000760s | 0.000788s | byte equality observed |
| has_logical_and_test.test | 10 | 0.000785s | 0.000779s | 0.000818s | byte equality observed |
| has_logical_not_test.test | 10 | 0.000784s | 0.000772s | 0.000801s | byte equality observed |
| has_logical_or_test.test | 10 | 0.000796s | 0.000782s | 0.000779s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.000806s | 0.000770s | 0.000784s | byte equality observed |
| has_minus_test.test | 10 | 0.000781s | 0.000756s | 0.000766s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.000785s | 0.000759s | 0.000796s | byte equality observed |
| has_modulus_test.test | 10 | 0.000791s | 0.000781s | 0.000785s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.000772s | 0.000767s | 0.000782s | byte equality observed |
| has_multiplies_test.test | 10 | 0.000780s | 0.000753s | 0.000795s | byte equality observed |
| has_negate_test.test | 10 | 0.000782s | 0.000767s | 0.000784s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.000799s | 0.000788s | 0.000805s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.000774s | 0.000765s | 0.000802s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.000785s | 0.000784s | 0.000795s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.000789s | 0.000777s | 0.000805s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.000803s | 0.000768s | 0.000792s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.000785s | 0.000769s | 0.000801s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.000780s | 0.000776s | 0.000786s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.000794s | 0.000781s | 0.000761s | byte equality observed |
| has_operator_new_test.test | 10 | 0.000764s | 0.000758s | 0.000794s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.000769s | 0.000759s | 0.000803s | byte equality observed |
| has_plus_test.test | 10 | 0.000797s | 0.000767s | 0.000770s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.000797s | 0.000754s | 0.000759s | byte equality observed |
| has_post_increment_test.test | 10 | 0.000790s | 0.000797s | 0.000783s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.000806s | 0.000771s | 0.000779s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.000796s | 0.000787s | 0.000776s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.000818s | 0.000780s | 0.000783s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.000807s | 0.000783s | 0.000796s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.000787s | 0.000792s | 0.000812s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.000784s | 0.000783s | 0.000781s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.000771s | 0.000760s | 0.000760s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.000778s | 0.000767s | 0.000810s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.000790s | 0.000802s | 0.000798s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.000789s | 0.000784s | 0.000788s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.000804s | 0.000789s | 0.000789s | byte equality observed |
| has_right_shift_test.test | 10 | 0.000788s | 0.000762s | 0.000810s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.000804s | 0.000796s | 0.000816s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.000824s | 0.000792s | 0.000803s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.000789s | 0.000799s | 0.000811s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.000776s | 0.000779s | 0.000760s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.000785s | 0.000796s | 0.000787s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.000780s | 0.000791s | 0.000769s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.000787s | 0.000800s | 0.000798s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.000787s | 0.000759s | 0.000799s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.000787s | 0.000765s | 0.000808s | byte equality observed |
| integral_constant_test.test | 10 | 0.000367s | 0.000371s | 0.000758s | byte equality observed |
| is_abstract_test.test | 10 | 0.000783s | 0.000762s | 0.000769s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.000793s | 0.000773s | 0.000789s | byte equality observed |
| is_array_test.test | 9 | 0.000793s | 0.000806s | 0.000770s | byte equality observed |
| is_assignable_test.test | 10 | 0.000804s | 0.000805s | 0.000802s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.000780s | 0.000800s | 0.000809s | byte equality observed |
| is_base_of_test.test | 10 | 0.000796s | 0.000768s | 0.000762s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.000771s | 0.000768s | 0.000765s | byte equality observed |
| is_class_test.test | 10 | 0.000764s | 0.000763s | 0.000790s | byte equality observed |
| is_complete_test.test | 10 | 0.000775s | 0.000762s | 0.000805s | byte equality observed |
| is_complex_test.test | 10 | 0.000779s | 0.000759s | 0.000798s | byte equality observed |
| is_compound_test.test | 10 | 0.000789s | 0.000766s | 0.000801s | byte equality observed |
| is_const_test.test | 10 | 0.000779s | 0.000777s | 0.000802s | byte equality observed |
| is_constructible_test.test | 10 | 0.000776s | 0.000785s | 0.000797s | byte equality observed |
| is_convertible_test.test | 10 | 0.000777s | 0.000766s | 0.000815s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.000788s | 0.000779s | 0.000820s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.000771s | 0.000790s | 0.000816s | byte equality observed |
| is_default_constr_test.test | 10 | 0.000768s | 0.000791s | 0.000809s | byte equality observed |
| is_destructible_test.test | 10 | 0.000772s | 0.000760s | 0.000793s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.000784s | 0.000787s | 0.000787s | byte equality observed |
| is_detected_test.test | 10 | 0.000773s | 0.000774s | 0.000764s | byte equality observed |
| is_empty_test.test | 10 | 0.000776s | 0.000768s | 0.000795s | byte equality observed |
| is_enum_test.test | 10 | 0.000778s | 0.000763s | 0.000797s | byte equality observed |
| is_final_test.test | 10 | 0.000779s | 0.000773s | 0.000806s | byte equality observed |
| is_float_test.test | 10 | 0.000778s | 0.000780s | 0.000787s | byte equality observed |
| is_floating_point_test.test | 10 | 0.000773s | 0.000772s | 0.000805s | byte equality observed |
| is_function_test.test | 10 | 0.000780s | 0.000786s | 0.000783s | byte equality observed |
| is_fundamental_test.test | 10 | 0.000795s | 0.000818s | 0.000812s | byte equality observed |
| is_integral_test.test | 10 | 0.000798s | 0.000795s | 0.000821s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.000787s | 0.000783s | 0.000806s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.000795s | 0.000792s | 0.000787s | byte equality observed |
| is_member_func_test.test | 10 | 0.000797s | 0.000765s | 0.000798s | byte equality observed |
| is_member_obj_test.test | 10 | 0.000798s | 0.000775s | 0.000784s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.000777s | 0.000774s | 0.000788s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.000787s | 0.000779s | 0.000793s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.000800s | 0.000778s | 0.000799s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.000777s | 0.000770s | 0.000829s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.000788s | 0.000770s | 0.000811s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.000780s | 0.000791s | 0.000780s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.000787s | 0.000786s | 0.000799s | byte equality observed |
| is_object_test.test | 10 | 0.000790s | 0.000765s | 0.000786s | byte equality observed |
| is_pod_test.test | 10 | 0.000792s | 0.000764s | 0.000800s | byte equality observed |
| is_pointer_test.test | 10 | 0.000789s | 0.000757s | 0.000784s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.000804s | 0.000770s | 0.000791s | byte equality observed |
| is_reference_test.test | 10 | 0.000789s | 0.000782s | 0.000775s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.000807s | 0.000790s | 0.000790s | byte equality observed |
| is_same_test.test | 10 | 0.000801s | 0.000782s | 0.000797s | byte equality observed |
| is_scalar_test.test | 10 | 0.000779s | 0.000761s | 0.000822s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.000779s | 0.000774s | 0.000784s | byte equality observed |
| is_signed_test.test | 10 | 0.000804s | 0.000801s | 0.000776s | byte equality observed |
| is_stateless_test.test | 10 | 0.000776s | 0.000807s | 0.000760s | byte equality observed |
| is_swappable_test.test | 10 | 0.000791s | 0.000800s | 0.000755s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.000791s | 0.000803s | 0.000805s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.000770s | 0.000780s | 0.000792s | byte equality observed |
| is_union_test.test | 10 | 0.000759s | 0.000806s | 0.000757s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.000771s | 0.000781s | 0.000780s | byte equality observed |
| is_unsigned_test.test | 10 | 0.000784s | 0.000772s | 0.000777s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.000798s | 0.000771s | 0.000808s | byte equality observed |
| is_void_test.test | 10 | 0.000792s | 0.000772s | 0.000803s | byte equality observed |
| is_volatile_test.test | 10 | 0.000771s | 0.000784s | 0.000824s | byte equality observed |
| make_signed_test.test | 10 | 0.000771s | 0.000802s | 0.000768s | byte equality observed |
| make_unsigned_test.test | 10 | 0.000792s | 0.000755s | 0.000780s | byte equality observed |
| make_void_test.test | 10 | 0.000782s | 0.000776s | 0.000785s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000373s | 0.000374s | 0.000781s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000374s | 0.000372s | 0.000771s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000363s | 0.000373s | 0.000778s | byte equality observed |
| negation_test.test | 10 | 0.000780s | 0.000772s | 0.000773s | byte equality observed |
| promote_basic_test.test | 10 | 0.000367s | 0.000366s | 0.000763s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000365s | 0.000372s | 0.000778s | byte equality observed |
| promote_enum_test.test | 10 | 0.000372s | 0.000368s | 0.000791s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000363s | 0.000364s | 0.000781s | byte equality observed |
| rank_test.test | 10 | 0.000769s | 0.000794s | 0.000790s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.000800s | 0.000771s | 0.000809s | byte equality observed |
| remove_bounds_test.test | 10 | 0.000788s | 0.000780s | 0.000783s | byte equality observed |
| remove_const_test.test | 10 | 0.000781s | 0.000772s | 0.000764s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.000779s | 0.000776s | 0.000772s | byte equality observed |
| remove_cv_test.test | 10 | 0.000782s | 0.000808s | 0.000794s | byte equality observed |
| remove_extent_test.test | 10 | 0.000788s | 0.000777s | 0.000824s | byte equality observed |
| remove_pointer_test.test | 10 | 0.000759s | 0.000765s | 0.000805s | byte equality observed |
| remove_reference_test.test | 10 | 0.000761s | 0.000771s | 0.000794s | byte equality observed |
| remove_volatile_test.test | 10 | 0.000791s | 0.000783s | 0.000798s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.000792s | 0.000785s | 0.000807s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.000803s | 0.000801s | 0.000809s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.000818s | 0.000767s | 0.000782s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.000790s | 0.000773s | 0.000795s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.000777s | 0.000780s | 0.000778s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.000782s | 0.000778s | 0.000784s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.000778s | 0.000771s | 0.000797s | byte equality observed |
| type_identity_test.test | 10 | 0.000775s | 0.000768s | 0.000794s | byte equality observed |
| type_traits_test.test | 10 | 0.000371s | 0.000373s | 0.000811s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.000823s | 0.000840s | 0.000834s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53260633985).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
