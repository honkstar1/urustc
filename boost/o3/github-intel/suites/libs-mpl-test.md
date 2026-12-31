# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.281937 | 0.846683 | 0.809583 | — | — | — |
| largest_int.test | COMPILE | 0.103715 | 0.233662 | 0.308607 | — | — | — |
| msvc_is_class.test | COMPILE | 0.011628 | 0.028638 | 0.034935 | — | — | — |
| template_arity.test | COMPILE | 0.101834 | 0.234770 | 0.307146 | — | — | — |
| is_seq.test | COMPILE | 0.003711 | 0.010028 | 0.021768 | — | — | — |
| token_equal.test | COMPILE | 0.004090 | 0.010191 | 0.022242 | — | — | — |
| advance.test | COMPILE | 0.111197 | 0.265779 | 0.321351 | — | — | — |
| always.test | COMPILE | 0.109331 | 0.271458 | 0.322097 | — | — | — |
| apply.test | COMPILE | 0.117605 | 0.284766 | 0.348878 | — | — | — |
| apply_wrap.test | COMPILE | 0.104038 | 0.246287 | 0.292842 | — | — | — |
| arithmetic.test | COMPILE | 0.107570 | 0.274224 | 0.331745 | — | — | — |
| as_sequence.test | COMPILE | 0.120560 | 0.298637 | 0.354085 | — | — | — |
| assert.test | COMPILE | 0.027600 | 0.056841 | 0.066318 | — | — | — |
| at.test | COMPILE | 0.119357 | 0.294339 | 0.355406 | — | — | — |
| back.test | COMPILE | 0.113802 | 0.280938 | 0.334759 | — | — | — |
| bind.test | COMPILE | 0.110063 | 0.268594 | 0.328689 | — | — | — |
| bitwise.test | COMPILE | 0.110487 | 0.274770 | 0.337220 | — | — | — |
| bool.test | RUN | 0.102845 | 0.245053 | 0.303707 | 0.001122 | 0.001179 | 0.001238 |
| comparison.test | COMPILE | 0.109230 | 0.272224 | 0.330434 | — | — | — |
| contains.test | COMPILE | 0.130027 | 0.330934 | 0.389587 | — | — | — |
| copy.test | COMPILE | 0.154956 | 0.395448 | 0.477524 | — | — | — |
| copy_if.test | COMPILE | 0.140891 | 0.354342 | 0.425518 | — | — | — |
| count.test | COMPILE | 0.130971 | 0.325200 | 0.403602 | — | — | — |
| count_if.test | COMPILE | 0.138726 | 0.345435 | 0.415336 | — | — | — |
| deque.test | COMPILE | 0.127497 | 0.331421 | 0.397234 | — | — | — |
| distance.test | COMPILE | 0.122671 | 0.304602 | 0.371841 | — | — | — |
| empty.test | COMPILE | 0.106850 | 0.273722 | 0.331615 | — | — | — |
| equal.test | COMPILE | 0.125608 | 0.316317 | 0.373422 | — | — | — |
| erase.test | COMPILE | 0.145396 | 0.365391 | 0.435770 | — | — | — |
| erase_range.test | COMPILE | 0.135486 | 0.348162 | 0.416107 | — | — | — |
| eval_if.test | COMPILE | 0.103658 | 0.248860 | 0.304366 | — | — | — |
| filter_view.test | COMPILE | 0.132238 | 0.349220 | 0.401649 | — | — | — |
| find.test | COMPILE | 0.128526 | 0.328832 | 0.398680 | — | — | — |
| find_if.test | COMPILE | 0.134767 | 0.345163 | 0.405977 | — | — | — |
| fold.test | COMPILE | 0.143100 | 0.354416 | 0.429781 | — | — | — |
| for_each.test | RUN | 0.212115 | 0.519029 | 0.671134 | 0.001309 | 0.001231 | 0.001159 |
| front.test | COMPILE | 0.112497 | 0.279255 | 0.334616 | — | — | — |
| get_tag_def.test | COMPILE | 0.099186 | 0.242141 | 0.295569 | — | — | — |
| has_xxx.test | COMPILE | 0.111417 | 0.264411 | 0.327155 | — | — | — |
| identity.test | COMPILE | 0.108386 | 0.278023 | 0.327332 | — | — | — |
| if.test | COMPILE | 0.097711 | 0.245914 | 0.288021 | — | — | — |
| index_of.test | COMPILE | 0.125926 | 0.317009 | 0.372958 | — | — | — |
| inherit.test | COMPILE | 0.104449 | 0.253316 | 0.299062 | — | — | — |
| insert.test | COMPILE | 0.147246 | 0.369431 | 0.451059 | — | — | — |
| insert_range.test | COMPILE | 0.201719 | 0.502860 | 0.638933 | — | — | — |
| int.test | RUN | 0.109419 | 0.269036 | 0.328103 | 0.001210 | 0.001161 | 0.001249 |
| char.test | RUN | 0.105014 | 0.271712 | 0.331067 | 0.001238 | 0.001203 | 0.001240 |
| char_unsigned.test | RUN | 0.104295 | 0.270058 | 0.325854 | 0.001365 | 0.001213 | 0.001193 |
| integral_c.test | RUN | 0.122124 | 0.350913 | 0.400805 | 0.001328 | 0.001350 | 0.001219 |
| integral_c_unsigned.test | RUN | 0.119707 | 0.348627 | 0.396827 | 0.001170 | 0.001234 | 0.001245 |
| is_placeholder.test | COMPILE | 0.102743 | 0.242256 | 0.300441 | — | — | — |
| is_sequence.test | COMPILE | 0.120622 | 0.300715 | 0.355676 | — | — | — |
| iterator_tags.test | COMPILE | 0.105725 | 0.256705 | 0.299235 | — | — | — |
| joint_view.test | COMPILE | 0.134518 | 0.340581 | 0.409513 | — | — | — |
| lambda.test | COMPILE | 0.126336 | 0.314382 | 0.380028 | — | — | — |
| lambda_args.test | COMPILE | 0.122727 | 0.289907 | 0.378952 | — | — | — |
| list.test | COMPILE | 0.122296 | 0.313626 | 0.369010 | — | — | — |
| list_c.test | COMPILE | 0.124635 | 0.303866 | 0.379578 | — | — | — |
| logical.test | COMPILE | 0.103295 | 0.242943 | 0.297264 | — | — | — |
| lower_bound.test | COMPILE | 0.128966 | 0.317204 | 0.378265 | — | — | — |
| map.test | COMPILE | 0.154083 | 0.397062 | 0.477616 | — | — | — |
| max_element.test | COMPILE | 0.120557 | 0.301308 | 0.362665 | — | — | — |
| min_max.test | COMPILE | 0.107329 | 0.253056 | 0.312006 | — | — | — |
| multiset.test | COMPILE | 0.128630 | 0.339425 | 0.398340 | — | — | — |
| next.test | COMPILE | 0.097061 | 0.242803 | 0.301459 | — | — | — |
| no_has_xxx.test | COMPILE | 0.110264 | 0.254218 | 0.333920 | — | — | — |
| numeric_ops.test | COMPILE | 0.117645 | 0.300169 | 0.349070 | — | — | — |
| pair_view.test | COMPILE | 0.133785 | 0.335364 | 0.404048 | — | — | — |
| partition.test | COMPILE | 0.148537 | 0.370106 | 0.454191 | — | — | — |
| pop_front.test | COMPILE | 0.124376 | 0.300680 | 0.366723 | — | — | — |
| push_back.test | COMPILE | 0.102540 | 0.254737 | 0.309950 | — | — | — |
| push_front.test | COMPILE | 0.122424 | 0.307443 | 0.379698 | — | — | — |
| quote.test | COMPILE | 0.103762 | 0.244141 | 0.308926 | — | — | — |
| range_c.test | COMPILE | 0.132112 | 0.325935 | 0.390742 | — | — | — |
| remove.test | COMPILE | 0.136806 | 0.333767 | 0.404985 | — | — | — |
| remove_if.test | COMPILE | 0.142205 | 0.351366 | 0.425408 | — | — | — |
| replace.test | COMPILE | 0.148883 | 0.375900 | 0.455290 | — | — | — |
| replace_if.test | COMPILE | 0.151554 | 0.383859 | 0.460925 | — | — | — |
| reverse.test | COMPILE | 0.144990 | 0.361152 | 0.428199 | — | — | — |
| same_as.test | COMPILE | 0.108303 | 0.264598 | 0.323097 | — | — | — |
| set.test | COMPILE | 0.192351 | 0.498953 | 0.667940 | — | — | — |
| set_c.test | COMPILE | 0.143736 | 0.351640 | 0.432526 | — | — | — |
| single_view.test | COMPILE | 0.123849 | 0.316273 | 0.379966 | — | — | — |
| size.test | COMPILE | 0.121150 | 0.297818 | 0.369168 | — | — | — |
| size_t.test | RUN | 0.105933 | 0.271758 | 0.343822 | 0.001209 | 0.001222 | 0.001268 |
| sizeof.test | COMPILE | 0.103124 | 0.234380 | 0.308305 | — | — | — |
| sort.test | COMPILE | 0.160174 | 0.394051 | 0.491661 | — | — | — |
| stable_partition.test | COMPILE | 0.152334 | 0.374449 | 0.455212 | — | — | — |
| transform.test | COMPILE | 0.156029 | 0.394750 | 0.498679 | — | — | — |
| transform_view.test | COMPILE | 0.131683 | 0.319995 | 0.389774 | — | — | — |
| unique.test | COMPILE | 0.132933 | 0.334829 | 0.409426 | — | — | — |
| unpack_args.test | COMPILE | 0.125482 | 0.317515 | 0.376709 | — | — | — |
| upper_bound.test | COMPILE | 0.129494 | 0.318549 | 0.388657 | — | — | — |
| vector.test | COMPILE | 0.147904 | 0.382722 | 0.459406 | — | — | — |
| vector_c.test | COMPILE | 0.130418 | 0.315939 | 0.399077 | — | — | — |
| zip_view.test | COMPILE | 0.178764 | 0.482953 | 0.551779 | — | — | — |
| string.test | RUN | 0.285748 | 0.948797 | 0.847355 | 0.000937 | 0.000883 | 0.000864 |
| issue_69.test | RUN | 0.008771 | 0.035967 | 0.040071 | 0.000400 | 0.000489 | 0.001178 |
| issue_84.test | RUN | 0.030559 | 0.072998 | 0.072432 | 0.000368 | 0.000382 | 0.000944 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.009× | 1.017×, 1.002× | 1.002× |
| clang | 1.110× | 1.106×, 1.113× | 0.980× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52910826791).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.000783s | 0.000821s | 0.000786s | byte equality observed |
| char.test | 10 | 0.000788s | 0.000801s | 0.000803s | byte equality observed |
| char_unsigned.test | 10 | 0.000783s | 0.000779s | 0.000807s | byte equality observed |
| for_each.test | 10 | 0.000788s | 0.000815s | 0.000800s | byte equality observed |
| int.test | 10 | 0.000786s | 0.000802s | 0.000764s | byte equality observed |
| integral_c.test | 10 | 0.000770s | 0.000790s | 0.000761s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.000775s | 0.000794s | 0.000792s | byte equality observed |
| issue_69.test | 10 | 0.000364s | 0.000363s | 0.000775s | byte equality observed |
| issue_84.test | 10 | 0.000359s | 0.000361s | 0.000779s | byte equality observed |
| size_t.test | 10 | 0.000770s | 0.000780s | 0.000782s | byte equality observed |
| string.test | 10 | 0.000811s | 0.000815s | 0.000795s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52910826791).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
