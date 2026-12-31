# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 1.240399 | 6.821501 | 6.602354 | 0.003479 | 0.002832 | 0.003548 |
| basic_parser.test | RUN | 7.867712 | 152.961780 | 100.018633 | 0.691276 | 0.274983 | 1.106270 |
| conversion.test | RUN | 0.918813 | 2.528716 | 3.405154 | 0.001849 | 0.002364 | 0.001980 |
| doc_background.test | RUN | 0.933660 | 2.580821 | 3.449441 | 0.002151 | 0.002364 | 0.001984 |
| doc_forward_conversion.test | RUN | 0.914099 | 3.033587 | 3.853558 | 0.002200 | 0.002084 | 0.002172 |
| doc_parsing.test | RUN | 0.943566 | 2.793755 | 3.595186 | 0.002137 | 0.002100 | 0.002121 |
| doc_quick_look.test | RUN | 1.205183 | 3.421498 | 4.803750 | 0.002084 | 0.001978 | 0.001781 |
| doc_serializing.test | RUN | 0.872973 | 2.494578 | 3.341200 | 0.002143 | 0.002146 | 0.001986 |
| doc_storage_ptr.test | RUN | 0.850434 | 2.580454 | 3.309065 | 0.001814 | 0.002154 | 0.001982 |
| doc_uses_allocator.test | RUN | 0.838671 | 2.457922 | 3.331134 | 0.002194 | 0.002253 | 0.002072 |
| doc_using_numbers.test | RUN | 0.943935 | 2.631894 | 3.682389 | 0.001976 | 0.002040 | 0.001966 |
| double.test | RUN | 1.021159 | 4.212754 | 4.400514 | 2.001286 | 1.923094 | 2.123803 |
| error.test | RUN | 0.714109 | 2.365770 | 2.730729 | 0.002134 | 0.002159 | 0.001871 |
| fwd.test | RUN | 0.832073 | 2.388801 | 2.997071 | 0.002038 | 0.002113 | 0.001813 |
| json.test | RUN | 0.902103 | 2.761236 | 3.946945 | 0.001940 | 0.002376 | 0.001891 |
| kind.test | RUN | 0.651540 | 2.255351 | 2.572940 | 0.002026 | 0.002102 | 0.001824 |
| memory_resource.test | RUN | 0.948059 | 2.972389 | 3.689609 | 0.002026 | 0.002344 | 0.002101 |
| monotonic_resource.test | RUN | 0.793560 | 2.656035 | 3.184438 | 0.003049 | 0.003040 | 0.003135 |
| natvis.test | RUN | 0.873031 | 2.676492 | 3.293296 | 0.002146 | 0.002354 | 0.002004 |
| null_resource.test | RUN | 0.721481 | 2.133117 | 2.816151 | 0.002209 | 0.002365 | 0.002311 |
| object.test | RUN | 1.500272 | 7.811907 | 7.119700 | 0.009950 | 0.007943 | 0.007643 |
| parse.test | RUN | 0.946202 | 4.051502 | 4.143022 | 0.002768 | 0.003165 | 0.003080 |
| parser.test | RUN | 0.900050 | 3.469860 | 3.840794 | 0.002378 | 0.002438 | 0.002462 |
| pilfer.test | RUN | 0.476941 | 1.521775 | 1.546098 | 0.001972 | 0.002308 | 0.002026 |
| pointer.test | RUN | 1.042361 | 4.630650 | 4.988797 | 0.002991 | 0.002578 | 0.002496 |
| result_for.test | RUN | 0.874144 | 2.824887 | 3.300093 | 0.002005 | 0.002254 | 0.002178 |
| serialize.test | RUN | 0.866521 | 2.849719 | 3.414144 | 0.002193 | 0.002181 | 0.002351 |
| serializer.test | RUN | 1.364319 | 8.287180 | 7.756751 | 0.003522 | 0.003725 | 0.003507 |
| snippets.test | RUN | 2.211426 | 10.552006 | 10.986687 | 0.002266 | 0.002701 | 0.002281 |
| static_resource.test | RUN | 0.851805 | 2.548564 | 3.246233 | 0.002133 | 0.002325 | 0.001894 |
| storage_ptr.test | RUN | 0.876677 | 2.812542 | 3.213188 | 0.002038 | 0.002338 | 0.002228 |
| stream_parser.test | RUN | 1.055085 | 5.009730 | 4.590447 | 0.132911 | 0.164317 | 0.129324 |
| string.test | RUN | 1.834837 | 11.905823 | 10.135856 | 0.003654 | 0.003073 | 0.003609 |
| string_view.test | RUN | 0.515359 | 1.488793 | 2.075365 | 0.001896 | 0.002080 | 0.002066 |
| value.test | RUN | 1.888093 | 12.909687 | 10.306253 | 0.004830 | 0.003822 | 0.005544 |
| value_from.test | RUN | 1.709472 | 7.369859 | 8.254126 | 0.002522 | 0.002385 | 0.002527 |
| value_stack.test | RUN | 0.843432 | 2.504424 | 3.069278 | 0.001914 | 0.002338 | 0.002180 |
| value_to.test | RUN | 3.873644 | 23.868565 | 19.329391 | 0.003667 | 0.004076 | 0.003801 |
| value_ref.test | RUN | 0.958355 | 3.228670 | 4.196920 | 0.002252 | 0.002400 | 0.002199 |
| utf8.test | RUN | 0.729722 | 2.327940 | 2.797424 | 0.002140 | 0.002377 | 0.001986 |
| visit.test | RUN | 0.945265 | 3.932981 | 3.960332 | 0.001897 | 0.002484 | 0.002336 |
| d2s_intrinsics_test.test | RUN | 0.692818 | 2.251401 | 2.765020 | 0.002087 | 0.002231 | 0.002167 |
| d2s_table_test.test | RUN | 0.712815 | 2.458771 | 2.884441 | 0.002112 | 0.002286 | 0.002155 |
| d2s_test.test | RUN | 0.780075 | 2.944690 | 3.170228 | 0.002075 | 0.002386 | 0.002156 |
| parse_into.test | RUN | 23.414618 | 181.643335 | 119.910331 | 0.003227 | 0.003003 | 0.003054 |
| limits.test | RUN | 2.938733 | 17.279342 | 14.085575 | 0.002357 | 0.002559 | 0.002514 |
| header_only.test | RUN | 1.808656 | 12.408863 | 9.611846 | 0.002250 | 0.002214 | 0.002020 |
| no_exceptions.test | RUN | 2.695470 | 15.259135 | 13.678771 | 0.002064 | 0.002052 | 0.001826 |
| intrusive_macros.test | RUN | 2.204662 | 14.361824 | 11.502524 | 0.002018 | 0.002356 | 0.002123 |
| _gdb-printers.test | RUN | 0.407848 | 1.048637 | 1.507871 | 0.235570 | 0.278659 | 0.266573 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.911× | 0.909×, 0.913× | 1.013× |
| clang | 1.095× | 1.100×, 1.089× | 1.006× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52942221194).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 8 | 0.002109s | 0.001854s | 0.002000s | native test oracle; output varies |
| basic_parser.test | 1 | 0.406597s | 0.300822s | 0.650893s | native test oracle; output varies |
| conversion.test | 10 | 0.001118s | 0.001121s | 0.001099s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.001102s | 0.001109s | 0.001105s | byte equality observed |
| d2s_table_test.test | 10 | 0.001130s | 0.001128s | 0.001128s | byte equality observed |
| d2s_test.test | 10 | 0.001199s | 0.001207s | 0.001165s | byte equality observed |
| doc_background.test | 10 | 0.001144s | 0.001118s | 0.001126s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.001153s | 0.001176s | 0.001162s | byte equality observed |
| doc_parsing.test | 10 | 0.001182s | 0.001177s | 0.001172s | byte equality observed |
| doc_quick_look.test | 10 | 0.001179s | 0.001144s | 0.001138s | byte equality observed |
| doc_serializing.test | 10 | 0.001155s | 0.001123s | 0.001139s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.001154s | 0.001156s | 0.001149s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.001154s | 0.001115s | 0.001142s | byte equality observed |
| doc_using_numbers.test | 10 | 0.001167s | 0.001123s | 0.001115s | byte equality observed |
| double.test | 1 | 1.222026s | 1.178885s | 1.176063s | native test oracle; output varies |
| error.test | 10 | 0.001201s | 0.001200s | 0.001240s | byte equality observed |
| fwd.test | 10 | 0.001127s | 0.001141s | 0.001142s | byte equality observed |
| header_only.test | 10 | 0.001112s | 0.001127s | 0.001127s | byte equality observed |
| intrusive_macros.test | 10 | 0.001174s | 0.001197s | 0.001165s | byte equality observed |
| json.test | 10 | 0.001148s | 0.001165s | 0.001165s | byte equality observed |
| kind.test | 10 | 0.001155s | 0.001182s | 0.001197s | byte equality observed |
| limits.test | 10 | 0.001362s | 0.001360s | 0.001351s | byte equality observed |
| memory_resource.test | 10 | 0.001153s | 0.001163s | 0.001164s | byte equality observed |
| monotonic_resource.test | 10 | 0.001609s | 0.001542s | 0.001728s | byte equality observed |
| natvis.test | 10 | 0.001160s | 0.001185s | 0.001172s | byte equality observed |
| no_exceptions.test | 10 | 0.001169s | 0.001166s | 0.001158s | byte equality observed |
| null_resource.test | 10 | 0.001188s | 0.001180s | 0.001201s | byte equality observed |
| object.test | 3 | 0.005148s | 0.003966s | 0.004814s | native test oracle; output varies |
| parse.test | 10 | 0.001635s | 0.001614s | 0.001626s | byte equality observed |
| parse_into.test | 6 | 0.002647s | 0.002535s | 0.002442s | native test oracle; output varies |
| parser.test | 10 | 0.001303s | 0.001285s | 0.001299s | byte equality observed |
| pilfer.test | 10 | 0.001150s | 0.001114s | 0.001160s | byte equality observed |
| pointer.test | 10 | 0.001372s | 0.001321s | 0.001359s | byte equality observed |
| result_for.test | 10 | 0.001157s | 0.001112s | 0.001146s | byte equality observed |
| serialize.test | 10 | 0.001196s | 0.001175s | 0.001198s | byte equality observed |
| serializer.test | 9 | 0.001960s | 0.001922s | 0.001923s | native test oracle; output varies |
| snippets.test | 10 | 0.001374s | 0.001337s | 0.001355s | byte equality observed |
| static_resource.test | 10 | 0.001245s | 0.001194s | 0.001207s | byte equality observed |
| storage_ptr.test | 10 | 0.001213s | 0.001170s | 0.001194s | byte equality observed |
| stream_parser.test | 1 | 0.081892s | 0.077307s | 0.056861s | native test oracle; output varies |
| string.test | 7 | 0.001945s | 0.001666s | 0.001950s | native test oracle; output varies |
| string_view.test | 10 | 0.001147s | 0.001127s | 0.001148s | byte equality observed |
| utf8.test | 10 | 0.001147s | 0.001113s | 0.001139s | byte equality observed |
| value.test | 6 | 0.002559s | 0.002316s | 0.002887s | native test oracle; output varies |
| value_from.test | 10 | 0.001345s | 0.001322s | 0.001344s | byte equality observed |
| value_ref.test | 10 | 0.001213s | 0.001218s | 0.001207s | byte equality observed |
| value_stack.test | 10 | 0.001191s | 0.001183s | 0.001196s | byte equality observed |
| value_to.test | 9 | 0.002081s | 0.002118s | 0.002159s | native test oracle; output varies |
| visit.test | 10 | 0.001172s | 0.001169s | 0.001191s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52942221194).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
