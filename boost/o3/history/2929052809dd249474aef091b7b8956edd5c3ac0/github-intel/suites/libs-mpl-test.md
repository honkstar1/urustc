# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.286127 | 0.859604 | 0.828221 | — | — | — |
| largest_int.test | COMPILE | 0.101012 | 0.245316 | 0.287462 | — | — | — |
| msvc_is_class.test | COMPILE | 0.011901 | 0.029223 | 0.037139 | — | — | — |
| template_arity.test | COMPILE | 0.098080 | 0.237961 | 0.286716 | — | — | — |
| is_seq.test | COMPILE | 0.004148 | 0.010338 | 0.024116 | — | — | — |
| token_equal.test | COMPILE | 0.004089 | 0.010759 | 0.024702 | — | — | — |
| advance.test | COMPILE | 0.113031 | 0.266580 | 0.335668 | — | — | — |
| always.test | COMPILE | 0.115586 | 0.277137 | 0.327902 | — | — | — |
| apply.test | COMPILE | 0.119891 | 0.293498 | 0.353843 | — | — | — |
| apply_wrap.test | COMPILE | 0.106952 | 0.251913 | 0.299717 | — | — | — |
| arithmetic.test | COMPILE | 0.115083 | 0.280038 | 0.325488 | — | — | — |
| as_sequence.test | COMPILE | 0.120900 | 0.301261 | 0.358105 | — | — | — |
| assert.test | COMPILE | 0.027628 | 0.057269 | 0.067093 | — | — | — |
| at.test | COMPILE | 0.123344 | 0.297580 | 0.355435 | — | — | — |
| back.test | COMPILE | 0.115304 | 0.285909 | 0.337605 | — | — | — |
| bind.test | COMPILE | 0.112081 | 0.267530 | 0.328933 | — | — | — |
| bitwise.test | COMPILE | 0.113493 | 0.276104 | 0.337137 | — | — | — |
| bool.test | RUN | 0.105360 | 0.245288 | 0.299683 | 0.001231 | 0.001280 | 0.001300 |
| comparison.test | COMPILE | 0.112878 | 0.275089 | 0.327834 | — | — | — |
| contains.test | COMPILE | 0.136723 | 0.334529 | 0.399540 | — | — | — |
| copy.test | COMPILE | 0.160652 | 0.395417 | 0.475255 | — | — | — |
| copy_if.test | COMPILE | 0.138818 | 0.358422 | 0.429063 | — | — | — |
| count.test | COMPILE | 0.134743 | 0.333523 | 0.406670 | — | — | — |
| count_if.test | COMPILE | 0.143360 | 0.345429 | 0.418248 | — | — | — |
| deque.test | COMPILE | 0.131353 | 0.338405 | 0.402211 | — | — | — |
| distance.test | COMPILE | 0.126757 | 0.308303 | 0.373476 | — | — | — |
| empty.test | COMPILE | 0.104381 | 0.267904 | 0.327667 | — | — | — |
| equal.test | COMPILE | 0.131407 | 0.323351 | 0.372735 | — | — | — |
| erase.test | COMPILE | 0.136574 | 0.370044 | 0.449281 | — | — | — |
| erase_range.test | COMPILE | 0.144323 | 0.352269 | 0.420014 | — | — | — |
| eval_if.test | COMPILE | 0.105442 | 0.251539 | 0.298710 | — | — | — |
| filter_view.test | COMPILE | 0.142257 | 0.357318 | 0.414553 | — | — | — |
| find.test | COMPILE | 0.139796 | 0.333953 | 0.402331 | — | — | — |
| find_if.test | COMPILE | 0.138915 | 0.351040 | 0.414454 | — | — | — |
| fold.test | COMPILE | 0.148019 | 0.359082 | 0.440106 | — | — | — |
| for_each.test | RUN | 0.215048 | 0.527122 | 0.690786 | 0.001164 | 0.001158 | 0.001174 |
| front.test | COMPILE | 0.117869 | 0.280762 | 0.343178 | — | — | — |
| get_tag_def.test | COMPILE | 0.099793 | 0.245441 | 0.299957 | — | — | — |
| has_xxx.test | COMPILE | 0.113668 | 0.269787 | 0.348751 | — | — | — |
| identity.test | COMPILE | 0.119341 | 0.278240 | 0.341200 | — | — | — |
| if.test | COMPILE | 0.100664 | 0.249714 | 0.311061 | — | — | — |
| index_of.test | COMPILE | 0.127870 | 0.320663 | 0.389951 | — | — | — |
| inherit.test | COMPILE | 0.106806 | 0.257412 | 0.312871 | — | — | — |
| insert.test | COMPILE | 0.152864 | 0.371547 | 0.455896 | — | — | — |
| insert_range.test | COMPILE | 0.202876 | 0.510863 | 0.657665 | — | — | — |
| int.test | RUN | 0.109898 | 0.275224 | 0.332739 | 0.001328 | 0.001270 | 0.001288 |
| char.test | RUN | 0.108259 | 0.277789 | 0.330960 | 0.001460 | 0.001179 | 0.001158 |
| char_unsigned.test | RUN | 0.109565 | 0.276543 | 0.326612 | 0.001226 | 0.001340 | 0.001448 |
| integral_c.test | RUN | 0.115102 | 0.355593 | 0.414290 | 0.001452 | 0.001263 | 0.001400 |
| integral_c_unsigned.test | RUN | 0.121297 | 0.355361 | 0.412180 | 0.001219 | 0.001318 | 0.001188 |
| is_placeholder.test | COMPILE | 0.102110 | 0.246327 | 0.294250 | — | — | — |
| is_sequence.test | COMPILE | 0.121062 | 0.310165 | 0.363153 | — | — | — |
| iterator_tags.test | COMPILE | 0.108276 | 0.257315 | 0.318776 | — | — | — |
| joint_view.test | COMPILE | 0.136458 | 0.344981 | 0.422283 | — | — | — |
| lambda.test | COMPILE | 0.129070 | 0.315040 | 0.388366 | — | — | — |
| lambda_args.test | COMPILE | 0.116077 | 0.303688 | 0.382939 | — | — | — |
| list.test | COMPILE | 0.127082 | 0.316858 | 0.384803 | — | — | — |
| list_c.test | COMPILE | 0.121969 | 0.313835 | 0.393050 | — | — | — |
| logical.test | COMPILE | 0.104549 | 0.253223 | 0.308962 | — | — | — |
| lower_bound.test | COMPILE | 0.128865 | 0.314352 | 0.381390 | — | — | — |
| map.test | COMPILE | 0.153815 | 0.398584 | 0.485312 | — | — | — |
| max_element.test | COMPILE | 0.129202 | 0.305514 | 0.372725 | — | — | — |
| min_max.test | COMPILE | 0.107817 | 0.268334 | 0.318441 | — | — | — |
| multiset.test | COMPILE | 0.137092 | 0.348188 | 0.400965 | — | — | — |
| next.test | COMPILE | 0.104222 | 0.250545 | 0.303617 | — | — | — |
| no_has_xxx.test | COMPILE | 0.109283 | 0.263037 | 0.336900 | — | — | — |
| numeric_ops.test | COMPILE | 0.120056 | 0.307706 | 0.364019 | — | — | — |
| pair_view.test | COMPILE | 0.139702 | 0.340398 | 0.404385 | — | — | — |
| partition.test | COMPILE | 0.148873 | 0.380611 | 0.457209 | — | — | — |
| pop_front.test | COMPILE | 0.122974 | 0.306554 | 0.372666 | — | — | — |
| push_back.test | COMPILE | 0.106980 | 0.260410 | 0.317472 | — | — | — |
| push_front.test | COMPILE | 0.125774 | 0.313386 | 0.364382 | — | — | — |
| quote.test | COMPILE | 0.106278 | 0.254103 | 0.301271 | — | — | — |
| range_c.test | COMPILE | 0.132687 | 0.330279 | 0.395926 | — | — | — |
| remove.test | COMPILE | 0.138474 | 0.344442 | 0.408624 | — | — | — |
| remove_if.test | COMPILE | 0.142953 | 0.355786 | 0.427905 | — | — | — |
| replace.test | COMPILE | 0.153693 | 0.395628 | 0.461450 | — | — | — |
| replace_if.test | COMPILE | 0.154268 | 0.392377 | 0.464686 | — | — | — |
| reverse.test | COMPILE | 0.145734 | 0.364621 | 0.436639 | — | — | — |
| same_as.test | COMPILE | 0.110797 | 0.266649 | 0.321255 | — | — | — |
| set.test | COMPILE | 0.194894 | 0.517516 | 0.655788 | — | — | — |
| set_c.test | COMPILE | 0.139840 | 0.354622 | 0.431509 | — | — | — |
| single_view.test | COMPILE | 0.130420 | 0.326887 | 0.382717 | — | — | — |
| size.test | COMPILE | 0.122658 | 0.308248 | 0.363963 | — | — | — |
| size_t.test | RUN | 0.107193 | 0.286913 | 0.339274 | 0.001194 | 0.001259 | 0.001266 |
| sizeof.test | COMPILE | 0.100476 | 0.247770 | 0.306758 | — | — | — |
| sort.test | COMPILE | 0.157605 | 0.403717 | 0.482257 | — | — | — |
| stable_partition.test | COMPILE | 0.152354 | 0.379184 | 0.453617 | — | — | — |
| transform.test | COMPILE | 0.158713 | 0.415310 | 0.493855 | — | — | — |
| transform_view.test | COMPILE | 0.133203 | 0.332699 | 0.396134 | — | — | — |
| unique.test | COMPILE | 0.135902 | 0.347693 | 0.407291 | — | — | — |
| unpack_args.test | COMPILE | 0.130173 | 0.323505 | 0.380661 | — | — | — |
| upper_bound.test | COMPILE | 0.126852 | 0.321648 | 0.376409 | — | — | — |
| vector.test | COMPILE | 0.151635 | 0.401324 | 0.467044 | — | — | — |
| vector_c.test | COMPILE | 0.135163 | 0.320448 | 0.394753 | — | — | — |
| zip_view.test | COMPILE | 0.184297 | 0.489117 | 0.580177 | — | — | — |
| string.test | RUN | 0.289741 | 0.950665 | 0.869723 | 0.000970 | 0.000858 | 0.000863 |
| issue_69.test | RUN | 0.012812 | 0.037470 | 0.040075 | 0.000503 | 0.000480 | 0.000825 |
| issue_84.test | RUN | 0.026893 | 0.069821 | 0.071671 | 0.000386 | 0.000361 | 0.000901 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.015× | 1.016×, 1.013× | 1.011× |
| clang | 1.096× | 1.087×, 1.104× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53260633985).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.000799s | 0.000827s | 0.000804s | byte equality observed |
| char.test | 10 | 0.000805s | 0.000801s | 0.000793s | byte equality observed |
| char_unsigned.test | 10 | 0.000818s | 0.000818s | 0.000812s | byte equality observed |
| for_each.test | 10 | 0.000823s | 0.000812s | 0.000810s | byte equality observed |
| int.test | 10 | 0.000787s | 0.000784s | 0.000812s | byte equality observed |
| integral_c.test | 10 | 0.000798s | 0.000798s | 0.000802s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.000786s | 0.000801s | 0.000797s | byte equality observed |
| issue_69.test | 10 | 0.000381s | 0.000376s | 0.000812s | byte equality observed |
| issue_84.test | 10 | 0.000371s | 0.000374s | 0.000796s | byte equality observed |
| size_t.test | 10 | 0.000812s | 0.000816s | 0.000814s | byte equality observed |
| string.test | 10 | 0.000814s | 0.000822s | 0.000815s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53260633985).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
