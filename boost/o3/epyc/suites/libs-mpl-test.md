# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.262358 | 0.814722 | 0.667745 | — | — | — |
| largest_int.test | COMPILE | 0.106162 | 0.243243 | 0.268409 | — | — | — |
| msvc_is_class.test | COMPILE | 0.012766 | 0.033322 | 0.031175 | — | — | — |
| template_arity.test | COMPILE | 0.105608 | 0.242932 | 0.261800 | — | — | — |
| is_seq.test | COMPILE | 0.004666 | 0.012801 | 0.021984 | — | — | — |
| token_equal.test | COMPILE | 0.004715 | 0.012942 | 0.023163 | — | — | — |
| advance.test | COMPILE | 0.112472 | 0.266612 | 0.280868 | — | — | — |
| always.test | COMPILE | 0.114805 | 0.271527 | 0.278059 | — | — | — |
| apply.test | COMPILE | 0.123693 | 0.279811 | 0.296818 | — | — | — |
| apply_wrap.test | COMPILE | 0.103896 | 0.242163 | 0.256930 | — | — | — |
| arithmetic.test | COMPILE | 0.111872 | 0.275453 | 0.271138 | — | — | — |
| as_sequence.test | COMPILE | 0.115140 | 0.285466 | 0.305563 | — | — | — |
| assert.test | COMPILE | 0.026715 | 0.063378 | 0.062173 | — | — | — |
| at.test | COMPILE | 0.112286 | 0.288115 | 0.303051 | — | — | — |
| back.test | COMPILE | 0.107474 | 0.280344 | 0.289761 | — | — | — |
| bind.test | COMPILE | 0.104944 | 0.260405 | 0.276019 | — | — | — |
| bitwise.test | COMPILE | 0.103401 | 0.266044 | 0.293844 | — | — | — |
| bool.test | RUN | 0.096188 | 0.247474 | 0.267608 | 0.001345 | 0.001534 | 0.001449 |
| comparison.test | COMPILE | 0.103238 | 0.273502 | 0.282202 | — | — | — |
| contains.test | COMPILE | 0.121688 | 0.329138 | 0.328263 | — | — | — |
| copy.test | COMPILE | 0.145727 | 0.393949 | 0.413663 | — | — | — |
| copy_if.test | COMPILE | 0.132168 | 0.350241 | 0.359887 | — | — | — |
| count.test | COMPILE | 0.124383 | 0.332066 | 0.333768 | — | — | — |
| count_if.test | COMPILE | 0.136716 | 0.343865 | 0.364330 | — | — | — |
| deque.test | COMPILE | 0.125670 | 0.336774 | 0.343728 | — | — | — |
| distance.test | COMPILE | 0.116725 | 0.301976 | 0.307989 | — | — | — |
| empty.test | COMPILE | 0.103493 | 0.273397 | 0.272266 | — | — | — |
| equal.test | COMPILE | 0.124646 | 0.317830 | 0.325483 | — | — | — |
| erase.test | COMPILE | 0.148542 | 0.372566 | 0.364402 | — | — | — |
| erase_range.test | COMPILE | 0.135370 | 0.347129 | 0.346032 | — | — | — |
| eval_if.test | COMPILE | 0.105475 | 0.252795 | 0.256264 | — | — | — |
| filter_view.test | COMPILE | 0.136228 | 0.357606 | 0.351043 | — | — | — |
| find.test | COMPILE | 0.136770 | 0.334161 | 0.341261 | — | — | — |
| find_if.test | COMPILE | 0.141058 | 0.352527 | 0.345565 | — | — | — |
| fold.test | COMPILE | 0.141349 | 0.362053 | 0.370115 | — | — | — |
| for_each.test | RUN | 0.221533 | 0.546252 | 0.582648 | 0.001698 | 0.001802 | 0.001594 |
| front.test | COMPILE | 0.117489 | 0.289425 | 0.284387 | — | — | — |
| get_tag_def.test | COMPILE | 0.108526 | 0.252983 | 0.254484 | — | — | — |
| has_xxx.test | COMPILE | 0.121288 | 0.277590 | 0.293917 | — | — | — |
| identity.test | COMPILE | 0.117071 | 0.284267 | 0.286697 | — | — | — |
| if.test | COMPILE | 0.101949 | 0.251489 | 0.259902 | — | — | — |
| index_of.test | COMPILE | 0.129251 | 0.321063 | 0.310862 | — | — | — |
| inherit.test | COMPILE | 0.106519 | 0.250319 | 0.258881 | — | — | — |
| insert.test | COMPILE | 0.146230 | 0.373528 | 0.369558 | — | — | — |
| insert_range.test | COMPILE | 0.197383 | 0.495126 | 0.550997 | — | — | — |
| int.test | RUN | 0.104695 | 0.273980 | 0.278897 | 0.001415 | 0.001687 | 0.001540 |
| char.test | RUN | 0.107053 | 0.270475 | 0.289997 | 0.001426 | 0.001566 | 0.001260 |
| char_unsigned.test | RUN | 0.109276 | 0.278423 | 0.276054 | 0.001533 | 0.001785 | 0.001572 |
| integral_c.test | RUN | 0.121654 | 0.348717 | 0.350485 | 0.001687 | 0.001653 | 0.001516 |
| integral_c_unsigned.test | RUN | 0.118378 | 0.346222 | 0.329985 | 0.001371 | 0.001561 | 0.001450 |
| is_placeholder.test | COMPILE | 0.104552 | 0.243282 | 0.265959 | — | — | — |
| is_sequence.test | COMPILE | 0.125923 | 0.308461 | 0.307617 | — | — | — |
| iterator_tags.test | COMPILE | 0.102223 | 0.269535 | 0.262924 | — | — | — |
| joint_view.test | COMPILE | 0.133170 | 0.336964 | 0.345692 | — | — | — |
| lambda.test | COMPILE | 0.124842 | 0.313289 | 0.316938 | — | — | — |
| lambda_args.test | COMPILE | 0.124705 | 0.291683 | 0.321017 | — | — | — |
| list.test | COMPILE | 0.122729 | 0.322097 | 0.327955 | — | — | — |
| list_c.test | COMPILE | 0.129777 | 0.312787 | 0.333994 | — | — | — |
| logical.test | COMPILE | 0.104154 | 0.254319 | 0.260051 | — | — | — |
| lower_bound.test | COMPILE | 0.134739 | 0.323618 | 0.329801 | — | — | — |
| map.test | COMPILE | 0.146302 | 0.410342 | 0.410591 | — | — | — |
| max_element.test | COMPILE | 0.118287 | 0.300805 | 0.319837 | — | — | — |
| min_max.test | COMPILE | 0.101155 | 0.260032 | 0.269487 | — | — | — |
| multiset.test | COMPILE | 0.119601 | 0.349690 | 0.340093 | — | — | — |
| next.test | COMPILE | 0.102340 | 0.261397 | 0.269194 | — | — | — |
| no_has_xxx.test | COMPILE | 0.108545 | 0.268021 | 0.288573 | — | — | — |
| numeric_ops.test | COMPILE | 0.115961 | 0.310512 | 0.299408 | — | — | — |
| pair_view.test | COMPILE | 0.135731 | 0.341157 | 0.353201 | — | — | — |
| partition.test | COMPILE | 0.140358 | 0.378446 | 0.388785 | — | — | — |
| pop_front.test | COMPILE | 0.116763 | 0.308389 | 0.311262 | — | — | — |
| push_back.test | COMPILE | 0.101360 | 0.259581 | 0.271366 | — | — | — |
| push_front.test | COMPILE | 0.115327 | 0.317732 | 0.312337 | — | — | — |
| quote.test | COMPILE | 0.103051 | 0.253400 | 0.260779 | — | — | — |
| range_c.test | COMPILE | 0.128935 | 0.331488 | 0.324564 | — | — | — |
| remove.test | COMPILE | 0.136041 | 0.341742 | 0.350996 | — | — | — |
| remove_if.test | COMPILE | 0.136068 | 0.353635 | 0.355125 | — | — | — |
| replace.test | COMPILE | 0.144052 | 0.380416 | 0.378783 | — | — | — |
| replace_if.test | COMPILE | 0.145729 | 0.391025 | 0.387123 | — | — | — |
| reverse.test | COMPILE | 0.137961 | 0.366656 | 0.365039 | — | — | — |
| same_as.test | COMPILE | 0.111106 | 0.271510 | 0.275886 | — | — | — |
| set.test | COMPILE | 0.183916 | 0.502674 | 0.530067 | — | — | — |
| set_c.test | COMPILE | 0.140306 | 0.344386 | 0.371037 | — | — | — |
| single_view.test | COMPILE | 0.129054 | 0.317526 | 0.320917 | — | — | — |
| size.test | COMPILE | 0.124690 | 0.306584 | 0.299849 | — | — | — |
| size_t.test | RUN | 0.116401 | 0.279100 | 0.288302 | 0.001493 | 0.001896 | 0.001617 |
| sizeof.test | COMPILE | 0.109080 | 0.240777 | 0.256264 | — | — | — |
| sort.test | COMPILE | 0.165987 | 0.395402 | 0.420129 | — | — | — |
| stable_partition.test | COMPILE | 0.163069 | 0.369612 | 0.384121 | — | — | — |
| transform.test | COMPILE | 0.160368 | 0.400410 | 0.419381 | — | — | — |
| transform_view.test | COMPILE | 0.132257 | 0.321876 | 0.331235 | — | — | — |
| unique.test | COMPILE | 0.140945 | 0.336613 | 0.343613 | — | — | — |
| unpack_args.test | COMPILE | 0.133395 | 0.311467 | 0.324801 | — | — | — |
| upper_bound.test | COMPILE | 0.143355 | 0.316001 | 0.321719 | — | — | — |
| vector.test | COMPILE | 0.155054 | 0.379036 | 0.391666 | — | — | — |
| vector_c.test | COMPILE | 0.142522 | 0.313257 | 0.337596 | — | — | — |
| zip_view.test | COMPILE | 0.189670 | 0.470319 | 0.494986 | — | — | — |
| string.test | RUN | 0.267786 | 0.919676 | 0.708000 | 0.001312 | 0.001294 | 0.001195 |
| issue_69.test | RUN | 0.014122 | 0.041174 | 0.037457 | 0.000675 | 0.000618 | 0.001463 |
| issue_84.test | RUN | 0.032624 | 0.073759 | 0.064843 | 0.000661 | 0.000653 | 0.001135 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.040× | 1.048×, 1.033× | 0.979× |
| clang | 1.136× | 1.141×, 1.132× | 1.015× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52977589836).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.000845s | 0.000907s | 0.000852s | byte equality observed |
| char.test | 10 | 0.000870s | 0.000897s | 0.000861s | byte equality observed |
| char_unsigned.test | 10 | 0.000846s | 0.000890s | 0.000870s | byte equality observed |
| for_each.test | 10 | 0.000864s | 0.000941s | 0.000887s | byte equality observed |
| int.test | 10 | 0.000858s | 0.000898s | 0.000878s | byte equality observed |
| integral_c.test | 10 | 0.000855s | 0.000899s | 0.000874s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.000841s | 0.000902s | 0.000863s | byte equality observed |
| issue_69.test | 10 | 0.000405s | 0.000441s | 0.000844s | byte equality observed |
| issue_84.test | 10 | 0.000405s | 0.000430s | 0.000870s | byte equality observed |
| size_t.test | 10 | 0.000867s | 0.000900s | 0.000858s | byte equality observed |
| string.test | 10 | 0.000847s | 0.000900s | 0.000916s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52977589836).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
