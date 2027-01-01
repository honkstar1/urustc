# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.572368 | 1.483303 | 1.752839 | 0.003298 | 0.003274 | 0.003204 |
| constrained_ops.test | RUN | 0.634134 | 1.529181 | 1.948611 | 0.003204 | 0.003251 | 0.003287 |
| cpp-next_bug.test | RUN | 0.650368 | 1.645076 | 2.002691 | 0.003016 | 0.003273 | 0.002918 |
| deep_copy.test | RUN | 0.554446 | 1.493551 | 1.693941 | 0.003257 | 0.003344 | 0.003077 |
| display_expr.test | RUN | 0.651236 | 1.807971 | 2.131776 | 0.003268 | 0.003325 | 0.003032 |
| deduce_domain.test | RUN | 0.535421 | 1.272832 | 1.549351 | 0.003157 | 0.002847 | 0.003399 |
| env_var.test | RUN | 0.712193 | 2.974208 | 2.454146 | 0.003693 | 0.003752 | 0.004043 |
| examples.test | RUN | 0.704405 | 2.008815 | 2.330957 | 0.003374 | 0.003049 | 0.003062 |
| external_transforms.test | RUN | 0.668852 | 1.742558 | 2.092029 | 0.003082 | 0.002950 | 0.003004 |
| lambda.test | RUN | 0.654340 | 1.763765 | 2.115696 | 0.002761 | 0.003113 | 0.003387 |
| make_expr.test | RUN | 0.649538 | 2.829821 | 2.245346 | 0.004273 | 0.004454 | 0.004396 |
| matches.test | RUN | 0.580896 | 1.458340 | 1.809649 | 0.003100 | 0.003255 | 0.003012 |
| flatten.test | RUN | 1.072110 | 4.273327 | 4.429813 | 0.003458 | 0.003623 | 0.003321 |
| switch.test | RUN | 0.563815 | 1.435794 | 1.709999 | 0.003328 | 0.003409 | 0.003342 |
| toy_spirit.test | RUN | 0.654463 | 1.859853 | 2.217108 | 0.003226 | 0.003166 | 0.002866 |
| toy_spirit2.test | RUN | 0.671162 | 1.892189 | 2.268076 | 0.003329 | 0.003464 | 0.003336 |
| make.test | RUN | 0.570822 | 1.731314 | 1.693325 | 0.003679 | 0.003914 | 0.003677 |
| mem_ptr.test | RUN | 0.719725 | 2.959699 | 2.491986 | 0.003786 | 0.003847 | 0.004122 |
| mpl.test | RUN | 0.630956 | 1.500991 | 1.846271 | 0.002691 | 0.003301 | 0.003493 |
| noinvoke.test | RUN | 0.530049 | 1.247773 | 1.565069 | 0.003185 | 0.003319 | 0.003215 |
| pack_expansion.test | RUN | 0.599337 | 1.882049 | 2.045720 | 0.002681 | 0.002617 | 0.003426 |
| protect.test | RUN | 0.486269 | 1.351531 | 1.171089 | 0.002549 | 0.002650 | 0.002400 |
| bug2407.test | COMPILE | 0.453727 | 0.806766 | 0.974225 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.977×† | 0.947×, 1.006× | 1.149× |
| clang | 0.962× | 0.952×, 0.972× | 1.024× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53202787784).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 10 | 0.002071s | 0.001956s | 0.001859s | byte equality observed |
| constrained_ops.test | 10 | 0.001998s | 0.001918s | 0.001821s | byte equality observed |
| cpp-next_bug.test | 10 | 0.002046s | 0.001785s | 0.001841s | byte equality observed |
| deduce_domain.test | 10 | 0.001891s | 0.001910s | 0.001855s | byte equality observed |
| deep_copy.test | 10 | 0.002016s | 0.001793s | 0.001854s | byte equality observed |
| display_expr.test | 10 | 0.002032s | 0.001899s | 0.001822s | byte equality observed |
| env_var.test | 9 | 0.002328s | 0.002318s | 0.002274s | byte equality observed |
| examples.test | 9 | 0.001976s | 0.001866s | 0.001910s | byte equality observed |
| external_transforms.test | 9 | 0.001880s | 0.001936s | 0.001971s | byte equality observed |
| flatten.test | 8 | 0.002153s | 0.001983s | 0.002041s | byte equality observed |
| lambda.test | 10 | 0.002052s | 0.001926s | 0.001998s | byte equality observed |
| make.test | 8 | 0.002257s | 0.002143s | 0.002118s | byte equality observed |
| make_expr.test | 8 | 0.002512s | 0.002383s | 0.002563s | byte equality observed |
| matches.test | 10 | 0.001995s | 0.001831s | 0.001931s | byte equality observed |
| mem_ptr.test | 9 | 0.002488s | 0.002109s | 0.002353s | byte equality observed |
| mpl.test | 9 | 0.002065s | 0.001842s | 0.002009s | byte equality observed |
| noinvoke.test | 9 | 0.002012s | 0.001869s | 0.001853s | byte equality observed |
| pack_expansion.test | 9 | 0.002056s | 0.001883s | 0.002128s | byte equality observed |
| protect.test | 10 | 0.002049s | 0.001996s | 0.002083s | byte equality observed |
| switch.test | 10 | 0.002030s | 0.001874s | 0.002024s | byte equality observed |
| toy_spirit.test | 10 | 0.002030s | 0.001853s | 0.001996s | byte equality observed |
| toy_spirit2.test | 10 | 0.001942s | 0.001988s | 0.002058s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53202787784).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
