# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.251448 | 1.390426 | 1.144632 | 0.001180 | 0.001364 | 0.001218 |
| function_test_no_rtti.test | RUN | 0.249060 | 1.385620 | 1.159526 | 0.001246 | 0.001271 | 0.001247 |
| function_n_test.test | RUN | 0.233102 | 1.119081 | 0.966055 | 0.001291 | 0.001341 | 0.001211 |
| allocator_test.test | RUN | 0.178032 | 0.633049 | 0.635148 | 0.001419 | 0.001297 | 0.001344 |
| stateless_test.test | RUN | 0.133181 | 0.328777 | 0.406388 | 0.001214 | 0.001267 | 0.001344 |
| lambda_test.test | RUN | 0.277914 | 0.814711 | 0.863963 | 0.001211 | 0.001253 | 0.001273 |
| function_test_fail1.test | COMPILE_FAIL | 0.098874 | 0.221660 | 0.266789 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.100762 | 0.227965 | 0.268179 | — | — | — |
| function_30.test | COMPILE | 0.101736 | 0.230007 | 0.281616 | — | — | — |
| function_30_repeat.test | COMPILE | 0.101292 | 0.236461 | 0.277818 | — | — | — |
| function_arith_cxx98.test | RUN | 0.137340 | 0.402020 | 0.437307 | 0.001206 | 0.000989 | 0.001253 |
| function_arith_portable.test | RUN | 0.136195 | 0.375208 | 0.409575 | 0.001249 | 0.001301 | 0.001094 |
| sum_avg_cxx98.test | RUN | 0.127902 | 0.330147 | 0.388224 | 0.001294 | 0.001137 | 0.001295 |
| sum_avg_portable.test | RUN | 0.130988 | 0.296605 | 0.375274 | 0.001192 | 0.001462 | 0.001144 |
| mem_fun_cxx98.test | RUN | 0.151597 | 0.477569 | 0.486603 | 0.001318 | 0.001334 | 0.001348 |
| mem_fun_portable.test | RUN | 0.147491 | 0.426813 | 0.460145 | 0.001113 | 0.001151 | 0.001357 |
| std_bind_cxx98.test | RUN | 0.137038 | 0.389258 | 0.429084 | 0.001225 | 0.001297 | 0.001345 |
| std_bind_portable.test | RUN | 0.138081 | 0.365382 | 0.391183 | 0.001199 | 0.001334 | 0.001392 |
| function_ref_cxx98.test | RUN | 0.127394 | 0.321748 | 0.391355 | 0.001205 | 0.001230 | 0.001401 |
| function_ref_portable.test | RUN | 0.126050 | 0.296747 | 0.379907 | 0.001250 | 0.001392 | 0.001139 |
| contains_test.test | RUN | 0.165052 | 0.631668 | 0.617939 | 0.001263 | 0.001255 | 0.001242 |
| contains2_test.test | RUN | 0.147269 | 0.450466 | 0.479477 | 0.001185 | 0.001141 | 0.001247 |
| nothrow_swap.test | RUN | 0.138020 | 0.421442 | 0.459357 | 0.001314 | 0.001392 | 0.001161 |
| rvalues_test.test | RUN | 0.160801 | 0.503243 | 0.534088 | 0.001291 | 0.001209 | 0.001170 |
| function_typeof_test.test | COMPILE | 0.097758 | 0.226627 | 0.273941 | — | — | — |
| result_arg_types_test.test | RUN | 0.149605 | 0.353660 | 0.468890 | 0.001182 | 0.001273 | 0.001194 |
| result_arg_n_types_test.test | RUN | 0.159619 | 0.390663 | 0.552488 | 0.001298 | 0.001473 | 0.001158 |
| test_bad_function_call_shared.test | RUN | 0.132902 | 0.326749 | 0.401308 | 0.001407 | 0.001426 | 0.001199 |
| test_bad_function_call_static.test | RUN | 0.131678 | 0.327000 | 0.392287 | 0.001120 | 0.001220 | 0.001140 |
| mixed_cxxstd_shared.test | RUN | 0.141372 | 0.387580 | 0.433910 | 0.001342 | 0.001365 | 0.001255 |
| mixed_cxxstd_static.test | RUN | 0.142986 | 0.387495 | 0.437266 | 0.001271 | 0.001227 | 0.001177 |
| mixed_cxxstd_shared_0x.test | RUN | 0.140583 | 0.384682 | 0.443461 | 0.001385 | 0.001354 | 0.001320 |
| mixed_cxxstd_static_0x.test | RUN | 0.140466 | 0.387037 | 0.440092 | 0.001210 | 0.001493 | 0.001166 |
| mixed_cxxstd_shared_14.test | RUN | 0.138491 | 0.387844 | 0.440682 | 0.001244 | 0.001413 | 0.001183 |
| mixed_cxxstd_static_14.test | RUN | 0.136458 | 0.388183 | 0.440628 | 0.001290 | 0.001180 | 0.001238 |
| return_function_shared.test | RUN | 0.133799 | 0.388337 | 0.434998 | 0.001395 | 0.001540 | 0.001267 |
| return_function_static.test | RUN | 0.136455 | 0.392610 | 0.433322 | 0.001355 | 0.001276 | 0.001060 |
| return_function_shared_0x.test | RUN | 0.130907 | 0.395280 | 0.428855 | 0.001246 | 0.001586 | 0.001362 |
| return_function_static_0x.test | RUN | 0.136986 | 0.393578 | 0.423215 | 0.001373 | 0.001480 | 0.001262 |
| return_function_shared_14.test | RUN | 0.135730 | 0.397129 | 0.427721 | 0.001374 | 0.001531 | 0.001170 |
| return_function_static_14.test | RUN | 0.137099 | 0.385658 | 0.431968 | 0.001234 | 0.001323 | 0.001272 |
| quick.test | RUN | 0.136799 | 0.390486 | 0.414009 | 0.001292 | 0.001346 | 0.001184 |
| issue_42.test | COMPILE | 0.106447 | 0.251723 | 0.293961 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.181085 | 0.527928 | 0.637400 | 0.001290 | 0.001178 | 0.001209 |
| contains_test_no_rtti.test | RUN | 0.170685 | 0.622911 | 0.602960 | 0.001237 | 0.001286 | 0.001050 |
| contains2_test_no_rtti.test | RUN | 0.150017 | 0.446449 | 0.473326 | 0.001143 | 0.001344 | 0.001131 |
| contains3_test.test | RUN | 0.137583 | 0.351915 | 0.416799 | 0.000937 | 0.001171 | 0.001200 |
| contains3_test_no_rtti.test | RUN | 0.093514 | 0.284889 | 0.266508 | 0.000924 | 0.001320 | 0.000827 |
| issue_53.test | COMPILE | 0.082945 | 0.204118 | 0.202654 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.012× | 1.013×, 1.012× | 0.994× |
| clang | 0.983× | 0.973×, 0.993× | 1.017× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53260633985).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.000742s | 0.000751s | 0.000751s | byte equality observed |
| contains2_test.test | 10 | 0.000726s | 0.000742s | 0.000743s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.000735s | 0.000741s | 0.000734s | byte equality observed |
| contains3_test.test | 10 | 0.000730s | 0.000749s | 0.000726s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.000727s | 0.000723s | 0.000752s | byte equality observed |
| contains_test.test | 10 | 0.000733s | 0.000743s | 0.000716s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.000717s | 0.000761s | 0.000730s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.000716s | 0.000737s | 0.000709s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.000726s | 0.000745s | 0.000743s | byte equality observed |
| function_arith_portable.test | 10 | 0.000726s | 0.000754s | 0.000745s | byte equality observed |
| function_n_test.test | 10 | 0.000738s | 0.000738s | 0.000744s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.000688s | 0.000719s | 0.000724s | byte equality observed |
| function_ref_portable.test | 10 | 0.000692s | 0.000715s | 0.000731s | byte equality observed |
| function_test.test | 10 | 0.000763s | 0.000773s | 0.000764s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.000780s | 0.000779s | 0.000767s | byte equality observed |
| lambda_test.test | 10 | 0.000729s | 0.000741s | 0.000720s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.000732s | 0.000765s | 0.000728s | byte equality observed |
| mem_fun_portable.test | 10 | 0.000739s | 0.000816s | 0.000720s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.000823s | 0.000865s | 0.000772s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.000859s | 0.000864s | 0.000781s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.000843s | 0.000857s | 0.000767s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.000811s | 0.000823s | 0.000749s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.000824s | 0.000789s | 0.000818s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.000831s | 0.000806s | 0.000822s | byte equality observed |
| nothrow_swap.test | 10 | 0.000828s | 0.000829s | 0.000825s | byte equality observed |
| quick.test | 10 | 0.000822s | 0.000787s | 0.000786s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.000811s | 0.000810s | 0.000805s | byte equality observed |
| result_arg_types_test.test | 10 | 0.000822s | 0.000832s | 0.000797s | byte equality observed |
| return_function_shared.test | 10 | 0.000866s | 0.000885s | 0.000846s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.000876s | 0.000892s | 0.000882s | byte equality observed |
| return_function_shared_14.test | 10 | 0.000869s | 0.000859s | 0.000871s | byte equality observed |
| return_function_static.test | 10 | 0.000810s | 0.000808s | 0.000838s | byte equality observed |
| return_function_static_0x.test | 10 | 0.000805s | 0.000853s | 0.000789s | byte equality observed |
| return_function_static_14.test | 10 | 0.000821s | 0.000848s | 0.000825s | byte equality observed |
| rvalues_test.test | 10 | 0.000809s | 0.000823s | 0.000835s | byte equality observed |
| stateless_test.test | 10 | 0.000834s | 0.000814s | 0.000827s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.000791s | 0.000777s | 0.000789s | byte equality observed |
| std_bind_portable.test | 10 | 0.000782s | 0.000789s | 0.000777s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.000794s | 0.000790s | 0.000760s | byte equality observed |
| sum_avg_portable.test | 10 | 0.000793s | 0.000772s | 0.000785s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.000862s | 0.000849s | 0.000847s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.000832s | 0.000834s | 0.000828s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53260633985).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
