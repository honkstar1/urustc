# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.417527 | 1.785092 | 1.521601 | 0.002402 | 0.002337 | 0.002194 |
| test_increment.test | RUN | 0.403029 | 1.343854 | 1.284828 | 0.002263 | 0.002472 | 0.002097 |
| test_add.test | RUN | 0.532069 | 2.171962 | 1.955162 | 0.002575 | 0.002453 | 0.002345 |
| test_add_assign.test | RUN | 0.532377 | 2.337008 | 2.012637 | 0.002401 | 0.002302 | 0.002191 |
| test_callable.test | RUN | 0.903015 | 4.008952 | 4.482417 | 0.003314 | 0.003313 | 0.003316 |
| test_reference.test | RUN | 0.425192 | 1.612194 | 1.384183 | 0.002388 | 0.002371 | 0.003058 |
| test_construct.test | RUN | 2.083454 | 19.299204 | 13.607586 | 0.004530 | 0.004260 | 0.004136 |
| test_relaxed.test | RUN | 0.398412 | 1.151513 | 1.199793 | 0.002260 | 0.002175 | 0.002082 |
| test_assign.test | RUN | 6.139035 | 62.493878 | 47.808013 | 0.006647 | 0.004001 | 0.004531 |
| test_construct_ref.test | RUN | 0.509195 | 2.847836 | 1.997769 | 0.002966 | 0.002823 | 0.002583 |
| test_construct_cref.test | RUN | 0.585803 | 2.679101 | 2.477119 | 0.003226 | 0.003033 | 0.002908 |
| test_any_cast.test | RUN | 0.479784 | 2.812911 | 1.924919 | 0.003146 | 0.002908 | 0.002465 |
| test_binding_of.test | RUN | 0.380108 | 1.061762 | 1.149976 | 0.002279 | 0.002202 | 0.002131 |
| test_typeid_of.test | RUN | 0.421986 | 1.551448 | 1.274769 | 0.002392 | 0.002365 | 0.002305 |
| test_nested.test | RUN | 0.450399 | 1.518620 | 1.502065 | 0.002552 | 0.002387 | 0.002290 |
| test_less.test | RUN | 0.611507 | 2.986577 | 2.454469 | 0.002825 | 0.002820 | 0.002722 |
| test_equal.test | RUN | 0.629088 | 2.835193 | 2.049465 | 0.002990 | 0.002621 | 0.002437 |
| test_negate.test | RUN | 0.382740 | 1.138390 | 1.201574 | 0.002274 | 0.002355 | 0.002180 |
| test_dereference.test | RUN | 0.435544 | 1.493756 | 1.394465 | 0.002313 | 0.002338 | 0.002110 |
| test_subscript.test | RUN | 0.563020 | 1.667612 | 1.338932 | 0.002250 | 0.002309 | 0.002281 |
| test_forward_iterator.test | RUN | 0.520112 | 1.865676 | 1.737931 | 0.002296 | 0.002268 | 0.002335 |
| test_tuple.test | RUN | 0.468933 | 1.890802 | 1.501475 | 0.002351 | 0.002352 | 0.002169 |
| test_stream.test | RUN | 0.765212 | 3.101999 | 2.426786 | 0.004022 | 0.002735 | 0.002859 |
| test_deduced.test | RUN | 0.380062 | 1.107263 | 1.125669 | 0.002201 | 0.002138 | 0.002179 |
| test_same_type.test | RUN | 0.440323 | 1.484925 | 1.438508 | 0.002162 | 0.002195 | 0.002164 |
| test_member.test | RUN | 0.577948 | 2.989039 | 2.267598 | 0.003592 | 0.003069 | 0.003090 |
| test_null.test | RUN | 0.401556 | 1.448438 | 1.231448 | 0.002390 | 0.002310 | 0.002061 |
| test_free.test | RUN | 0.543178 | 2.504576 | 1.758546 | 0.002726 | 0.002763 | 0.002341 |
| test_is_empty.test | RUN | 0.372933 | 1.205989 | 1.152750 | 0.002325 | 0.002205 | 0.002032 |
| test_dynamic_any_cast.test | RUN | 0.737439 | 3.629372 | 3.435045 | 0.003092 | 0.003094 | 0.002935 |
| test_limits.test | RUN | 0.685567 | 2.507557 | 2.255560 | 0.002379 | 0.002458 | 0.002213 |
| test_param.test | COMPILE | 0.255407 | 0.682839 | 0.732246 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.249515 | 0.516574 | 0.650992 | — | — | — |
| test_sfinae.test | COMPILE | 0.251821 | 0.511252 | 0.673742 | — | — | — |
| test_interface_order.test | COMPILE | 0.239802 | 0.512627 | 0.628776 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.027003 | 0.049041 | 0.056086 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.233550 | 0.508196 | 0.594878 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.237456 | 0.497152 | 0.581632 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.231142 | 0.494543 | 0.606019 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.232536 | 0.492805 | 0.606693 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.230805 | 0.495005 | 0.569405 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.224334 | 0.483774 | 0.582004 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.233482 | 0.482064 | 0.601854 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.243601 | 0.515422 | 0.604004 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.230521 | 0.488480 | 0.580158 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.233792 | 0.472468 | 0.596049 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.231217 | 0.484058 | 0.594616 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.230317 | 0.506330 | 0.597560 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.233730 | 0.526403 | 0.622723 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.236473 | 0.532076 | 0.590189 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.235410 | 0.514904 | 0.615718 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.229991 | 0.502787 | 0.582752 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.238270 | 0.503566 | 0.612341 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.235850 | 0.510696 | 0.609808 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.236069 | 0.509779 | 0.622065 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.234945 | 0.504909 | 0.606618 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.237789 | 0.509358 | 0.617402 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.237697 | 0.502891 | 0.615481 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.231335 | 0.419569 | 0.620692 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.169934 | 0.401857 | 0.433514 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.976× | 0.975×, 0.978× | 1.004× |
| clang | 0.970× | 0.976×, 0.965× | 0.992× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52910826791).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 10 | 0.001382s | 0.001356s | 0.001342s | byte equality observed |
| test_add_assign.test | 10 | 0.001400s | 0.001322s | 0.001353s | byte equality observed |
| test_any_cast.test | 10 | 0.001490s | 0.001496s | 0.001461s | byte equality observed |
| test_assign.test | 5 | 0.003994s | 0.003350s | 0.003817s | byte equality observed |
| test_binding.test | 10 | 0.001292s | 0.001311s | 0.001265s | byte equality observed |
| test_binding_of.test | 10 | 0.001250s | 0.001262s | 0.001202s | byte equality observed |
| test_callable.test | 10 | 0.001835s | 0.001778s | 0.001744s | byte equality observed |
| test_construct.test | 7 | 0.002304s | 0.002320s | 0.002243s | byte equality observed |
| test_construct_cref.test | 10 | 0.001680s | 0.001659s | 0.001621s | byte equality observed |
| test_construct_ref.test | 9 | 0.001545s | 0.001539s | 0.001485s | byte equality observed |
| test_deduced.test | 10 | 0.001259s | 0.001258s | 0.001232s | byte equality observed |
| test_dereference.test | 10 | 0.001316s | 0.001306s | 0.001250s | byte equality observed |
| test_dynamic_any_cast.test | 10 | 0.001656s | 0.001645s | 0.001636s | byte equality observed |
| test_equal.test | 10 | 0.001473s | 0.001458s | 0.001439s | byte equality observed |
| test_forward_iterator.test | 10 | 0.001310s | 0.001300s | 0.001292s | byte equality observed |
| test_free.test | 10 | 0.001443s | 0.001445s | 0.001385s | byte equality observed |
| test_increment.test | 10 | 0.001310s | 0.001300s | 0.001250s | byte equality observed |
| test_is_empty.test | 10 | 0.001282s | 0.001301s | 0.001255s | byte equality observed |
| test_less.test | 10 | 0.001543s | 0.001512s | 0.001496s | byte equality observed |
| test_limits.test | 10 | 0.001371s | 0.001359s | 0.001357s | byte equality observed |
| test_member.test | 10 | 0.001683s | 0.001685s | 0.001658s | byte equality observed |
| test_negate.test | 10 | 0.001255s | 0.001235s | 0.001227s | byte equality observed |
| test_nested.test | 10 | 0.001286s | 0.001262s | 0.001215s | byte equality observed |
| test_null.test | 10 | 0.001296s | 0.001292s | 0.001294s | byte equality observed |
| test_reference.test | 10 | 0.001311s | 0.001309s | 0.001284s | byte equality observed |
| test_relaxed.test | 10 | 0.001279s | 0.001271s | 0.001256s | byte equality observed |
| test_same_type.test | 10 | 0.001308s | 0.001326s | 0.001274s | byte equality observed |
| test_stream.test | 10 | 0.001591s | 0.001631s | 0.001553s | byte equality observed |
| test_subscript.test | 10 | 0.001361s | 0.001317s | 0.001262s | byte equality observed |
| test_tuple.test | 10 | 0.001333s | 0.001313s | 0.001311s | byte equality observed |
| test_typeid_of.test | 10 | 0.001342s | 0.001325s | 0.001289s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52910826791).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
