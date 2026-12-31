# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.252640 | 1.364177 | 1.130054 | 0.001286 | 0.001376 | 0.001128 |
| function_test_no_rtti.test | RUN | 0.248939 | 1.364005 | 1.110631 | 0.001401 | 0.001354 | 0.001271 |
| function_n_test.test | RUN | 0.224815 | 1.109753 | 0.934125 | 0.001333 | 0.001452 | 0.001216 |
| allocator_test.test | RUN | 0.175361 | 0.629613 | 0.617772 | 0.001268 | 0.001325 | 0.001143 |
| stateless_test.test | RUN | 0.130225 | 0.325091 | 0.398451 | 0.001253 | 0.001335 | 0.001130 |
| lambda_test.test | RUN | 0.279222 | 0.804543 | 0.841503 | 0.001154 | 0.001183 | 0.001103 |
| function_test_fail1.test | COMPILE_FAIL | 0.097470 | 0.217874 | 0.264456 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.099593 | 0.223309 | 0.264734 | — | — | — |
| function_30.test | COMPILE | 0.104259 | 0.227155 | 0.273366 | — | — | — |
| function_30_repeat.test | COMPILE | 0.100694 | 0.231120 | 0.275668 | — | — | — |
| function_arith_cxx98.test | RUN | 0.134264 | 0.395544 | 0.417199 | 0.001184 | 0.001051 | 0.001143 |
| function_arith_portable.test | RUN | 0.134376 | 0.373192 | 0.396232 | 0.001224 | 0.001366 | 0.001169 |
| sum_avg_cxx98.test | RUN | 0.128973 | 0.324289 | 0.379711 | 0.001233 | 0.001145 | 0.001204 |
| sum_avg_portable.test | RUN | 0.129973 | 0.297667 | 0.362125 | 0.001273 | 0.001340 | 0.001134 |
| mem_fun_cxx98.test | RUN | 0.139023 | 0.465189 | 0.479114 | 0.001179 | 0.001094 | 0.001129 |
| mem_fun_portable.test | RUN | 0.145986 | 0.423583 | 0.457357 | 0.001238 | 0.001254 | 0.001084 |
| std_bind_cxx98.test | RUN | 0.135829 | 0.383351 | 0.412170 | 0.001278 | 0.001394 | 0.001238 |
| std_bind_portable.test | RUN | 0.134666 | 0.364453 | 0.391666 | 0.001174 | 0.001497 | 0.001122 |
| function_ref_cxx98.test | RUN | 0.127711 | 0.324988 | 0.372026 | 0.001345 | 0.001283 | 0.001163 |
| function_ref_portable.test | RUN | 0.130034 | 0.295191 | 0.351283 | 0.001162 | 0.001262 | 0.001226 |
| contains_test.test | RUN | 0.165202 | 0.630380 | 0.585848 | 0.001175 | 0.001383 | 0.001246 |
| contains2_test.test | RUN | 0.144556 | 0.449120 | 0.456691 | 0.001134 | 0.001367 | 0.001094 |
| nothrow_swap.test | RUN | 0.142043 | 0.421968 | 0.439837 | 0.001194 | 0.001299 | 0.001122 |
| rvalues_test.test | RUN | 0.157001 | 0.513906 | 0.512615 | 0.001307 | 0.001287 | 0.001176 |
| function_typeof_test.test | COMPILE | 0.102411 | 0.226317 | 0.275915 | — | — | — |
| result_arg_types_test.test | RUN | 0.146287 | 0.351838 | 0.455237 | 0.001126 | 0.001386 | 0.001100 |
| result_arg_n_types_test.test | RUN | 0.159546 | 0.382262 | 0.538355 | 0.001151 | 0.001286 | 0.001160 |
| test_bad_function_call_shared.test | RUN | 0.129200 | 0.315972 | 0.388509 | 0.001293 | 0.001091 | 0.001274 |
| test_bad_function_call_static.test | RUN | 0.128968 | 0.317921 | 0.380532 | 0.001189 | 0.001333 | 0.001044 |
| mixed_cxxstd_shared.test | RUN | 0.138483 | 0.386749 | 0.432919 | 0.001254 | 0.001224 | 0.001362 |
| mixed_cxxstd_static.test | RUN | 0.137609 | 0.386277 | 0.439326 | 0.001300 | 0.001218 | 0.001282 |
| mixed_cxxstd_shared_0x.test | RUN | 0.138159 | 0.384241 | 0.434359 | 0.001209 | 0.001397 | 0.001398 |
| mixed_cxxstd_static_0x.test | RUN | 0.141247 | 0.385157 | 0.425023 | 0.001044 | 0.001322 | 0.001212 |
| mixed_cxxstd_shared_14.test | RUN | 0.138562 | 0.386272 | 0.435226 | 0.001327 | 0.001528 | 0.001195 |
| mixed_cxxstd_static_14.test | RUN | 0.137233 | 0.387835 | 0.432284 | 0.001238 | 0.001474 | 0.001153 |
| return_function_shared.test | RUN | 0.136501 | 0.388564 | 0.420124 | 0.001265 | 0.001335 | 0.001349 |
| return_function_static.test | RUN | 0.137090 | 0.383966 | 0.418669 | 0.001168 | 0.001344 | 0.001142 |
| return_function_shared_0x.test | RUN | 0.135908 | 0.386826 | 0.421855 | 0.001373 | 0.001404 | 0.001331 |
| return_function_static_0x.test | RUN | 0.139160 | 0.386025 | 0.426799 | 0.001188 | 0.001352 | 0.001136 |
| return_function_shared_14.test | RUN | 0.133910 | 0.384383 | 0.427856 | 0.001332 | 0.001295 | 0.001185 |
| return_function_static_14.test | RUN | 0.136879 | 0.385064 | 0.418430 | 0.001173 | 0.001404 | 0.001179 |
| quick.test | RUN | 0.139855 | 0.389743 | 0.419816 | 0.001320 | 0.001471 | 0.001051 |
| issue_42.test | COMPILE | 0.106254 | 0.254308 | 0.274728 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.180019 | 0.535380 | 0.618867 | 0.001077 | 0.001410 | 0.001139 |
| contains_test_no_rtti.test | RUN | 0.168226 | 0.618125 | 0.594966 | 0.001208 | 0.001220 | 0.001101 |
| contains2_test_no_rtti.test | RUN | 0.145832 | 0.453199 | 0.458123 | 0.001192 | 0.001230 | 0.001134 |
| contains3_test.test | RUN | 0.136388 | 0.350830 | 0.404304 | 0.001220 | 0.001306 | 0.001111 |
| contains3_test_no_rtti.test | RUN | 0.102990 | 0.290054 | 0.272068 | 0.000853 | 0.000921 | 0.000821 |
| issue_53.test | COMPILE | 0.080345 | 0.194487 | 0.202800 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.001× | 0.981×, 1.020× | 0.993× |
| clang | 0.983× | 0.979×, 0.987× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52910826791).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.000744s | 0.000743s | 0.000721s | byte equality observed |
| contains2_test.test | 10 | 0.000728s | 0.000727s | 0.000727s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.000727s | 0.000728s | 0.000723s | byte equality observed |
| contains3_test.test | 10 | 0.000734s | 0.000729s | 0.000716s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.000732s | 0.000729s | 0.000720s | byte equality observed |
| contains_test.test | 10 | 0.000724s | 0.000728s | 0.000732s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.000717s | 0.000738s | 0.000734s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.000723s | 0.000727s | 0.000728s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.000738s | 0.000744s | 0.000725s | byte equality observed |
| function_arith_portable.test | 10 | 0.000730s | 0.000724s | 0.000737s | byte equality observed |
| function_n_test.test | 10 | 0.000742s | 0.000737s | 0.000740s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.000702s | 0.000708s | 0.000702s | byte equality observed |
| function_ref_portable.test | 10 | 0.000702s | 0.000696s | 0.000691s | byte equality observed |
| function_test.test | 10 | 0.000773s | 0.000773s | 0.000757s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.000765s | 0.000777s | 0.000761s | byte equality observed |
| lambda_test.test | 10 | 0.000733s | 0.000766s | 0.000723s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.000747s | 0.000770s | 0.000728s | byte equality observed |
| mem_fun_portable.test | 10 | 0.000780s | 0.000819s | 0.000719s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.000844s | 0.000840s | 0.000774s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.000807s | 0.000861s | 0.000772s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.000835s | 0.000860s | 0.000767s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.000820s | 0.000781s | 0.000828s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.000792s | 0.000799s | 0.000799s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.000792s | 0.000786s | 0.000809s | byte equality observed |
| nothrow_swap.test | 10 | 0.000790s | 0.000799s | 0.000816s | byte equality observed |
| quick.test | 10 | 0.000793s | 0.000828s | 0.000789s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.000803s | 0.000806s | 0.000782s | byte equality observed |
| result_arg_types_test.test | 10 | 0.000818s | 0.000749s | 0.000792s | byte equality observed |
| return_function_shared.test | 10 | 0.000858s | 0.000827s | 0.000841s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.000859s | 0.000825s | 0.000835s | byte equality observed |
| return_function_shared_14.test | 10 | 0.000835s | 0.000855s | 0.000837s | byte equality observed |
| return_function_static.test | 10 | 0.000800s | 0.000797s | 0.000779s | byte equality observed |
| return_function_static_0x.test | 10 | 0.000791s | 0.000801s | 0.000787s | byte equality observed |
| return_function_static_14.test | 10 | 0.000807s | 0.000808s | 0.000778s | byte equality observed |
| rvalues_test.test | 10 | 0.000804s | 0.000791s | 0.000794s | byte equality observed |
| stateless_test.test | 10 | 0.000785s | 0.000773s | 0.000768s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.000765s | 0.000781s | 0.000772s | byte equality observed |
| std_bind_portable.test | 10 | 0.000759s | 0.000743s | 0.000760s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.000792s | 0.000771s | 0.000763s | byte equality observed |
| sum_avg_portable.test | 10 | 0.000767s | 0.000774s | 0.000756s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.000867s | 0.000848s | 0.000842s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.000826s | 0.000800s | 0.000813s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52910826791).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
