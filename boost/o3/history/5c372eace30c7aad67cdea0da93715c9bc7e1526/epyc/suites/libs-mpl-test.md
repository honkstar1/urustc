# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.350786 | 1.051376 | 1.033243 | — | — | — |
| largest_int.test | COMPILE | 0.136434 | 0.297271 | 0.350197 | — | — | — |
| msvc_is_class.test | COMPILE | 0.016312 | 0.039972 | 0.042936 | — | — | — |
| template_arity.test | COMPILE | 0.136043 | 0.301426 | 0.348477 | — | — | — |
| is_seq.test | COMPILE | 0.005088 | 0.015539 | 0.027673 | — | — | — |
| token_equal.test | COMPILE | 0.004831 | 0.015777 | 0.027821 | — | — | — |
| advance.test | COMPILE | 0.146147 | 0.331179 | 0.424188 | — | — | — |
| always.test | COMPILE | 0.143897 | 0.335893 | 0.416709 | — | — | — |
| apply.test | COMPILE | 0.152827 | 0.339148 | 0.458084 | — | — | — |
| apply_wrap.test | COMPILE | 0.132441 | 0.299008 | 0.367756 | — | — | — |
| arithmetic.test | COMPILE | 0.142328 | 0.332782 | 0.440829 | — | — | — |
| as_sequence.test | COMPILE | 0.152189 | 0.361390 | 0.453620 | — | — | — |
| assert.test | COMPILE | 0.036521 | 0.070647 | 0.086923 | — | — | — |
| at.test | COMPILE | 0.151735 | 0.348876 | 0.462957 | — | — | — |
| back.test | COMPILE | 0.146404 | 0.340159 | 0.441737 | — | — | — |
| bind.test | COMPILE | 0.140078 | 0.324856 | 0.419607 | — | — | — |
| bitwise.test | COMPILE | 0.143206 | 0.336406 | 0.439917 | — | — | — |
| bool.test | RUN | 0.131980 | 0.287490 | 0.401246 | 0.001624 | 0.001728 | 0.001773 |
| comparison.test | COMPILE | 0.140993 | 0.329631 | 0.431892 | — | — | — |
| contains.test | COMPILE | 0.170765 | 0.399976 | 0.506946 | — | — | — |
| copy.test | COMPILE | 0.209692 | 0.478902 | 0.653246 | — | — | — |
| copy_if.test | COMPILE | 0.182287 | 0.423103 | 0.543159 | — | — | — |
| count.test | COMPILE | 0.174903 | 0.401521 | 0.519373 | — | — | — |
| count_if.test | COMPILE | 0.184976 | 0.422593 | 0.572602 | — | — | — |
| deque.test | COMPILE | 0.173355 | 0.415361 | 0.533696 | — | — | — |
| distance.test | COMPILE | 0.165506 | 0.376434 | 0.465545 | — | — | — |
| empty.test | COMPILE | 0.141953 | 0.341318 | 0.415351 | — | — | — |
| equal.test | COMPILE | 0.170364 | 0.395336 | 0.487823 | — | — | — |
| erase.test | COMPILE | 0.192004 | 0.446816 | 0.564587 | — | — | — |
| erase_range.test | COMPILE | 0.183554 | 0.418532 | 0.519881 | — | — | — |
| eval_if.test | COMPILE | 0.138801 | 0.305518 | 0.405943 | — | — | — |
| filter_view.test | COMPILE | 0.184819 | 0.419043 | 0.520351 | — | — | — |
| find.test | COMPILE | 0.176186 | 0.402361 | 0.523321 | — | — | — |
| find_if.test | COMPILE | 0.183825 | 0.412027 | 0.532817 | — | — | — |
| fold.test | COMPILE | 0.188658 | 0.429438 | 0.559315 | — | — | — |
| for_each.test | RUN | 0.279626 | 0.613267 | 0.869974 | 0.001585 | 0.001564 | 0.001778 |
| front.test | COMPILE | 0.147312 | 0.348531 | 0.437496 | — | — | — |
| get_tag_def.test | COMPILE | 0.135008 | 0.278493 | 0.386248 | — | — | — |
| has_xxx.test | COMPILE | 0.151539 | 0.314029 | 0.444654 | — | — | — |
| identity.test | COMPILE | 0.144800 | 0.327877 | 0.442395 | — | — | — |
| if.test | COMPILE | 0.136202 | 0.282277 | 0.404341 | — | — | — |
| index_of.test | COMPILE | 0.168722 | 0.381117 | 0.475241 | — | — | — |
| inherit.test | COMPILE | 0.136833 | 0.305336 | 0.401786 | — | — | — |
| insert.test | COMPILE | 0.192737 | 0.452614 | 0.582565 | — | — | — |
| insert_range.test | COMPILE | 0.260269 | 0.597438 | 0.847913 | — | — | — |
| int.test | RUN | 0.139962 | 0.334369 | 0.420787 | 0.001621 | 0.001762 | 0.001594 |
| char.test | RUN | 0.142718 | 0.331959 | 0.415315 | 0.001821 | 0.001574 | 0.001701 |
| char_unsigned.test | RUN | 0.142131 | 0.335141 | 0.423586 | 0.001862 | 0.002016 | 0.001698 |
| integral_c.test | RUN | 0.153923 | 0.418050 | 0.514335 | 0.001851 | 0.001740 | 0.001666 |
| integral_c_unsigned.test | RUN | 0.157720 | 0.433495 | 0.494744 | 0.001748 | 0.001846 | 0.001388 |
| is_placeholder.test | COMPILE | 0.141334 | 0.283566 | 0.397511 | — | — | — |
| is_sequence.test | COMPILE | 0.167301 | 0.366951 | 0.462230 | — | — | — |
| iterator_tags.test | COMPILE | 0.146169 | 0.308420 | 0.396249 | — | — | — |
| joint_view.test | COMPILE | 0.182451 | 0.454475 | 0.534726 | — | — | — |
| lambda.test | COMPILE | 0.165290 | 0.454962 | 0.501499 | — | — | — |
| lambda_args.test | COMPILE | 0.163644 | 0.414623 | 0.490275 | — | — | — |
| list.test | COMPILE | 0.168314 | 0.434326 | 0.489932 | — | — | — |
| list_c.test | COMPILE | 0.167552 | 0.388524 | 0.503117 | — | — | — |
| logical.test | COMPILE | 0.138338 | 0.313215 | 0.400194 | — | — | — |
| lower_bound.test | COMPILE | 0.173903 | 0.401517 | 0.487955 | — | — | — |
| map.test | COMPILE | 0.201351 | 0.504821 | 0.611098 | — | — | — |
| max_element.test | COMPILE | 0.168193 | 0.376635 | 0.472190 | — | — | — |
| min_max.test | COMPILE | 0.142024 | 0.325543 | 0.417960 | — | — | — |
| multiset.test | COMPILE | 0.179181 | 0.428604 | 0.513716 | — | — | — |
| next.test | COMPILE | 0.138524 | 0.318395 | 0.390538 | — | — | — |
| no_has_xxx.test | COMPILE | 0.150495 | 0.328555 | 0.428773 | — | — | — |
| numeric_ops.test | COMPILE | 0.160977 | 0.381678 | 0.474808 | — | — | — |
| pair_view.test | COMPILE | 0.186642 | 0.414655 | 0.525138 | — | — | — |
| partition.test | COMPILE | 0.198817 | 0.453028 | 0.594940 | — | — | — |
| pop_front.test | COMPILE | 0.162464 | 0.368509 | 0.468919 | — | — | — |
| push_back.test | COMPILE | 0.138756 | 0.314043 | 0.421228 | — | — | — |
| push_front.test | COMPILE | 0.161320 | 0.378889 | 0.480697 | — | — | — |
| quote.test | COMPILE | 0.138358 | 0.301579 | 0.405308 | — | — | — |
| range_c.test | COMPILE | 0.173879 | 0.397409 | 0.503132 | — | — | — |
| remove.test | COMPILE | 0.181052 | 0.422198 | 0.524776 | — | — | — |
| remove_if.test | COMPILE | 0.189291 | 0.425303 | 0.545742 | — | — | — |
| replace.test | COMPILE | 0.193498 | 0.466324 | 0.582124 | — | — | — |
| replace_if.test | COMPILE | 0.203283 | 0.478368 | 0.587299 | — | — | — |
| reverse.test | COMPILE | 0.190721 | 0.442182 | 0.560147 | — | — | — |
| same_as.test | COMPILE | 0.151774 | 0.325721 | 0.416863 | — | — | — |
| set.test | COMPILE | 0.242676 | 0.630766 | 0.865139 | — | — | — |
| set_c.test | COMPILE | 0.188487 | 0.419277 | 0.558854 | — | — | — |
| single_view.test | COMPILE | 0.164950 | 0.409432 | 0.501168 | — | — | — |
| size.test | COMPILE | 0.162636 | 0.367039 | 0.469566 | — | — | — |
| size_t.test | RUN | 0.138111 | 0.331708 | 0.447821 | 0.001766 | 0.001898 | 0.001806 |
| sizeof.test | COMPILE | 0.130448 | 0.294368 | 0.411414 | — | — | — |
| sort.test | COMPILE | 0.208068 | 0.483924 | 0.632705 | — | — | — |
| stable_partition.test | COMPILE | 0.203406 | 0.451073 | 0.600081 | — | — | — |
| transform.test | COMPILE | 0.204114 | 0.495790 | 0.633826 | — | — | — |
| transform_view.test | COMPILE | 0.169301 | 0.392803 | 0.525504 | — | — | — |
| unique.test | COMPILE | 0.177063 | 0.424762 | 0.601831 | — | — | — |
| unpack_args.test | COMPILE | 0.165477 | 0.388994 | 0.561089 | — | — | — |
| upper_bound.test | COMPILE | 0.168660 | 0.397249 | 0.519857 | — | — | — |
| vector.test | COMPILE | 0.194761 | 0.471824 | 0.638495 | — | — | — |
| vector_c.test | COMPILE | 0.170629 | 0.403364 | 0.511144 | — | — | — |
| zip_view.test | COMPILE | 0.232636 | 0.600548 | 0.747034 | — | — | — |
| string.test | RUN | 0.353002 | 1.133623 | 1.069576 | 0.001407 | 0.001406 | 0.001295 |
| issue_69.test | RUN | 0.017395 | 0.047425 | 0.052010 | 0.000786 | 0.000673 | 0.001746 |
| issue_84.test | RUN | 0.031214 | 0.095004 | 0.085352 | 0.000657 | 0.000637 | 0.001359 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.012×† | 0.929×, 1.095× | 1.049× |
| clang | 1.024× | 1.034×, 1.014× | 0.966× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53202787784).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.001101s | 0.001116s | 0.000971s | byte equality observed |
| char.test | 10 | 0.001080s | 0.001031s | 0.000970s | byte equality observed |
| char_unsigned.test | 10 | 0.001063s | 0.001004s | 0.001000s | byte equality observed |
| for_each.test | 10 | 0.001081s | 0.001049s | 0.001015s | byte equality observed |
| int.test | 10 | 0.001066s | 0.001061s | 0.000993s | byte equality observed |
| integral_c.test | 10 | 0.001084s | 0.001049s | 0.001048s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.001084s | 0.001085s | 0.001022s | byte equality observed |
| issue_69.test | 10 | 0.000507s | 0.000507s | 0.000990s | byte equality observed |
| issue_84.test | 10 | 0.000509s | 0.000490s | 0.001002s | byte equality observed |
| size_t.test | 10 | 0.001092s | 0.001050s | 0.000984s | byte equality observed |
| string.test | 10 | 0.001095s | 0.001058s | 0.001053s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53202787784).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
