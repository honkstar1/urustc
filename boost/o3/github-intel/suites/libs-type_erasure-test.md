# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.412424 | 1.845578 | 1.503888 | 0.002394 | 0.002283 | 0.002120 |
| test_increment.test | RUN | 0.406235 | 1.392386 | 1.307628 | 0.002219 | 0.002482 | 0.002072 |
| test_add.test | RUN | 0.528878 | 2.284162 | 1.966700 | 0.002651 | 0.002902 | 0.002310 |
| test_add_assign.test | RUN | 0.538942 | 2.421630 | 2.017898 | 0.002479 | 0.002461 | 0.002140 |
| test_callable.test | RUN | 0.907882 | 4.217339 | 4.530276 | 0.003367 | 0.003684 | 0.003056 |
| test_reference.test | RUN | 0.424318 | 1.685137 | 1.383940 | 0.002351 | 0.002667 | 0.002263 |
| test_construct.test | RUN | 1.848858 | 21.012174 | 13.806491 | 0.003926 | 0.004309 | 0.004225 |
| test_relaxed.test | RUN | 0.392307 | 1.193336 | 1.228522 | 0.002089 | 0.002208 | 0.002146 |
| test_assign.test | RUN | 5.110986 | 67.605390 | 49.443081 | 0.006982 | 0.004240 | 0.004528 |
| test_construct_ref.test | RUN | 0.522745 | 2.944665 | 1.996614 | 0.002878 | 0.002800 | 0.002709 |
| test_construct_cref.test | RUN | 0.590820 | 2.745610 | 2.579480 | 0.002976 | 0.003298 | 0.003170 |
| test_any_cast.test | RUN | 0.477434 | 2.864006 | 1.954779 | 0.003032 | 0.003092 | 0.002671 |
| test_binding_of.test | RUN | 0.375114 | 1.086810 | 1.143206 | 0.002104 | 0.002122 | 0.001848 |
| test_typeid_of.test | RUN | 0.421522 | 1.588998 | 1.318512 | 0.002359 | 0.002452 | 0.002347 |
| test_nested.test | RUN | 0.447894 | 1.549008 | 1.520278 | 0.002236 | 0.002719 | 0.002314 |
| test_less.test | RUN | 0.626585 | 3.028823 | 2.535588 | 0.003145 | 0.002804 | 0.002763 |
| test_equal.test | RUN | 0.545875 | 2.944385 | 2.122651 | 0.002668 | 0.003010 | 0.002718 |
| test_negate.test | RUN | 0.376992 | 1.175560 | 1.237239 | 0.002163 | 0.002241 | 0.002219 |
| test_dereference.test | RUN | 0.427411 | 1.502786 | 1.438122 | 0.002078 | 0.002576 | 0.002360 |
| test_subscript.test | RUN | 0.475884 | 1.715882 | 1.539038 | 0.002197 | 0.002574 | 0.002316 |
| test_forward_iterator.test | RUN | 0.513154 | 1.933598 | 1.796041 | 0.002439 | 0.002466 | 0.002219 |
| test_tuple.test | RUN | 0.458771 | 1.924210 | 1.587902 | 0.002211 | 0.002473 | 0.002255 |
| test_stream.test | RUN | 0.657258 | 3.221826 | 2.466393 | 0.003102 | 0.003088 | 0.003039 |
| test_deduced.test | RUN | 0.383562 | 1.139246 | 1.185571 | 0.002000 | 0.002582 | 0.002217 |
| test_same_type.test | RUN | 0.432720 | 1.527251 | 1.470929 | 0.002393 | 0.002320 | 0.002306 |
| test_member.test | RUN | 0.608720 | 3.091493 | 2.453853 | 0.003105 | 0.003395 | 0.003258 |
| test_null.test | RUN | 0.384947 | 1.414020 | 1.202233 | 0.002408 | 0.002493 | 0.002305 |
| test_free.test | RUN | 0.503127 | 2.566886 | 1.821938 | 0.002632 | 0.002781 | 0.002585 |
| test_is_empty.test | RUN | 0.378738 | 1.273347 | 1.130788 | 0.002578 | 0.002252 | 0.002189 |
| test_dynamic_any_cast.test | RUN | 0.737124 | 3.758931 | 3.494238 | 0.003145 | 0.003310 | 0.003232 |
| test_limits.test | RUN | 0.655273 | 2.571942 | 2.374618 | 0.002324 | 0.002582 | 0.002412 |
| test_param.test | COMPILE | 0.253535 | 0.689976 | 0.735978 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.245673 | 0.523229 | 0.643266 | — | — | — |
| test_sfinae.test | COMPILE | 0.247341 | 0.543112 | 0.650828 | — | — | — |
| test_interface_order.test | COMPILE | 0.247388 | 0.512600 | 0.676830 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.028919 | 0.048796 | 0.056261 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.232521 | 0.496846 | 0.605281 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.233521 | 0.506524 | 0.613212 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.226626 | 0.496110 | 0.580849 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.231816 | 0.513483 | 0.611747 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.232457 | 0.498982 | 0.607363 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.223678 | 0.488234 | 0.562575 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.231149 | 0.508034 | 0.615915 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.244041 | 0.519159 | 0.642948 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.230591 | 0.502322 | 0.567244 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.228211 | 0.490788 | 0.614264 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.229220 | 0.502385 | 0.604712 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.228298 | 0.517799 | 0.620776 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.233807 | 0.527008 | 0.633905 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.233443 | 0.532667 | 0.626550 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.232561 | 0.533555 | 0.607139 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.228747 | 0.509809 | 0.603502 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.232201 | 0.514112 | 0.631294 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.231449 | 0.515200 | 0.624371 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.232633 | 0.515994 | 0.643989 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.233371 | 0.508471 | 0.629822 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.236671 | 0.522227 | 0.607358 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.235281 | 0.523049 | 0.637037 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.231771 | 0.512284 | 0.472929 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.225896 | 0.466067 | 0.571504 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.979× | 0.983×, 0.975× | 1.007× |
| clang | 0.968× | 0.963×, 0.973× | 1.002× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53260633985).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 10 | 0.001437s | 0.001374s | 0.001357s | byte equality observed |
| test_add_assign.test | 10 | 0.001375s | 0.001380s | 0.001350s | byte equality observed |
| test_any_cast.test | 10 | 0.001536s | 0.001491s | 0.001499s | byte equality observed |
| test_assign.test | 5 | 0.003993s | 0.003480s | 0.003882s | byte equality observed |
| test_binding.test | 10 | 0.001311s | 0.001275s | 0.001277s | byte equality observed |
| test_binding_of.test | 10 | 0.001288s | 0.001267s | 0.001238s | byte equality observed |
| test_callable.test | 8 | 0.001852s | 0.001822s | 0.001780s | byte equality observed |
| test_construct.test | 7 | 0.002296s | 0.002325s | 0.002276s | byte equality observed |
| test_construct_cref.test | 9 | 0.001703s | 0.001676s | 0.001651s | byte equality observed |
| test_construct_ref.test | 10 | 0.001553s | 0.001547s | 0.001518s | byte equality observed |
| test_deduced.test | 10 | 0.001281s | 0.001266s | 0.001280s | byte equality observed |
| test_dereference.test | 10 | 0.001348s | 0.001299s | 0.001299s | byte equality observed |
| test_dynamic_any_cast.test | 10 | 0.001689s | 0.001667s | 0.001651s | byte equality observed |
| test_equal.test | 10 | 0.001488s | 0.001455s | 0.001446s | byte equality observed |
| test_forward_iterator.test | 10 | 0.001340s | 0.001311s | 0.001313s | byte equality observed |
| test_free.test | 10 | 0.001468s | 0.001480s | 0.001421s | byte equality observed |
| test_increment.test | 10 | 0.001330s | 0.001270s | 0.001285s | byte equality observed |
| test_is_empty.test | 10 | 0.001302s | 0.001274s | 0.001273s | byte equality observed |
| test_less.test | 10 | 0.001579s | 0.001548s | 0.001517s | byte equality observed |
| test_limits.test | 10 | 0.001407s | 0.001373s | 0.001362s | byte equality observed |
| test_member.test | 10 | 0.001732s | 0.001673s | 0.001691s | byte equality observed |
| test_negate.test | 10 | 0.001278s | 0.001283s | 0.001237s | byte equality observed |
| test_nested.test | 10 | 0.001331s | 0.001311s | 0.001257s | byte equality observed |
| test_null.test | 8 | 0.001311s | 0.001343s | 0.001321s | byte equality observed |
| test_reference.test | 10 | 0.001342s | 0.001350s | 0.001300s | byte equality observed |
| test_relaxed.test | 10 | 0.001279s | 0.001306s | 0.001272s | byte equality observed |
| test_same_type.test | 10 | 0.001322s | 0.001326s | 0.001287s | byte equality observed |
| test_stream.test | 10 | 0.001628s | 0.001616s | 0.001588s | byte equality observed |
| test_subscript.test | 10 | 0.001380s | 0.001346s | 0.001371s | byte equality observed |
| test_tuple.test | 10 | 0.001348s | 0.001362s | 0.001292s | byte equality observed |
| test_typeid_of.test | 10 | 0.001352s | 0.001354s | 0.001336s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53260633985).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
