# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 0.787866 | 4.340348 | 3.750370 | 0.002270 | 0.002090 | 0.002244 |
| basic_parser.test | RUN | 5.609811 | 108.909426 | 65.541224 | 0.346049 | 0.181492 | 0.456714 |
| conversion.test | RUN | 0.524807 | 1.611289 | 1.826006 | 0.001304 | 0.001370 | 0.001100 |
| doc_background.test | RUN | 0.536514 | 1.623109 | 1.819601 | 0.001278 | 0.001232 | 0.001199 |
| doc_forward_conversion.test | RUN | 0.586364 | 1.893759 | 2.095684 | 0.001343 | 0.001277 | 0.001277 |
| doc_parsing.test | RUN | 0.558042 | 1.770645 | 1.916237 | 0.001355 | 0.001270 | 0.001359 |
| doc_quick_look.test | RUN | 0.738409 | 2.098127 | 2.554905 | 0.001329 | 0.001319 | 0.001276 |
| doc_serializing.test | RUN | 0.505348 | 1.546914 | 1.718977 | 0.001330 | 0.001298 | 0.001270 |
| doc_storage_ptr.test | RUN | 0.506391 | 1.601923 | 1.769751 | 0.001215 | 0.001303 | 0.001360 |
| doc_uses_allocator.test | RUN | 0.520799 | 1.554876 | 1.760104 | 0.001480 | 0.001290 | 0.001363 |
| doc_using_numbers.test | RUN | 0.575164 | 1.621856 | 1.956410 | 0.001486 | 0.001436 | 0.001347 |
| double.test | RUN | 0.604762 | 2.747225 | 2.178951 | 1.284733 | 1.222018 | 1.295147 |
| error.test | RUN | 0.439261 | 1.556933 | 1.454696 | 0.001344 | 0.001434 | 0.001330 |
| fwd.test | RUN | 0.474400 | 1.513728 | 1.685008 | 0.001210 | 0.001367 | 0.001354 |
| json.test | RUN | 0.515235 | 1.708643 | 2.029394 | 0.001473 | 0.001308 | 0.001257 |
| kind.test | RUN | 0.380008 | 1.429661 | 1.412267 | 0.001295 | 0.001340 | 0.001333 |
| memory_resource.test | RUN | 0.569587 | 1.846515 | 1.923068 | 0.001446 | 0.001402 | 0.001501 |
| monotonic_resource.test | RUN | 0.511482 | 1.747854 | 1.836926 | 0.001926 | 0.001902 | 0.001927 |
| natvis.test | RUN | 0.496394 | 1.678726 | 1.814787 | 0.001332 | 0.001520 | 0.001293 |
| null_resource.test | RUN | 0.423641 | 1.378614 | 1.450977 | 0.001358 | 0.001377 | 0.001580 |
| object.test | RUN | 0.927134 | 5.149095 | 4.553965 | 0.005351 | 0.004523 | 0.005224 |
| parse.test | RUN | 0.579395 | 2.562325 | 2.062836 | 0.001699 | 0.001920 | 0.001909 |
| parser.test | RUN | 0.541637 | 2.171859 | 1.963021 | 0.001297 | 0.001522 | 0.001437 |
| pilfer.test | RUN | 0.287368 | 0.975126 | 0.941381 | 0.001319 | 0.001309 | 0.001626 |
| pointer.test | RUN | 0.635330 | 2.978748 | 2.563852 | 0.001424 | 0.001631 | 0.001717 |
| result_for.test | RUN | 0.516515 | 1.755532 | 1.893722 | 0.001289 | 0.001464 | 0.001233 |
| serialize.test | RUN | 0.529492 | 1.813696 | 1.843370 | 0.001423 | 0.001385 | 0.001540 |
| serializer.test | RUN | 0.879064 | 5.284640 | 4.263891 | 0.002326 | 0.002319 | 0.002218 |
| snippets.test | RUN | 1.487883 | 7.752615 | 6.422920 | 0.001634 | 0.001895 | 0.001703 |
| static_resource.test | RUN | 0.504360 | 1.600210 | 1.709312 | 0.001381 | 0.001612 | 0.001648 |
| storage_ptr.test | RUN | 0.533383 | 1.755652 | 1.913166 | 0.001292 | 0.001330 | 0.001347 |
| stream_parser.test | RUN | 0.675284 | 3.323608 | 2.719798 | 0.078222 | 0.068557 | 0.072473 |
| string.test | RUN | 1.254973 | 8.364324 | 6.994641 | 0.002190 | 0.002194 | 0.002527 |
| string_view.test | RUN | 0.306753 | 1.112402 | 1.015088 | 0.001244 | 0.001497 | 0.001441 |
| value.test | RUN | 1.158314 | 8.485360 | 5.771652 | 0.002805 | 0.002760 | 0.003292 |
| value_from.test | RUN | 1.085005 | 5.583304 | 4.950562 | 0.001463 | 0.001702 | 0.001606 |
| value_stack.test | RUN | 0.510852 | 1.577360 | 1.753398 | 0.001476 | 0.001310 | 0.001410 |
| value_to.test | RUN | 2.665679 | 17.543952 | 12.968741 | 0.002592 | 0.002458 | 0.002442 |
| value_ref.test | RUN | 0.579619 | 2.315099 | 2.226990 | 0.001285 | 0.001452 | 0.001604 |
| utf8.test | RUN | 0.430058 | 1.498662 | 1.415005 | 0.001324 | 0.001812 | 0.001349 |
| visit.test | RUN | 0.575165 | 2.607282 | 2.063324 | 0.001261 | 0.001398 | 0.001433 |
| d2s_intrinsics_test.test | RUN | 0.421916 | 1.395462 | 1.442758 | 0.001377 | 0.001277 | 0.001507 |
| d2s_table_test.test | RUN | 0.440288 | 1.553895 | 1.473429 | 0.001299 | 0.001227 | 0.001380 |
| d2s_test.test | RUN | 0.469977 | 1.876288 | 1.771917 | 0.001382 | 0.001528 | 0.001690 |
| parse_into.test | RUN | 18.775366 | 138.507973 | 85.680766 | 0.002432 | 0.002650 | 0.002391 |
| limits.test | RUN | 1.943154 | 12.409565 | 8.271971 | 0.001626 | 0.002122 | 0.001671 |
| header_only.test | RUN | 1.269400 | 9.022760 | 6.215445 | 0.001290 | 0.001417 | 0.001393 |
| no_exceptions.test | RUN | 1.748207 | 10.420513 | 7.513883 | 0.001317 | 0.001413 | 0.001508 |
| intrusive_macros.test | RUN | 1.515325 | 10.030702 | 6.881676 | 0.001259 | 0.001509 | 0.001338 |
| _gdb-printers.test | RUN | 0.231031 | 0.671854 | 0.784703 | 0.153504 | 0.257617 | 0.177430 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.903× | 0.913×, 0.892× | 1.003× |
| clang | 1.142× | 1.136×, 1.148× | 1.004× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53260633985).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 9 | 0.001411s | 0.001234s | 0.001332s | byte equality observed |
| basic_parser.test | 1 | 0.242945s | 0.188222s | 0.430584s | native test oracle; output varies |
| conversion.test | 10 | 0.000744s | 0.000723s | 0.000739s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.000746s | 0.000732s | 0.000737s | byte equality observed |
| d2s_table_test.test | 10 | 0.000766s | 0.000758s | 0.000753s | byte equality observed |
| d2s_test.test | 10 | 0.000789s | 0.000801s | 0.000792s | byte equality observed |
| doc_background.test | 10 | 0.000761s | 0.000738s | 0.000730s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.000774s | 0.000779s | 0.000765s | byte equality observed |
| doc_parsing.test | 10 | 0.000799s | 0.000777s | 0.000778s | byte equality observed |
| doc_quick_look.test | 10 | 0.000765s | 0.000781s | 0.000755s | byte equality observed |
| doc_serializing.test | 10 | 0.000766s | 0.000757s | 0.000738s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.000762s | 0.000782s | 0.000763s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.000771s | 0.000749s | 0.000738s | byte equality observed |
| doc_using_numbers.test | 10 | 0.000768s | 0.000764s | 0.000730s | byte equality observed |
| double.test | 1 | 0.876366s | 0.810156s | 0.862183s | native test oracle; output varies |
| error.test | 10 | 0.000853s | 0.000809s | 0.000863s | byte equality observed |
| fwd.test | 10 | 0.000760s | 0.000754s | 0.000756s | byte equality observed |
| header_only.test | 10 | 0.000749s | 0.000750s | 0.000753s | byte equality observed |
| intrusive_macros.test | 10 | 0.000793s | 0.000772s | 0.000775s | byte equality observed |
| json.test | 10 | 0.000772s | 0.000784s | 0.000767s | byte equality observed |
| kind.test | 10 | 0.000787s | 0.000795s | 0.000778s | byte equality observed |
| limits.test | 10 | 0.000932s | 0.000907s | 0.000930s | byte equality observed |
| memory_resource.test | 10 | 0.000787s | 0.000784s | 0.000778s | byte equality observed |
| monotonic_resource.test | 10 | 0.001154s | 0.001148s | 0.001140s | byte equality observed |
| natvis.test | 10 | 0.000795s | 0.000784s | 0.000788s | byte equality observed |
| no_exceptions.test | 10 | 0.000779s | 0.000786s | 0.000782s | byte equality observed |
| null_resource.test | 10 | 0.000796s | 0.000799s | 0.000795s | byte equality observed |
| object.test | 6 | 0.003471s | 0.002832s | 0.003312s | native test oracle; output varies |
| parse.test | 10 | 0.001095s | 0.001106s | 0.001089s | byte equality observed |
| parse_into.test | 8 | 0.001899s | 0.001777s | 0.001754s | native test oracle; output varies |
| parser.test | 10 | 0.000858s | 0.000860s | 0.000872s | byte equality observed |
| pilfer.test | 10 | 0.000752s | 0.000763s | 0.000755s | byte equality observed |
| pointer.test | 10 | 0.000911s | 0.000912s | 0.000915s | byte equality observed |
| result_for.test | 10 | 0.000749s | 0.000769s | 0.000749s | byte equality observed |
| serialize.test | 10 | 0.000783s | 0.000803s | 0.000796s | byte equality observed |
| serializer.test | 10 | 0.001358s | 0.001359s | 0.001378s | byte equality observed |
| snippets.test | 10 | 0.000907s | 0.000908s | 0.000906s | byte equality observed |
| static_resource.test | 10 | 0.000813s | 0.000823s | 0.000811s | byte equality observed |
| storage_ptr.test | 10 | 0.000789s | 0.000803s | 0.000790s | byte equality observed |
| stream_parser.test | 1 | 0.044528s | 0.040085s | 0.042931s | native test oracle; output varies |
| string.test | 10 | 0.001339s | 0.001178s | 0.001354s | byte equality observed |
| string_view.test | 10 | 0.000750s | 0.000754s | 0.000770s | byte equality observed |
| utf8.test | 10 | 0.000746s | 0.000765s | 0.000748s | byte equality observed |
| value.test | 10 | 0.001683s | 0.001599s | 0.001986s | native test oracle; output varies |
| value_from.test | 10 | 0.000887s | 0.000899s | 0.000897s | byte equality observed |
| value_ref.test | 10 | 0.000800s | 0.000809s | 0.000811s | byte equality observed |
| value_stack.test | 10 | 0.000771s | 0.000780s | 0.000784s | byte equality observed |
| value_to.test | 10 | 0.001414s | 0.001441s | 0.001433s | byte equality observed |
| visit.test | 10 | 0.000774s | 0.000787s | 0.000774s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53260633985).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
