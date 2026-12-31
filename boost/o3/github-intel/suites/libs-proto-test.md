# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.434302 | 1.177626 | 1.331080 | 0.002372 | 0.001911 | 0.002028 |
| constrained_ops.test | RUN | 0.501771 | 1.258266 | 1.486763 | 0.001843 | 0.001814 | 0.001930 |
| cpp-next_bug.test | RUN | 0.506274 | 1.349442 | 1.554259 | 0.001883 | 0.002087 | 0.002159 |
| deep_copy.test | RUN | 0.427283 | 1.183262 | 1.371789 | 0.002075 | 0.002196 | 0.001894 |
| display_expr.test | RUN | 0.511262 | 1.482657 | 1.603835 | 0.002148 | 0.002004 | 0.002013 |
| deduce_domain.test | RUN | 0.414141 | 1.048420 | 1.235145 | 0.002018 | 0.001973 | 0.001981 |
| env_var.test | RUN | 0.555376 | 2.594581 | 1.954014 | 0.002198 | 0.002354 | 0.002533 |
| examples.test | RUN | 0.534396 | 1.674974 | 1.808705 | 0.002015 | 0.002059 | 0.001888 |
| external_transforms.test | RUN | 0.519960 | 1.426349 | 1.638317 | 0.002084 | 0.001998 | 0.002274 |
| lambda.test | RUN | 0.509589 | 1.453186 | 1.651358 | 0.001955 | 0.002140 | 0.001850 |
| make_expr.test | RUN | 0.507328 | 2.407077 | 1.761911 | 0.002270 | 0.002581 | 0.002505 |
| matches.test | RUN | 0.453838 | 1.171791 | 1.414542 | 0.001896 | 0.002222 | 0.001957 |
| flatten.test | RUN | 0.858543 | 3.485998 | 3.502432 | 0.002304 | 0.002186 | 0.002117 |
| switch.test | RUN | 0.444497 | 1.163243 | 1.330876 | 0.002431 | 0.002042 | 0.002112 |
| toy_spirit.test | RUN | 0.500167 | 1.519156 | 1.724038 | 0.001978 | 0.002297 | 0.002241 |
| toy_spirit2.test | RUN | 0.546004 | 1.593588 | 1.873234 | 0.002076 | 0.001964 | 0.002085 |
| make.test | RUN | 0.429051 | 1.521344 | 1.340264 | 0.002234 | 0.002191 | 0.002299 |
| mem_ptr.test | RUN | 0.560204 | 2.511333 | 1.955913 | 0.002365 | 0.002497 | 0.002212 |
| mpl.test | RUN | 0.486099 | 1.263077 | 1.485111 | 0.001993 | 0.002292 | 0.002074 |
| noinvoke.test | RUN | 0.415395 | 1.035323 | 1.204747 | 0.002053 | 0.002025 | 0.002097 |
| pack_expansion.test | RUN | 0.443058 | 1.544243 | 1.514580 | 0.001597 | 0.002229 | 0.001593 |
| protect.test | RUN | 0.404417 | 0.978436 | 1.022900 | 0.001546 | 0.001670 | 0.001600 |
| bug2407.test | COMPILE | 0.382859 | 0.721464 | 0.877184 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.000× | 0.998×, 1.001× | 1.008× |
| clang | 0.978× | 0.983×, 0.973× | 1.009× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52910826791).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 10 | 0.001267s | 0.001279s | 0.001260s | byte equality observed |
| constrained_ops.test | 10 | 0.001241s | 0.001241s | 0.001216s | byte equality observed |
| cpp-next_bug.test | 10 | 0.001233s | 0.001229s | 0.001212s | byte equality observed |
| deduce_domain.test | 10 | 0.001250s | 0.001232s | 0.001214s | byte equality observed |
| deep_copy.test | 10 | 0.001229s | 0.001239s | 0.001180s | byte equality observed |
| display_expr.test | 10 | 0.001221s | 0.001217s | 0.001205s | byte equality observed |
| env_var.test | 10 | 0.001351s | 0.001361s | 0.001303s | byte equality observed |
| examples.test | 10 | 0.001273s | 0.001230s | 0.001292s | byte equality observed |
| external_transforms.test | 10 | 0.001239s | 0.001257s | 0.001217s | byte equality observed |
| flatten.test | 10 | 0.001258s | 0.001256s | 0.001244s | byte equality observed |
| lambda.test | 10 | 0.001253s | 0.001237s | 0.001176s | byte equality observed |
| make.test | 10 | 0.001293s | 0.001316s | 0.001264s | byte equality observed |
| make_expr.test | 10 | 0.001408s | 0.001420s | 0.001366s | byte equality observed |
| matches.test | 10 | 0.001246s | 0.001230s | 0.001254s | byte equality observed |
| mem_ptr.test | 10 | 0.001360s | 0.001376s | 0.001322s | byte equality observed |
| mpl.test | 10 | 0.001266s | 0.001225s | 0.001214s | byte equality observed |
| noinvoke.test | 10 | 0.001220s | 0.001220s | 0.001240s | byte equality observed |
| pack_expansion.test | 10 | 0.001246s | 0.001255s | 0.001197s | byte equality observed |
| protect.test | 10 | 0.001253s | 0.001250s | 0.001219s | byte equality observed |
| switch.test | 10 | 0.001211s | 0.001233s | 0.001192s | byte equality observed |
| toy_spirit.test | 10 | 0.001227s | 0.001225s | 0.001217s | byte equality observed |
| toy_spirit2.test | 10 | 0.001232s | 0.001222s | 0.001206s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52910826791).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
