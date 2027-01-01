# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.523297 | 2.093569 | 1.861856 | 0.003389 | 0.003444 | 0.003484 |
| test_increment.test | RUN | 0.545114 | 1.596785 | 1.640287 | 0.003161 | 0.003546 | 0.003052 |
| test_add.test | RUN | 0.658267 | 2.512468 | 2.393969 | 0.003457 | 0.003904 | 0.003831 |
| test_add_assign.test | RUN | 0.690094 | 2.673442 | 2.450910 | 0.003507 | 0.003800 | 0.003715 |
| test_callable.test | RUN | 1.117950 | 4.666180 | 5.356234 | 0.006475 | 0.006814 | 0.006387 |
| test_reference.test | RUN | 0.559494 | 1.863798 | 1.702012 | 0.003520 | 0.003833 | 0.003629 |
| test_construct.test | RUN | 2.168133 | 25.831425 | 15.620635 | 0.009404 | 0.007360 | 0.006662 |
| test_relaxed.test | RUN | 0.500541 | 1.352019 | 1.515154 | 0.003441 | 0.003535 | 0.003073 |
| test_assign.test | RUN | 5.283798 | 84.771804 | 55.122689 | 0.011624 | 0.007737 | 0.007992 |
| test_construct_ref.test | RUN | 0.631987 | 3.303909 | 2.373790 | 0.004757 | 0.004708 | 0.004793 |
| test_construct_cref.test | RUN | 0.728734 | 2.988592 | 3.042010 | 0.005531 | 0.005281 | 0.005200 |
| test_any_cast.test | RUN | 0.600597 | 3.119602 | 2.319946 | 0.004618 | 0.004235 | 0.004473 |
| test_binding_of.test | RUN | 0.503110 | 1.271391 | 1.463143 | 0.003224 | 0.003259 | 0.003174 |
| test_typeid_of.test | RUN | 0.503247 | 1.781315 | 1.622303 | 0.004100 | 0.003404 | 0.003459 |
| test_nested.test | RUN | 0.553912 | 1.667993 | 1.910982 | 0.003318 | 0.003461 | 0.003263 |
| test_less.test | RUN | 0.733646 | 3.372888 | 2.876951 | 0.005239 | 0.004821 | 0.004835 |
| test_equal.test | RUN | 0.664081 | 3.226891 | 2.541250 | 0.004158 | 0.003936 | 0.004583 |
| test_negate.test | RUN | 0.488018 | 1.337670 | 1.445484 | 0.003254 | 0.003170 | 0.003325 |
| test_dereference.test | RUN | 0.541313 | 1.573017 | 1.699853 | 0.003705 | 0.003189 | 0.003488 |
| test_subscript.test | RUN | 0.572254 | 1.863876 | 1.615722 | 0.003591 | 0.003799 | 0.003439 |
| test_forward_iterator.test | RUN | 0.675399 | 2.072786 | 2.255555 | 0.003612 | 0.003773 | 0.003111 |
| test_tuple.test | RUN | 0.571359 | 2.028390 | 1.957443 | 0.003626 | 0.003890 | 0.003682 |
| test_stream.test | RUN | 0.736949 | 3.461500 | 2.663389 | 0.005168 | 0.005256 | 0.004816 |
| test_deduced.test | RUN | 0.491717 | 1.249399 | 1.508651 | 0.003117 | 0.002995 | 0.003101 |
| test_same_type.test | RUN | 0.545064 | 1.680599 | 1.829483 | 0.003572 | 0.003444 | 0.003638 |
| test_member.test | RUN | 0.706170 | 3.263353 | 2.637187 | 0.005548 | 0.006067 | 0.005153 |
| test_null.test | RUN | 0.494817 | 1.583699 | 1.573231 | 0.003514 | 0.003450 | 0.003540 |
| test_free.test | RUN | 0.650987 | 2.884268 | 2.285224 | 0.004116 | 0.004261 | 0.004043 |
| test_is_empty.test | RUN | 0.506244 | 1.475856 | 1.464468 | 0.003301 | 0.003531 | 0.003306 |
| test_dynamic_any_cast.test | RUN | 0.873831 | 4.161660 | 4.019792 | 0.005437 | 0.005185 | 0.005526 |
| test_limits.test | RUN | 0.819926 | 3.009984 | 2.662219 | 0.003475 | 0.003788 | 0.003471 |
| test_param.test | COMPILE | 0.333761 | 0.747339 | 0.965160 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.318871 | 0.645443 | 0.859006 | — | — | — |
| test_sfinae.test | COMPILE | 0.325913 | 0.629227 | 0.813818 | — | — | — |
| test_interface_order.test | COMPILE | 0.310220 | 0.639080 | 0.795250 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.039527 | 0.061706 | 0.066440 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.298791 | 0.561756 | 0.717007 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.300347 | 0.619935 | 0.783024 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.297162 | 0.596748 | 0.741386 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.295619 | 0.570233 | 0.716125 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.297942 | 0.576549 | 0.794071 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.293565 | 0.555178 | 0.723782 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.304654 | 0.620213 | 0.797640 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.310568 | 0.636252 | 0.840264 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.299246 | 0.618075 | 0.657531 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.297334 | 0.560889 | 0.793044 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.299710 | 0.588121 | 0.791215 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.291347 | 0.619216 | 0.681779 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.302417 | 0.595020 | 0.766881 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.315156 | 0.647142 | 0.833223 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.306107 | 0.652697 | 0.828926 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.305604 | 0.563199 | 0.743296 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.300618 | 0.626230 | 0.822748 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.306200 | 0.570372 | 0.700401 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.307511 | 0.639151 | 0.832945 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.307871 | 0.623094 | 0.751095 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.303125 | 0.612191 | 0.837013 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.308142 | 0.614578 | 0.829487 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.276250 | 0.432856 | 0.746873 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.296321 | 0.554152 | 0.732569 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.957×† | 0.965×, 0.948× | 1.054× |
| clang | 0.999×† | 1.033×, 0.965× | 0.985× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53202787784).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 8 | 0.002432s | 0.002425s | 0.002413s | byte equality observed |
| test_add_assign.test | 9 | 0.002437s | 0.002404s | 0.002309s | byte equality observed |
| test_any_cast.test | 8 | 0.002881s | 0.002761s | 0.002768s | byte equality observed |
| test_assign.test | 4 | 0.007879s | 0.006966s | 0.007549s | byte equality observed |
| test_binding.test | 10 | 0.002285s | 0.002168s | 0.002215s | byte equality observed |
| test_binding_of.test | 10 | 0.002110s | 0.002048s | 0.002017s | byte equality observed |
| test_callable.test | 5 | 0.003775s | 0.003826s | 0.003779s | byte equality observed |
| test_construct.test | 4 | 0.004928s | 0.004964s | 0.004857s | byte equality observed |
| test_construct_cref.test | 7 | 0.003346s | 0.003286s | 0.003576s | byte equality observed |
| test_construct_ref.test | 8 | 0.002934s | 0.002966s | 0.003035s | byte equality observed |
| test_deduced.test | 10 | 0.002096s | 0.002045s | 0.002208s | byte equality observed |
| test_dereference.test | 10 | 0.002229s | 0.002175s | 0.002534s | byte equality observed |
| test_dynamic_any_cast.test | 7 | 0.003362s | 0.003296s | 0.003637s | byte equality observed |
| test_equal.test | 8 | 0.002763s | 0.002754s | 0.003051s | byte equality observed |
| test_forward_iterator.test | 9 | 0.002285s | 0.002226s | 0.002500s | byte equality observed |
| test_free.test | 8 | 0.002753s | 0.002658s | 0.002734s | byte equality observed |
| test_increment.test | 10 | 0.002215s | 0.002151s | 0.002079s | byte equality observed |
| test_is_empty.test | 9 | 0.002199s | 0.002100s | 0.002153s | byte equality observed |
| test_less.test | 8 | 0.003093s | 0.002932s | 0.002929s | byte equality observed |
| test_limits.test | 9 | 0.002465s | 0.002346s | 0.002343s | byte equality observed |
| test_member.test | 6 | 0.003425s | 0.003266s | 0.003379s | byte equality observed |
| test_negate.test | 10 | 0.002098s | 0.002076s | 0.002077s | byte equality observed |
| test_nested.test | 10 | 0.002196s | 0.002137s | 0.002141s | byte equality observed |
| test_null.test | 9 | 0.002279s | 0.002237s | 0.002251s | byte equality observed |
| test_reference.test | 10 | 0.002368s | 0.002280s | 0.002260s | byte equality observed |
| test_relaxed.test | 10 | 0.002134s | 0.002020s | 0.002136s | byte equality observed |
| test_same_type.test | 10 | 0.002275s | 0.002189s | 0.002199s | byte equality observed |
| test_stream.test | 7 | 0.003194s | 0.003174s | 0.003146s | byte equality observed |
| test_subscript.test | 9 | 0.002386s | 0.002287s | 0.002295s | byte equality observed |
| test_tuple.test | 6 | 0.002358s | 0.002263s | 0.002324s | byte equality observed |
| test_typeid_of.test | 8 | 0.002412s | 0.002367s | 0.002373s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53202787784).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
