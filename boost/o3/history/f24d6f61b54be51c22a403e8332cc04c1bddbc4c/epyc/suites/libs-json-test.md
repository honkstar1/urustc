# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 0.730403 | 4.121215 | 3.444893 | 0.002425 | 0.002651 | 0.002389 |
| basic_parser.test | RUN | 4.395485 | 115.017915 | 60.967690 | 0.297138 | 0.143371 | 0.308973 |
| conversion.test | RUN | 0.508602 | 1.528487 | 1.693025 | 0.001441 | 0.001859 | 0.001541 |
| doc_background.test | RUN | 0.511330 | 1.546441 | 1.661332 | 0.001695 | 0.001708 | 0.001746 |
| doc_forward_conversion.test | RUN | 0.527358 | 1.858192 | 1.909863 | 0.001414 | 0.001834 | 0.001513 |
| doc_parsing.test | RUN | 0.526253 | 1.742002 | 1.696135 | 0.001816 | 0.001766 | 0.001333 |
| doc_quick_look.test | RUN | 0.686143 | 2.049844 | 2.254804 | 0.001516 | 0.001422 | 0.001730 |
| doc_serializing.test | RUN | 0.476474 | 1.523422 | 1.520817 | 0.001616 | 0.001785 | 0.001654 |
| doc_storage_ptr.test | RUN | 0.472135 | 1.446583 | 1.572184 | 0.001672 | 0.001805 | 0.001515 |
| doc_uses_allocator.test | RUN | 0.487946 | 1.422062 | 1.572272 | 0.001767 | 0.001758 | 0.001531 |
| doc_using_numbers.test | RUN | 0.551861 | 1.569074 | 1.693599 | 0.001546 | 0.001825 | 0.001577 |
| double.test | RUN | 0.625311 | 2.407295 | 1.856045 | 1.018733 | 0.890936 | 1.024843 |
| error.test | RUN | 0.438646 | 1.394330 | 1.331197 | 0.001799 | 0.001792 | 0.001787 |
| fwd.test | RUN | 0.506776 | 1.492846 | 1.699551 | 0.001582 | 0.001694 | 0.001670 |
| json.test | RUN | 0.499807 | 1.701676 | 1.731880 | 0.001531 | 0.001666 | 0.001784 |
| kind.test | RUN | 0.365412 | 1.291831 | 1.333054 | 0.001681 | 0.001844 | 0.001829 |
| memory_resource.test | RUN | 0.522696 | 1.725266 | 1.678907 | 0.001579 | 0.001776 | 0.001740 |
| monotonic_resource.test | RUN | 0.478028 | 1.604897 | 1.733205 | 0.002223 | 0.002434 | 0.002396 |
| natvis.test | RUN | 0.486993 | 1.618544 | 1.555276 | 0.001546 | 0.001886 | 0.001836 |
| null_resource.test | RUN | 0.416293 | 1.323499 | 1.270191 | 0.001756 | 0.001826 | 0.001687 |
| object.test | RUN | 0.847187 | 4.889437 | 4.028163 | 0.005283 | 0.004786 | 0.004813 |
| parse.test | RUN | 0.561699 | 2.437066 | 1.723761 | 0.001930 | 0.002442 | 0.002214 |
| parser.test | RUN | 0.525673 | 2.135338 | 1.629972 | 0.001902 | 0.002036 | 0.001601 |
| pilfer.test | RUN | 0.272084 | 0.977639 | 0.794776 | 0.001680 | 0.001762 | 0.001577 |
| pointer.test | RUN | 0.607273 | 2.759670 | 2.195564 | 0.001754 | 0.002208 | 0.002010 |
| result_for.test | RUN | 0.497911 | 1.676220 | 1.544698 | 0.001335 | 0.001858 | 0.001555 |
| serialize.test | RUN | 0.490902 | 1.746381 | 1.591678 | 0.001774 | 0.002248 | 0.001746 |
| serializer.test | RUN | 0.793057 | 4.847820 | 3.654908 | 0.002488 | 0.002649 | 0.002485 |
| snippets.test | RUN | 1.325016 | 7.038082 | 5.784722 | 0.001762 | 0.001942 | 0.001808 |
| static_resource.test | RUN | 0.486058 | 1.581855 | 1.492407 | 0.001801 | 0.002005 | 0.001920 |
| storage_ptr.test | RUN | 0.507088 | 1.636493 | 1.590581 | 0.001425 | 0.001826 | 0.001794 |
| stream_parser.test | RUN | 0.612024 | 3.020990 | 2.217801 | 0.068198 | 0.078574 | 0.063482 |
| string.test | RUN | 1.062785 | 6.979632 | 6.069357 | 0.002468 | 0.002404 | 0.002604 |
| string_view.test | RUN | 0.294723 | 0.999664 | 0.957118 | 0.001369 | 0.001891 | 0.001552 |
| value.test | RUN | 1.012123 | 8.567357 | 5.069074 | 0.002858 | 0.003087 | 0.003422 |
| value_from.test | RUN | 0.970417 | 4.806561 | 4.269299 | 0.001946 | 0.002092 | 0.001881 |
| value_stack.test | RUN | 0.480560 | 1.445514 | 1.555544 | 0.001716 | 0.001901 | 0.001735 |
| value_to.test | RUN | 2.307555 | 15.313036 | 11.840757 | 0.002515 | 0.002781 | 0.002886 |
| value_ref.test | RUN | 0.530574 | 1.979331 | 1.875679 | 0.001948 | 0.001766 | 0.001867 |
| utf8.test | RUN | 0.401877 | 1.321466 | 1.314807 | 0.001856 | 0.001756 | 0.001667 |
| visit.test | RUN | 0.550414 | 1.942979 | 1.834076 | 0.001928 | 0.001728 | 0.001876 |
| d2s_intrinsics_test.test | RUN | 0.420891 | 1.252954 | 1.248212 | 0.001658 | 0.001808 | 0.001506 |
| d2s_table_test.test | RUN | 0.424817 | 1.276832 | 1.224109 | 0.001786 | 0.001747 | 0.001833 |
| d2s_test.test | RUN | 0.442362 | 1.724108 | 1.511471 | 0.001552 | 0.001764 | 0.001808 |
| parse_into.test | RUN | 15.406866 | 126.618424 | 74.676701 | 0.003139 | 0.003049 | 0.002725 |
| limits.test | RUN | 1.683900 | 10.471555 | 7.250802 | 0.001846 | 0.002265 | 0.001928 |
| header_only.test | RUN | 1.135554 | 8.390156 | 5.840176 | 0.001745 | 0.001782 | 0.001779 |
| no_exceptions.test | RUN | 1.582929 | 9.443976 | 6.653198 | 0.001758 | 0.001679 | 0.001622 |
| intrusive_macros.test | RUN | 1.344563 | 8.846819 | 6.448109 | 0.001594 | 0.001678 | 0.001914 |
| _gdb-printers.test | RUN | 0.222804 | 0.659679 | 0.663899 | 0.153822 | 0.229358 | 0.208994 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.919× | 0.928×, 0.910× | 1.005× |
| clang | 1.096× | 1.087×, 1.105× | 1.010× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52977589836).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 10 | 0.001394s | 0.001343s | 0.001320s | byte equality observed |
| basic_parser.test | 1 | 0.191839s | 0.164442s | 0.317743s | native test oracle; output varies |
| conversion.test | 10 | 0.000831s | 0.000881s | 0.000830s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.000845s | 0.000873s | 0.000842s | byte equality observed |
| d2s_table_test.test | 10 | 0.000855s | 0.000897s | 0.000851s | byte equality observed |
| d2s_test.test | 10 | 0.000919s | 0.000954s | 0.000904s | byte equality observed |
| doc_background.test | 10 | 0.000864s | 0.000873s | 0.000831s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.000905s | 0.000933s | 0.000895s | byte equality observed |
| doc_parsing.test | 10 | 0.000905s | 0.000952s | 0.000898s | byte equality observed |
| doc_quick_look.test | 10 | 0.000877s | 0.000923s | 0.000856s | byte equality observed |
| doc_serializing.test | 10 | 0.000872s | 0.000882s | 0.000835s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.000888s | 0.000903s | 0.000857s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.000906s | 0.000877s | 0.000845s | byte equality observed |
| doc_using_numbers.test | 10 | 0.000892s | 0.000895s | 0.000854s | byte equality observed |
| double.test | 1 | 0.695311s | 0.660280s | 0.665779s | native test oracle; output varies |
| error.test | 10 | 0.000972s | 0.000954s | 0.001001s | byte equality observed |
| fwd.test | 10 | 0.000853s | 0.000890s | 0.000840s | byte equality observed |
| header_only.test | 10 | 0.000835s | 0.000886s | 0.000823s | byte equality observed |
| intrusive_macros.test | 10 | 0.000897s | 0.000952s | 0.000845s | byte equality observed |
| json.test | 10 | 0.000861s | 0.000911s | 0.000822s | byte equality observed |
| kind.test | 10 | 0.000878s | 0.000917s | 0.000857s | byte equality observed |
| limits.test | 10 | 0.001045s | 0.001092s | 0.000993s | byte equality observed |
| memory_resource.test | 10 | 0.000881s | 0.000932s | 0.000864s | byte equality observed |
| monotonic_resource.test | 10 | 0.001202s | 0.001198s | 0.001144s | byte equality observed |
| natvis.test | 10 | 0.000897s | 0.000957s | 0.000875s | byte equality observed |
| no_exceptions.test | 10 | 0.000895s | 0.000927s | 0.000881s | byte equality observed |
| null_resource.test | 10 | 0.000907s | 0.000950s | 0.000901s | byte equality observed |
| object.test | 7 | 0.002974s | 0.002626s | 0.002829s | native test oracle; output varies |
| parse.test | 10 | 0.001221s | 0.001326s | 0.001196s | byte equality observed |
| parse_into.test | 7 | 0.002267s | 0.002509s | 0.002122s | native test oracle; output varies |
| parser.test | 10 | 0.000989s | 0.001049s | 0.000945s | byte equality observed |
| pilfer.test | 10 | 0.000841s | 0.000909s | 0.000828s | byte equality observed |
| pointer.test | 10 | 0.001033s | 0.001072s | 0.000995s | byte equality observed |
| result_for.test | 10 | 0.000847s | 0.000905s | 0.000829s | byte equality observed |
| serialize.test | 10 | 0.000897s | 0.000986s | 0.000861s | byte equality observed |
| serializer.test | 10 | 0.001389s | 0.001541s | 0.001366s | byte equality observed |
| snippets.test | 10 | 0.001034s | 0.001108s | 0.001029s | byte equality observed |
| static_resource.test | 10 | 0.000935s | 0.000997s | 0.000903s | byte equality observed |
| storage_ptr.test | 10 | 0.000891s | 0.000965s | 0.000896s | byte equality observed |
| stream_parser.test | 1 | 0.052567s | 0.045685s | 0.036628s | native test oracle; output varies |
| string.test | 10 | 0.001442s | 0.001499s | 0.001401s | byte equality observed |
| string_view.test | 10 | 0.000829s | 0.000944s | 0.000859s | byte equality observed |
| utf8.test | 10 | 0.000838s | 0.000893s | 0.000845s | byte equality observed |
| value.test | 10 | 0.001688s | 0.001643s | 0.001788s | native test oracle; output varies |
| value_from.test | 10 | 0.001010s | 0.001084s | 0.000986s | byte equality observed |
| value_ref.test | 10 | 0.000936s | 0.000973s | 0.000907s | byte equality observed |
| value_stack.test | 10 | 0.000906s | 0.000971s | 0.000879s | byte equality observed |
| value_to.test | 9 | 0.001465s | 0.001547s | 0.001432s | byte equality observed |
| visit.test | 10 | 0.000873s | 0.000937s | 0.000894s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52977589836).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
