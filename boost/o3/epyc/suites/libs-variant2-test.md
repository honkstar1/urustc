# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.104407 | 0.209574 | 0.233837 | 0.001552 | 0.000833 | 0.001467 |
| variant_size.test | RUN | 0.170851 | 0.529663 | 0.468701 | 0.001680 | 0.001732 | 0.001397 |
| variant_alternative.test | RUN | 0.214346 | 1.680697 | 0.787395 | 0.001682 | 0.001718 | 0.001133 |
| variant_holds_alternative.test | RUN | 0.160280 | 0.400263 | 0.455243 | 0.001371 | 0.001758 | 0.001295 |
| variant_holds_alternative_cx.test | COMPILE | 0.105364 | 0.215471 | 0.252206 | — | — | — |
| variant_get_by_index.test | RUN | 0.252949 | 1.819564 | 0.963688 | 0.001614 | 0.001926 | 0.001565 |
| variant_get_by_index_cx.test | COMPILE | 0.112017 | 0.239566 | 0.257300 | — | — | — |
| variant_get_by_type.test | RUN | 0.253532 | 1.965114 | 1.026542 | 0.001427 | 0.001743 | 0.001475 |
| variant_get_by_type_cx.test | COMPILE | 0.101347 | 0.205594 | 0.229943 | — | — | — |
| variant_default_construct.test | RUN | 0.234396 | 1.456901 | 0.821663 | 0.001683 | 0.001882 | 0.001221 |
| variant_default_construct_cx.test | COMPILE | 0.105709 | 0.237037 | 0.263194 | — | — | — |
| variant_copy_construct.test | RUN | 0.365368 | 2.434612 | 1.554460 | 0.001515 | 0.001698 | 0.001462 |
| variant_copy_construct_cx.test | COMPILE | 0.115157 | 0.264512 | 0.293903 | — | — | — |
| variant_move_construct.test | RUN | 0.339690 | 2.151459 | 1.330197 | 0.001322 | 0.001453 | 0.001514 |
| variant_move_construct_cx.test | COMPILE | 0.094685 | 0.222767 | 0.215745 | — | — | — |
| variant_value_construct.test | RUN | 0.186711 | 0.548823 | 0.564705 | 0.001266 | 0.001872 | 0.001514 |
| variant_value_construct_cx.test | COMPILE | 0.104709 | 0.246936 | 0.284026 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.182758 | 0.535571 | 0.581194 | 0.001599 | 0.001866 | 0.001281 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.101222 | 0.236154 | 0.270730 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.186887 | 0.543131 | 0.567320 | 0.001663 | 0.001654 | 0.001462 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.102014 | 0.241850 | 0.262896 | — | — | — |
| variant_copy_assign.test | RUN | 0.248283 | 1.675209 | 0.887361 | 0.001659 | 0.001618 | 0.001410 |
| variant_copy_assign_cx.test | COMPILE | 0.092901 | 0.211374 | 0.216793 | — | — | — |
| variant_move_assign.test | RUN | 0.242733 | 1.676206 | 0.917006 | 0.001439 | 0.001964 | 0.001283 |
| variant_move_assign_cx.test | COMPILE | 0.088485 | 0.213393 | 0.220092 | — | — | — |
| variant_value_assign.test | RUN | 0.187343 | 0.601797 | 0.641649 | 0.001626 | 0.001769 | 0.001386 |
| variant_value_assign_cx.test | COMPILE | 0.095337 | 0.196311 | 0.223477 | — | — | — |
| variant_emplace_index.test | RUN | 0.211584 | 0.684346 | 0.666872 | 0.001643 | 0.001786 | 0.001450 |
| variant_emplace_index_cx.test | COMPILE | 0.088946 | 0.205553 | 0.212596 | — | — | — |
| variant_emplace_type.test | RUN | 0.193972 | 0.576274 | 0.614099 | 0.001542 | 0.001805 | 0.001312 |
| variant_emplace_type_cx.test | COMPILE | 0.092946 | 0.214550 | 0.210983 | — | — | — |
| variant_swap.test | RUN | 0.199813 | 0.715136 | 0.661524 | 0.001608 | 0.001458 | 0.001444 |
| variant_eq_ne.test | RUN | 0.163386 | 0.435512 | 0.458866 | 0.001738 | 0.001868 | 0.001363 |
| variant_eq_ne_cx.test | COMPILE | 0.089575 | 0.212852 | 0.222019 | — | — | — |
| variant_lt_gt.test | RUN | 0.185887 | 0.509526 | 0.494193 | 0.001682 | 0.001744 | 0.001505 |
| variant_lt_gt_cx.test | COMPILE | 0.093836 | 0.208597 | 0.219975 | — | — | — |
| variant_destroy.test | RUN | 0.179965 | 0.505730 | 0.492707 | 0.001762 | 0.001898 | 0.001492 |
| variant_visit.test | RUN | 0.962962 | 3.871358 | 8.641202 | 0.001684 | 0.001834 | 0.001272 |
| variant_convert_construct.test | RUN | 0.220662 | 0.664940 | 0.708490 | 0.002076 | 0.001728 | 0.001453 |
| variant_subset.test | RUN | 0.226189 | 0.714756 | 0.758140 | 0.001788 | 0.001816 | 0.001400 |
| variant_valueless.test | RUN | 0.170982 | 0.460091 | 0.518745 | 0.001672 | 0.001977 | 0.001316 |
| variant_copy_construct_throw.test | RUN | 0.137924 | 0.330110 | 0.355566 | 0.001838 | 0.001822 | 0.001488 |
| variant_move_construct_throw.test | RUN | 0.143504 | 0.335580 | 0.359715 | 0.001819 | 0.001782 | 0.001406 |
| variant_convert_construct_throw.test | RUN | 0.139173 | 0.373128 | 0.375986 | 0.001724 | 0.001944 | 0.001415 |
| variant_copy_assign_throw.test | RUN | 0.138385 | 0.330171 | 0.355186 | 0.001686 | 0.001821 | 0.001393 |
| variant_move_assign_throw.test | RUN | 0.133894 | 0.331314 | 0.366163 | 0.001752 | 0.001566 | 0.001394 |
| variant_get_by_index_nx.test | RUN | 0.278578 | 1.596899 | 0.926553 | 0.001702 | 0.001734 | 0.001508 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.104969 | 0.230699 | 0.260356 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.288670 | 1.756970 | 0.986504 | 0.001571 | 0.001439 | 0.001544 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.097202 | 0.215595 | 0.220021 | — | — | — |
| variant_subset_nx.test | RUN | 0.241307 | 0.742699 | 0.763302 | 0.001822 | 0.001716 | 0.001428 |
| variant_hash.test | RUN | 0.231059 | 0.813573 | 0.692662 | 0.001832 | 0.001498 | 0.001496 |
| variant_trivial.test | RUN | 1.377209 | 4.642914 | 5.082931 | 0.002066 | 0.001934 | 0.001452 |
| variant_special.test | RUN | 1.328584 | 4.877634 | 5.397527 | 0.001889 | 0.001922 | 0.001520 |
| variant_visit_derived.test | RUN | 0.163045 | 0.414892 | 0.543338 | 0.001694 | 0.001608 | 0.001490 |
| variant_many_types.test | RUN | 1.223235 | 6.428484 | 7.382681 | 0.001723 | 0.001878 | 0.001224 |
| variant_visit_r.test | RUN | 0.514389 | 1.927063 | 2.929679 | 0.001834 | 0.001819 | 0.001530 |
| variant_derived_construct.test | COMPILE | 0.098102 | 0.199530 | 0.224634 | — | — | — |
| variant_visit_by_index.test | RUN | 0.218771 | 0.549885 | 0.685832 | 0.001734 | 0.001803 | 0.001526 |
| variant_ostream_insert.test | RUN | 0.152133 | 0.472994 | 0.411344 | 0.001403 | 0.001732 | 0.001528 |
| is_output_streamable.test | RUN | 0.192896 | 0.881672 | 0.632349 | 0.001619 | 0.001899 | 0.001542 |
| variant_json_value_from.test | RUN | 0.289847 | 0.787447 | 0.780259 | 0.001602 | 0.001540 | 0.001555 |
| variant_json_value_to.test | RUN | 0.354418 | 1.034631 | 1.102176 | 0.001712 | 0.001997 | 0.001530 |
| variant_uses_double_storage.test | COMPILE | 0.099225 | 0.211937 | 0.267942 | — | — | — |
| variant_derived_construct2.test | RUN | 0.130313 | 0.353569 | 0.378463 | 0.001705 | 0.001454 | 0.001416 |
| variant_visit_cx.test | COMPILE | 0.090669 | 0.204642 | 0.232325 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.098140 | 0.202821 | 0.211220 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.100254 | 0.205360 | 0.212722 | — | — | — |
| variant_index_type_126.test | RUN | 0.799622 | 2.043381 | 3.135774 | 0.001603 | 0.002029 | 0.001577 |
| variant_index_type_127.test | RUN | 0.816836 | 2.058419 | 3.204961 | 0.001824 | 0.001740 | 0.001352 |
| variant_index_type_128.test | RUN | 0.824352 | 2.076252 | 3.216562 | 0.001560 | 0.001782 | 0.001298 |
| variant_index_type_129.test | RUN | 0.808959 | 2.076494 | 3.191620 | 0.001686 | 0.001920 | 0.001247 |
| variant_index_type_254.test | RUN | 3.060012 | 7.510351 | 10.286163 | 0.001735 | 0.002060 | 0.001573 |
| variant_index_type_255.test | RUN | 3.032965 | 7.450273 | 10.284369 | 0.001560 | 0.001869 | 0.001268 |
| variant_index_type_256.test | RUN | 2.984603 | 7.670048 | 10.398844 | 0.001565 | 0.001798 | 0.000952 |
| variant_index_type_257.test | RUN | 3.004420 | 7.687098 | 10.414561 | 0.001870 | 0.001537 | 0.001399 |
| variant_default_construct_cx_2.test | COMPILE | 0.103283 | 0.220778 | 0.209482 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.102950 | 0.220213 | 0.210131 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.097868 | 0.196935 | 0.208258 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.095562 | 0.205793 | 0.217041 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.095042 | 0.207212 | 0.211499 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.080740 | 0.196624 | 0.216160 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.089086 | 0.153874 | 0.211662 | — | — | — |
| variant_issue_55.test | RUN | 0.128813 | 0.358912 | 0.322059 | 0.001315 | 0.001362 | 0.001061 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.085×† | 1.116×, 1.054× | 0.981× |
| clang | 0.985× | 1.003×, 0.968× | 1.046× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52977589836).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.000887s | 0.000945s | 0.000845s | byte equality observed |
| quick.test | 10 | 0.000859s | 0.000458s | 0.000840s | byte equality observed |
| variant_alternative.test | 10 | 0.000880s | 0.000981s | 0.000857s | byte equality observed |
| variant_convert_construct.test | 10 | 0.000907s | 0.000971s | 0.000864s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.000932s | 0.000989s | 0.000870s | byte equality observed |
| variant_copy_assign.test | 10 | 0.000868s | 0.000967s | 0.000858s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.000889s | 0.000994s | 0.000912s | byte equality observed |
| variant_copy_construct.test | 10 | 0.000912s | 0.000988s | 0.000884s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.000894s | 0.001007s | 0.000894s | byte equality observed |
| variant_default_construct.test | 10 | 0.000894s | 0.000982s | 0.000872s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.000880s | 0.000957s | 0.000849s | byte equality observed |
| variant_destroy.test | 10 | 0.000878s | 0.000978s | 0.000855s | byte equality observed |
| variant_emplace_index.test | 10 | 0.000876s | 0.000967s | 0.000873s | byte equality observed |
| variant_emplace_type.test | 10 | 0.000880s | 0.000988s | 0.000877s | byte equality observed |
| variant_eq_ne.test | 10 | 0.000898s | 0.000970s | 0.000844s | byte equality observed |
| variant_get_by_index.test | 10 | 0.000932s | 0.001052s | 0.000923s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.000888s | 0.001005s | 0.000851s | byte equality observed |
| variant_get_by_type.test | 10 | 0.000925s | 0.001039s | 0.000874s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.000900s | 0.001012s | 0.000857s | byte equality observed |
| variant_hash.test | 10 | 0.000868s | 0.001022s | 0.000846s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.000874s | 0.001002s | 0.000856s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.000868s | 0.001014s | 0.000859s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.000871s | 0.001016s | 0.000851s | byte equality observed |
| variant_index_type_126.test | 10 | 0.000880s | 0.000999s | 0.000873s | byte equality observed |
| variant_index_type_127.test | 10 | 0.000869s | 0.001003s | 0.000861s | byte equality observed |
| variant_index_type_128.test | 10 | 0.000855s | 0.001002s | 0.000846s | byte equality observed |
| variant_index_type_129.test | 10 | 0.000883s | 0.001003s | 0.000861s | byte equality observed |
| variant_index_type_254.test | 10 | 0.000859s | 0.000995s | 0.000881s | byte equality observed |
| variant_index_type_255.test | 10 | 0.000856s | 0.001004s | 0.000868s | byte equality observed |
| variant_index_type_256.test | 10 | 0.000884s | 0.001016s | 0.000854s | byte equality observed |
| variant_index_type_257.test | 10 | 0.000876s | 0.001012s | 0.000860s | byte equality observed |
| variant_issue_55.test | 10 | 0.000900s | 0.001036s | 0.000875s | byte equality observed |
| variant_json_value_from.test | 10 | 0.000916s | 0.001054s | 0.000855s | byte equality observed |
| variant_json_value_to.test | 10 | 0.000912s | 0.001048s | 0.000895s | byte equality observed |
| variant_lt_gt.test | 10 | 0.000880s | 0.001020s | 0.000845s | byte equality observed |
| variant_many_types.test | 10 | 0.000918s | 0.001043s | 0.000872s | byte equality observed |
| variant_move_assign.test | 10 | 0.000877s | 0.001035s | 0.000855s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.000905s | 0.001026s | 0.000863s | byte equality observed |
| variant_move_construct.test | 10 | 0.000875s | 0.001028s | 0.000863s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.000877s | 0.001059s | 0.000855s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.000915s | 0.001060s | 0.000898s | byte equality observed |
| variant_size.test | 10 | 0.000880s | 0.001014s | 0.000878s | byte equality observed |
| variant_special.test | 10 | 0.000979s | 0.001160s | 0.000940s | byte equality observed |
| variant_subset.test | 10 | 0.000918s | 0.001048s | 0.000902s | byte equality observed |
| variant_subset_nx.test | 10 | 0.000862s | 0.001021s | 0.000856s | byte equality observed |
| variant_swap.test | 10 | 0.000888s | 0.001029s | 0.000881s | byte equality observed |
| variant_trivial.test | 10 | 0.000922s | 0.001114s | 0.000901s | byte equality observed |
| variant_value_assign.test | 10 | 0.000857s | 0.001026s | 0.000879s | byte equality observed |
| variant_value_construct.test | 10 | 0.000863s | 0.001024s | 0.000864s | byte equality observed |
| variant_valueless.test | 10 | 0.000916s | 0.001041s | 0.000891s | byte equality observed |
| variant_visit.test | 10 | 0.000897s | 0.001035s | 0.000876s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.000874s | 0.001013s | 0.000863s | byte equality observed |
| variant_visit_derived.test | 10 | 0.000885s | 0.001007s | 0.000842s | byte equality observed |
| variant_visit_r.test | 10 | 0.000884s | 0.001039s | 0.000848s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52977589836).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
