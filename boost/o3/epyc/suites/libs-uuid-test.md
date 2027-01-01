# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.448377 | 0.983824 | 1.458976 | 0.000792 | 0.000792 | 0.001862 |
| test_uuid.test | RUN | 0.291333 | 0.784383 | 1.042834 | 0.001818 | 0.001839 | 0.001783 |
| test_uuid_no_simd.test | RUN | 0.259116 | 0.755860 | 0.893882 | 0.001790 | 0.001832 | 0.001446 |
| test_uuid_2.test | RUN | 0.195232 | 0.592532 | 0.677339 | 0.001837 | 0.001716 | 0.001480 |
| test_uuid_3.test | RUN | 0.163185 | 0.403439 | 0.563907 | 0.001683 | 0.001920 | 0.001592 |
| test_alignment.test | RUN | 0.144655 | 0.376359 | 0.474254 | 0.001800 | 0.001798 | 0.001876 |
| test_alignment_2.test | RUN | 0.151802 | 0.345193 | 0.473256 | 0.001875 | 0.001908 | 0.001838 |
| test_attribute_packed.test | RUN | 0.149891 | 0.363927 | 0.518018 | 0.001834 | 0.001948 | 0.001400 |
| test_pragma_pack.test | RUN | 0.152876 | 0.360628 | 0.520521 | 0.001776 | 0.001840 | 0.001458 |
| test_data.test | RUN | 0.172949 | 0.658315 | 0.689316 | 0.001829 | 0.001881 | 0.001846 |
| test_comparison.test | RUN | 0.259076 | 0.734238 | 0.906613 | 0.002379 | 0.001858 | 0.001224 |
| test_comparison_no_simd.test | RUN | 0.241165 | 0.853876 | 0.879463 | 0.001794 | 0.001804 | 0.001563 |
| test_io.test | RUN | 0.324508 | 1.437518 | 1.413484 | 0.001956 | 0.002077 | 0.001827 |
| test_io_no_simd.test | RUN | 0.319953 | 1.431816 | 1.284535 | 0.001691 | 0.001797 | 0.001762 |
| test_io_2.test | RUN | 0.240632 | 1.450490 | 0.973966 | 0.002005 | 0.001784 | 0.001691 |
| test_io_2_no_simd.test | RUN | 0.223139 | 1.390277 | 0.895366 | 0.001808 | 0.002014 | 0.001581 |
| test_to_chars.test | RUN | 0.225491 | 0.924153 | 0.904177 | 0.001926 | 0.002032 | 0.001893 |
| test_to_chars_no_simd.test | RUN | 0.215872 | 0.932728 | 0.893659 | 0.001876 | 0.001565 | 0.001834 |
| test_to_chars_2.test | RUN | 0.268552 | 1.668214 | 1.106707 | 0.001782 | 0.001822 | 0.001580 |
| test_to_chars_2_no_simd.test | RUN | 0.277653 | 1.766412 | 0.920231 | 0.001834 | 0.001612 | 0.001398 |
| test_to_chars_3.test | RUN | 0.184984 | 0.616786 | 0.666946 | 0.001636 | 0.001402 | 0.001493 |
| test_from_chars.test | RUN | 0.208991 | 0.855180 | 0.747599 | 0.001780 | 0.001914 | 0.001673 |
| test_from_chars_no_simd.test | RUN | 0.167409 | 0.677191 | 0.616651 | 0.001495 | 0.001631 | 0.001748 |
| test_from_chars_2.test | RUN | 0.195838 | 0.818861 | 0.747594 | 0.001706 | 0.001877 | 0.001753 |
| test_from_chars_2_no_simd.test | RUN | 0.165890 | 0.618490 | 0.620288 | 0.001640 | 0.001870 | 0.001640 |
| test_uuid_from_string.test | RUN | 0.231202 | 0.902614 | 0.889045 | 0.001568 | 0.001710 | 0.001704 |
| test_uuid_from_string_2.test | RUN | 0.209652 | 0.802968 | 0.761889 | 0.001946 | 0.002032 | 0.001654 |
| test_uuid_from_string_3.test | RUN | 0.211579 | 0.811483 | 0.771084 | 0.001612 | 0.001941 | 0.001511 |
| test_uuid_clock.test | RUN | 0.136148 | 0.353704 | 0.482293 | 0.001584 | 0.001849 | 0.001621 |
| test_nil_generator.test | RUN | 0.161132 | 0.398081 | 0.548917 | 0.001463 | 0.001432 | 0.001812 |
| test_string_generator.test | RUN | 0.197863 | 0.658175 | 0.740046 | 0.001776 | 0.001993 | 0.001856 |
| test_string_generator_2.test | RUN | 0.213259 | 0.899336 | 0.857271 | 0.001572 | 0.001829 | 0.001785 |
| test_random_generator.test | RUN | 0.331780 | 1.761303 | 1.264520 | 0.002508 | 0.002741 | 0.002707 |
| test_random_generator_2.test | RUN | 0.238465 | 0.687015 | 0.874090 | 0.001445 | 0.001903 | 0.001607 |
| test_name_generator.test | RUN | 0.218935 | 2.310324 | 0.925851 | 0.001632 | 0.001905 | 0.001824 |
| test_namespaces.test | RUN | 0.171666 | 0.485061 | 0.597261 | 0.001882 | 0.001822 | 0.001384 |
| test_name_generator_md5.test | RUN | 0.218126 | 1.014205 | 0.873911 | 0.001798 | 0.001999 | 0.001805 |
| test_name_generator_sha1.test | RUN | 0.212477 | 3.387119 | 0.907146 | 0.001624 | 0.001752 | 0.001564 |
| test_time_generator.test | RUN | 0.240041 | 0.685011 | 0.912871 | 0.001680 | 0.001823 | 0.001484 |
| test_time_generator_v1.test | RUN | 0.259769 | 0.757387 | 0.949551 | 0.002104 | 0.002370 | 0.002449 |
| test_time_generator_v1_2.test | RUN | 0.256278 | 0.692867 | 0.891249 | 0.001865 | 0.002259 | 0.001966 |
| test_time_generator_v1_3.test | RUN | 0.286436 | 0.749273 | 1.004931 | 0.003713 | 0.003730 | 0.004181 |
| test_time_generator_v6.test | RUN | 0.263228 | 0.763543 | 0.963145 | 0.002127 | 0.002486 | 0.001807 |
| test_time_generator_v6_2.test | RUN | 0.252040 | 0.710787 | 0.874882 | 0.001872 | 0.002180 | 0.002080 |
| test_time_generator_v6_3.test | RUN | 0.289421 | 0.746452 | 1.014477 | 0.004170 | 0.004570 | 0.005264 |
| test_time_generator_v7.test | RUN | 0.248930 | 0.738734 | 0.898989 | 0.001669 | 0.001856 | 0.002044 |
| test_time_generator_v7_2.test | RUN | 0.230913 | 0.653465 | 0.854997 | 0.001744 | 0.001904 | 0.001730 |
| test_time_generator_v7_3.test | RUN | 0.244801 | 0.836585 | 0.866312 | 0.002131 | 0.002635 | 0.002469 |
| test_serialization.test | RUN | 0.425818 | 1.283872 | 1.516824 | 0.002068 | 0.001778 | 0.001870 |
| test_tagging.test | RUN | 0.244769 | 0.818152 | 0.878568 | 0.001794 | 0.001520 | 0.001442 |
| test_uuid_class.test | RUN | 0.249838 | 0.728256 | 0.925360 | 0.001712 | 0.001780 | 0.001642 |
| test_uuid_in_map.test | RUN | 0.268102 | 0.844595 | 0.971618 | 0.001909 | 0.001984 | 0.001699 |
| test_hash.test | RUN | 0.284719 | 0.759923 | 0.950844 | 0.001744 | 0.001720 | 0.001860 |
| test_hash_value.test | RUN | 0.199791 | 0.530024 | 0.671639 | 0.004991 | 0.004785 | 0.004771 |
| test_std_unordered.test | RUN | 0.268184 | 0.841529 | 0.949008 | 0.001949 | 0.001850 | 0.001739 |
| test_boost_unordered.test | RUN | 0.375968 | 1.088430 | 1.202328 | 0.001902 | 0.001690 | 0.001561 |
| test_detail_md5.test | RUN | 0.175759 | 0.525652 | 0.635911 | 0.001372 | 0.001681 | 0.001674 |
| test_detail_sha1.test | RUN | 0.163283 | 0.673769 | 0.597146 | 0.010718 | 0.009379 | 0.008585 |
| test_detail_endian.test | RUN | 0.125199 | 0.379490 | 0.415091 | 0.001542 | 0.001716 | 0.001656 |
| test_detail_chacha20.test | RUN | 0.141430 | 0.483895 | 0.427423 | 0.001658 | 0.001770 | 0.001544 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.122094 | 0.257693 | 0.373674 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.124906 | 0.288087 | 0.388811 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.219992 | 0.533485 | 0.642610 | 0.001920 | 0.001916 | 0.001755 |
| test_bench_random.test | RUN | 0.236534 | 0.694407 | 0.868463 | 0.005854 | 0.005761 | 0.005468 |
| test_entropy_error.test | RUN | 0.118068 | 0.312499 | 0.390771 | 0.001726 | 0.001596 | 0.001642 |
| test_detail_random_provider.test | RUN | 0.231298 | 0.551061 | 0.750788 | 0.001916 | 0.001825 | 0.001800 |
| test_constants.test | RUN | 0.178563 | 0.509277 | 0.590014 | 0.001561 | 0.001903 | 0.001610 |
| test_uuid_cx.test | COMPILE | 0.100787 | 0.228084 | 0.305538 | — | — | — |
| test_uuid_cx2.test | RUN | 0.189853 | 0.558569 | 0.638773 | 0.001802 | 0.001478 | 0.001652 |
| test_uuid_cx3.test | RUN | 0.167628 | 0.443899 | 0.613153 | 0.001392 | 0.001670 | 0.001632 |
| test_uuid_cx3_no_simd.test | RUN | 0.155295 | 0.414605 | 0.546863 | 0.001816 | 0.001462 | 0.001576 |
| test_hash_value_cx.test | RUN | 0.155609 | 0.398692 | 0.515175 | 0.001582 | 0.001840 | 0.001634 |
| test_string_generator_cx.test | RUN | 0.178696 | 0.501870 | 0.593637 | 0.001772 | 0.001875 | 0.001776 |
| test_string_generator_cx2.test | RUN | 0.225220 | 0.614601 | 0.706675 | 0.001958 | 0.001653 | 0.001758 |
| test_constants_cx.test | RUN | 0.149143 | 0.351357 | 0.523748 | 0.001732 | 0.001608 | 0.001678 |
| test_from_chars_cx.test | RUN | 0.190909 | 0.666162 | 0.647253 | 0.001713 | 0.001931 | 0.001485 |
| test_from_chars_cx2.test | RUN | 0.195994 | 0.790057 | 0.705559 | 0.001863 | 0.001476 | 0.001644 |
| test_to_chars_cx.test | RUN | 0.203273 | 0.727565 | 0.775398 | 0.001806 | 0.001769 | 0.001717 |
| test_uuid_from_string_cx.test | RUN | 0.209723 | 0.736894 | 0.745927 | 0.001348 | 0.001441 | 0.001171 |
| quick.test | RUN | 0.223673 | 0.603620 | 0.666532 | 0.001220 | 0.001329 | 0.001208 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.984× | 0.991×, 0.978× | 0.988× |
| clang | 0.985× | 0.965×, 1.005× | 0.993× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53202787784).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.001126s | 0.001146s | 0.001101s | byte equality observed |
| test_alignment.test | 10 | 0.001157s | 0.001134s | 0.001158s | byte equality observed |
| test_alignment_2.test | 10 | 0.001127s | 0.001175s | 0.001149s | byte equality observed |
| test_attribute_packed.test | 10 | 0.001149s | 0.001162s | 0.001086s | byte equality observed |
| test_bench_random.test | 4 | 0.005199s | 0.005236s | 0.005085s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.001224s | 0.001195s | 0.001192s | byte equality observed |
| test_comparison.test | 10 | 0.001180s | 0.001206s | 0.001076s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.001189s | 0.001128s | 0.001165s | byte equality observed |
| test_constants.test | 10 | 0.001150s | 0.001154s | 0.001115s | byte equality observed |
| test_constants_cx.test | 10 | 0.001088s | 0.001096s | 0.001126s | byte equality observed |
| test_data.test | 10 | 0.001156s | 0.001147s | 0.001128s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.001124s | 0.001131s | 0.001094s | byte equality observed |
| test_detail_endian.test | 10 | 0.001128s | 0.001153s | 0.001141s | byte equality observed |
| test_detail_md5.test | 10 | 0.001173s | 0.001155s | 0.001154s | byte equality observed |
| test_detail_random_provider.test | 10 | 0.001172s | 0.001133s | 0.001135s | byte equality observed |
| test_detail_sha1.test | 3 | 0.009308s | 0.008485s | 0.007579s | byte equality observed |
| test_entropy_error.test | 10 | 0.001116s | 0.001113s | 0.001121s | byte equality observed |
| test_from_chars.test | 10 | 0.001125s | 0.001129s | 0.001124s | byte equality observed |
| test_from_chars_2.test | 10 | 0.001139s | 0.001130s | 0.001118s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.001124s | 0.001142s | 0.001146s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.001155s | 0.001168s | 0.001143s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.001145s | 0.001127s | 0.001117s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.001142s | 0.001142s | 0.001072s | byte equality observed |
| test_hash.test | 10 | 0.001156s | 0.001150s | 0.001136s | byte equality observed |
| test_hash_value.test | 6 | 0.004190s | 0.004140s | 0.003708s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.001160s | 0.001162s | 0.001141s | byte equality observed |
| test_include1.test | 10 | 0.000516s | 0.000525s | 0.001111s | byte equality observed |
| test_io.test | 10 | 0.001218s | 0.001215s | 0.001199s | byte equality observed |
| test_io_2.test | 10 | 0.001272s | 0.001276s | 0.001280s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.001262s | 0.001310s | 0.001286s | byte equality observed |
| test_io_no_simd.test | 10 | 0.001220s | 0.001230s | 0.001217s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.001150s | 0.001151s | 0.001142s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.001180s | 0.001181s | 0.001144s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.001172s | 0.001169s | 0.001135s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.001196s | 0.001196s | 0.001136s | byte equality observed |
| test_namespaces.test | 10 | 0.001154s | 0.001130s | 0.001123s | byte equality observed |
| test_nil_generator.test | 10 | 0.001156s | 0.001139s | 0.001100s | byte equality observed |
| test_pragma_pack.test | 10 | 0.001140s | 0.001110s | 0.001106s | byte equality observed |
| test_random_generator.test | 10 | 0.002017s | 0.001968s | 0.001926s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.001145s | 0.001138s | 0.001096s | byte equality observed |
| test_serialization.test | 10 | 0.001269s | 0.001268s | 0.001232s | byte equality observed |
| test_std_unordered.test | 10 | 0.001228s | 0.001208s | 0.001182s | byte equality observed |
| test_string_generator.test | 10 | 0.001269s | 0.001236s | 0.001237s | byte equality observed |
| test_string_generator_2.test | 10 | 0.001181s | 0.001161s | 0.001177s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.001157s | 0.001134s | 0.001140s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.001169s | 0.001144s | 0.001117s | byte equality observed |
| test_tagging.test | 10 | 0.001180s | 0.001127s | 0.001135s | byte equality observed |
| test_time_generator.test | 10 | 0.001166s | 0.001154s | 0.001146s | byte equality observed |
| test_time_generator_v1.test | 10 | 0.001606s | 0.001686s | 0.001642s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.001405s | 0.001463s | 0.001466s | byte equality observed |
| test_time_generator_v1_3.test | 6 | 0.003691s | 0.003658s | 0.003782s | byte equality observed |
| test_time_generator_v6.test | 10 | 0.001630s | 0.001641s | 0.001697s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.001437s | 0.001403s | 0.001465s | byte equality observed |
| test_time_generator_v6_3.test | 5 | 0.003763s | 0.003679s | 0.003771s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.001435s | 0.001393s | 0.001485s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.001240s | 0.001191s | 0.001251s | byte equality observed |
| test_time_generator_v7_3.test | 10 | 0.001816s | 0.001810s | 0.001822s | byte equality observed |
| test_to_chars.test | 10 | 0.001205s | 0.001238s | 0.001196s | byte equality observed |
| test_to_chars_2.test | 10 | 0.001182s | 0.001179s | 0.001171s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.001183s | 0.001161s | 0.001095s | byte equality observed |
| test_to_chars_3.test | 10 | 0.001153s | 0.001159s | 0.001131s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.001136s | 0.001124s | 0.001172s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.001203s | 0.001226s | 0.001224s | byte equality observed |
| test_uuid.test | 10 | 0.001146s | 0.001174s | 0.001126s | byte equality observed |
| test_uuid_2.test | 9 | 0.001123s | 0.001128s | 0.001141s | byte equality observed |
| test_uuid_3.test | 10 | 0.001126s | 0.001119s | 0.001129s | byte equality observed |
| test_uuid_class.test | 10 | 0.001149s | 0.001135s | 0.001165s | byte equality observed |
| test_uuid_clock.test | 10 | 0.001140s | 0.001087s | 0.001129s | byte equality observed |
| test_uuid_cx2.test | 9 | 0.001135s | 0.001166s | 0.001137s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.001128s | 0.001158s | 0.001104s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.001113s | 0.001115s | 0.001127s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.001176s | 0.001153s | 0.001143s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.001410s | 0.001425s | 0.001413s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.001226s | 0.001247s | 0.001250s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.001151s | 0.001113s | 0.001150s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.001166s | 0.001147s | 0.001150s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.001164s | 0.001162s | 0.001122s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53202787784).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
