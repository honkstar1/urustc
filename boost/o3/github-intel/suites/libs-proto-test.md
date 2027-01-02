# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.446156 | 1.195875 | 1.340750 | 0.002146 | 0.002458 | 0.002221 |
| constrained_ops.test | RUN | 0.495884 | 1.296224 | 1.569459 | 0.001891 | 0.002415 | 0.002116 |
| cpp-next_bug.test | RUN | 0.522823 | 1.397984 | 1.562903 | 0.001996 | 0.002246 | 0.002036 |
| deep_copy.test | RUN | 0.434620 | 1.220790 | 1.304574 | 0.002074 | 0.002382 | 0.002039 |
| display_expr.test | RUN | 0.519707 | 1.539279 | 1.633041 | 0.002306 | 0.002519 | 0.001766 |
| deduce_domain.test | RUN | 0.413695 | 1.088178 | 1.246688 | 0.002159 | 0.002337 | 0.001931 |
| env_var.test | RUN | 0.561972 | 2.679304 | 1.974083 | 0.002435 | 0.002469 | 0.002205 |
| examples.test | RUN | 0.543191 | 1.713286 | 1.824419 | 0.001996 | 0.002403 | 0.002097 |
| external_transforms.test | RUN | 0.525027 | 1.469942 | 1.650175 | 0.001932 | 0.002277 | 0.001971 |
| lambda.test | RUN | 0.514708 | 1.494188 | 1.661641 | 0.001943 | 0.002234 | 0.001899 |
| make_expr.test | RUN | 0.511193 | 2.471433 | 1.777940 | 0.002356 | 0.002574 | 0.002498 |
| matches.test | RUN | 0.460766 | 1.204915 | 1.444542 | 0.002044 | 0.002020 | 0.002202 |
| flatten.test | RUN | 0.867991 | 3.640753 | 3.611373 | 0.002209 | 0.002440 | 0.002035 |
| switch.test | RUN | 0.450502 | 1.215534 | 1.359962 | 0.002185 | 0.002044 | 0.002029 |
| toy_spirit.test | RUN | 0.517441 | 1.550868 | 1.766355 | 0.002171 | 0.002269 | 0.002278 |
| toy_spirit2.test | RUN | 0.557178 | 1.662296 | 1.897502 | 0.002276 | 0.002119 | 0.002139 |
| make.test | RUN | 0.436696 | 1.545132 | 1.345767 | 0.002356 | 0.002346 | 0.002176 |
| mem_ptr.test | RUN | 0.579888 | 2.590055 | 1.979043 | 0.002508 | 0.002360 | 0.002380 |
| mpl.test | RUN | 0.495342 | 1.246386 | 1.477296 | 0.002117 | 0.002371 | 0.002039 |
| noinvoke.test | RUN | 0.424633 | 1.080543 | 1.225171 | 0.002138 | 0.002292 | 0.002374 |
| pack_expansion.test | RUN | 0.466044 | 1.602187 | 1.532506 | 0.001632 | 0.002186 | 0.001882 |
| protect.test | RUN | 0.387386 | 1.049928 | 1.033519 | 0.001577 | 0.001540 | 0.001578 |
| bug2407.test | COMPILE | 0.358760 | 0.688659 | 0.878873 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.001× | 0.998×, 1.004× | 0.998× |
| clang | 0.977× | 0.982×, 0.973× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53260633985).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 10 | 0.001282s | 0.001284s | 0.001283s | byte equality observed |
| constrained_ops.test | 10 | 0.001265s | 0.001262s | 0.001267s | byte equality observed |
| cpp-next_bug.test | 10 | 0.001250s | 0.001266s | 0.001223s | byte equality observed |
| deduce_domain.test | 10 | 0.001257s | 0.001237s | 0.001225s | byte equality observed |
| deep_copy.test | 10 | 0.001259s | 0.001212s | 0.001228s | byte equality observed |
| display_expr.test | 10 | 0.001258s | 0.001289s | 0.001262s | byte equality observed |
| env_var.test | 10 | 0.001372s | 0.001390s | 0.001354s | byte equality observed |
| examples.test | 10 | 0.001309s | 0.001313s | 0.001312s | byte equality observed |
| external_transforms.test | 10 | 0.001281s | 0.001259s | 0.001250s | byte equality observed |
| flatten.test | 10 | 0.001299s | 0.001303s | 0.001266s | byte equality observed |
| lambda.test | 10 | 0.001287s | 0.001264s | 0.001232s | byte equality observed |
| make.test | 10 | 0.001339s | 0.001336s | 0.001302s | byte equality observed |
| make_expr.test | 10 | 0.001435s | 0.001424s | 0.001397s | byte equality observed |
| matches.test | 10 | 0.001279s | 0.001282s | 0.001254s | byte equality observed |
| mem_ptr.test | 10 | 0.001373s | 0.001364s | 0.001345s | byte equality observed |
| mpl.test | 10 | 0.001272s | 0.001255s | 0.001256s | byte equality observed |
| noinvoke.test | 10 | 0.001242s | 0.001272s | 0.001285s | byte equality observed |
| pack_expansion.test | 10 | 0.001262s | 0.001288s | 0.001255s | byte equality observed |
| protect.test | 10 | 0.001258s | 0.001283s | 0.001250s | byte equality observed |
| switch.test | 10 | 0.001262s | 0.001226s | 0.001214s | byte equality observed |
| toy_spirit.test | 10 | 0.001256s | 0.001240s | 0.001214s | byte equality observed |
| toy_spirit2.test | 10 | 0.001269s | 0.001256s | 0.001224s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53260633985).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
