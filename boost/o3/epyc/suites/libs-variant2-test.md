# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.120791 | 0.265980 | 0.385426 | 0.001737 | 0.000866 | 0.001673 |
| variant_size.test | RUN | 0.211637 | 0.640299 | 0.677147 | 0.001866 | 0.002248 | 0.001714 |
| variant_alternative.test | RUN | 0.259568 | 2.012693 | 1.162142 | 0.001853 | 0.001951 | 0.001636 |
| variant_holds_alternative.test | RUN | 0.205061 | 0.493034 | 0.706498 | 0.001876 | 0.001896 | 0.001835 |
| variant_holds_alternative_cx.test | COMPILE | 0.133501 | 0.285909 | 0.404959 | — | — | — |
| variant_get_by_index.test | RUN | 0.308230 | 2.193254 | 1.457691 | 0.001612 | 0.001861 | 0.001796 |
| variant_get_by_index_cx.test | COMPILE | 0.139567 | 0.296836 | 0.424737 | — | — | — |
| variant_get_by_type.test | RUN | 0.339619 | 2.344311 | 1.552173 | 0.001676 | 0.001727 | 0.001613 |
| variant_get_by_type_cx.test | COMPILE | 0.116361 | 0.249394 | 0.320753 | — | — | — |
| variant_default_construct.test | RUN | 0.298336 | 1.734473 | 1.284092 | 0.001798 | 0.001796 | 0.001593 |
| variant_default_construct_cx.test | COMPILE | 0.133261 | 0.280013 | 0.384635 | — | — | — |
| variant_copy_construct.test | RUN | 0.453709 | 2.886106 | 2.283929 | 0.001352 | 0.001646 | 0.001887 |
| variant_copy_construct_cx.test | COMPILE | 0.147960 | 0.331822 | 0.503478 | — | — | — |
| variant_move_construct.test | RUN | 0.424242 | 2.532201 | 2.086978 | 0.001708 | 0.001864 | 0.001897 |
| variant_move_construct_cx.test | COMPILE | 0.117948 | 0.267345 | 0.344342 | — | — | — |
| variant_value_construct.test | RUN | 0.240500 | 0.644517 | 0.887611 | 0.001549 | 0.001914 | 0.001809 |
| variant_value_construct_cx.test | COMPILE | 0.133420 | 0.302354 | 0.432208 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.238199 | 0.647183 | 0.875257 | 0.001780 | 0.001852 | 0.001746 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.131920 | 0.294829 | 0.395207 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.239357 | 0.661224 | 0.868214 | 0.001686 | 0.001838 | 0.001395 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.132120 | 0.295605 | 0.423731 | — | — | — |
| variant_copy_assign.test | RUN | 0.309256 | 2.005320 | 1.413460 | 0.001740 | 0.001890 | 0.001723 |
| variant_copy_assign_cx.test | COMPILE | 0.122795 | 0.263814 | 0.325292 | — | — | — |
| variant_move_assign.test | RUN | 0.318974 | 2.000501 | 1.372947 | 0.001608 | 0.002038 | 0.001757 |
| variant_move_assign_cx.test | COMPILE | 0.124670 | 0.260536 | 0.352165 | — | — | — |
| variant_value_assign.test | RUN | 0.250226 | 0.725935 | 0.965952 | 0.002017 | 0.001582 | 0.001894 |
| variant_value_assign_cx.test | COMPILE | 0.116817 | 0.244865 | 0.372391 | — | — | — |
| variant_emplace_index.test | RUN | 0.280539 | 0.840078 | 1.044202 | 0.001970 | 0.001700 | 0.001765 |
| variant_emplace_index_cx.test | COMPILE | 0.121680 | 0.250521 | 0.318755 | — | — | — |
| variant_emplace_type.test | RUN | 0.264333 | 0.725526 | 0.927869 | 0.001876 | 0.001982 | 0.001738 |
| variant_emplace_type_cx.test | COMPILE | 0.125508 | 0.266140 | 0.369520 | — | — | — |
| variant_swap.test | RUN | 0.268374 | 0.891708 | 1.063619 | 0.001694 | 0.001892 | 0.001413 |
| variant_eq_ne.test | RUN | 0.225457 | 0.545008 | 0.753658 | 0.001628 | 0.001874 | 0.001412 |
| variant_eq_ne_cx.test | COMPILE | 0.125573 | 0.268373 | 0.309954 | — | — | — |
| variant_lt_gt.test | RUN | 0.238840 | 0.617332 | 0.785801 | 0.001792 | 0.001897 | 0.001684 |
| variant_lt_gt_cx.test | COMPILE | 0.117775 | 0.244557 | 0.359820 | — | — | — |
| variant_destroy.test | RUN | 0.227763 | 0.584629 | 0.812629 | 0.001925 | 0.001882 | 0.001743 |
| variant_visit.test | RUN | 1.338968 | 4.809398 | 12.541068 | 0.001663 | 0.001928 | 0.001774 |
| variant_convert_construct.test | RUN | 0.318634 | 0.786367 | 1.096951 | 0.001921 | 0.001966 | 0.001833 |
| variant_subset.test | RUN | 0.285936 | 0.885478 | 1.157540 | 0.001862 | 0.002139 | 0.001581 |
| variant_valueless.test | RUN | 0.212475 | 0.556230 | 0.780558 | 0.001788 | 0.001876 | 0.001853 |
| variant_copy_construct_throw.test | RUN | 0.170703 | 0.402396 | 0.541106 | 0.002029 | 0.002238 | 0.001918 |
| variant_move_construct_throw.test | RUN | 0.173217 | 0.380080 | 0.532464 | 0.001930 | 0.001925 | 0.001613 |
| variant_convert_construct_throw.test | RUN | 0.179694 | 0.445681 | 0.616762 | 0.001785 | 0.001752 | 0.001578 |
| variant_copy_assign_throw.test | RUN | 0.165325 | 0.416099 | 0.527551 | 0.001653 | 0.002038 | 0.001900 |
| variant_move_assign_throw.test | RUN | 0.168194 | 0.422054 | 0.586294 | 0.001633 | 0.001952 | 0.001611 |
| variant_get_by_index_nx.test | RUN | 0.360252 | 1.900409 | 1.401469 | 0.001768 | 0.001872 | 0.001794 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.138516 | 0.304596 | 0.441704 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.362924 | 2.100146 | 1.520916 | 0.001703 | 0.001713 | 0.001754 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.116204 | 0.276921 | 0.349692 | — | — | — |
| variant_subset_nx.test | RUN | 0.302237 | 0.847312 | 1.141130 | 0.001782 | 0.001840 | 0.001795 |
| variant_hash.test | RUN | 0.289729 | 0.947016 | 1.092662 | 0.001808 | 0.001906 | 0.001618 |
| variant_trivial.test | RUN | 1.713523 | 5.378336 | 7.849662 | 0.001730 | 0.001946 | 0.001769 |
| variant_special.test | RUN | 1.708926 | 5.797477 | 8.563733 | 0.001912 | 0.002018 | 0.001867 |
| variant_visit_derived.test | RUN | 0.200411 | 0.514095 | 0.755424 | 0.001882 | 0.001849 | 0.001840 |
| variant_many_types.test | RUN | 1.572110 | 7.733750 | 11.026593 | 0.001885 | 0.001960 | 0.001794 |
| variant_visit_r.test | RUN | 0.673700 | 2.422724 | 4.104775 | 0.001936 | 0.001820 | 0.001462 |
| variant_derived_construct.test | COMPILE | 0.118680 | 0.251024 | 0.383053 | — | — | — |
| variant_visit_by_index.test | RUN | 0.272057 | 0.648735 | 1.056308 | 0.001852 | 0.001832 | 0.001820 |
| variant_ostream_insert.test | RUN | 0.190868 | 0.511870 | 0.684735 | 0.001770 | 0.002122 | 0.001852 |
| is_output_streamable.test | RUN | 0.231436 | 1.095629 | 0.911387 | 0.001605 | 0.001442 | 0.001777 |
| variant_json_value_from.test | RUN | 0.371974 | 0.898482 | 1.190648 | 0.001753 | 0.001931 | 0.001764 |
| variant_json_value_to.test | RUN | 0.455401 | 1.224568 | 1.590694 | 0.001816 | 0.001853 | 0.001874 |
| variant_uses_double_storage.test | COMPILE | 0.128174 | 0.257821 | 0.401652 | — | — | — |
| variant_derived_construct2.test | RUN | 0.164950 | 0.420632 | 0.601739 | 0.001698 | 0.001933 | 0.001437 |
| variant_visit_cx.test | COMPILE | 0.119379 | 0.254434 | 0.338626 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.117587 | 0.244220 | 0.317569 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.116771 | 0.255269 | 0.354466 | — | — | — |
| variant_index_type_126.test | RUN | 1.049454 | 2.532705 | 5.149012 | 0.001617 | 0.002012 | 0.001730 |
| variant_index_type_127.test | RUN | 1.072994 | 2.569876 | 5.225413 | 0.001756 | 0.002012 | 0.001570 |
| variant_index_type_128.test | RUN | 1.086571 | 2.611944 | 5.211489 | 0.001584 | 0.001965 | 0.001846 |
| variant_index_type_129.test | RUN | 1.068623 | 2.596239 | 5.256149 | 0.001816 | 0.001992 | 0.001746 |
| variant_index_type_254.test | RUN | 3.688452 | 9.391139 | 15.743175 | 0.001558 | 0.001881 | 0.001960 |
| variant_index_type_255.test | RUN | 3.715411 | 9.395918 | 16.025158 | 0.001783 | 0.001764 | 0.001510 |
| variant_index_type_256.test | RUN | 3.761391 | 9.593394 | 15.988029 | 0.001826 | 0.001984 | 0.001618 |
| variant_index_type_257.test | RUN | 3.790994 | 9.709007 | 16.007322 | 0.001562 | 0.001509 | 0.001815 |
| variant_default_construct_cx_2.test | COMPILE | 0.117986 | 0.249059 | 0.302199 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.117573 | 0.252451 | 0.359333 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.115322 | 0.255673 | 0.359511 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.119582 | 0.253224 | 0.329984 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.119111 | 0.256334 | 0.347185 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.116895 | 0.254435 | 0.337421 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.103706 | 0.214728 | 0.331050 | — | — | — |
| variant_issue_55.test | RUN | 0.167792 | 0.469074 | 0.514580 | 0.001398 | 0.001433 | 0.001194 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.975× | 0.975×, 0.975× | 1.008× |
| clang | 0.986× | 0.982×, 0.990× | 0.993× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53202787784).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.001155s | 0.001148s | 0.001147s | byte equality observed |
| quick.test | 10 | 0.001136s | 0.000516s | 0.001100s | byte equality observed |
| variant_alternative.test | 10 | 0.001144s | 0.001151s | 0.001123s | byte equality observed |
| variant_convert_construct.test | 10 | 0.001154s | 0.001123s | 0.001140s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.001178s | 0.001117s | 0.001144s | byte equality observed |
| variant_copy_assign.test | 10 | 0.001168s | 0.001131s | 0.001141s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.001176s | 0.001153s | 0.001180s | byte equality observed |
| variant_copy_construct.test | 10 | 0.001135s | 0.001171s | 0.001136s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.001139s | 0.001157s | 0.001165s | byte equality observed |
| variant_default_construct.test | 10 | 0.001143s | 0.001181s | 0.001170s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.001150s | 0.001095s | 0.001136s | byte equality observed |
| variant_destroy.test | 10 | 0.001135s | 0.001136s | 0.001129s | byte equality observed |
| variant_emplace_index.test | 10 | 0.001142s | 0.001136s | 0.001127s | byte equality observed |
| variant_emplace_type.test | 10 | 0.001142s | 0.001165s | 0.001143s | byte equality observed |
| variant_eq_ne.test | 10 | 0.001160s | 0.001155s | 0.001107s | byte equality observed |
| variant_get_by_index.test | 10 | 0.001216s | 0.001229s | 0.001197s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.001133s | 0.001171s | 0.001145s | byte equality observed |
| variant_get_by_type.test | 10 | 0.001199s | 0.001198s | 0.001160s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.001139s | 0.001134s | 0.001138s | byte equality observed |
| variant_hash.test | 10 | 0.001180s | 0.001142s | 0.001125s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.001167s | 0.001130s | 0.001132s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.001148s | 0.001123s | 0.001139s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.001139s | 0.001139s | 0.001167s | byte equality observed |
| variant_index_type_126.test | 10 | 0.001142s | 0.001088s | 0.001133s | byte equality observed |
| variant_index_type_127.test | 10 | 0.001141s | 0.001079s | 0.001136s | byte equality observed |
| variant_index_type_128.test | 10 | 0.001136s | 0.001120s | 0.001113s | byte equality observed |
| variant_index_type_129.test | 10 | 0.001126s | 0.001152s | 0.001125s | byte equality observed |
| variant_index_type_254.test | 10 | 0.001155s | 0.001135s | 0.001128s | byte equality observed |
| variant_index_type_255.test | 10 | 0.001130s | 0.001112s | 0.001116s | byte equality observed |
| variant_index_type_256.test | 10 | 0.001140s | 0.001153s | 0.001136s | byte equality observed |
| variant_index_type_257.test | 10 | 0.001138s | 0.001116s | 0.001143s | byte equality observed |
| variant_issue_55.test | 10 | 0.001157s | 0.001147s | 0.001087s | byte equality observed |
| variant_json_value_from.test | 10 | 0.001183s | 0.001168s | 0.001153s | byte equality observed |
| variant_json_value_to.test | 10 | 0.001204s | 0.001186s | 0.001121s | byte equality observed |
| variant_lt_gt.test | 10 | 0.001155s | 0.001133s | 0.001119s | byte equality observed |
| variant_many_types.test | 10 | 0.001178s | 0.001153s | 0.001158s | byte equality observed |
| variant_move_assign.test | 10 | 0.001114s | 0.001134s | 0.001076s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.001188s | 0.001124s | 0.001140s | byte equality observed |
| variant_move_construct.test | 10 | 0.001130s | 0.001168s | 0.001118s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.001142s | 0.001158s | 0.001136s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.001170s | 0.001130s | 0.001147s | byte equality observed |
| variant_size.test | 10 | 0.001131s | 0.001140s | 0.001127s | byte equality observed |
| variant_special.test | 10 | 0.001221s | 0.001210s | 0.001158s | byte equality observed |
| variant_subset.test | 10 | 0.001184s | 0.001180s | 0.001139s | byte equality observed |
| variant_subset_nx.test | 10 | 0.001132s | 0.001174s | 0.001119s | byte equality observed |
| variant_swap.test | 10 | 0.001145s | 0.001142s | 0.001110s | byte equality observed |
| variant_trivial.test | 10 | 0.001176s | 0.001205s | 0.001119s | byte equality observed |
| variant_value_assign.test | 10 | 0.001148s | 0.001132s | 0.001104s | byte equality observed |
| variant_value_construct.test | 10 | 0.001127s | 0.001114s | 0.001047s | byte equality observed |
| variant_valueless.test | 10 | 0.001195s | 0.001146s | 0.001098s | byte equality observed |
| variant_visit.test | 10 | 0.001149s | 0.001098s | 0.001093s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.001147s | 0.001132s | 0.001108s | byte equality observed |
| variant_visit_derived.test | 10 | 0.001144s | 0.001131s | 0.001136s | byte equality observed |
| variant_visit_r.test | 10 | 0.001183s | 0.001145s | 0.001171s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53202787784).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
