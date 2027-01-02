# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.337076 | 0.816611 | 1.112592 | 0.000522 | 0.000523 | 0.001172 |
| test_uuid.test | RUN | 0.223142 | 0.677940 | 0.799289 | 0.001050 | 0.001292 | 0.001237 |
| test_uuid_no_simd.test | RUN | 0.215916 | 0.643549 | 0.707086 | 0.001381 | 0.001211 | 0.001231 |
| test_uuid_2.test | RUN | 0.151963 | 0.489170 | 0.525135 | 0.001179 | 0.001254 | 0.001242 |
| test_uuid_3.test | RUN | 0.124282 | 0.338391 | 0.415533 | 0.001250 | 0.001343 | 0.001226 |
| test_alignment.test | RUN | 0.114091 | 0.300168 | 0.377474 | 0.001266 | 0.001205 | 0.001205 |
| test_alignment_2.test | RUN | 0.112210 | 0.292337 | 0.381751 | 0.001273 | 0.001308 | 0.001316 |
| test_attribute_packed.test | RUN | 0.119183 | 0.303604 | 0.370695 | 0.001171 | 0.001355 | 0.001345 |
| test_pragma_pack.test | RUN | 0.118657 | 0.305092 | 0.376384 | 0.001180 | 0.001397 | 0.001229 |
| test_data.test | RUN | 0.138156 | 0.553081 | 0.536525 | 0.001197 | 0.001318 | 0.001209 |
| test_comparison.test | RUN | 0.188651 | 0.649423 | 0.737843 | 0.001423 | 0.001512 | 0.001236 |
| test_comparison_no_simd.test | RUN | 0.197706 | 0.743313 | 0.670325 | 0.001299 | 0.001219 | 0.001419 |
| test_io.test | RUN | 0.273817 | 1.269618 | 1.121251 | 0.001407 | 0.001517 | 0.001352 |
| test_io_no_simd.test | RUN | 0.276268 | 1.265644 | 1.079053 | 0.001374 | 0.001437 | 0.001263 |
| test_io_2.test | RUN | 0.207824 | 1.313008 | 0.784845 | 0.001284 | 0.001374 | 0.000988 |
| test_io_2_no_simd.test | RUN | 0.189717 | 1.235389 | 0.717958 | 0.001409 | 0.001325 | 0.001247 |
| test_to_chars.test | RUN | 0.190346 | 0.831587 | 0.736997 | 0.001320 | 0.001577 | 0.001358 |
| test_to_chars_no_simd.test | RUN | 0.183531 | 0.827788 | 0.700229 | 0.001543 | 0.001420 | 0.001227 |
| test_to_chars_2.test | RUN | 0.240187 | 1.530626 | 0.862456 | 0.001311 | 0.001452 | 0.001164 |
| test_to_chars_2_no_simd.test | RUN | 0.240444 | 1.605196 | 0.790383 | 0.001239 | 0.001165 | 0.001308 |
| test_to_chars_3.test | RUN | 0.153352 | 0.526811 | 0.531362 | 0.001229 | 0.001358 | 0.001181 |
| test_from_chars.test | RUN | 0.167070 | 0.764778 | 0.602685 | 0.001427 | 0.001379 | 0.001213 |
| test_from_chars_no_simd.test | RUN | 0.139103 | 0.605571 | 0.495404 | 0.001160 | 0.001115 | 0.001208 |
| test_from_chars_2.test | RUN | 0.160811 | 0.716581 | 0.582076 | 0.001132 | 0.001215 | 0.001183 |
| test_from_chars_2_no_simd.test | RUN | 0.133893 | 0.538771 | 0.477217 | 0.001197 | 0.001474 | 0.001334 |
| test_uuid_from_string.test | RUN | 0.192691 | 0.797898 | 0.718126 | 0.001397 | 0.001302 | 0.001132 |
| test_uuid_from_string_2.test | RUN | 0.174837 | 0.715024 | 0.597166 | 0.001503 | 0.001625 | 0.001482 |
| test_uuid_from_string_3.test | RUN | 0.173515 | 0.716980 | 0.626558 | 0.001133 | 0.001552 | 0.001300 |
| test_uuid_clock.test | RUN | 0.104199 | 0.285896 | 0.365442 | 0.001125 | 0.001329 | 0.001210 |
| test_nil_generator.test | RUN | 0.126565 | 0.340016 | 0.422170 | 0.001126 | 0.001420 | 0.001254 |
| test_string_generator.test | RUN | 0.163521 | 0.573971 | 0.599582 | 0.001368 | 0.001432 | 0.001353 |
| test_string_generator_2.test | RUN | 0.177551 | 0.815053 | 0.673314 | 0.001201 | 0.001326 | 0.001362 |
| test_random_generator.test | RUN | 0.272571 | 1.558384 | 0.998316 | 0.004313 | 0.004369 | 0.004292 |
| test_random_generator_2.test | RUN | 0.191902 | 0.594833 | 0.677157 | 0.001136 | 0.001430 | 0.001238 |
| test_name_generator.test | RUN | 0.183084 | 2.051900 | 0.737667 | 0.001082 | 0.001450 | 0.001172 |
| test_namespaces.test | RUN | 0.140505 | 0.430715 | 0.475132 | 0.001155 | 0.001543 | 0.001181 |
| test_name_generator_md5.test | RUN | 0.184004 | 0.962115 | 0.715218 | 0.001283 | 0.001390 | 0.001184 |
| test_name_generator_sha1.test | RUN | 0.173320 | 3.018169 | 0.703232 | 0.001299 | 0.001500 | 0.001151 |
| test_time_generator.test | RUN | 0.187517 | 0.594023 | 0.664541 | 0.001104 | 0.001491 | 0.001161 |
| test_time_generator_v1.test | RUN | 0.209035 | 0.661938 | 0.728909 | 0.001586 | 0.001828 | 0.001769 |
| test_time_generator_v1_2.test | RUN | 0.202874 | 0.625659 | 0.702846 | 0.001128 | 0.001672 | 0.001572 |
| test_time_generator_v1_3.test | RUN | 0.224922 | 0.648357 | 0.785004 | 0.003808 | 0.004003 | 0.004122 |
| test_time_generator_v6.test | RUN | 0.210758 | 0.660717 | 0.743085 | 0.001551 | 0.001756 | 0.001835 |
| test_time_generator_v6_2.test | RUN | 0.205386 | 0.622074 | 0.700646 | 0.001440 | 0.001734 | 0.001530 |
| test_time_generator_v6_3.test | RUN | 0.225384 | 0.658811 | 0.789868 | 0.003444 | 0.003727 | 0.006186 |
| test_time_generator_v7.test | RUN | 0.201368 | 0.657399 | 0.707946 | 0.001450 | 0.001590 | 0.001461 |
| test_time_generator_v7_2.test | RUN | 0.187997 | 0.574375 | 0.659717 | 0.001352 | 0.001393 | 0.001131 |
| test_time_generator_v7_3.test | RUN | 0.191484 | 0.734770 | 0.672073 | 0.002668 | 0.003052 | 0.002768 |
| test_serialization.test | RUN | 0.331535 | 1.120776 | 1.236439 | 0.001419 | 0.001434 | 0.001572 |
| test_tagging.test | RUN | 0.193531 | 0.688546 | 0.674494 | 0.001129 | 0.001062 | 0.001395 |
| test_uuid_class.test | RUN | 0.198272 | 0.609975 | 0.715949 | 0.001260 | 0.001303 | 0.001387 |
| test_uuid_in_map.test | RUN | 0.218716 | 0.699612 | 0.788302 | 0.001170 | 0.001253 | 0.001526 |
| test_hash.test | RUN | 0.213100 | 0.640219 | 0.724802 | 0.001102 | 0.001338 | 0.001490 |
| test_hash_value.test | RUN | 0.160906 | 0.443148 | 0.537050 | 0.004340 | 0.004348 | 0.004181 |
| test_std_unordered.test | RUN | 0.205895 | 0.719480 | 0.742260 | 0.001302 | 0.001399 | 0.001373 |
| test_boost_unordered.test | RUN | 0.295590 | 0.932538 | 0.955170 | 0.001330 | 0.001195 | 0.001338 |
| test_detail_md5.test | RUN | 0.139402 | 0.441116 | 0.524680 | 0.001278 | 0.001319 | 0.001348 |
| test_detail_sha1.test | RUN | 0.130616 | 0.571194 | 0.484288 | 0.008258 | 0.008400 | 0.007025 |
| test_detail_endian.test | RUN | 0.103071 | 0.321975 | 0.356259 | 0.001227 | 0.001257 | 0.001216 |
| test_detail_chacha20.test | RUN | 0.111225 | 0.403650 | 0.365065 | 0.001249 | 0.001163 | 0.001403 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.093190 | 0.223373 | 0.294517 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.094506 | 0.224847 | 0.289135 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.162101 | 0.445862 | 0.510205 | 0.001201 | 0.001387 | 0.001400 |
| test_bench_random.test | RUN | 0.185700 | 0.591223 | 0.693737 | 0.016969 | 0.016984 | 0.016814 |
| test_entropy_error.test | RUN | 0.091809 | 0.259341 | 0.316319 | 0.001294 | 0.001375 | 0.001134 |
| test_detail_random_provider.test | RUN | 0.182016 | 0.452662 | 0.601687 | 0.001213 | 0.001301 | 0.001191 |
| test_constants.test | RUN | 0.137261 | 0.429982 | 0.481389 | 0.001089 | 0.001281 | 0.001050 |
| test_uuid_cx.test | COMPILE | 0.078047 | 0.195917 | 0.240949 | — | — | — |
| test_uuid_cx2.test | RUN | 0.148869 | 0.493007 | 0.524967 | 0.001408 | 0.001190 | 0.001434 |
| test_uuid_cx3.test | RUN | 0.132325 | 0.377643 | 0.478384 | 0.001162 | 0.001223 | 0.001244 |
| test_uuid_cx3_no_simd.test | RUN | 0.124166 | 0.352838 | 0.410140 | 0.001341 | 0.001054 | 0.001073 |
| test_hash_value_cx.test | RUN | 0.126191 | 0.341650 | 0.423669 | 0.001163 | 0.001266 | 0.001218 |
| test_string_generator_cx.test | RUN | 0.143321 | 0.429103 | 0.490636 | 0.001218 | 0.001370 | 0.001091 |
| test_string_generator_cx2.test | RUN | 0.196127 | 0.521431 | 0.566870 | 0.001240 | 0.001261 | 0.001181 |
| test_constants_cx.test | RUN | 0.122627 | 0.288178 | 0.384363 | 0.001311 | 0.001273 | 0.001276 |
| test_from_chars_cx.test | RUN | 0.159309 | 0.563997 | 0.534023 | 0.001195 | 0.001446 | 0.000992 |
| test_from_chars_cx2.test | RUN | 0.162736 | 0.706551 | 0.594419 | 0.001320 | 0.001367 | 0.001295 |
| test_to_chars_cx.test | RUN | 0.163561 | 0.653891 | 0.627966 | 0.001416 | 0.001241 | 0.000938 |
| test_uuid_from_string_cx.test | RUN | 0.173284 | 0.645406 | 0.612667 | 0.000882 | 0.000986 | 0.000922 |
| quick.test | RUN | 0.177292 | 0.495941 | 0.601477 | 0.000883 | 0.000932 | 0.000892 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.012× | 1.017×, 1.006× | 1.000× |
| clang | 1.002× | 0.998×, 1.007× | 0.992× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53260633985).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.000793s | 0.000781s | 0.000807s | byte equality observed |
| test_alignment.test | 10 | 0.000783s | 0.000803s | 0.000800s | byte equality observed |
| test_alignment_2.test | 10 | 0.000807s | 0.000812s | 0.000815s | byte equality observed |
| test_attribute_packed.test | 9 | 0.000750s | 0.000750s | 0.000730s | byte equality observed |
| test_bench_random.test | 2 | 0.016328s | 0.016348s | 0.016376s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.000800s | 0.000793s | 0.000776s | byte equality observed |
| test_comparison.test | 10 | 0.000756s | 0.000743s | 0.000741s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.000787s | 0.000801s | 0.000804s | byte equality observed |
| test_constants.test | 10 | 0.000798s | 0.000826s | 0.000798s | byte equality observed |
| test_constants_cx.test | 10 | 0.000777s | 0.000783s | 0.000787s | byte equality observed |
| test_data.test | 10 | 0.000805s | 0.000798s | 0.000821s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.000819s | 0.000797s | 0.000848s | byte equality observed |
| test_detail_endian.test | 10 | 0.000845s | 0.000806s | 0.000834s | byte equality observed |
| test_detail_md5.test | 10 | 0.000828s | 0.000829s | 0.000799s | byte equality observed |
| test_detail_random_provider.test | 10 | 0.000816s | 0.000811s | 0.000796s | byte equality observed |
| test_detail_sha1.test | 4 | 0.005303s | 0.006357s | 0.005678s | byte equality observed |
| test_entropy_error.test | 10 | 0.000773s | 0.000755s | 0.000749s | byte equality observed |
| test_from_chars.test | 10 | 0.000773s | 0.000758s | 0.000737s | byte equality observed |
| test_from_chars_2.test | 10 | 0.000813s | 0.000786s | 0.000824s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.000839s | 0.000796s | 0.000818s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.000824s | 0.000790s | 0.000821s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.000815s | 0.000807s | 0.000839s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.000828s | 0.000817s | 0.000806s | byte equality observed |
| test_hash.test | 10 | 0.000791s | 0.000825s | 0.000821s | byte equality observed |
| test_hash_value.test | 6 | 0.003241s | 0.003182s | 0.003152s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.000748s | 0.000764s | 0.000756s | byte equality observed |
| test_include1.test | 10 | 0.000352s | 0.000355s | 0.000748s | byte equality observed |
| test_io.test | 10 | 0.000857s | 0.000861s | 0.000827s | byte equality observed |
| test_io_2.test | 10 | 0.000903s | 0.000881s | 0.000886s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.000905s | 0.000886s | 0.000866s | byte equality observed |
| test_io_no_simd.test | 10 | 0.000842s | 0.000851s | 0.000861s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.000820s | 0.000820s | 0.000817s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.000833s | 0.000869s | 0.000816s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.000848s | 0.000836s | 0.000822s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.000857s | 0.000842s | 0.000830s | byte equality observed |
| test_namespaces.test | 10 | 0.000811s | 0.000809s | 0.000819s | byte equality observed |
| test_nil_generator.test | 10 | 0.000817s | 0.000785s | 0.000808s | byte equality observed |
| test_pragma_pack.test | 10 | 0.000779s | 0.000761s | 0.000773s | byte equality observed |
| test_random_generator.test | 5 | 0.003829s | 0.003824s | 0.003815s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.000774s | 0.000758s | 0.000747s | byte equality observed |
| test_serialization.test | 10 | 0.000876s | 0.000878s | 0.000859s | byte equality observed |
| test_std_unordered.test | 10 | 0.000871s | 0.000902s | 0.000844s | byte equality observed |
| test_string_generator.test | 10 | 0.000873s | 0.000892s | 0.000863s | byte equality observed |
| test_string_generator_2.test | 10 | 0.000827s | 0.000834s | 0.000807s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.000813s | 0.000844s | 0.000807s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.000803s | 0.000850s | 0.000826s | byte equality observed |
| test_tagging.test | 10 | 0.000851s | 0.000817s | 0.000832s | byte equality observed |
| test_time_generator.test | 10 | 0.000856s | 0.000845s | 0.000830s | byte equality observed |
| test_time_generator_v1.test | 10 | 0.001148s | 0.001213s | 0.001251s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.000997s | 0.001030s | 0.001015s | byte equality observed |
| test_time_generator_v1_3.test | 4 | 0.004646s | 0.004180s | 0.004647s | byte equality observed |
| test_time_generator_v6.test | 10 | 0.001163s | 0.001240s | 0.001245s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.001027s | 0.001055s | 0.001056s | byte equality observed |
| test_time_generator_v6_3.test | 4 | 0.004597s | 0.004848s | 0.004578s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.000992s | 0.001062s | 0.001048s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.000859s | 0.000871s | 0.000856s | byte equality observed |
| test_time_generator_v7_3.test | 8 | 0.002359s | 0.002370s | 0.002360s | byte equality observed |
| test_to_chars.test | 10 | 0.000815s | 0.000822s | 0.000801s | byte equality observed |
| test_to_chars_2.test | 10 | 0.000791s | 0.000792s | 0.000794s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.000845s | 0.000800s | 0.000831s | byte equality observed |
| test_to_chars_3.test | 10 | 0.000806s | 0.000800s | 0.000829s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.000814s | 0.000818s | 0.000795s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.000861s | 0.000839s | 0.000846s | byte equality observed |
| test_uuid.test | 10 | 0.000812s | 0.000819s | 0.000821s | byte equality observed |
| test_uuid_2.test | 10 | 0.000834s | 0.000818s | 0.000821s | byte equality observed |
| test_uuid_3.test | 10 | 0.000801s | 0.000781s | 0.000821s | byte equality observed |
| test_uuid_class.test | 10 | 0.000811s | 0.000811s | 0.000801s | byte equality observed |
| test_uuid_clock.test | 10 | 0.000808s | 0.000821s | 0.000782s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.000812s | 0.000819s | 0.000826s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.000797s | 0.000809s | 0.000806s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.000807s | 0.000807s | 0.000806s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.000829s | 0.000811s | 0.000798s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.000981s | 0.000964s | 0.000998s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.000892s | 0.000885s | 0.000864s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.000788s | 0.000807s | 0.000792s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.000826s | 0.000811s | 0.000794s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.000800s | 0.000809s | 0.000845s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53260633985).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
