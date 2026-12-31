# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.407757 | 1.780694 | 1.258261 | 0.003120 | 0.003523 | 0.002838 |
| test_increment.test | RUN | 0.415321 | 1.351221 | 1.086441 | 0.003049 | 0.003210 | 0.002783 |
| test_add.test | RUN | 0.550979 | 2.119927 | 1.617756 | 0.003236 | 0.003510 | 0.003150 |
| test_add_assign.test | RUN | 0.536329 | 2.294943 | 1.673342 | 0.003260 | 0.003765 | 0.003200 |
| test_callable.test | RUN | 0.874269 | 4.088318 | 3.811891 | 0.005063 | 0.005914 | 0.005253 |
| test_reference.test | RUN | 0.422209 | 1.611706 | 1.151129 | 0.002950 | 0.003535 | 0.003070 |
| test_construct.test | RUN | 1.637658 | 23.163684 | 11.889711 | 0.006707 | 0.007372 | 0.006884 |
| test_relaxed.test | RUN | 0.397546 | 1.201965 | 1.021817 | 0.003907 | 0.003163 | 0.002802 |
| test_assign.test | RUN | 4.145629 | 76.067031 | 40.024736 | 0.008947 | 0.006664 | 0.006858 |
| test_construct_ref.test | RUN | 0.528370 | 2.768555 | 1.696811 | 0.004248 | 0.004477 | 0.004054 |
| test_construct_cref.test | RUN | 0.575407 | 2.644176 | 2.176581 | 0.004728 | 0.005364 | 0.004802 |
| test_any_cast.test | RUN | 0.470299 | 2.669935 | 1.657325 | 0.004119 | 0.004321 | 0.003977 |
| test_binding_of.test | RUN | 0.385130 | 1.015678 | 0.970902 | 0.002699 | 0.003209 | 0.002866 |
| test_typeid_of.test | RUN | 0.409129 | 1.537301 | 1.114480 | 0.003271 | 0.003509 | 0.003108 |
| test_nested.test | RUN | 0.436415 | 1.518876 | 1.314723 | 0.002958 | 0.003302 | 0.002942 |
| test_less.test | RUN | 0.550269 | 2.962620 | 2.088309 | 0.004126 | 0.004545 | 0.003971 |
| test_equal.test | RUN | 0.544171 | 2.790613 | 1.819095 | 0.003977 | 0.003983 | 0.003721 |
| test_negate.test | RUN | 0.369711 | 1.119470 | 1.020333 | 0.002453 | 0.003138 | 0.002735 |
| test_dereference.test | RUN | 0.414816 | 1.498917 | 1.086245 | 0.003156 | 0.003332 | 0.002919 |
| test_subscript.test | RUN | 0.450445 | 1.674474 | 1.283285 | 0.003298 | 0.003549 | 0.003070 |
| test_forward_iterator.test | RUN | 0.531849 | 1.870847 | 1.348404 | 0.003032 | 0.003498 | 0.002735 |
| test_tuple.test | RUN | 0.456293 | 1.869191 | 1.293446 | 0.002940 | 0.003651 | 0.003108 |
| test_stream.test | RUN | 0.578861 | 3.156597 | 2.131606 | 0.004097 | 0.004624 | 0.004109 |
| test_deduced.test | RUN | 0.383990 | 1.139135 | 0.921635 | 0.002740 | 0.003104 | 0.002638 |
| test_same_type.test | RUN | 0.424386 | 1.500215 | 1.235082 | 0.002590 | 0.003513 | 0.002579 |
| test_member.test | RUN | 0.570424 | 2.811581 | 1.855134 | 0.004370 | 0.004993 | 0.004626 |
| test_null.test | RUN | 0.395649 | 1.303859 | 1.071620 | 0.003093 | 0.003311 | 0.003024 |
| test_free.test | RUN | 0.492301 | 2.233366 | 1.546290 | 0.003716 | 0.003964 | 0.003757 |
| test_is_empty.test | RUN | 0.383465 | 1.215741 | 0.930248 | 0.002614 | 0.003315 | 0.002689 |
| test_dynamic_any_cast.test | RUN | 0.716153 | 3.647621 | 2.866771 | 0.004615 | 0.004779 | 0.004468 |
| test_limits.test | RUN | 0.627305 | 2.412079 | 2.025030 | 0.003234 | 0.003483 | 0.003132 |
| test_param.test | COMPILE | 0.251960 | 0.634776 | 0.604398 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.238513 | 0.533667 | 0.501966 | — | — | — |
| test_sfinae.test | COMPILE | 0.254894 | 0.554622 | 0.538777 | — | — | — |
| test_interface_order.test | COMPILE | 0.240863 | 0.513686 | 0.536430 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.030573 | 0.050981 | 0.049345 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.227324 | 0.484268 | 0.500660 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.230962 | 0.507734 | 0.503688 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.228823 | 0.462383 | 0.487979 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.221755 | 0.480660 | 0.512779 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.219645 | 0.474246 | 0.489220 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.218536 | 0.479428 | 0.488493 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.220843 | 0.474387 | 0.506180 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.235257 | 0.499819 | 0.484243 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.226355 | 0.479534 | 0.484167 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.232940 | 0.466021 | 0.460100 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.231365 | 0.469382 | 0.514751 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.236129 | 0.489809 | 0.517634 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.233038 | 0.509810 | 0.472804 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.240057 | 0.511303 | 0.527091 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.235413 | 0.485136 | 0.536433 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.239389 | 0.479561 | 0.477275 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.235213 | 0.495807 | 0.539031 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.240460 | 0.475070 | 0.533997 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.237130 | 0.492435 | 0.483004 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.245205 | 0.496857 | 0.550167 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.236105 | 0.493612 | 0.543109 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.231142 | 0.492586 | 0.507937 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.192132 | 0.470311 | 0.514081 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.186641 | 0.469516 | 0.457853 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.002× | 1.014×, 0.989× | 1.007× |
| clang | 1.024× | 1.003×, 1.044× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52977589836).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 10 | 0.001791s | 0.001856s | 0.001773s | byte equality observed |
| test_add_assign.test | 10 | 0.001763s | 0.001844s | 0.001764s | byte equality observed |
| test_any_cast.test | 9 | 0.002046s | 0.002140s | 0.002064s | byte equality observed |
| test_assign.test | 4 | 0.005201s | 0.004946s | 0.005187s | byte equality observed |
| test_binding.test | 10 | 0.001639s | 0.001706s | 0.001681s | byte equality observed |
| test_binding_of.test | 10 | 0.001505s | 0.001554s | 0.001550s | byte equality observed |
| test_callable.test | 7 | 0.002712s | 0.002850s | 0.002795s | byte equality observed |
| test_construct.test | 6 | 0.003474s | 0.003722s | 0.003686s | byte equality observed |
| test_construct_cref.test | 8 | 0.002431s | 0.002568s | 0.002473s | byte equality observed |
| test_construct_ref.test | 9 | 0.002163s | 0.002236s | 0.002148s | byte equality observed |
| test_deduced.test | 10 | 0.001535s | 0.001576s | 0.001488s | byte equality observed |
| test_dereference.test | 10 | 0.001630s | 0.001677s | 0.001599s | byte equality observed |
| test_dynamic_any_cast.test | 7 | 0.002364s | 0.002481s | 0.002367s | byte equality observed |
| test_equal.test | 9 | 0.002045s | 0.002067s | 0.001934s | byte equality observed |
| test_forward_iterator.test | 10 | 0.001671s | 0.001699s | 0.001620s | byte equality observed |
| test_free.test | 9 | 0.002009s | 0.002039s | 0.001944s | byte equality observed |
| test_increment.test | 10 | 0.001593s | 0.001646s | 0.001545s | byte equality observed |
| test_is_empty.test | 10 | 0.001601s | 0.001630s | 0.001586s | byte equality observed |
| test_less.test | 9 | 0.002201s | 0.002231s | 0.002174s | byte equality observed |
| test_limits.test | 10 | 0.001721s | 0.001784s | 0.001673s | byte equality observed |
| test_member.test | 7 | 0.002564s | 0.002585s | 0.002444s | byte equality observed |
| test_negate.test | 10 | 0.001577s | 0.001567s | 0.001475s | byte equality observed |
| test_nested.test | 10 | 0.001568s | 0.001648s | 0.001538s | byte equality observed |
| test_null.test | 10 | 0.001637s | 0.001695s | 0.001580s | byte equality observed |
| test_reference.test | 10 | 0.001709s | 0.001767s | 0.001646s | byte equality observed |
| test_relaxed.test | 10 | 0.001551s | 0.001620s | 0.001479s | byte equality observed |
| test_same_type.test | 10 | 0.001652s | 0.001686s | 0.001586s | byte equality observed |
| test_stream.test | 8 | 0.002323s | 0.002373s | 0.002246s | byte equality observed |
| test_subscript.test | 10 | 0.001688s | 0.001736s | 0.001617s | byte equality observed |
| test_tuple.test | 10 | 0.001725s | 0.001732s | 0.001670s | byte equality observed |
| test_typeid_of.test | 10 | 0.001675s | 0.001793s | 0.001627s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52977589836).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
