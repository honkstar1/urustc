# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.571266 | 1.370195 | 2.331685 | 0.000863 | 0.000967 | 0.002081 |
| test_uuid.test | RUN | 0.385856 | 1.076886 | 1.564648 | 0.001908 | 0.002124 | 0.002041 |
| test_uuid_no_simd.test | RUN | 0.334831 | 1.030356 | 1.391086 | 0.002349 | 0.002230 | 0.002130 |
| test_uuid_2.test | RUN | 0.259110 | 0.794629 | 1.039865 | 0.002036 | 0.001860 | 0.002211 |
| test_uuid_3.test | RUN | 0.207987 | 0.536981 | 0.813412 | 0.002050 | 0.002232 | 0.001798 |
| test_alignment.test | RUN | 0.190166 | 0.495885 | 0.745919 | 0.002040 | 0.002204 | 0.002225 |
| test_alignment_2.test | RUN | 0.201035 | 0.488332 | 0.717571 | 0.001986 | 0.001989 | 0.001880 |
| test_attribute_packed.test | RUN | 0.189279 | 0.494215 | 0.736297 | 0.001968 | 0.002220 | 0.001756 |
| test_pragma_pack.test | RUN | 0.200474 | 0.490164 | 0.767905 | 0.001714 | 0.002278 | 0.002158 |
| test_data.test | RUN | 0.228904 | 0.893849 | 1.050526 | 0.001982 | 0.002096 | 0.002190 |
| test_comparison.test | RUN | 0.335117 | 1.042609 | 1.443481 | 0.002068 | 0.002160 | 0.001766 |
| test_comparison_no_simd.test | RUN | 0.313225 | 1.200140 | 1.338371 | 0.002031 | 0.002203 | 0.001806 |
| test_io.test | RUN | 0.431017 | 1.905387 | 2.034992 | 0.002185 | 0.002332 | 0.002330 |
| test_io_no_simd.test | RUN | 0.424943 | 1.871831 | 1.968375 | 0.001894 | 0.002176 | 0.002209 |
| test_io_2.test | RUN | 0.320207 | 1.949430 | 1.512339 | 0.002259 | 0.002168 | 0.002082 |
| test_io_2_no_simd.test | RUN | 0.291648 | 1.860113 | 1.283079 | 0.002085 | 0.002232 | 0.002232 |
| test_to_chars.test | RUN | 0.289943 | 1.239073 | 1.334919 | 0.002094 | 0.002107 | 0.002259 |
| test_to_chars_no_simd.test | RUN | 0.283198 | 1.307216 | 1.288260 | 0.002040 | 0.002031 | 0.002162 |
| test_to_chars_2.test | RUN | 0.346825 | 2.278388 | 1.555625 | 0.001988 | 0.002068 | 0.002132 |
| test_to_chars_2_no_simd.test | RUN | 0.353797 | 2.445883 | 1.432646 | 0.001892 | 0.001912 | 0.002203 |
| test_to_chars_3.test | RUN | 0.239573 | 0.877593 | 1.054481 | 0.001822 | 0.002094 | 0.002226 |
| test_from_chars.test | RUN | 0.271328 | 1.170021 | 1.151208 | 0.001842 | 0.002000 | 0.002170 |
| test_from_chars_no_simd.test | RUN | 0.225931 | 0.934663 | 0.911767 | 0.001688 | 0.001789 | 0.002074 |
| test_from_chars_2.test | RUN | 0.246240 | 1.094351 | 1.087680 | 0.001705 | 0.002016 | 0.001915 |
| test_from_chars_2_no_simd.test | RUN | 0.221297 | 0.847992 | 0.895751 | 0.001910 | 0.002116 | 0.001779 |
| test_uuid_from_string.test | RUN | 0.301404 | 1.209760 | 1.325610 | 0.001775 | 0.001964 | 0.001865 |
| test_uuid_from_string_2.test | RUN | 0.273497 | 1.120226 | 1.162544 | 0.002116 | 0.002298 | 0.002123 |
| test_uuid_from_string_3.test | RUN | 0.273746 | 1.102243 | 1.171114 | 0.002038 | 0.002198 | 0.002252 |
| test_uuid_clock.test | RUN | 0.182308 | 0.474513 | 0.730568 | 0.001669 | 0.002246 | 0.002095 |
| test_nil_generator.test | RUN | 0.209319 | 0.552162 | 0.833196 | 0.001824 | 0.001850 | 0.002144 |
| test_string_generator.test | RUN | 0.258166 | 0.884619 | 1.166337 | 0.001795 | 0.002289 | 0.002151 |
| test_string_generator_2.test | RUN | 0.288371 | 1.265311 | 1.264479 | 0.001761 | 0.002088 | 0.002116 |
| test_random_generator.test | RUN | 0.435225 | 2.388126 | 1.915339 | 0.003022 | 0.003538 | 0.003520 |
| test_random_generator_2.test | RUN | 0.316617 | 0.948571 | 1.351494 | 0.001681 | 0.002191 | 0.002070 |
| test_name_generator.test | RUN | 0.286275 | 3.200317 | 1.372627 | 0.001572 | 0.001908 | 0.002125 |
| test_namespaces.test | RUN | 0.229639 | 0.665675 | 0.910196 | 0.001744 | 0.002012 | 0.001824 |
| test_name_generator_md5.test | RUN | 0.289921 | 1.449739 | 1.282651 | 0.001948 | 0.002292 | 0.002070 |
| test_name_generator_sha1.test | RUN | 0.277191 | 4.597233 | 1.248974 | 0.002143 | 0.001922 | 0.002174 |
| test_time_generator.test | RUN | 0.314252 | 0.942585 | 1.348337 | 0.001850 | 0.002214 | 0.002109 |
| test_time_generator_v1.test | RUN | 0.350021 | 0.981679 | 1.465935 | 0.002307 | 0.002626 | 0.002967 |
| test_time_generator_v1_2.test | RUN | 0.341082 | 0.946977 | 1.371296 | 0.002106 | 0.002330 | 0.002562 |
| test_time_generator_v1_3.test | RUN | 0.368902 | 0.991534 | 1.533697 | 0.005590 | 0.005462 | 0.005652 |
| test_time_generator_v6.test | RUN | 0.345286 | 1.013557 | 1.421267 | 0.002448 | 0.002730 | 0.002725 |
| test_time_generator_v6_2.test | RUN | 0.340341 | 0.962472 | 1.374345 | 0.002046 | 0.002529 | 0.002562 |
| test_time_generator_v6_3.test | RUN | 0.362501 | 1.006024 | 1.499241 | 0.005587 | 0.005208 | 0.006080 |
| test_time_generator_v7.test | RUN | 0.326624 | 1.037744 | 1.427991 | 0.002060 | 0.002352 | 0.002269 |
| test_time_generator_v7_2.test | RUN | 0.305441 | 0.909950 | 1.337416 | 0.001930 | 0.002186 | 0.001757 |
| test_time_generator_v7_3.test | RUN | 0.311394 | 1.142287 | 1.314262 | 0.002820 | 0.003257 | 0.003238 |
| test_serialization.test | RUN | 0.551467 | 1.746676 | 2.331052 | 0.002114 | 0.002048 | 0.002291 |
| test_tagging.test | RUN | 0.319858 | 1.109162 | 1.385196 | 0.001878 | 0.001928 | 0.001784 |
| test_uuid_class.test | RUN | 0.329809 | 0.997718 | 1.448643 | 0.001790 | 0.001992 | 0.001981 |
| test_uuid_in_map.test | RUN | 0.357317 | 1.145905 | 1.561650 | 0.001870 | 0.002108 | 0.002112 |
| test_hash.test | RUN | 0.359923 | 1.034318 | 1.474801 | 0.002028 | 0.002075 | 0.002217 |
| test_hash_value.test | RUN | 0.261894 | 0.705780 | 1.085031 | 0.006207 | 0.006077 | 0.006124 |
| test_std_unordered.test | RUN | 0.339731 | 1.144896 | 1.409053 | 0.002007 | 0.002270 | 0.002236 |
| test_boost_unordered.test | RUN | 0.470351 | 1.484666 | 1.824429 | 0.001847 | 0.001932 | 0.002152 |
| test_detail_md5.test | RUN | 0.233902 | 0.723567 | 1.064857 | 0.002066 | 0.002194 | 0.002103 |
| test_detail_sha1.test | RUN | 0.208747 | 0.927473 | 0.919846 | 0.013802 | 0.011365 | 0.012073 |
| test_detail_endian.test | RUN | 0.166476 | 0.515317 | 0.683456 | 0.001787 | 0.002277 | 0.002186 |
| test_detail_chacha20.test | RUN | 0.187976 | 0.654763 | 0.653741 | 0.002014 | 0.001970 | 0.002084 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.163477 | 0.391906 | 0.564190 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.166245 | 0.368850 | 0.586334 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.274711 | 0.737452 | 1.071476 | 0.001916 | 0.002210 | 0.002119 |
| test_bench_random.test | RUN | 0.316813 | 0.938293 | 1.400030 | 0.008749 | 0.008434 | 0.009005 |
| test_entropy_error.test | RUN | 0.152877 | 0.431018 | 0.609929 | 0.001748 | 0.002042 | 0.001986 |
| test_detail_random_provider.test | RUN | 0.299928 | 0.732463 | 1.217064 | 0.001886 | 0.002024 | 0.002194 |
| test_constants.test | RUN | 0.233459 | 0.678856 | 0.931090 | 0.002014 | 0.002118 | 0.001854 |
| test_uuid_cx.test | COMPILE | 0.130063 | 0.338568 | 0.488959 | — | — | — |
| test_uuid_cx2.test | RUN | 0.246328 | 0.774201 | 1.007243 | 0.001938 | 0.002048 | 0.002214 |
| test_uuid_cx3.test | RUN | 0.220888 | 0.620384 | 0.928606 | 0.001714 | 0.001934 | 0.001778 |
| test_uuid_cx3_no_simd.test | RUN | 0.207284 | 0.554083 | 0.818390 | 0.002196 | 0.001977 | 0.002158 |
| test_hash_value_cx.test | RUN | 0.213375 | 0.554019 | 0.791531 | 0.001974 | 0.002060 | 0.001727 |
| test_string_generator_cx.test | RUN | 0.220870 | 0.676832 | 0.927565 | 0.001873 | 0.001922 | 0.002126 |
| test_string_generator_cx2.test | RUN | 0.289652 | 0.832437 | 1.094726 | 0.001800 | 0.002236 | 0.001960 |
| test_constants_cx.test | RUN | 0.197907 | 0.467806 | 0.817228 | 0.001982 | 0.001858 | 0.001712 |
| test_from_chars_cx.test | RUN | 0.252152 | 0.908580 | 1.004620 | 0.002017 | 0.002231 | 0.002136 |
| test_from_chars_cx2.test | RUN | 0.264915 | 1.097489 | 1.118097 | 0.001914 | 0.001884 | 0.002176 |
| test_to_chars_cx.test | RUN | 0.267900 | 1.035954 | 1.216406 | 0.001962 | 0.002164 | 0.001831 |
| test_uuid_from_string_cx.test | RUN | 0.279823 | 1.010503 | 1.164023 | 0.001441 | 0.001472 | 0.001433 |
| quick.test | RUN | 0.273917 | 0.775382 | 1.065398 | 0.001534 | 0.001462 | 0.001350 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.979× | 0.981×, 0.977× | 1.012× |
| clang | 0.991× | 0.995×, 0.986× | 1.002× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52942221194).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.001427s | 0.001443s | 0.001386s | byte equality observed |
| test_alignment.test | 8 | 0.001429s | 0.001392s | 0.001420s | byte equality observed |
| test_alignment_2.test | 10 | 0.001413s | 0.001415s | 0.001391s | byte equality observed |
| test_attribute_packed.test | 10 | 0.001346s | 0.001374s | 0.001412s | byte equality observed |
| test_bench_random.test | 3 | 0.008267s | 0.008258s | 0.008212s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.001426s | 0.001402s | 0.001401s | byte equality observed |
| test_comparison.test | 10 | 0.001429s | 0.001436s | 0.001438s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.001447s | 0.001492s | 0.001427s | byte equality observed |
| test_constants.test | 10 | 0.001436s | 0.001422s | 0.001402s | byte equality observed |
| test_constants_cx.test | 10 | 0.001391s | 0.001352s | 0.001387s | byte equality observed |
| test_data.test | 10 | 0.001430s | 0.001439s | 0.001413s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.001425s | 0.001416s | 0.001411s | byte equality observed |
| test_detail_endian.test | 10 | 0.001397s | 0.001432s | 0.001372s | byte equality observed |
| test_detail_md5.test | 10 | 0.001438s | 0.001432s | 0.001435s | byte equality observed |
| test_detail_random_provider.test | 10 | 0.001420s | 0.001419s | 0.001391s | byte equality observed |
| test_detail_sha1.test | 2 | 0.012923s | 0.010445s | 0.010864s | byte equality observed |
| test_entropy_error.test | 10 | 0.001397s | 0.001371s | 0.001381s | byte equality observed |
| test_from_chars.test | 10 | 0.001382s | 0.001356s | 0.001342s | byte equality observed |
| test_from_chars_2.test | 10 | 0.001419s | 0.001401s | 0.001426s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.001440s | 0.001465s | 0.001459s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.001405s | 0.001412s | 0.001400s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.001423s | 0.001438s | 0.001416s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.001434s | 0.001423s | 0.001400s | byte equality observed |
| test_hash.test | 10 | 0.001416s | 0.001449s | 0.001450s | byte equality observed |
| test_hash_value.test | 4 | 0.005496s | 0.005311s | 0.005257s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.001402s | 0.001392s | 0.001386s | byte equality observed |
| test_include1.test | 10 | 0.000627s | 0.000631s | 0.001413s | byte equality observed |
| test_io.test | 10 | 0.001500s | 0.001503s | 0.001481s | byte equality observed |
| test_io_2.test | 10 | 0.001604s | 0.001614s | 0.001590s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.001570s | 0.001630s | 0.001606s | byte equality observed |
| test_io_no_simd.test | 10 | 0.001495s | 0.001534s | 0.001480s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.001432s | 0.001427s | 0.001418s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.001464s | 0.001485s | 0.001457s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.001463s | 0.001475s | 0.001453s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.001467s | 0.001499s | 0.001492s | byte equality observed |
| test_namespaces.test | 10 | 0.001418s | 0.001442s | 0.001433s | byte equality observed |
| test_nil_generator.test | 10 | 0.001412s | 0.001437s | 0.001438s | byte equality observed |
| test_pragma_pack.test | 10 | 0.001387s | 0.001407s | 0.001412s | byte equality observed |
| test_random_generator.test | 7 | 0.002814s | 0.002841s | 0.002837s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.001421s | 0.001377s | 0.001405s | byte equality observed |
| test_serialization.test | 10 | 0.001546s | 0.001548s | 0.001529s | byte equality observed |
| test_std_unordered.test | 10 | 0.001526s | 0.001526s | 0.001520s | byte equality observed |
| test_string_generator.test | 10 | 0.001579s | 0.001557s | 0.001585s | byte equality observed |
| test_string_generator_2.test | 10 | 0.001473s | 0.001422s | 0.001423s | byte equality observed |
| test_string_generator_cx.test | 7 | 0.001462s | 0.001454s | 0.001410s | byte equality observed |
| test_string_generator_cx2.test | 8 | 0.001450s | 0.001447s | 0.001425s | byte equality observed |
| test_tagging.test | 10 | 0.001432s | 0.001417s | 0.001423s | byte equality observed |
| test_time_generator.test | 10 | 0.001455s | 0.001437s | 0.001447s | byte equality observed |
| test_time_generator_v1.test | 10 | 0.002041s | 0.002085s | 0.002116s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.001751s | 0.001830s | 0.001808s | byte equality observed |
| test_time_generator_v1_3.test | 5 | 0.004606s | 0.004513s | 0.004538s | byte equality observed |
| test_time_generator_v6.test | 9 | 0.002019s | 0.002102s | 0.002147s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.001746s | 0.001765s | 0.001761s | byte equality observed |
| test_time_generator_v6_3.test | 4 | 0.004573s | 0.004500s | 0.004596s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.001783s | 0.001791s | 0.001820s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.001506s | 0.001525s | 0.001480s | byte equality observed |
| test_time_generator_v7_3.test | 8 | 0.002463s | 0.002481s | 0.002445s | byte equality observed |
| test_to_chars.test | 10 | 0.001510s | 0.001529s | 0.001502s | byte equality observed |
| test_to_chars_2.test | 10 | 0.001443s | 0.001456s | 0.001445s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.001442s | 0.001476s | 0.001433s | byte equality observed |
| test_to_chars_3.test | 10 | 0.001458s | 0.001437s | 0.001410s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.001436s | 0.001430s | 0.001425s | byte equality observed |
| test_to_chars_no_simd.test | 9 | 0.001537s | 0.001515s | 0.001493s | byte equality observed |
| test_uuid.test | 10 | 0.001413s | 0.001425s | 0.001436s | byte equality observed |
| test_uuid_2.test | 8 | 0.001444s | 0.001437s | 0.001442s | byte equality observed |
| test_uuid_3.test | 10 | 0.001419s | 0.001454s | 0.001447s | byte equality observed |
| test_uuid_class.test | 10 | 0.001457s | 0.001440s | 0.001466s | byte equality observed |
| test_uuid_clock.test | 10 | 0.001424s | 0.001432s | 0.001384s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.001456s | 0.001448s | 0.001439s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.001405s | 0.001429s | 0.001426s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.001428s | 0.001400s | 0.001414s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.001451s | 0.001447s | 0.001434s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.001835s | 0.001846s | 0.001935s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.001566s | 0.001572s | 0.001577s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.001445s | 0.001458s | 0.001403s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.001449s | 0.001400s | 0.001416s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.001432s | 0.001440s | 0.001429s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52942221194).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
