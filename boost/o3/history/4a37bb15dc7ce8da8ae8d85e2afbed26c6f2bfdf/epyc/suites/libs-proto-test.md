# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.732879 | 1.868258 | 2.573390 | 0.003514 | 0.003536 | 0.003784 |
| constrained_ops.test | RUN | 0.840065 | 1.971407 | 2.805041 | 0.003384 | 0.003728 | 0.003992 |
| cpp-next_bug.test | RUN | 0.853367 | 2.118812 | 2.953509 | 0.003303 | 0.003641 | 0.003566 |
| deep_copy.test | RUN | 0.707397 | 1.909741 | 2.439199 | 0.003282 | 0.003660 | 0.003989 |
| display_expr.test | RUN | 0.865260 | 2.277337 | 2.978999 | 0.004022 | 0.003385 | 0.004011 |
| deduce_domain.test | RUN | 0.708800 | 1.628325 | 2.311930 | 0.003714 | 0.003412 | 0.003832 |
| env_var.test | RUN | 0.949380 | 3.866778 | 3.446279 | 0.004442 | 0.004346 | 0.004841 |
| examples.test | RUN | 0.901053 | 2.569844 | 3.363332 | 0.003799 | 0.003421 | 0.003641 |
| external_transforms.test | RUN | 0.872227 | 2.281085 | 3.071931 | 0.003369 | 0.003566 | 0.003879 |
| lambda.test | RUN | 0.863207 | 2.226587 | 3.078106 | 0.003509 | 0.003245 | 0.003944 |
| make_expr.test | RUN | 0.850336 | 3.638593 | 3.257376 | 0.004842 | 0.005344 | 0.005462 |
| matches.test | RUN | 0.797820 | 1.851499 | 2.589011 | 0.003663 | 0.003326 | 0.003879 |
| flatten.test | RUN | 1.408494 | 5.146885 | 6.401318 | 0.003963 | 0.004173 | 0.003786 |
| switch.test | RUN | 0.741799 | 1.841837 | 2.614676 | 0.003512 | 0.004003 | 0.003930 |
| toy_spirit.test | RUN | 0.833159 | 2.411248 | 3.182941 | 0.003679 | 0.003967 | 0.003403 |
| toy_spirit2.test | RUN | 0.938243 | 2.409057 | 3.320967 | 0.003734 | 0.003588 | 0.003865 |
| make.test | RUN | 0.713602 | 2.329678 | 2.470841 | 0.004586 | 0.004108 | 0.004400 |
| mem_ptr.test | RUN | 0.953830 | 3.869655 | 3.649486 | 0.004610 | 0.004385 | 0.004204 |
| mpl.test | RUN | 0.827437 | 1.998847 | 2.696103 | 0.003310 | 0.004328 | 0.003317 |
| noinvoke.test | RUN | 0.695524 | 1.584183 | 2.286169 | 0.003861 | 0.003712 | 0.003405 |
| pack_expansion.test | RUN | 0.747278 | 2.509277 | 2.959987 | 0.003731 | 0.002689 | 0.004096 |
| protect.test | RUN | 0.620591 | 1.769130 | 1.674227 | 0.002989 | 0.002573 | 0.002543 |
| bug2407.test | COMPILE | 0.548008 | 1.145685 | 1.274338 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.988× | 0.984×, 0.992× | 0.992× |
| clang | 0.980× | 0.981×, 0.979× | 0.996× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52942221194).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 9 | 0.002088s | 0.002057s | 0.002042s | byte equality observed |
| constrained_ops.test | 9 | 0.002031s | 0.001964s | 0.002022s | byte equality observed |
| cpp-next_bug.test | 9 | 0.002067s | 0.001976s | 0.001943s | byte equality observed |
| deduce_domain.test | 9 | 0.002058s | 0.002073s | 0.002109s | byte equality observed |
| deep_copy.test | 9 | 0.002058s | 0.002097s | 0.002021s | byte equality observed |
| display_expr.test | 9 | 0.002088s | 0.002087s | 0.002008s | byte equality observed |
| env_var.test | 8 | 0.002378s | 0.002393s | 0.002375s | byte equality observed |
| examples.test | 9 | 0.002088s | 0.002034s | 0.002052s | byte equality observed |
| external_transforms.test | 9 | 0.002083s | 0.002036s | 0.001988s | byte equality observed |
| flatten.test | 8 | 0.002152s | 0.002076s | 0.002052s | byte equality observed |
| lambda.test | 9 | 0.001990s | 0.002020s | 0.001972s | byte equality observed |
| make.test | 8 | 0.002247s | 0.002281s | 0.002248s | byte equality observed |
| make_expr.test | 8 | 0.002583s | 0.002516s | 0.002543s | byte equality observed |
| matches.test | 9 | 0.002018s | 0.002012s | 0.001975s | byte equality observed |
| mem_ptr.test | 8 | 0.002426s | 0.002409s | 0.002408s | byte equality observed |
| mpl.test | 9 | 0.002006s | 0.002006s | 0.001958s | byte equality observed |
| noinvoke.test | 9 | 0.002043s | 0.001997s | 0.002033s | byte equality observed |
| pack_expansion.test | 9 | 0.002085s | 0.002079s | 0.002071s | byte equality observed |
| protect.test | 8 | 0.002137s | 0.002046s | 0.002013s | byte equality observed |
| switch.test | 9 | 0.002012s | 0.002003s | 0.001957s | byte equality observed |
| toy_spirit.test | 9 | 0.002087s | 0.001945s | 0.002038s | byte equality observed |
| toy_spirit2.test | 9 | 0.002056s | 0.001975s | 0.001993s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52942221194).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
