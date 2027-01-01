# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 0.994777 | 4.855083 | 4.680527 | 0.002740 | 0.002108 | 0.002940 |
| basic_parser.test | RUN | 5.880301 | 133.564150 | 85.405524 | 0.441102 | 0.198778 | 0.426214 |
| conversion.test | RUN | 0.715565 | 1.845609 | 2.431097 | 0.001664 | 0.001830 | 0.001806 |
| doc_background.test | RUN | 0.688867 | 1.860317 | 2.404100 | 0.002002 | 0.001854 | 0.001726 |
| doc_forward_conversion.test | RUN | 0.704088 | 2.132727 | 2.637260 | 0.001792 | 0.001726 | 0.001739 |
| doc_parsing.test | RUN | 0.709550 | 1.968604 | 2.478117 | 0.002021 | 0.001826 | 0.001928 |
| doc_quick_look.test | RUN | 0.914782 | 2.451855 | 3.372559 | 0.001852 | 0.001693 | 0.001862 |
| doc_serializing.test | RUN | 0.643306 | 1.735365 | 2.292172 | 0.001848 | 0.001767 | 0.001910 |
| doc_storage_ptr.test | RUN | 0.648284 | 1.797367 | 2.289049 | 0.001642 | 0.001770 | 0.001962 |
| doc_uses_allocator.test | RUN | 0.642419 | 1.811121 | 2.256673 | 0.001965 | 0.001742 | 0.001818 |
| doc_using_numbers.test | RUN | 0.706129 | 1.783622 | 2.519455 | 0.001911 | 0.001763 | 0.001906 |
| double.test | RUN | 0.760497 | 2.970460 | 3.033147 | 1.348511 | 1.285956 | 1.411399 |
| error.test | RUN | 0.539445 | 1.696183 | 1.692797 | 0.001898 | 0.001667 | 0.001926 |
| fwd.test | RUN | 0.628339 | 1.750509 | 2.065738 | 0.001801 | 0.001941 | 0.001840 |
| json.test | RUN | 0.671522 | 2.029720 | 2.692276 | 0.001864 | 0.002900 | 0.001917 |
| kind.test | RUN | 0.517017 | 1.614181 | 1.787044 | 0.001816 | 0.002024 | 0.001755 |
| memory_resource.test | RUN | 0.691169 | 2.067536 | 2.412639 | 0.001926 | 0.002025 | 0.001986 |
| monotonic_resource.test | RUN | 0.649332 | 1.977610 | 2.132108 | 0.002399 | 0.002413 | 0.002377 |
| natvis.test | RUN | 0.659494 | 1.948294 | 2.397258 | 0.001956 | 0.001722 | 0.002029 |
| null_resource.test | RUN | 0.545813 | 1.575424 | 1.687192 | 0.001978 | 0.002058 | 0.002131 |
| object.test | RUN | 1.096554 | 5.802600 | 5.864753 | 0.007039 | 0.005542 | 0.006600 |
| parse.test | RUN | 0.730880 | 2.974271 | 2.681169 | 0.002261 | 0.002584 | 0.002670 |
| parser.test | RUN | 0.697097 | 2.531262 | 2.259100 | 0.002062 | 0.002279 | 0.002068 |
| pilfer.test | RUN | 0.346728 | 1.160797 | 0.992014 | 0.001868 | 0.001796 | 0.001672 |
| pointer.test | RUN | 0.783025 | 3.452933 | 3.164417 | 0.002174 | 0.002254 | 0.002201 |
| result_for.test | RUN | 0.658881 | 2.029734 | 2.245904 | 0.001723 | 0.001996 | 0.001890 |
| serialize.test | RUN | 0.657156 | 2.123644 | 2.438571 | 0.001906 | 0.002029 | 0.002060 |
| serializer.test | RUN | 1.043181 | 6.015905 | 4.992341 | 0.002979 | 0.003039 | 0.002982 |
| snippets.test | RUN | 1.714554 | 8.569112 | 8.305253 | 0.002188 | 0.002344 | 0.002264 |
| static_resource.test | RUN | 0.651151 | 1.873358 | 2.075545 | 0.002134 | 0.001878 | 0.001740 |
| storage_ptr.test | RUN | 0.680055 | 1.934756 | 2.283732 | 0.001828 | 0.002074 | 0.001792 |
| stream_parser.test | RUN | 0.848576 | 3.523461 | 3.184836 | 0.092083 | 0.098797 | 0.090035 |
| string.test | RUN | 1.397036 | 8.810529 | 8.264927 | 0.003054 | 0.002466 | 0.002551 |
| string_view.test | RUN | 0.404983 | 1.228467 | 1.338761 | 0.001878 | 0.001885 | 0.001834 |
| value.test | RUN | 1.375099 | 9.871804 | 6.188816 | 0.003524 | 0.003585 | 0.003596 |
| value_from.test | RUN | 1.306641 | 5.784875 | 6.220683 | 0.002718 | 0.002166 | 0.002211 |
| value_stack.test | RUN | 0.627949 | 1.756352 | 1.930695 | 0.001891 | 0.002028 | 0.001728 |
| value_to.test | RUN | 3.014164 | 17.910761 | 15.255043 | 0.003297 | 0.003276 | 0.002792 |
| value_ref.test | RUN | 0.737771 | 2.701833 | 2.487052 | 0.001978 | 0.002075 | 0.001918 |
| utf8.test | RUN | 0.539745 | 1.751288 | 1.579859 | 0.001980 | 0.001879 | 0.001842 |
| visit.test | RUN | 0.728759 | 2.785295 | 2.646569 | 0.001954 | 0.002127 | 0.001754 |
| d2s_intrinsics_test.test | RUN | 0.530364 | 1.537083 | 1.779378 | 0.001878 | 0.001782 | 0.001716 |
| d2s_table_test.test | RUN | 0.544362 | 1.832116 | 1.758684 | 0.001896 | 0.002000 | 0.001747 |
| d2s_test.test | RUN | 0.599515 | 2.259905 | 2.177106 | 0.002078 | 0.001928 | 0.001933 |
| parse_into.test | RUN | 19.626614 | 158.505532 | 94.259739 | 0.003220 | 0.003168 | 0.002795 |
| limits.test | RUN | 2.191050 | 12.312227 | 10.946027 | 0.002202 | 0.002174 | 0.002224 |
| header_only.test | RUN | 1.413285 | 9.868953 | 6.825192 | 0.001837 | 0.001826 | 0.001829 |
| no_exceptions.test | RUN | 2.125974 | 10.603381 | 9.660831 | 0.001965 | 0.001770 | 0.001699 |
| intrusive_macros.test | RUN | 1.740298 | 10.776374 | 7.501632 | 0.001804 | 0.001784 | 0.001926 |
| _gdb-printers.test | RUN | 0.314811 | 0.694667 | 0.939471 | 0.190647 | 0.284065 | 0.283985 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.901×† | 0.868×, 0.933× | 1.011× |
| clang | 1.127× | 1.110×, 1.143× | 1.005× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53202787784).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 10 | 0.001751s | 0.001630s | 0.001638s | byte equality observed |
| basic_parser.test | 1 | 0.293422s | 0.208643s | 0.451098s | native test oracle; output varies |
| conversion.test | 10 | 0.001038s | 0.001011s | 0.001005s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.001014s | 0.001010s | 0.000985s | byte equality observed |
| d2s_table_test.test | 10 | 0.001024s | 0.001050s | 0.000990s | byte equality observed |
| d2s_test.test | 10 | 0.001125s | 0.001125s | 0.001048s | byte equality observed |
| doc_background.test | 10 | 0.001061s | 0.000995s | 0.001053s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.001099s | 0.001055s | 0.001053s | byte equality observed |
| doc_parsing.test | 10 | 0.001093s | 0.001047s | 0.001038s | byte equality observed |
| doc_quick_look.test | 10 | 0.001074s | 0.001057s | 0.001008s | byte equality observed |
| doc_serializing.test | 10 | 0.001059s | 0.001061s | 0.000976s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.001039s | 0.001044s | 0.001012s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.001050s | 0.001008s | 0.000998s | byte equality observed |
| doc_using_numbers.test | 10 | 0.001041s | 0.001021s | 0.000983s | byte equality observed |
| double.test | 1 | 0.863846s | 0.826027s | 0.872560s | native test oracle; output varies |
| error.test | 10 | 0.001184s | 0.001173s | 0.001169s | byte equality observed |
| fwd.test | 10 | 0.001033s | 0.001043s | 0.001009s | byte equality observed |
| header_only.test | 10 | 0.000980s | 0.001069s | 0.000979s | byte equality observed |
| intrusive_macros.test | 10 | 0.001061s | 0.001101s | 0.001011s | byte equality observed |
| json.test | 10 | 0.001014s | 0.001031s | 0.001017s | byte equality observed |
| kind.test | 10 | 0.001039s | 0.001054s | 0.001015s | byte equality observed |
| limits.test | 10 | 0.001237s | 0.001238s | 0.001191s | byte equality observed |
| memory_resource.test | 10 | 0.001039s | 0.001075s | 0.001030s | byte equality observed |
| monotonic_resource.test | 10 | 0.001482s | 0.001354s | 0.001402s | byte equality observed |
| natvis.test | 10 | 0.001078s | 0.001039s | 0.001040s | byte equality observed |
| no_exceptions.test | 10 | 0.001090s | 0.001034s | 0.001003s | byte equality observed |
| null_resource.test | 10 | 0.001091s | 0.001052s | 0.001041s | byte equality observed |
| object.test | 5 | 0.004227s | 0.003267s | 0.003852s | native test oracle; output varies |
| parse.test | 10 | 0.001580s | 0.001468s | 0.001478s | byte equality observed |
| parse_into.test | 7 | 0.002425s | 0.002476s | 0.002257s | native test oracle; output varies |
| parser.test | 10 | 0.001165s | 0.001149s | 0.001132s | byte equality observed |
| pilfer.test | 10 | 0.001007s | 0.000999s | 0.000960s | byte equality observed |
| pointer.test | 10 | 0.001217s | 0.001280s | 0.001158s | byte equality observed |
| result_for.test | 10 | 0.000990s | 0.001015s | 0.001008s | byte equality observed |
| serialize.test | 10 | 0.001067s | 0.001116s | 0.001025s | byte equality observed |
| serializer.test | 10 | 0.001691s | 0.001814s | 0.001646s | native test oracle; output varies |
| snippets.test | 10 | 0.001215s | 0.001234s | 0.001167s | byte equality observed |
| static_resource.test | 10 | 0.001096s | 0.001116s | 0.001116s | byte equality observed |
| storage_ptr.test | 10 | 0.001087s | 0.001068s | 0.001049s | byte equality observed |
| stream_parser.test | 1 | 0.052275s | 0.065490s | 0.046978s | native test oracle; output varies |
| string.test | 9 | 0.001792s | 0.001638s | 0.001822s | native test oracle; output varies |
| string_view.test | 10 | 0.001046s | 0.001042s | 0.001018s | byte equality observed |
| utf8.test | 10 | 0.001045s | 0.001008s | 0.000996s | byte equality observed |
| value.test | 8 | 0.002210s | 0.001966s | 0.002421s | native test oracle; output varies |
| value_from.test | 10 | 0.001229s | 0.001196s | 0.001209s | byte equality observed |
| value_ref.test | 10 | 0.001075s | 0.001075s | 0.001065s | byte equality observed |
| value_stack.test | 10 | 0.001067s | 0.001085s | 0.001032s | byte equality observed |
| value_to.test | 9 | 0.001878s | 0.001790s | 0.001822s | native test oracle; output varies |
| visit.test | 10 | 0.001066s | 0.001089s | 0.001017s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53202787784).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
