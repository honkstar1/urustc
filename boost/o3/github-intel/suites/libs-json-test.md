# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 0.788305 | 4.347792 | 3.687759 | 0.002176 | 0.001921 | 0.002042 |
| basic_parser.test | RUN | 6.121127 | 107.516569 | 63.508357 | 0.351256 | 0.181837 | 0.590894 |
| conversion.test | RUN | 0.526230 | 1.567287 | 1.807656 | 0.001494 | 0.001253 | 0.001399 |
| doc_background.test | RUN | 0.527815 | 1.557546 | 1.778845 | 0.001212 | 0.001216 | 0.001354 |
| doc_forward_conversion.test | RUN | 0.572007 | 1.853196 | 2.028012 | 0.001265 | 0.001313 | 0.001374 |
| doc_parsing.test | RUN | 0.585835 | 1.721398 | 1.886005 | 0.002139 | 0.001178 | 0.001362 |
| doc_quick_look.test | RUN | 0.738765 | 2.102763 | 2.526479 | 0.001326 | 0.001196 | 0.001294 |
| doc_serializing.test | RUN | 0.536503 | 1.527234 | 1.694643 | 0.001442 | 0.001424 | 0.001220 |
| doc_storage_ptr.test | RUN | 0.505311 | 1.580223 | 1.732892 | 0.001516 | 0.001380 | 0.001294 |
| doc_uses_allocator.test | RUN | 0.554084 | 1.542636 | 1.722124 | 0.001394 | 0.001384 | 0.001179 |
| doc_using_numbers.test | RUN | 0.567245 | 1.601517 | 1.884895 | 0.001480 | 0.001264 | 0.001313 |
| double.test | RUN | 0.638838 | 2.725160 | 2.139405 | 1.272311 | 1.146825 | 1.292797 |
| error.test | RUN | 0.455874 | 1.551416 | 1.425291 | 0.001620 | 0.001328 | 0.001271 |
| fwd.test | RUN | 0.489330 | 1.575768 | 1.663700 | 0.001487 | 0.001437 | 0.001206 |
| json.test | RUN | 0.491288 | 1.833481 | 1.993459 | 0.001157 | 0.001455 | 0.001266 |
| kind.test | RUN | 0.428192 | 1.393629 | 1.414085 | 0.001419 | 0.001385 | 0.001448 |
| memory_resource.test | RUN | 0.538110 | 1.844111 | 1.883932 | 0.001371 | 0.001311 | 0.001303 |
| monotonic_resource.test | RUN | 0.521183 | 1.764251 | 1.794063 | 0.001908 | 0.002046 | 0.001904 |
| natvis.test | RUN | 0.514565 | 1.667282 | 1.805950 | 0.001234 | 0.001523 | 0.001455 |
| null_resource.test | RUN | 0.424082 | 1.369066 | 1.415489 | 0.001491 | 0.001355 | 0.001609 |
| object.test | RUN | 0.932467 | 5.094506 | 4.259382 | 0.005341 | 0.004328 | 0.005325 |
| parse.test | RUN | 0.528806 | 2.551606 | 2.119888 | 0.001786 | 0.001949 | 0.002156 |
| parser.test | RUN | 0.549525 | 2.146411 | 1.993989 | 0.001546 | 0.001502 | 0.001588 |
| pilfer.test | RUN | 0.283808 | 0.970747 | 0.953349 | 0.001186 | 0.001383 | 0.001288 |
| pointer.test | RUN | 0.644625 | 2.946717 | 2.475789 | 0.001510 | 0.001726 | 0.001754 |
| result_for.test | RUN | 0.524365 | 1.741735 | 1.889342 | 0.001257 | 0.001392 | 0.001435 |
| serialize.test | RUN | 0.525018 | 1.805029 | 1.810243 | 0.001397 | 0.001479 | 0.001284 |
| serializer.test | RUN | 0.873696 | 5.230137 | 4.256727 | 0.002030 | 0.002328 | 0.002408 |
| snippets.test | RUN | 1.485283 | 7.622719 | 6.137989 | 0.001582 | 0.001612 | 0.001728 |
| static_resource.test | RUN | 0.507860 | 1.577802 | 1.763514 | 0.001321 | 0.001397 | 0.001553 |
| storage_ptr.test | RUN | 0.532279 | 1.741066 | 1.853930 | 0.001493 | 0.001486 | 0.001525 |
| stream_parser.test | RUN | 0.680807 | 3.262040 | 2.632012 | 0.076634 | 0.073876 | 0.072578 |
| string.test | RUN | 1.253290 | 8.353162 | 6.742203 | 0.002280 | 0.001823 | 0.002152 |
| string_view.test | RUN | 0.308468 | 1.026596 | 1.005536 | 0.001316 | 0.001382 | 0.001354 |
| value.test | RUN | 1.218155 | 8.949338 | 5.588016 | 0.002792 | 0.002444 | 0.003272 |
| value_from.test | RUN | 1.083549 | 5.240645 | 4.868441 | 0.001594 | 0.001709 | 0.001528 |
| value_stack.test | RUN | 0.525440 | 1.577531 | 1.698128 | 0.001168 | 0.001502 | 0.001314 |
| value_to.test | RUN | 2.666346 | 16.531972 | 12.441515 | 0.002458 | 0.002444 | 0.002517 |
| value_ref.test | RUN | 0.577651 | 2.246933 | 2.144328 | 0.001560 | 0.001414 | 0.001454 |
| utf8.test | RUN | 0.427859 | 1.507899 | 1.456951 | 0.001418 | 0.001780 | 0.001385 |
| visit.test | RUN | 0.575589 | 2.476366 | 2.033904 | 0.001348 | 0.001404 | 0.001470 |
| d2s_intrinsics_test.test | RUN | 0.426844 | 1.305848 | 1.393701 | 0.001392 | 0.001338 | 0.001504 |
| d2s_table_test.test | RUN | 0.439451 | 1.572738 | 1.482849 | 0.001296 | 0.001568 | 0.001527 |
| d2s_test.test | RUN | 0.462597 | 1.927422 | 1.719649 | 0.001470 | 0.001590 | 0.001522 |
| parse_into.test | RUN | 18.811722 | 136.122229 | 83.064814 | 0.002401 | 0.002418 | 0.002344 |
| limits.test | RUN | 1.895062 | 12.433196 | 8.108751 | 0.001810 | 0.001757 | 0.001502 |
| header_only.test | RUN | 1.309404 | 9.071965 | 6.054157 | 0.001286 | 0.001320 | 0.001200 |
| no_exceptions.test | RUN | 1.758497 | 10.279806 | 7.749784 | 0.001358 | 0.001494 | 0.001361 |
| intrusive_macros.test | RUN | 1.524463 | 10.009127 | 6.869809 | 0.001231 | 0.001722 | 0.001615 |
| _gdb-printers.test | RUN | 0.240867 | 0.674425 | 0.800876 | 0.151191 | 0.255694 | 0.177748 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.915× | 0.922×, 0.908× | 1.003× |
| clang | 1.166× | 1.162×, 1.169× | 0.989× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52910826791).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 8 | 0.001376s | 0.001217s | 0.001348s | byte equality observed |
| basic_parser.test | 1 | 0.243276s | 0.188271s | 0.427440s | native test oracle; output varies |
| conversion.test | 10 | 0.000723s | 0.000753s | 0.000743s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.000716s | 0.000737s | 0.000731s | byte equality observed |
| d2s_table_test.test | 10 | 0.000733s | 0.000742s | 0.000738s | byte equality observed |
| d2s_test.test | 10 | 0.000780s | 0.000788s | 0.000761s | byte equality observed |
| doc_background.test | 10 | 0.000739s | 0.000727s | 0.000736s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.000759s | 0.000766s | 0.000763s | byte equality observed |
| doc_parsing.test | 10 | 0.000763s | 0.000778s | 0.000773s | byte equality observed |
| doc_quick_look.test | 10 | 0.000743s | 0.000762s | 0.000743s | byte equality observed |
| doc_serializing.test | 10 | 0.000738s | 0.000727s | 0.000737s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.000741s | 0.000753s | 0.000744s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.000754s | 0.000727s | 0.000741s | byte equality observed |
| doc_using_numbers.test | 10 | 0.000746s | 0.000731s | 0.000732s | byte equality observed |
| double.test | 1 | 0.851425s | 0.811970s | 0.858473s | native test oracle; output varies |
| error.test | 10 | 0.000838s | 0.000820s | 0.000822s | byte equality observed |
| fwd.test | 10 | 0.000754s | 0.000732s | 0.000748s | byte equality observed |
| header_only.test | 10 | 0.000731s | 0.000720s | 0.000731s | byte equality observed |
| intrusive_macros.test | 10 | 0.000769s | 0.000772s | 0.000747s | byte equality observed |
| json.test | 10 | 0.000758s | 0.000752s | 0.000731s | byte equality observed |
| kind.test | 10 | 0.000764s | 0.000761s | 0.000760s | byte equality observed |
| limits.test | 10 | 0.000912s | 0.000901s | 0.000902s | byte equality observed |
| memory_resource.test | 10 | 0.000768s | 0.000770s | 0.000751s | byte equality observed |
| monotonic_resource.test | 10 | 0.001140s | 0.001137s | 0.001115s | byte equality observed |
| natvis.test | 10 | 0.000781s | 0.000780s | 0.000768s | byte equality observed |
| no_exceptions.test | 10 | 0.000755s | 0.000766s | 0.000735s | byte equality observed |
| null_resource.test | 10 | 0.000791s | 0.000795s | 0.000762s | byte equality observed |
| object.test | 6 | 0.003476s | 0.002811s | 0.003277s | native test oracle; output varies |
| parse.test | 10 | 0.001083s | 0.001081s | 0.001080s | byte equality observed |
| parse_into.test | 9 | 0.001758s | 0.001750s | 0.001703s | native test oracle; output varies |
| parser.test | 10 | 0.000854s | 0.000850s | 0.000837s | byte equality observed |
| pilfer.test | 10 | 0.000735s | 0.000728s | 0.000723s | byte equality observed |
| pointer.test | 10 | 0.000904s | 0.000896s | 0.000889s | byte equality observed |
| result_for.test | 10 | 0.000750s | 0.000747s | 0.000740s | byte equality observed |
| serialize.test | 10 | 0.000789s | 0.000775s | 0.000758s | byte equality observed |
| serializer.test | 10 | 0.001343s | 0.001352s | 0.001335s | byte equality observed |
| snippets.test | 10 | 0.000911s | 0.000888s | 0.000885s | byte equality observed |
| static_resource.test | 10 | 0.000812s | 0.000797s | 0.000790s | byte equality observed |
| storage_ptr.test | 10 | 0.000781s | 0.000780s | 0.000758s | byte equality observed |
| stream_parser.test | 1 | 0.044787s | 0.040250s | 0.042804s | native test oracle; output varies |
| string.test | 10 | 0.001332s | 0.001148s | 0.001300s | byte equality observed |
| string_view.test | 10 | 0.000755s | 0.000758s | 0.000743s | byte equality observed |
| utf8.test | 10 | 0.000727s | 0.000742s | 0.000731s | byte equality observed |
| value.test | 9 | 0.001680s | 0.001580s | 0.001956s | native test oracle; output varies |
| value_from.test | 10 | 0.000881s | 0.000880s | 0.000864s | byte equality observed |
| value_ref.test | 10 | 0.000801s | 0.000798s | 0.000785s | byte equality observed |
| value_stack.test | 10 | 0.000779s | 0.000777s | 0.000749s | byte equality observed |
| value_to.test | 10 | 0.001400s | 0.001423s | 0.001415s | byte equality observed |
| visit.test | 10 | 0.000762s | 0.000763s | 0.000757s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52910826791).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
