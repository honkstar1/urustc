# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.164816 | 0.360144 | 0.584683 | 0.001764 | 0.000941 | 0.002089 |
| variant_size.test | RUN | 0.268147 | 0.864295 | 1.064703 | 0.002072 | 0.002149 | 0.002108 |
| variant_alternative.test | RUN | 0.350491 | 2.651127 | 1.828711 | 0.001874 | 0.002213 | 0.002108 |
| variant_holds_alternative.test | RUN | 0.270598 | 0.653794 | 1.062056 | 0.002030 | 0.002143 | 0.001846 |
| variant_holds_alternative_cx.test | COMPILE | 0.173314 | 0.385374 | 0.635782 | — | — | — |
| variant_get_by_index.test | RUN | 0.420717 | 2.969255 | 2.163626 | 0.002172 | 0.002065 | 0.002242 |
| variant_get_by_index_cx.test | COMPILE | 0.185391 | 0.401825 | 0.654143 | — | — | — |
| variant_get_by_type.test | RUN | 0.436543 | 3.129520 | 2.293845 | 0.001974 | 0.002181 | 0.002135 |
| variant_get_by_type_cx.test | COMPILE | 0.154413 | 0.365591 | 0.548236 | — | — | — |
| variant_default_construct.test | RUN | 0.426560 | 2.356797 | 1.874012 | 0.002027 | 0.002020 | 0.002126 |
| variant_default_construct_cx.test | COMPILE | 0.164265 | 0.353520 | 0.654088 | — | — | — |
| variant_copy_construct.test | RUN | 0.610636 | 3.861244 | 3.364851 | 0.002030 | 0.001772 | 0.002016 |
| variant_copy_construct_cx.test | COMPILE | 0.189006 | 0.446510 | 0.782336 | — | — | — |
| variant_move_construct.test | RUN | 0.579223 | 3.362527 | 3.045338 | 0.002053 | 0.002064 | 0.001863 |
| variant_move_construct_cx.test | COMPILE | 0.155405 | 0.368058 | 0.542510 | — | — | — |
| variant_value_construct.test | RUN | 0.325354 | 0.879253 | 1.344223 | 0.001749 | 0.002166 | 0.002124 |
| variant_value_construct_cx.test | COMPILE | 0.177182 | 0.408523 | 0.649762 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.325998 | 0.877486 | 1.357705 | 0.001986 | 0.002092 | 0.002044 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.182051 | 0.403873 | 0.627555 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.329540 | 0.867697 | 1.337776 | 0.002002 | 0.002030 | 0.002082 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.185736 | 0.398237 | 0.663340 | — | — | — |
| variant_copy_assign.test | RUN | 0.418270 | 2.659552 | 2.160301 | 0.001795 | 0.002086 | 0.002089 |
| variant_copy_assign_cx.test | COMPILE | 0.163462 | 0.351170 | 0.509898 | — | — | — |
| variant_move_assign.test | RUN | 0.419684 | 2.696176 | 2.076669 | 0.002030 | 0.002044 | 0.002156 |
| variant_move_assign_cx.test | COMPILE | 0.160078 | 0.357734 | 0.554293 | — | — | — |
| variant_value_assign.test | RUN | 0.333897 | 0.979002 | 1.498976 | 0.002118 | 0.001844 | 0.002013 |
| variant_value_assign_cx.test | COMPILE | 0.148631 | 0.342012 | 0.555157 | — | — | — |
| variant_emplace_index.test | RUN | 0.373733 | 1.127178 | 1.599591 | 0.001896 | 0.002216 | 0.002211 |
| variant_emplace_index_cx.test | COMPILE | 0.149460 | 0.345865 | 0.477367 | — | — | — |
| variant_emplace_type.test | RUN | 0.340989 | 0.985355 | 1.445292 | 0.001854 | 0.002172 | 0.002218 |
| variant_emplace_type_cx.test | COMPILE | 0.149295 | 0.370271 | 0.539569 | — | — | — |
| variant_swap.test | RUN | 0.344421 | 1.201140 | 1.600005 | 0.001925 | 0.002240 | 0.002168 |
| variant_eq_ne.test | RUN | 0.281756 | 0.719578 | 1.167556 | 0.001867 | 0.001876 | 0.002188 |
| variant_eq_ne_cx.test | COMPILE | 0.155942 | 0.365855 | 0.491543 | — | — | — |
| variant_lt_gt.test | RUN | 0.320956 | 0.820539 | 1.162860 | 0.002010 | 0.002234 | 0.002076 |
| variant_lt_gt_cx.test | COMPILE | 0.160380 | 0.339880 | 0.530755 | — | — | — |
| variant_destroy.test | RUN | 0.294796 | 0.827061 | 1.251025 | 0.002040 | 0.002166 | 0.002142 |
| variant_visit.test | RUN | 1.778548 | 6.256493 | 18.652359 | 0.001880 | 0.002216 | 0.002183 |
| variant_convert_construct.test | RUN | 0.372561 | 1.067525 | 1.668975 | 0.002065 | 0.002228 | 0.002170 |
| variant_subset.test | RUN | 0.381687 | 1.194067 | 1.818935 | 0.001975 | 0.002162 | 0.002010 |
| variant_valueless.test | RUN | 0.287827 | 0.746246 | 1.196553 | 0.001971 | 0.002122 | 0.002164 |
| variant_copy_construct_throw.test | RUN | 0.239650 | 0.558546 | 0.829557 | 0.001874 | 0.002272 | 0.002256 |
| variant_move_construct_throw.test | RUN | 0.223851 | 0.526492 | 0.884977 | 0.002008 | 0.002245 | 0.001998 |
| variant_convert_construct_throw.test | RUN | 0.227285 | 0.607643 | 0.868916 | 0.001930 | 0.002118 | 0.001988 |
| variant_copy_assign_throw.test | RUN | 0.226593 | 0.532761 | 0.818134 | 0.002242 | 0.002305 | 0.002227 |
| variant_move_assign_throw.test | RUN | 0.221526 | 0.527503 | 0.880205 | 0.002161 | 0.002352 | 0.002300 |
| variant_get_by_index_nx.test | RUN | 0.470913 | 2.534391 | 2.148463 | 0.002016 | 0.002118 | 0.002104 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.166198 | 0.376735 | 0.661014 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.488601 | 2.801786 | 2.249458 | 0.002090 | 0.002213 | 0.002206 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.154456 | 0.359596 | 0.569918 | — | — | — |
| variant_subset_nx.test | RUN | 0.397402 | 1.148320 | 1.813102 | 0.001962 | 0.002038 | 0.002002 |
| variant_hash.test | RUN | 0.390697 | 1.289902 | 1.635303 | 0.002125 | 0.002216 | 0.002228 |
| variant_trivial.test | RUN | 2.248372 | 6.812325 | 12.278163 | 0.002291 | 0.002338 | 0.002245 |
| variant_special.test | RUN | 2.311178 | 7.391882 | 12.495311 | 0.002004 | 0.002240 | 0.002124 |
| variant_visit_derived.test | RUN | 0.285314 | 0.700909 | 1.218138 | 0.002098 | 0.002360 | 0.002112 |
| variant_many_types.test | RUN | 2.125299 | 10.213665 | 16.791483 | 0.002044 | 0.002227 | 0.001794 |
| variant_visit_r.test | RUN | 1.011950 | 3.205692 | 6.307987 | 0.002154 | 0.001901 | 0.001822 |
| variant_derived_construct.test | COMPILE | 0.158003 | 0.321957 | 0.613193 | — | — | — |
| variant_visit_by_index.test | RUN | 0.341823 | 0.851637 | 1.508485 | 0.001976 | 0.002114 | 0.002174 |
| variant_ostream_insert.test | RUN | 0.243400 | 0.726181 | 1.094363 | 0.001890 | 0.002284 | 0.002142 |
| is_output_streamable.test | RUN | 0.315003 | 1.442132 | 1.463443 | 0.001766 | 0.002253 | 0.002070 |
| variant_json_value_from.test | RUN | 0.481147 | 1.307219 | 1.941145 | 0.001972 | 0.002216 | 0.002142 |
| variant_json_value_to.test | RUN | 0.582562 | 1.611039 | 2.433239 | 0.002189 | 0.002296 | 0.002274 |
| variant_uses_double_storage.test | COMPILE | 0.176046 | 0.411547 | 0.613374 | — | — | — |
| variant_derived_construct2.test | RUN | 0.237880 | 0.606036 | 0.952766 | 0.001751 | 0.002204 | 0.002150 |
| variant_visit_cx.test | COMPILE | 0.147849 | 0.338055 | 0.541560 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.157519 | 0.357327 | 0.534783 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.153685 | 0.346514 | 0.536063 | — | — | — |
| variant_index_type_126.test | RUN | 1.435854 | 3.360487 | 7.871357 | 0.001976 | 0.002188 | 0.002159 |
| variant_index_type_127.test | RUN | 1.454604 | 3.480782 | 7.776158 | 0.001907 | 0.002180 | 0.001897 |
| variant_index_type_128.test | RUN | 1.526901 | 3.488619 | 8.044630 | 0.002024 | 0.001944 | 0.002232 |
| variant_index_type_129.test | RUN | 1.460942 | 3.504985 | 7.958495 | 0.001778 | 0.001978 | 0.002259 |
| variant_index_type_254.test | RUN | 4.766923 | 11.847529 | 22.738949 | 0.001951 | 0.002168 | 0.001754 |
| variant_index_type_255.test | RUN | 4.935835 | 12.038843 | 22.681208 | 0.001810 | 0.002031 | 0.001705 |
| variant_index_type_256.test | RUN | 5.059475 | 12.108208 | 23.050990 | 0.001915 | 0.002002 | 0.001820 |
| variant_index_type_257.test | RUN | 4.938989 | 12.240754 | 23.046325 | 0.001714 | 0.001492 | 0.002096 |
| variant_default_construct_cx_2.test | COMPILE | 0.145240 | 0.373222 | 0.539262 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.146306 | 0.327120 | 0.551802 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.136336 | 0.370726 | 0.549236 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.157093 | 0.336315 | 0.547474 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.153442 | 0.350336 | 0.528092 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.151697 | 0.337932 | 0.464800 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.122064 | 0.333961 | 0.400257 | — | — | — |
| variant_issue_55.test | RUN | 0.178756 | 0.625727 | 0.784753 | 0.001512 | 0.001501 | 0.001696 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.997× | 0.991×, 1.003× | 1.013× |
| clang | 0.992× | 1.004×, 0.980× | 1.011× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52942221194).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.001418s | 0.001492s | 0.001436s | byte equality observed |
| quick.test | 10 | 0.001362s | 0.000648s | 0.001418s | byte equality observed |
| variant_alternative.test | 10 | 0.001414s | 0.001468s | 0.001410s | byte equality observed |
| variant_convert_construct.test | 10 | 0.001424s | 0.001439s | 0.001415s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.001458s | 0.001450s | 0.001445s | byte equality observed |
| variant_copy_assign.test | 10 | 0.001451s | 0.001472s | 0.001423s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.001467s | 0.001436s | 0.001476s | byte equality observed |
| variant_copy_construct.test | 10 | 0.001448s | 0.001409s | 0.001437s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.001466s | 0.001469s | 0.001471s | byte equality observed |
| variant_default_construct.test | 10 | 0.001432s | 0.001469s | 0.001414s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.001416s | 0.001445s | 0.001427s | byte equality observed |
| variant_destroy.test | 10 | 0.001435s | 0.001440s | 0.001419s | byte equality observed |
| variant_emplace_index.test | 10 | 0.001421s | 0.001442s | 0.001399s | byte equality observed |
| variant_emplace_type.test | 10 | 0.001433s | 0.001411s | 0.001448s | byte equality observed |
| variant_eq_ne.test | 10 | 0.001405s | 0.001420s | 0.001428s | byte equality observed |
| variant_get_by_index.test | 10 | 0.001522s | 0.001570s | 0.001500s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.001434s | 0.001443s | 0.001412s | byte equality observed |
| variant_get_by_type.test | 10 | 0.001499s | 0.001527s | 0.001486s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.001416s | 0.001441s | 0.001414s | byte equality observed |
| variant_hash.test | 10 | 0.001434s | 0.001438s | 0.001444s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.001418s | 0.001448s | 0.001440s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.001456s | 0.001404s | 0.001429s | byte equality observed |
| variant_in_place_type_construct.test | 9 | 0.001420s | 0.001474s | 0.001415s | byte equality observed |
| variant_index_type_126.test | 10 | 0.001437s | 0.001443s | 0.001402s | byte equality observed |
| variant_index_type_127.test | 8 | 0.001427s | 0.001448s | 0.001403s | byte equality observed |
| variant_index_type_128.test | 10 | 0.001420s | 0.001423s | 0.001420s | byte equality observed |
| variant_index_type_129.test | 6 | 0.001432s | 0.001401s | 0.001398s | byte equality observed |
| variant_index_type_254.test | 10 | 0.001409s | 0.001462s | 0.001395s | byte equality observed |
| variant_index_type_255.test | 10 | 0.001432s | 0.001417s | 0.001433s | byte equality observed |
| variant_index_type_256.test | 9 | 0.001410s | 0.001429s | 0.001428s | byte equality observed |
| variant_index_type_257.test | 10 | 0.001413s | 0.001429s | 0.001424s | byte equality observed |
| variant_issue_55.test | 10 | 0.001427s | 0.001469s | 0.001415s | byte equality observed |
| variant_json_value_from.test | 10 | 0.001473s | 0.001452s | 0.001464s | byte equality observed |
| variant_json_value_to.test | 9 | 0.001509s | 0.001505s | 0.001425s | byte equality observed |
| variant_lt_gt.test | 10 | 0.001437s | 0.001454s | 0.001422s | byte equality observed |
| variant_many_types.test | 10 | 0.001468s | 0.001458s | 0.001487s | byte equality observed |
| variant_move_assign.test | 10 | 0.001429s | 0.001463s | 0.001405s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.001433s | 0.001429s | 0.001459s | byte equality observed |
| variant_move_construct.test | 10 | 0.001454s | 0.001427s | 0.001422s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.001457s | 0.001481s | 0.001489s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.001463s | 0.001456s | 0.001448s | byte equality observed |
| variant_size.test | 10 | 0.001439s | 0.001417s | 0.001438s | byte equality observed |
| variant_special.test | 10 | 0.001519s | 0.001506s | 0.001489s | byte equality observed |
| variant_subset.test | 10 | 0.001473s | 0.001485s | 0.001477s | byte equality observed |
| variant_subset_nx.test | 10 | 0.001429s | 0.001438s | 0.001398s | byte equality observed |
| variant_swap.test | 10 | 0.001443s | 0.001451s | 0.001417s | byte equality observed |
| variant_trivial.test | 10 | 0.001491s | 0.001479s | 0.001459s | byte equality observed |
| variant_value_assign.test | 10 | 0.001412s | 0.001453s | 0.001414s | byte equality observed |
| variant_value_construct.test | 8 | 0.001434s | 0.001398s | 0.001409s | byte equality observed |
| variant_valueless.test | 10 | 0.001511s | 0.001457s | 0.001483s | byte equality observed |
| variant_visit.test | 10 | 0.001438s | 0.001443s | 0.001433s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.001413s | 0.001411s | 0.001440s | byte equality observed |
| variant_visit_derived.test | 10 | 0.001400s | 0.001412s | 0.001446s | byte equality observed |
| variant_visit_r.test | 10 | 0.001438s | 0.001388s | 0.001450s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52942221194).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
