# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.341319 | 0.781895 | 1.068273 | 0.000517 | 0.000463 | 0.001187 |
| test_uuid.test | RUN | 0.222420 | 0.652809 | 0.769009 | 0.001366 | 0.001318 | 0.001145 |
| test_uuid_no_simd.test | RUN | 0.210382 | 0.626523 | 0.683598 | 0.001247 | 0.001015 | 0.001062 |
| test_uuid_2.test | RUN | 0.151701 | 0.476684 | 0.516750 | 0.001203 | 0.001001 | 0.001234 |
| test_uuid_3.test | RUN | 0.125588 | 0.330240 | 0.410082 | 0.001296 | 0.001169 | 0.000998 |
| test_alignment.test | RUN | 0.116084 | 0.291599 | 0.359927 | 0.001273 | 0.001091 | 0.001047 |
| test_alignment_2.test | RUN | 0.114464 | 0.283417 | 0.360791 | 0.001218 | 0.001080 | 0.001139 |
| test_attribute_packed.test | RUN | 0.118694 | 0.295426 | 0.370014 | 0.001249 | 0.001202 | 0.001161 |
| test_pragma_pack.test | RUN | 0.115092 | 0.295592 | 0.366144 | 0.001271 | 0.001273 | 0.001027 |
| test_data.test | RUN | 0.141127 | 0.541158 | 0.522989 | 0.001197 | 0.001305 | 0.001095 |
| test_comparison.test | RUN | 0.196019 | 0.628629 | 0.702991 | 0.001392 | 0.001163 | 0.001048 |
| test_comparison_no_simd.test | RUN | 0.195798 | 0.720057 | 0.644916 | 0.001433 | 0.001288 | 0.001137 |
| test_io.test | RUN | 0.274226 | 1.217728 | 1.091401 | 0.001444 | 0.001321 | 0.001153 |
| test_io_no_simd.test | RUN | 0.275342 | 1.217999 | 1.030657 | 0.001219 | 0.001389 | 0.001271 |
| test_io_2.test | RUN | 0.208871 | 1.268747 | 0.759293 | 0.001247 | 0.001304 | 0.001299 |
| test_io_2_no_simd.test | RUN | 0.190897 | 1.195270 | 0.700287 | 0.001392 | 0.001471 | 0.001344 |
| test_to_chars.test | RUN | 0.184088 | 0.794490 | 0.701400 | 0.001407 | 0.001218 | 0.001156 |
| test_to_chars_no_simd.test | RUN | 0.181944 | 0.803284 | 0.690160 | 0.001270 | 0.001303 | 0.001209 |
| test_to_chars_2.test | RUN | 0.232868 | 1.454539 | 0.845264 | 0.001218 | 0.001305 | 0.001100 |
| test_to_chars_2_no_simd.test | RUN | 0.239414 | 1.563673 | 0.775384 | 0.001237 | 0.001141 | 0.001077 |
| test_to_chars_3.test | RUN | 0.149075 | 0.500465 | 0.519425 | 0.001193 | 0.001117 | 0.001044 |
| test_from_chars.test | RUN | 0.171315 | 0.733298 | 0.585025 | 0.001266 | 0.001130 | 0.001316 |
| test_from_chars_no_simd.test | RUN | 0.136482 | 0.590562 | 0.488112 | 0.001476 | 0.001330 | 0.001141 |
| test_from_chars_2.test | RUN | 0.160897 | 0.693094 | 0.568207 | 0.001382 | 0.001194 | 0.001044 |
| test_from_chars_2_no_simd.test | RUN | 0.139399 | 0.530245 | 0.469587 | 0.001180 | 0.001332 | 0.001074 |
| test_uuid_from_string.test | RUN | 0.194179 | 0.751865 | 0.692894 | 0.000953 | 0.001244 | 0.000967 |
| test_uuid_from_string_2.test | RUN | 0.173515 | 0.692806 | 0.592815 | 0.001524 | 0.001462 | 0.001472 |
| test_uuid_from_string_3.test | RUN | 0.178316 | 0.694916 | 0.607858 | 0.001332 | 0.001273 | 0.001140 |
| test_uuid_clock.test | RUN | 0.107872 | 0.279556 | 0.361163 | 0.001177 | 0.001294 | 0.001203 |
| test_nil_generator.test | RUN | 0.128391 | 0.332771 | 0.401070 | 0.000929 | 0.001183 | 0.001101 |
| test_string_generator.test | RUN | 0.163968 | 0.551406 | 0.582785 | 0.001372 | 0.001303 | 0.001304 |
| test_string_generator_2.test | RUN | 0.179080 | 0.777236 | 0.643399 | 0.001234 | 0.001171 | 0.001132 |
| test_random_generator.test | RUN | 0.271500 | 1.487204 | 0.963223 | 0.004077 | 0.004210 | 0.004175 |
| test_random_generator_2.test | RUN | 0.191399 | 0.568490 | 0.667221 | 0.001125 | 0.001333 | 0.001089 |
| test_name_generator.test | RUN | 0.184705 | 1.959394 | 0.723653 | 0.001181 | 0.001302 | 0.001192 |
| test_namespaces.test | RUN | 0.140107 | 0.412509 | 0.466884 | 0.000952 | 0.001147 | 0.001184 |
| test_name_generator_md5.test | RUN | 0.184377 | 0.927517 | 0.700162 | 0.001258 | 0.001289 | 0.001299 |
| test_name_generator_sha1.test | RUN | 0.173533 | 2.890880 | 0.696091 | 0.001227 | 0.001224 | 0.001155 |
| test_time_generator.test | RUN | 0.187017 | 0.569065 | 0.645924 | 0.001180 | 0.001376 | 0.001086 |
| test_time_generator_v1.test | RUN | 0.209669 | 0.628562 | 0.731401 | 0.001655 | 0.001688 | 0.001622 |
| test_time_generator_v1_2.test | RUN | 0.205775 | 0.594066 | 0.682923 | 0.001612 | 0.001615 | 0.001505 |
| test_time_generator_v1_3.test | RUN | 0.225522 | 0.609785 | 0.761151 | 0.003577 | 0.003740 | 0.004204 |
| test_time_generator_v6.test | RUN | 0.211152 | 0.634810 | 0.735207 | 0.001741 | 0.001575 | 0.001712 |
| test_time_generator_v6_2.test | RUN | 0.205436 | 0.597354 | 0.699820 | 0.001494 | 0.001533 | 0.001372 |
| test_time_generator_v6_3.test | RUN | 0.226047 | 0.622242 | 0.763463 | 0.004666 | 0.003432 | 0.003652 |
| test_time_generator_v7.test | RUN | 0.200614 | 0.620842 | 0.698268 | 0.001360 | 0.001492 | 0.001464 |
| test_time_generator_v7_2.test | RUN | 0.185434 | 0.549345 | 0.634763 | 0.001221 | 0.001357 | 0.001266 |
| test_time_generator_v7_3.test | RUN | 0.188485 | 0.713876 | 0.657525 | 0.002634 | 0.002683 | 0.002539 |
| test_serialization.test | RUN | 0.331582 | 1.071318 | 1.209018 | 0.001452 | 0.001267 | 0.001313 |
| test_tagging.test | RUN | 0.193078 | 0.669481 | 0.655537 | 0.001498 | 0.001251 | 0.001226 |
| test_uuid_class.test | RUN | 0.198775 | 0.597404 | 0.691849 | 0.001152 | 0.001239 | 0.001251 |
| test_uuid_in_map.test | RUN | 0.216965 | 0.684872 | 0.761164 | 0.001235 | 0.001153 | 0.001266 |
| test_hash.test | RUN | 0.218681 | 0.613602 | 0.696031 | 0.001393 | 0.001252 | 0.001204 |
| test_hash_value.test | RUN | 0.159406 | 0.436613 | 0.522113 | 0.004383 | 0.004094 | 0.004110 |
| test_std_unordered.test | RUN | 0.206305 | 0.698394 | 0.713739 | 0.001233 | 0.001336 | 0.001414 |
| test_boost_unordered.test | RUN | 0.293330 | 0.893546 | 0.930547 | 0.001162 | 0.001328 | 0.001063 |
| test_detail_md5.test | RUN | 0.137708 | 0.435503 | 0.507417 | 0.001336 | 0.001221 | 0.001250 |
| test_detail_sha1.test | RUN | 0.132266 | 0.561151 | 0.467450 | 0.007770 | 0.008166 | 0.006984 |
| test_detail_endian.test | RUN | 0.102062 | 0.312372 | 0.343609 | 0.001279 | 0.001341 | 0.001179 |
| test_detail_chacha20.test | RUN | 0.113869 | 0.394130 | 0.362185 | 0.001280 | 0.001154 | 0.001129 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.095217 | 0.212013 | 0.284311 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.096080 | 0.217337 | 0.276373 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.166039 | 0.431786 | 0.511173 | 0.001272 | 0.001205 | 0.001185 |
| test_bench_random.test | RUN | 0.185528 | 0.564437 | 0.679320 | 0.016208 | 0.016270 | 0.016285 |
| test_entropy_error.test | RUN | 0.091783 | 0.255414 | 0.312943 | 0.001284 | 0.001313 | 0.001139 |
| test_detail_random_provider.test | RUN | 0.178834 | 0.448288 | 0.589815 | 0.001230 | 0.001182 | 0.001206 |
| test_constants.test | RUN | 0.137035 | 0.411147 | 0.481306 | 0.001165 | 0.001317 | 0.001109 |
| test_uuid_cx.test | COMPILE | 0.079932 | 0.187229 | 0.242446 | — | — | — |
| test_uuid_cx2.test | RUN | 0.151245 | 0.476254 | 0.523935 | 0.001365 | 0.001182 | 0.001338 |
| test_uuid_cx3.test | RUN | 0.134713 | 0.369610 | 0.462750 | 0.001031 | 0.001026 | 0.000994 |
| test_uuid_cx3_no_simd.test | RUN | 0.126700 | 0.344236 | 0.412837 | 0.001308 | 0.001192 | 0.001117 |
| test_hash_value_cx.test | RUN | 0.123840 | 0.324969 | 0.403699 | 0.001116 | 0.001160 | 0.001123 |
| test_string_generator_cx.test | RUN | 0.141350 | 0.415454 | 0.477044 | 0.001213 | 0.001255 | 0.001133 |
| test_string_generator_cx2.test | RUN | 0.194249 | 0.511669 | 0.542206 | 0.001243 | 0.001208 | 0.001176 |
| test_constants_cx.test | RUN | 0.121251 | 0.282004 | 0.380352 | 0.001292 | 0.001330 | 0.001124 |
| test_from_chars_cx.test | RUN | 0.158503 | 0.546925 | 0.508488 | 0.001288 | 0.001256 | 0.001110 |
| test_from_chars_cx2.test | RUN | 0.161572 | 0.688619 | 0.563652 | 0.001248 | 0.001175 | 0.001281 |
| test_to_chars_cx.test | RUN | 0.162998 | 0.639532 | 0.614141 | 0.001358 | 0.001321 | 0.001128 |
| test_uuid_from_string_cx.test | RUN | 0.172947 | 0.636209 | 0.589509 | 0.000902 | 0.000854 | 0.000838 |
| quick.test | RUN | 0.180839 | 0.490836 | 0.550862 | 0.000881 | 0.000812 | 0.000832 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.011× | 1.007×, 1.015× | 1.003× |
| clang | 1.002× | 0.994×, 1.009× | 0.997× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52910826791).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.000794s | 0.000795s | 0.000748s | byte equality observed |
| test_alignment.test | 10 | 0.000783s | 0.000806s | 0.000784s | byte equality observed |
| test_alignment_2.test | 10 | 0.000789s | 0.000805s | 0.000771s | byte equality observed |
| test_attribute_packed.test | 10 | 0.000730s | 0.000726s | 0.000731s | byte equality observed |
| test_bench_random.test | 2 | 0.015623s | 0.015650s | 0.015674s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.000793s | 0.000771s | 0.000772s | byte equality observed |
| test_comparison.test | 10 | 0.000736s | 0.000729s | 0.000717s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.000816s | 0.000774s | 0.000784s | byte equality observed |
| test_constants.test | 10 | 0.000814s | 0.000805s | 0.000777s | byte equality observed |
| test_constants_cx.test | 10 | 0.000787s | 0.000792s | 0.000765s | byte equality observed |
| test_data.test | 10 | 0.000757s | 0.000799s | 0.000763s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.000789s | 0.000794s | 0.000775s | byte equality observed |
| test_detail_endian.test | 10 | 0.000797s | 0.000798s | 0.000791s | byte equality observed |
| test_detail_md5.test | 10 | 0.000823s | 0.000798s | 0.000813s | byte equality observed |
| test_detail_random_provider.test | 10 | 0.000822s | 0.000794s | 0.000775s | byte equality observed |
| test_detail_sha1.test | 4 | 0.005322s | 0.006399s | 0.005609s | byte equality observed |
| test_entropy_error.test | 10 | 0.000724s | 0.000738s | 0.000720s | byte equality observed |
| test_from_chars.test | 10 | 0.000739s | 0.000731s | 0.000737s | byte equality observed |
| test_from_chars_2.test | 10 | 0.000778s | 0.000753s | 0.000808s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.000803s | 0.000762s | 0.000788s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.000792s | 0.000779s | 0.000770s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.000794s | 0.000767s | 0.000776s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.000799s | 0.000830s | 0.000782s | byte equality observed |
| test_hash.test | 7 | 0.000823s | 0.000824s | 0.000781s | byte equality observed |
| test_hash_value.test | 6 | 0.003237s | 0.003158s | 0.003070s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.000742s | 0.000726s | 0.000747s | byte equality observed |
| test_include1.test | 10 | 0.000351s | 0.000344s | 0.000728s | byte equality observed |
| test_io.test | 10 | 0.000817s | 0.000828s | 0.000826s | byte equality observed |
| test_io_2.test | 10 | 0.000856s | 0.000859s | 0.000849s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.000875s | 0.000873s | 0.000864s | byte equality observed |
| test_io_no_simd.test | 10 | 0.000851s | 0.000851s | 0.000831s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.000808s | 0.000772s | 0.000768s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.000815s | 0.000798s | 0.000777s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.000839s | 0.000846s | 0.000791s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.000831s | 0.000836s | 0.000798s | byte equality observed |
| test_namespaces.test | 10 | 0.000823s | 0.000835s | 0.000783s | byte equality observed |
| test_nil_generator.test | 10 | 0.000806s | 0.000783s | 0.000799s | byte equality observed |
| test_pragma_pack.test | 10 | 0.000765s | 0.000783s | 0.000746s | byte equality observed |
| test_random_generator.test | 5 | 0.003667s | 0.003664s | 0.003659s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.000764s | 0.000747s | 0.000735s | byte equality observed |
| test_serialization.test | 10 | 0.000866s | 0.000836s | 0.000846s | byte equality observed |
| test_std_unordered.test | 10 | 0.000834s | 0.000827s | 0.000875s | byte equality observed |
| test_string_generator.test | 10 | 0.000854s | 0.000865s | 0.000872s | byte equality observed |
| test_string_generator_2.test | 10 | 0.000822s | 0.000819s | 0.000815s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.000803s | 0.000804s | 0.000762s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.000792s | 0.000793s | 0.000791s | byte equality observed |
| test_tagging.test | 10 | 0.000812s | 0.000791s | 0.000828s | byte equality observed |
| test_time_generator.test | 10 | 0.000827s | 0.000794s | 0.000826s | byte equality observed |
| test_time_generator_v1.test | 10 | 0.001129s | 0.001223s | 0.001219s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.001004s | 0.001019s | 0.001036s | byte equality observed |
| test_time_generator_v1_3.test | 5 | 0.004736s | 0.004299s | 0.004458s | byte equality observed |
| test_time_generator_v6.test | 10 | 0.001148s | 0.001226s | 0.001242s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.001001s | 0.001038s | 0.001041s | byte equality observed |
| test_time_generator_v6_3.test | 4 | 0.004339s | 0.004635s | 0.004389s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.000980s | 0.001016s | 0.001015s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.000842s | 0.000857s | 0.000839s | byte equality observed |
| test_time_generator_v7_3.test | 8 | 0.002272s | 0.002278s | 0.002262s | byte equality observed |
| test_to_chars.test | 10 | 0.000795s | 0.000790s | 0.000791s | byte equality observed |
| test_to_chars_2.test | 10 | 0.000765s | 0.000806s | 0.000797s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.000823s | 0.000805s | 0.000812s | byte equality observed |
| test_to_chars_3.test | 10 | 0.000792s | 0.000805s | 0.000804s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.000801s | 0.000808s | 0.000808s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.000846s | 0.000869s | 0.000837s | byte equality observed |
| test_uuid.test | 10 | 0.000786s | 0.000778s | 0.000827s | byte equality observed |
| test_uuid_2.test | 10 | 0.000789s | 0.000815s | 0.000771s | byte equality observed |
| test_uuid_3.test | 10 | 0.000781s | 0.000788s | 0.000792s | byte equality observed |
| test_uuid_class.test | 10 | 0.000817s | 0.000789s | 0.000824s | byte equality observed |
| test_uuid_clock.test | 10 | 0.000778s | 0.000784s | 0.000781s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.000782s | 0.000812s | 0.000762s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.000783s | 0.000837s | 0.000770s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.000759s | 0.000814s | 0.000811s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.000802s | 0.000794s | 0.000780s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.000937s | 0.000935s | 0.000944s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.000867s | 0.000822s | 0.000867s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.000804s | 0.000783s | 0.000765s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.000813s | 0.000789s | 0.000792s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.000789s | 0.000771s | 0.000773s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52910826791).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
