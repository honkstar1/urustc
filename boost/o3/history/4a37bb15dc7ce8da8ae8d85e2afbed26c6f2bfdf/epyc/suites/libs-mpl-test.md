# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.467074 | 1.391645 | 1.501871 | — | — | — |
| largest_int.test | COMPILE | 0.169413 | 0.380856 | 0.568897 | — | — | — |
| msvc_is_class.test | COMPILE | 0.020520 | 0.048133 | 0.057025 | — | — | — |
| template_arity.test | COMPILE | 0.170360 | 0.384834 | 0.565274 | — | — | — |
| is_seq.test | COMPILE | 0.005809 | 0.017687 | 0.030959 | — | — | — |
| token_equal.test | COMPILE | 0.005985 | 0.018005 | 0.030858 | — | — | — |
| advance.test | COMPILE | 0.188616 | 0.428414 | 0.600554 | — | — | — |
| always.test | COMPILE | 0.191511 | 0.415100 | 0.620240 | — | — | — |
| apply.test | COMPILE | 0.202783 | 0.471907 | 0.683134 | — | — | — |
| apply_wrap.test | COMPILE | 0.173514 | 0.395738 | 0.567778 | — | — | — |
| arithmetic.test | COMPILE | 0.187949 | 0.439783 | 0.603911 | — | — | — |
| as_sequence.test | COMPILE | 0.197601 | 0.488785 | 0.679632 | — | — | — |
| assert.test | COMPILE | 0.047602 | 0.095160 | 0.120957 | — | — | — |
| at.test | COMPILE | 0.201459 | 0.465870 | 0.683785 | — | — | — |
| back.test | COMPILE | 0.191647 | 0.452679 | 0.636841 | — | — | — |
| bind.test | COMPILE | 0.185272 | 0.433928 | 0.642445 | — | — | — |
| bitwise.test | COMPILE | 0.190151 | 0.452795 | 0.639966 | — | — | — |
| bool.test | RUN | 0.172633 | 0.386922 | 0.567517 | 0.001723 | 0.002082 | 0.001919 |
| comparison.test | COMPILE | 0.187728 | 0.424130 | 0.638619 | — | — | — |
| contains.test | COMPILE | 0.230313 | 0.539433 | 0.739022 | — | — | — |
| copy.test | COMPILE | 0.267078 | 0.645158 | 0.921322 | — | — | — |
| copy_if.test | COMPILE | 0.236870 | 0.568539 | 0.837367 | — | — | — |
| count.test | COMPILE | 0.230597 | 0.531511 | 0.794783 | — | — | — |
| count_if.test | COMPILE | 0.236435 | 0.558144 | 0.827312 | — | — | — |
| deque.test | COMPILE | 0.224829 | 0.542205 | 0.771685 | — | — | — |
| distance.test | COMPILE | 0.211231 | 0.491948 | 0.727030 | — | — | — |
| empty.test | COMPILE | 0.186712 | 0.433757 | 0.618130 | — | — | — |
| equal.test | COMPILE | 0.215130 | 0.516104 | 0.743029 | — | — | — |
| erase.test | COMPILE | 0.245923 | 0.597171 | 0.861751 | — | — | — |
| erase_range.test | COMPILE | 0.232699 | 0.555682 | 0.823018 | — | — | — |
| eval_if.test | COMPILE | 0.173975 | 0.414137 | 0.584969 | — | — | — |
| filter_view.test | COMPILE | 0.231002 | 0.566474 | 0.793996 | — | — | — |
| find.test | COMPILE | 0.227941 | 0.527649 | 0.760161 | — | — | — |
| find_if.test | COMPILE | 0.230925 | 0.563501 | 0.803974 | — | — | — |
| fold.test | COMPILE | 0.244137 | 0.571069 | 0.849978 | — | — | — |
| for_each.test | RUN | 0.357140 | 0.837036 | 1.316998 | 0.001845 | 0.001808 | 0.002166 |
| front.test | COMPILE | 0.195794 | 0.453398 | 0.656187 | — | — | — |
| get_tag_def.test | COMPILE | 0.174061 | 0.411309 | 0.609684 | — | — | — |
| has_xxx.test | COMPILE | 0.192266 | 0.440852 | 0.652129 | — | — | — |
| identity.test | COMPILE | 0.188201 | 0.452395 | 0.633436 | — | — | — |
| if.test | COMPILE | 0.173171 | 0.404007 | 0.559351 | — | — | — |
| index_of.test | COMPILE | 0.226514 | 0.521656 | 0.736228 | — | — | — |
| inherit.test | COMPILE | 0.180993 | 0.414393 | 0.579600 | — | — | — |
| insert.test | COMPILE | 0.257072 | 0.600248 | 0.898537 | — | — | — |
| insert_range.test | COMPILE | 0.348440 | 0.823803 | 1.239026 | — | — | — |
| int.test | RUN | 0.179499 | 0.441406 | 0.660292 | 0.002021 | 0.001887 | 0.002028 |
| char.test | RUN | 0.192331 | 0.452384 | 0.649376 | 0.002046 | 0.002130 | 0.001692 |
| char_unsigned.test | RUN | 0.185064 | 0.444860 | 0.642952 | 0.001840 | 0.002128 | 0.002007 |
| integral_c.test | RUN | 0.198245 | 0.570831 | 0.758952 | 0.001956 | 0.001894 | 0.002133 |
| integral_c_unsigned.test | RUN | 0.212176 | 0.569455 | 0.778872 | 0.001782 | 0.002044 | 0.001964 |
| is_placeholder.test | COMPILE | 0.187148 | 0.411374 | 0.619388 | — | — | — |
| is_sequence.test | COMPILE | 0.203745 | 0.477323 | 0.661928 | — | — | — |
| iterator_tags.test | COMPILE | 0.178815 | 0.405058 | 0.573482 | — | — | — |
| joint_view.test | COMPILE | 0.240154 | 0.540992 | 0.796939 | — | — | — |
| lambda.test | COMPILE | 0.221050 | 0.516086 | 0.748158 | — | — | — |
| lambda_args.test | COMPILE | 0.211903 | 0.494477 | 0.763159 | — | — | — |
| list.test | COMPILE | 0.213005 | 0.515412 | 0.731038 | — | — | — |
| list_c.test | COMPILE | 0.215705 | 0.499799 | 0.730856 | — | — | — |
| logical.test | COMPILE | 0.175782 | 0.394728 | 0.585731 | — | — | — |
| lower_bound.test | COMPILE | 0.226395 | 0.532145 | 0.764800 | — | — | — |
| map.test | COMPILE | 0.261637 | 0.660639 | 0.918415 | — | — | — |
| max_element.test | COMPILE | 0.211620 | 0.488767 | 0.717114 | — | — | — |
| min_max.test | COMPILE | 0.186942 | 0.441176 | 0.645386 | — | — | — |
| multiset.test | COMPILE | 0.230251 | 0.565080 | 0.764214 | — | — | — |
| next.test | COMPILE | 0.175677 | 0.415831 | 0.591598 | — | — | — |
| no_has_xxx.test | COMPILE | 0.190731 | 0.425670 | 0.639120 | — | — | — |
| numeric_ops.test | COMPILE | 0.202440 | 0.494136 | 0.711290 | — | — | — |
| pair_view.test | COMPILE | 0.236411 | 0.537096 | 0.800051 | — | — | — |
| partition.test | COMPILE | 0.252417 | 0.602832 | 0.875980 | — | — | — |
| pop_front.test | COMPILE | 0.210047 | 0.504957 | 0.733474 | — | — | — |
| push_back.test | COMPILE | 0.181294 | 0.419657 | 0.606073 | — | — | — |
| push_front.test | COMPILE | 0.209976 | 0.502692 | 0.707821 | — | — | — |
| quote.test | COMPILE | 0.175060 | 0.417713 | 0.593997 | — | — | — |
| range_c.test | COMPILE | 0.221690 | 0.524592 | 0.757107 | — | — | — |
| remove.test | COMPILE | 0.230791 | 0.552468 | 0.785818 | — | — | — |
| remove_if.test | COMPILE | 0.235852 | 0.573534 | 0.799562 | — | — | — |
| replace.test | COMPILE | 0.257045 | 0.639604 | 0.852734 | — | — | — |
| replace_if.test | COMPILE | 0.249017 | 0.606703 | 0.879811 | — | — | — |
| reverse.test | COMPILE | 0.240679 | 0.562405 | 0.848149 | — | — | — |
| same_as.test | COMPILE | 0.195975 | 0.425878 | 0.619595 | — | — | — |
| set.test | COMPILE | 0.330863 | 0.854764 | 1.246790 | — | — | — |
| set_c.test | COMPILE | 0.248513 | 0.562470 | 0.845820 | — | — | — |
| single_view.test | COMPILE | 0.219542 | 0.515563 | 0.734967 | — | — | — |
| size.test | COMPILE | 0.211474 | 0.509738 | 0.695727 | — | — | — |
| size_t.test | RUN | 0.184116 | 0.465065 | 0.641951 | 0.001782 | 0.002353 | 0.002068 |
| sizeof.test | COMPILE | 0.172238 | 0.402902 | 0.548591 | — | — | — |
| sort.test | COMPILE | 0.266071 | 0.642144 | 0.903557 | — | — | — |
| stable_partition.test | COMPILE | 0.255225 | 0.607117 | 0.868854 | — | — | — |
| transform.test | COMPILE | 0.274016 | 0.671009 | 0.947688 | — | — | — |
| transform_view.test | COMPILE | 0.221058 | 0.551148 | 0.749214 | — | — | — |
| unique.test | COMPILE | 0.234601 | 0.552488 | 0.785442 | — | — | — |
| unpack_args.test | COMPILE | 0.225820 | 0.507522 | 0.732492 | — | — | — |
| upper_bound.test | COMPILE | 0.229596 | 0.518121 | 0.730884 | — | — | — |
| vector.test | COMPILE | 0.253853 | 0.614373 | 0.898703 | — | — | — |
| vector_c.test | COMPILE | 0.229468 | 0.518743 | 0.778020 | — | — | — |
| zip_view.test | COMPILE | 0.317329 | 0.792724 | 1.105963 | — | — | — |
| string.test | RUN | 0.451781 | 1.412792 | 1.499226 | 0.001591 | 0.001576 | 0.001459 |
| issue_69.test | RUN | 0.023100 | 0.065372 | 0.067783 | 0.000686 | 0.000829 | 0.001952 |
| issue_84.test | RUN | 0.046780 | 0.113915 | 0.093301 | 0.000649 | 0.000684 | 0.001477 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.981× | 0.979×, 0.984× | 0.987× |
| clang | 1.079× | 1.075×, 1.082× | 1.009× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52942221194).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.001176s | 0.001195s | 0.001218s | byte equality observed |
| char.test | 10 | 0.001201s | 0.001180s | 0.001194s | byte equality observed |
| char_unsigned.test | 10 | 0.001247s | 0.001187s | 0.001159s | byte equality observed |
| for_each.test | 10 | 0.001210s | 0.001234s | 0.001190s | byte equality observed |
| int.test | 10 | 0.001219s | 0.001207s | 0.001175s | byte equality observed |
| integral_c.test | 10 | 0.001235s | 0.001171s | 0.001250s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.001229s | 0.001205s | 0.001183s | byte equality observed |
| issue_69.test | 10 | 0.000589s | 0.000566s | 0.001189s | byte equality observed |
| issue_84.test | 10 | 0.000590s | 0.000590s | 0.001160s | byte equality observed |
| size_t.test | 10 | 0.001216s | 0.001208s | 0.001161s | byte equality observed |
| string.test | 10 | 0.001247s | 0.001246s | 0.001201s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52942221194).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
