# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.702986 | 2.819832 | 2.774855 | 0.004381 | 0.004434 | 0.003974 |
| test_increment.test | RUN | 0.693212 | 2.069211 | 2.376761 | 0.004253 | 0.004201 | 0.003989 |
| test_add.test | RUN | 0.839208 | 3.298190 | 3.529761 | 0.004412 | 0.004355 | 0.004359 |
| test_add_assign.test | RUN | 0.862338 | 3.538021 | 3.645206 | 0.004672 | 0.004300 | 0.004632 |
| test_callable.test | RUN | 1.439938 | 5.995523 | 7.729422 | 0.006570 | 0.008338 | 0.008150 |
| test_reference.test | RUN | 0.664728 | 2.521555 | 2.571973 | 0.004188 | 0.004440 | 0.004352 |
| test_construct.test | RUN | 2.840487 | 28.456080 | 21.557458 | 0.009351 | 0.009824 | 0.010432 |
| test_relaxed.test | RUN | 0.666773 | 1.780090 | 2.272790 | 0.004056 | 0.003994 | 0.003916 |
| test_assign.test | RUN | 7.429909 | 86.671155 | 71.456450 | 0.015813 | 0.008552 | 0.009184 |
| test_construct_ref.test | RUN | 0.828033 | 4.223367 | 3.638627 | 0.006275 | 0.006144 | 0.006084 |
| test_construct_cref.test | RUN | 0.931432 | 4.111844 | 4.416029 | 0.005864 | 0.007265 | 0.007036 |
| test_any_cast.test | RUN | 0.826626 | 4.131854 | 3.553863 | 0.005401 | 0.005049 | 0.004787 |
| test_binding_of.test | RUN | 0.611654 | 1.688226 | 2.146950 | 0.003482 | 0.003864 | 0.003729 |
| test_typeid_of.test | RUN | 0.658016 | 2.196534 | 2.465143 | 0.004133 | 0.004382 | 0.004391 |
| test_nested.test | RUN | 0.727934 | 2.291919 | 2.633884 | 0.003699 | 0.004102 | 0.003919 |
| test_less.test | RUN | 0.941729 | 4.383054 | 4.365574 | 0.005583 | 0.006370 | 0.006106 |
| test_equal.test | RUN | 0.877765 | 4.153327 | 3.675841 | 0.004895 | 0.004718 | 0.005474 |
| test_negate.test | RUN | 0.672982 | 1.642536 | 2.119146 | 0.003658 | 0.003862 | 0.003834 |
| test_dereference.test | RUN | 0.708559 | 2.110303 | 2.641720 | 0.004229 | 0.004246 | 0.004330 |
| test_subscript.test | RUN | 0.730238 | 2.373677 | 2.731395 | 0.003957 | 0.003957 | 0.004313 |
| test_forward_iterator.test | RUN | 0.875674 | 2.864610 | 3.340540 | 0.004099 | 0.003552 | 0.004296 |
| test_tuple.test | RUN | 0.756787 | 2.908870 | 2.353920 | 0.004400 | 0.004306 | 0.004462 |
| test_stream.test | RUN | 0.981880 | 4.854851 | 4.439954 | 0.006287 | 0.006243 | 0.005740 |
| test_deduced.test | RUN | 0.622086 | 1.826433 | 2.020802 | 0.003951 | 0.003774 | 0.003750 |
| test_same_type.test | RUN | 0.667673 | 2.337042 | 2.681258 | 0.003818 | 0.004330 | 0.004181 |
| test_member.test | RUN | 0.930922 | 4.500586 | 3.698357 | 0.007538 | 0.006654 | 0.006315 |
| test_null.test | RUN | 0.655874 | 2.241817 | 2.410685 | 0.004040 | 0.004221 | 0.004189 |
| test_free.test | RUN | 0.745875 | 3.769972 | 3.267706 | 0.005077 | 0.004688 | 0.005934 |
| test_is_empty.test | RUN | 0.612563 | 1.868563 | 1.968976 | 0.004230 | 0.003792 | 0.003744 |
| test_dynamic_any_cast.test | RUN | 1.134737 | 5.355608 | 5.958272 | 0.005949 | 0.006366 | 0.007154 |
| test_limits.test | RUN | 1.061150 | 3.740717 | 4.303974 | 0.003334 | 0.003749 | 0.004528 |
| test_param.test | COMPILE | 0.438390 | 0.990916 | 1.323459 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.420716 | 0.779726 | 1.202611 | — | — | — |
| test_sfinae.test | COMPILE | 0.414294 | 0.828320 | 1.122112 | — | — | — |
| test_interface_order.test | COMPILE | 0.396501 | 0.805308 | 1.231336 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.052554 | 0.082868 | 0.085366 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.393205 | 0.783618 | 1.033054 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.396662 | 0.820307 | 1.198211 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.385962 | 0.766264 | 1.224855 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.390962 | 0.777143 | 1.023084 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.395065 | 0.812546 | 1.237530 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.378591 | 0.714533 | 1.191987 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.388823 | 0.811679 | 1.110910 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.409757 | 0.854917 | 1.278322 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.388505 | 0.718541 | 1.011800 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.384870 | 0.805235 | 1.207559 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.391989 | 0.737797 | 1.201333 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.391863 | 0.814601 | 1.093023 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.391393 | 0.833134 | 1.236052 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.393673 | 0.839120 | 1.147269 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.398743 | 0.867274 | 1.256375 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.390026 | 0.787661 | 1.193071 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.394244 | 0.822657 | 1.084474 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.393604 | 0.856602 | 1.254898 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.399903 | 0.780956 | 1.242037 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.400300 | 0.825380 | 1.074188 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.399979 | 0.844676 | 1.267378 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.401495 | 0.758996 | 1.242586 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.390376 | 0.821874 | 1.122720 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.287046 | 0.770056 | 0.937671 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.968× | 0.972×, 0.964× | 1.008× |
| clang | 0.972× | 0.983×, 0.961× | 1.002× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52942221194).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 8 | 0.003004s | 0.002882s | 0.002961s | byte equality observed |
| test_add_assign.test | 8 | 0.003017s | 0.002932s | 0.002889s | byte equality observed |
| test_any_cast.test | 7 | 0.003569s | 0.003505s | 0.003449s | byte equality observed |
| test_assign.test | 3 | 0.010887s | 0.008948s | 0.009898s | byte equality observed |
| test_binding.test | 9 | 0.002808s | 0.002682s | 0.002689s | byte equality observed |
| test_binding_of.test | 8 | 0.002556s | 0.002503s | 0.002456s | byte equality observed |
| test_callable.test | 6 | 0.004727s | 0.004714s | 0.004621s | byte equality observed |
| test_construct.test | 4 | 0.006052s | 0.006202s | 0.006084s | byte equality observed |
| test_construct_cref.test | 6 | 0.004200s | 0.004180s | 0.004084s | byte equality observed |
| test_construct_ref.test | 7 | 0.003733s | 0.003616s | 0.003689s | byte equality observed |
| test_deduced.test | 9 | 0.002592s | 0.002564s | 0.002476s | byte equality observed |
| test_dereference.test | 8 | 0.002766s | 0.002754s | 0.002691s | byte equality observed |
| test_dynamic_any_cast.test | 6 | 0.004093s | 0.004134s | 0.004036s | byte equality observed |
| test_equal.test | 7 | 0.003373s | 0.003377s | 0.003330s | byte equality observed |
| test_forward_iterator.test | 8 | 0.002809s | 0.002748s | 0.002762s | byte equality observed |
| test_free.test | 7 | 0.003391s | 0.003331s | 0.003389s | byte equality observed |
| test_increment.test | 8 | 0.002663s | 0.002692s | 0.002592s | byte equality observed |
| test_is_empty.test | 8 | 0.002695s | 0.002637s | 0.002557s | byte equality observed |
| test_less.test | 6 | 0.003745s | 0.003643s | 0.003720s | byte equality observed |
| test_limits.test | 8 | 0.002934s | 0.002849s | 0.002872s | byte equality observed |
| test_member.test | 6 | 0.004418s | 0.004344s | 0.004321s | byte equality observed |
| test_negate.test | 8 | 0.002542s | 0.002535s | 0.002505s | byte equality observed |
| test_nested.test | 9 | 0.002659s | 0.002614s | 0.002595s | byte equality observed |
| test_null.test | 8 | 0.002795s | 0.002765s | 0.002746s | byte equality observed |
| test_reference.test | 8 | 0.002887s | 0.002820s | 0.002853s | byte equality observed |
| test_relaxed.test | 8 | 0.002614s | 0.002562s | 0.002609s | byte equality observed |
| test_same_type.test | 8 | 0.002753s | 0.002737s | 0.002754s | byte equality observed |
| test_stream.test | 6 | 0.004031s | 0.003941s | 0.003883s | byte equality observed |
| test_subscript.test | 8 | 0.002870s | 0.002849s | 0.002857s | byte equality observed |
| test_tuple.test | 8 | 0.002965s | 0.002884s | 0.002825s | byte equality observed |
| test_typeid_of.test | 7 | 0.002868s | 0.002825s | 0.002848s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52942221194).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
