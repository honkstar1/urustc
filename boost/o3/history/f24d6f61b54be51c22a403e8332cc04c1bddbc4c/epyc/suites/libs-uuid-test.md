# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.354514 | 0.842571 | 0.906789 | 0.000613 | 0.000800 | 0.001434 |
| test_uuid.test | RUN | 0.216752 | 0.688652 | 0.644416 | 0.001660 | 0.001803 | 0.001450 |
| test_uuid_no_simd.test | RUN | 0.204818 | 0.629812 | 0.575689 | 0.001527 | 0.001634 | 0.001494 |
| test_uuid_2.test | RUN | 0.143900 | 0.459379 | 0.434257 | 0.001534 | 0.001762 | 0.001279 |
| test_uuid_3.test | RUN | 0.127097 | 0.326846 | 0.359119 | 0.001662 | 0.001835 | 0.001195 |
| test_alignment.test | RUN | 0.112349 | 0.298161 | 0.300097 | 0.001580 | 0.001848 | 0.001434 |
| test_alignment_2.test | RUN | 0.114360 | 0.294788 | 0.320270 | 0.001501 | 0.001584 | 0.001366 |
| test_attribute_packed.test | RUN | 0.108764 | 0.295762 | 0.317095 | 0.001354 | 0.001714 | 0.001272 |
| test_pragma_pack.test | RUN | 0.123062 | 0.293621 | 0.302551 | 0.001714 | 0.001754 | 0.001342 |
| test_data.test | RUN | 0.140087 | 0.527644 | 0.439781 | 0.001535 | 0.001709 | 0.001440 |
| test_comparison.test | RUN | 0.195115 | 0.611891 | 0.594992 | 0.001726 | 0.001821 | 0.001336 |
| test_comparison_no_simd.test | RUN | 0.184522 | 0.696305 | 0.555485 | 0.001468 | 0.001870 | 0.001313 |
| test_io.test | RUN | 0.259220 | 1.219506 | 0.907888 | 0.001800 | 0.001926 | 0.001552 |
| test_io_no_simd.test | RUN | 0.258675 | 1.214462 | 0.861654 | 0.001514 | 0.001896 | 0.001483 |
| test_io_2.test | RUN | 0.198924 | 1.248369 | 0.658135 | 0.001618 | 0.001658 | 0.001586 |
| test_io_2_no_simd.test | RUN | 0.183509 | 1.177953 | 0.599996 | 0.001628 | 0.001619 | 0.001263 |
| test_to_chars.test | RUN | 0.178285 | 0.804357 | 0.609182 | 0.001766 | 0.001980 | 0.001552 |
| test_to_chars_no_simd.test | RUN | 0.172271 | 0.802358 | 0.585391 | 0.001580 | 0.001564 | 0.001598 |
| test_to_chars_2.test | RUN | 0.221327 | 1.396901 | 0.719070 | 0.001792 | 0.001837 | 0.001307 |
| test_to_chars_2_no_simd.test | RUN | 0.219194 | 1.500613 | 0.664405 | 0.001703 | 0.001661 | 0.001482 |
| test_to_chars_3.test | RUN | 0.146101 | 0.529648 | 0.442320 | 0.001542 | 0.001819 | 0.001355 |
| test_from_chars.test | RUN | 0.164585 | 0.708553 | 0.500335 | 0.001448 | 0.001831 | 0.001483 |
| test_from_chars_no_simd.test | RUN | 0.131868 | 0.573179 | 0.417608 | 0.001407 | 0.001434 | 0.001240 |
| test_from_chars_2.test | RUN | 0.152960 | 0.668446 | 0.484549 | 0.001354 | 0.001416 | 0.001191 |
| test_from_chars_2_no_simd.test | RUN | 0.124464 | 0.500511 | 0.386673 | 0.001405 | 0.001770 | 0.001266 |
| test_uuid_from_string.test | RUN | 0.181923 | 0.744485 | 0.600163 | 0.001248 | 0.001800 | 0.001361 |
| test_uuid_from_string_2.test | RUN | 0.161928 | 0.669347 | 0.484939 | 0.001400 | 0.001798 | 0.001621 |
| test_uuid_from_string_3.test | RUN | 0.168058 | 0.694499 | 0.514237 | 0.001401 | 0.001554 | 0.001402 |
| test_uuid_clock.test | RUN | 0.108156 | 0.281456 | 0.302368 | 0.001491 | 0.001966 | 0.001443 |
| test_nil_generator.test | RUN | 0.124824 | 0.353930 | 0.351721 | 0.001731 | 0.001526 | 0.001615 |
| test_string_generator.test | RUN | 0.155537 | 0.558124 | 0.496607 | 0.001582 | 0.001993 | 0.001428 |
| test_string_generator_2.test | RUN | 0.171588 | 0.796040 | 0.546604 | 0.001348 | 0.001803 | 0.001484 |
| test_random_generator.test | RUN | 0.258870 | 1.493709 | 0.831687 | 0.059351 | 0.059623 | 0.059298 |
| test_random_generator_2.test | RUN | 0.194950 | 0.599620 | 0.530656 | 0.001524 | 0.001881 | 0.001477 |
| test_name_generator.test | RUN | 0.181557 | 2.027533 | 0.618382 | 0.001541 | 0.001782 | 0.001518 |
| test_namespaces.test | RUN | 0.141248 | 0.416216 | 0.400607 | 0.001499 | 0.001939 | 0.001343 |
| test_name_generator_md5.test | RUN | 0.178719 | 0.934603 | 0.577538 | 0.001690 | 0.001922 | 0.001571 |
| test_name_generator_sha1.test | RUN | 0.169996 | 2.797525 | 0.568316 | 0.001340 | 0.001770 | 0.001578 |
| test_time_generator.test | RUN | 0.184392 | 0.579935 | 0.562308 | 0.001348 | 0.001806 | 0.001631 |
| test_time_generator_v1.test | RUN | 0.208244 | 0.620556 | 0.616519 | 0.001820 | 0.002225 | 0.001948 |
| test_time_generator_v1_2.test | RUN | 0.205116 | 0.593808 | 0.557581 | 0.001770 | 0.002052 | 0.001755 |
| test_time_generator_v1_3.test | RUN | 0.227784 | 0.604352 | 0.646321 | 0.003431 | 0.004147 | 0.004222 |
| test_time_generator_v6.test | RUN | 0.209579 | 0.632645 | 0.600921 | 0.001848 | 0.002233 | 0.001824 |
| test_time_generator_v6_2.test | RUN | 0.208248 | 0.580506 | 0.575704 | 0.001615 | 0.002030 | 0.001709 |
| test_time_generator_v6_3.test | RUN | 0.224132 | 0.624052 | 0.636807 | 0.003735 | 0.003912 | 0.003732 |
| test_time_generator_v7.test | RUN | 0.198442 | 0.619586 | 0.579198 | 0.001382 | 0.002112 | 0.001578 |
| test_time_generator_v7_2.test | RUN | 0.183479 | 0.549756 | 0.534707 | 0.001382 | 0.002050 | 0.001330 |
| test_time_generator_v7_3.test | RUN | 0.185936 | 0.704951 | 0.544300 | 0.030034 | 0.030167 | 0.030278 |
| test_serialization.test | RUN | 0.336107 | 1.056827 | 0.972750 | 0.001841 | 0.001838 | 0.001581 |
| test_tagging.test | RUN | 0.184023 | 0.645128 | 0.554318 | 0.001712 | 0.001676 | 0.001306 |
| test_uuid_class.test | RUN | 0.184274 | 0.560952 | 0.586231 | 0.001548 | 0.001735 | 0.001481 |
| test_uuid_in_map.test | RUN | 0.211422 | 0.665237 | 0.622402 | 0.001832 | 0.001852 | 0.001433 |
| test_hash.test | RUN | 0.228990 | 0.586671 | 0.579686 | 0.003181 | 0.001732 | 0.001575 |
| test_hash_value.test | RUN | 0.171662 | 0.421747 | 0.440953 | 0.004010 | 0.003969 | 0.003855 |
| test_std_unordered.test | RUN | 0.231351 | 0.705038 | 0.619413 | 0.001712 | 0.001896 | 0.001584 |
| test_boost_unordered.test | RUN | 0.345245 | 0.902723 | 0.754976 | 0.001601 | 0.001571 | 0.001507 |
| test_detail_md5.test | RUN | 0.136769 | 0.432838 | 0.451684 | 0.001452 | 0.001733 | 0.001332 |
| test_detail_sha1.test | RUN | 0.128220 | 0.552814 | 0.392420 | 0.007246 | 0.007281 | 0.005916 |
| test_detail_endian.test | RUN | 0.099376 | 0.307151 | 0.294071 | 0.001398 | 0.001811 | 0.001430 |
| test_detail_chacha20.test | RUN | 0.110441 | 0.375958 | 0.305606 | 0.001452 | 0.001506 | 0.001320 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.094521 | 0.212261 | 0.234675 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.097289 | 0.217080 | 0.229004 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.168121 | 0.430821 | 0.420787 | 0.001471 | 0.001799 | 0.001475 |
| test_bench_random.test | RUN | 0.191886 | 0.572520 | 0.562027 | 0.310824 | 0.311856 | 0.312611 |
| test_entropy_error.test | RUN | 0.093940 | 0.257107 | 0.264392 | 0.001341 | 0.001787 | 0.001358 |
| test_detail_random_provider.test | RUN | 0.175375 | 0.444010 | 0.480665 | 0.002873 | 0.003343 | 0.002686 |
| test_constants.test | RUN | 0.136962 | 0.376440 | 0.337217 | 0.001470 | 0.001534 | 0.001216 |
| test_uuid_cx.test | COMPILE | 0.066324 | 0.190742 | 0.188010 | — | — | — |
| test_uuid_cx2.test | RUN | 0.141258 | 0.460257 | 0.428107 | 0.001300 | 0.001717 | 0.001277 |
| test_uuid_cx3.test | RUN | 0.127077 | 0.374131 | 0.383386 | 0.001306 | 0.001676 | 0.001260 |
| test_uuid_cx3_no_simd.test | RUN | 0.105761 | 0.334022 | 0.348289 | 0.001590 | 0.001635 | 0.001272 |
| test_hash_value_cx.test | RUN | 0.119250 | 0.327620 | 0.345840 | 0.001734 | 0.001402 | 0.001063 |
| test_string_generator_cx.test | RUN | 0.135699 | 0.403583 | 0.410872 | 0.001485 | 0.001820 | 0.001205 |
| test_string_generator_cx2.test | RUN | 0.175981 | 0.490202 | 0.461545 | 0.001313 | 0.001818 | 0.001293 |
| test_constants_cx.test | RUN | 0.114251 | 0.279874 | 0.316394 | 0.001604 | 0.001741 | 0.001310 |
| test_from_chars_cx.test | RUN | 0.148943 | 0.527702 | 0.423646 | 0.001939 | 0.001782 | 0.001293 |
| test_from_chars_cx2.test | RUN | 0.159963 | 0.666824 | 0.478156 | 0.001718 | 0.001651 | 0.001412 |
| test_to_chars_cx.test | RUN | 0.162051 | 0.613138 | 0.521408 | 0.001258 | 0.001333 | 0.001476 |
| test_uuid_from_string_cx.test | RUN | 0.161908 | 0.631830 | 0.497324 | 0.001393 | 0.001166 | 0.000957 |
| quick.test | RUN | 0.167527 | 0.526695 | 0.478997 | 0.001224 | 0.001195 | 0.001049 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.008× | 1.009×, 1.007× | 0.999× |
| clang | 0.997× | 1.001×, 0.994× | 1.003× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52977589836).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.000844s | 0.000904s | 0.000841s | byte equality observed |
| test_alignment.test | 10 | 0.000852s | 0.000917s | 0.000847s | byte equality observed |
| test_alignment_2.test | 10 | 0.000854s | 0.000926s | 0.000875s | byte equality observed |
| test_attribute_packed.test | 10 | 0.000809s | 0.000882s | 0.000800s | byte equality observed |
| test_bench_random.test | 1 | 0.323649s | 0.323633s | 0.323630s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.001409s | 0.001450s | 0.001378s | byte equality observed |
| test_comparison.test | 10 | 0.000834s | 0.000898s | 0.000820s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.000831s | 0.000856s | 0.000825s | byte equality observed |
| test_constants.test | 10 | 0.000819s | 0.000839s | 0.000813s | byte equality observed |
| test_constants_cx.test | 10 | 0.000781s | 0.000818s | 0.000785s | byte equality observed |
| test_data.test | 10 | 0.000810s | 0.000829s | 0.000804s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.000799s | 0.000825s | 0.000803s | byte equality observed |
| test_detail_endian.test | 10 | 0.000825s | 0.000840s | 0.000819s | byte equality observed |
| test_detail_md5.test | 10 | 0.000826s | 0.000852s | 0.000829s | byte equality observed |
| test_detail_random_provider.test | 8 | 0.002430s | 0.002435s | 0.002412s | byte equality observed |
| test_detail_sha1.test | 4 | 0.004810s | 0.005529s | 0.004051s | byte equality observed |
| test_entropy_error.test | 10 | 0.000852s | 0.000935s | 0.000869s | byte equality observed |
| test_from_chars.test | 10 | 0.000817s | 0.000846s | 0.000840s | byte equality observed |
| test_from_chars_2.test | 10 | 0.000843s | 0.000849s | 0.000826s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.000845s | 0.000850s | 0.000829s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.000828s | 0.000845s | 0.000808s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.000832s | 0.000866s | 0.000813s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.000835s | 0.000860s | 0.000819s | byte equality observed |
| test_hash.test | 10 | 0.001393s | 0.001422s | 0.001371s | byte equality observed |
| test_hash_value.test | 7 | 0.002727s | 0.002876s | 0.002683s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.000824s | 0.000871s | 0.000830s | byte equality observed |
| test_include1.test | 10 | 0.000397s | 0.000423s | 0.000823s | byte equality observed |
| test_io.test | 10 | 0.000924s | 0.001003s | 0.000880s | byte equality observed |
| test_io_2.test | 10 | 0.000962s | 0.001034s | 0.000940s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.000943s | 0.001013s | 0.000944s | byte equality observed |
| test_io_no_simd.test | 10 | 0.000927s | 0.000963s | 0.000900s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.000872s | 0.000903s | 0.000849s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.000883s | 0.000949s | 0.000861s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.000886s | 0.000945s | 0.000876s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.000886s | 0.000959s | 0.000861s | byte equality observed |
| test_namespaces.test | 10 | 0.000882s | 0.000913s | 0.000848s | byte equality observed |
| test_nil_generator.test | 10 | 0.000868s | 0.000936s | 0.000856s | byte equality observed |
| test_pragma_pack.test | 10 | 0.000858s | 0.000864s | 0.000853s | byte equality observed |
| test_random_generator.test | 1 | 0.061514s | 0.061604s | 0.061511s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.000806s | 0.000876s | 0.000816s | byte equality observed |
| test_serialization.test | 10 | 0.000901s | 0.000959s | 0.000926s | byte equality observed |
| test_std_unordered.test | 10 | 0.001404s | 0.001460s | 0.001421s | byte equality observed |
| test_string_generator.test | 10 | 0.000897s | 0.000943s | 0.000892s | byte equality observed |
| test_string_generator_2.test | 10 | 0.000868s | 0.000925s | 0.000854s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.000876s | 0.000910s | 0.000869s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.000888s | 0.000922s | 0.000853s | byte equality observed |
| test_tagging.test | 10 | 0.000926s | 0.000961s | 0.000868s | byte equality observed |
| test_time_generator.test | 10 | 0.000886s | 0.000932s | 0.000892s | byte equality observed |
| test_time_generator_v1.test | 10 | 0.001170s | 0.001319s | 0.001255s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.001031s | 0.001133s | 0.001081s | byte equality observed |
| test_time_generator_v1_3.test | 7 | 0.003099s | 0.003170s | 0.003065s | byte equality observed |
| test_time_generator_v6.test | 10 | 0.001182s | 0.001348s | 0.001283s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.001093s | 0.001139s | 0.001113s | byte equality observed |
| test_time_generator_v6_3.test | 6 | 0.003144s | 0.003252s | 0.003105s | byte equality observed |
| test_time_generator_v7.test | 7 | 0.001063s | 0.001160s | 0.001114s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.001158s | 0.001185s | 0.001196s | byte equality observed |
| test_time_generator_v7_3.test | 1 | 0.031061s | 0.030967s | 0.031125s | byte equality observed |
| test_to_chars.test | 10 | 0.000865s | 0.000907s | 0.000824s | byte equality observed |
| test_to_chars_2.test | 10 | 0.000861s | 0.000911s | 0.000839s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.000910s | 0.000943s | 0.000872s | byte equality observed |
| test_to_chars_3.test | 10 | 0.000893s | 0.000944s | 0.000877s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.000878s | 0.000917s | 0.000870s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.000914s | 0.000954s | 0.000911s | byte equality observed |
| test_uuid.test | 10 | 0.000879s | 0.000905s | 0.000869s | byte equality observed |
| test_uuid_2.test | 10 | 0.000870s | 0.000914s | 0.000850s | byte equality observed |
| test_uuid_3.test | 10 | 0.000865s | 0.000903s | 0.000872s | byte equality observed |
| test_uuid_class.test | 10 | 0.000903s | 0.000929s | 0.000871s | byte equality observed |
| test_uuid_clock.test | 10 | 0.000877s | 0.000891s | 0.000834s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.000901s | 0.000901s | 0.000884s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.000861s | 0.000907s | 0.000853s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.000851s | 0.000906s | 0.000869s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.000897s | 0.000914s | 0.000878s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.001052s | 0.001053s | 0.001034s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.000940s | 0.000956s | 0.000909s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.000880s | 0.000903s | 0.000860s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.000901s | 0.000940s | 0.000896s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.000880s | 0.000939s | 0.000842s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52977589836).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
