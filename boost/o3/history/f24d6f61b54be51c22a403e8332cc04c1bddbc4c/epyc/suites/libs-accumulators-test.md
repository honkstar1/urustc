# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.545678 | 1.584876 | 1.687480 | 0.003324 | 0.003053 | 0.002804 |
| covariance.test | RUN | 1.129732 | 4.405950 | 4.724406 | 0.003245 | 0.003353 | 0.003255 |
| droppable.test | RUN | 0.699613 | 2.232614 | 2.361090 | 0.004191 | 0.003323 | 0.003022 |
| error_of.test | RUN | 0.768789 | 2.155684 | 2.588783 | 0.002776 | 0.003274 | 0.002946 |
| extended_p_square.test | RUN | 0.814334 | 2.724621 | 2.761362 | 0.004354 | 0.004541 | 0.003901 |
| extended_p_square_quantile.test | RUN | 1.075462 | 4.403548 | 3.899117 | 0.007415 | 0.007893 | 0.006295 |
| external_accumulator.test | RUN | 0.687121 | 2.085860 | 2.381243 | 0.003116 | 0.003167 | 0.002933 |
| external_weights.test | RUN | 0.597537 | 1.684156 | 1.866832 | 0.003040 | 0.002897 | 0.002902 |
| kurtosis.test | RUN | 0.939079 | 2.735882 | 3.077038 | 0.003841 | 0.004807 | 0.003753 |
| max.test | RUN | 0.573690 | 1.609035 | 1.784472 | 0.002899 | 0.003039 | 0.003341 |
| mean.test | RUN | 0.740358 | 2.324881 | 2.540617 | 0.003306 | 0.003160 | 0.002646 |
| median.test | RUN | 1.039529 | 4.598263 | 3.930611 | 0.096249 | 0.098517 | 0.090842 |
| min.test | RUN | 0.562885 | 1.610842 | 1.724499 | 0.003095 | 0.002961 | 0.002958 |
| moment.test | RUN | 0.647259 | 1.869942 | 2.062386 | 0.003143 | 0.003203 | 0.003078 |
| p_square_cumul_dist.test | RUN | 0.879568 | 3.185162 | 2.923693 | 0.704413 | 0.757904 | 0.652741 |
| p_square_quantile.test | RUN | 0.781326 | 2.853815 | 2.433282 | 0.022006 | 0.021456 | 0.020287 |
| reference.test | RUN | 0.670182 | 1.758267 | 2.085037 | 0.003085 | 0.003139 | 0.003163 |
| rolling_count.test | RUN | 0.698968 | 2.001888 | 2.118531 | 0.002993 | 0.003127 | 0.003222 |
| rolling_sum.test | RUN | 0.670436 | 2.060648 | 2.121169 | 0.003260 | 0.003093 | 0.003240 |
| rolling_mean.test | RUN | 0.912101 | 3.684352 | 3.662913 | 0.003029 | 0.003387 | 0.003291 |
| rolling_variance.test | RUN | 1.007294 | 4.347501 | 4.297723 | 0.003263 | 0.003438 | 0.003246 |
| rolling_moment.test | RUN | 0.830061 | 2.506683 | 2.708326 | 0.003327 | 0.003344 | 0.003312 |
| skewness.test | RUN | 0.893916 | 2.549872 | 3.069730 | 0.004204 | 0.004870 | 0.004158 |
| sum.test | RUN | 0.625476 | 1.773466 | 1.961172 | 0.003103 | 0.003205 | 0.003145 |
| sum_kahan.test | RUN | 0.669053 | 1.901873 | 2.060068 | 0.012162 | 0.021396 | 0.011254 |
| tail.test | RUN | 0.719726 | 2.655104 | 2.418892 | 0.003075 | 0.003089 | 0.003251 |
| tail_mean.test | RUN | 0.997437 | 3.107295 | 3.581204 | 0.018124 | 0.022772 | 0.018350 |
| tail_quantile.test | RUN | 0.824102 | 2.553380 | 2.729401 | 0.020891 | 0.025111 | 0.019100 |
| variance.test | RUN | 0.765676 | 2.193892 | 2.628121 | 0.003005 | 0.003008 | 0.003116 |
| vector.test | RUN | 0.834235 | 2.659805 | 3.293747 | 0.002939 | 0.002869 | 0.003160 |
| weighted_covariance.test | RUN | 1.136531 | 4.242768 | 4.873146 | 0.002928 | 0.002430 | 0.003067 |
| weighted_extended_p_square.test | RUN | 0.752059 | 2.353719 | 2.433638 | 0.017555 | 0.019699 | 0.015809 |
| weighted_kurtosis.test | RUN | 0.863305 | 2.376704 | 3.039106 | 0.003696 | 0.005137 | 0.003978 |
| weighted_mean.test | RUN | 0.746725 | 2.192245 | 2.649953 | 0.002640 | 0.002899 | 0.003121 |
| weighted_median.test | RUN | 0.964816 | 2.964028 | 3.546043 | 0.896855 | 0.903585 | 0.893336 |
| weighted_moment.test | RUN | 0.595661 | 1.645255 | 1.951704 | 0.002887 | 0.002775 | 0.003002 |
| weighted_p_square_cumul_dist.test | RUN | 0.739849 | 2.371287 | 2.476579 | 0.094507 | 0.122727 | 0.088031 |
| weighted_p_square_quantile.test | RUN | 0.705818 | 2.323301 | 2.122371 | 0.020798 | 0.024440 | 0.020866 |
| weighted_skewness.test | RUN | 0.862946 | 2.278137 | 2.927550 | 0.003328 | 0.004737 | 0.003872 |
| weighted_sum.test | RUN | 0.474209 | 1.320198 | 1.562556 | 0.002866 | 0.002855 | 0.002920 |
| weighted_sum_kahan.test | RUN | 0.588608 | 1.458095 | 1.662475 | 0.007121 | 0.012267 | 0.007200 |
| weighted_variance.test | RUN | 0.868337 | 2.661629 | 3.410778 | 0.003108 | 0.003422 | 0.003071 |
| valarray.test | RUN | 0.832130 | 2.582927 | 3.226657 | 0.003075 | 0.003004 | 0.002756 |
| tail_variate_means.test | RUN | 1.070069 | 4.314089 | 4.460681 | 0.003097 | 0.003091 | 0.002895 |
| pot_quantile.test | RUN | 1.345719 | 4.761722 | 5.188331 | 0.010474 | 0.011213 | 0.009466 |
| weighted_pot_quantile.test | RUN | 1.428135 | 4.708790 | 5.194463 | 0.020434 | 0.023329 | 0.021363 |
| weighted_tail_mean.test | RUN | 1.229582 | 3.642222 | 4.330303 | 0.018947 | 0.023170 | 0.016365 |
| weighted_tail_quantile.test | RUN | 1.271861 | 3.081575 | 3.909073 | 0.015992 | 0.017803 | 0.015978 |
| weighted_tail_variate_means.test | RUN | 1.402220 | 4.041222 | 4.731835 | 0.002318 | 0.002239 | 0.002320 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.121× | 1.132×, 1.110× | 1.004× |
| clang | 0.956× | 0.958×, 0.955× | 1.003× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52977589836).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.002331s | 0.002435s | 0.002271s | byte equality observed |
| covariance.test | 1 | 0.002363s | 0.002415s | 0.002281s | byte equality observed |
| droppable.test | 1 | 0.002365s | 0.002448s | 0.002266s | byte equality observed |
| error_of.test | 1 | 0.002239s | 0.002210s | 0.002222s | byte equality observed |
| extended_p_square.test | 6 | 0.002935s | 0.003217s | 0.002872s | byte equality observed |
| extended_p_square_quantile.test | 4 | 0.005687s | 0.006246s | 0.005053s | byte equality observed |
| external_accumulator.test | 9 | 0.001884s | 0.001985s | 0.001797s | byte equality observed |
| external_weights.test | 8 | 0.001785s | 0.001840s | 0.001693s | byte equality observed |
| kurtosis.test | 6 | 0.002521s | 0.003370s | 0.002465s | byte equality observed |
| max.test | 8 | 0.001892s | 0.001916s | 0.001817s | byte equality observed |
| mean.test | 8 | 0.001898s | 0.001943s | 0.001804s | byte equality observed |
| median.test | 1 | 0.092069s | 0.098133s | 0.085634s | byte equality observed |
| min.test | 9 | 0.001899s | 0.001985s | 0.001904s | byte equality observed |
| moment.test | 5 | 0.001938s | 0.001936s | 0.001853s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.643717s | 0.733331s | 0.594795s | byte equality observed |
| p_square_quantile.test | 1 | 0.020612s | 0.021622s | 0.018474s | byte equality observed |
| pot_quantile.test | 3 | 0.008047s | 0.009774s | 0.007814s | byte equality observed |
| reference.test | 8 | 0.002002s | 0.002019s | 0.001941s | byte equality observed |
| rolling_count.test | 8 | 0.001983s | 0.001942s | 0.001865s | byte equality observed |
| rolling_mean.test | 9 | 0.002018s | 0.002020s | 0.001915s | byte equality observed |
| rolling_moment.test | 7 | 0.002021s | 0.002002s | 0.001880s | byte equality observed |
| rolling_sum.test | 8 | 0.001902s | 0.001927s | 0.001877s | byte equality observed |
| rolling_variance.test | 7 | 0.001984s | 0.001980s | 0.001915s | byte equality observed |
| skewness.test | 6 | 0.002613s | 0.003386s | 0.002643s | byte equality observed |
| sum.test | 8 | 0.001938s | 0.001922s | 0.001868s | byte equality observed |
| sum_kahan.test | 1 | 0.010909s | 0.019998s | 0.009673s | byte equality observed |
| tail.test | 9 | 0.001932s | 0.001958s | 0.001882s | byte equality observed |
| tail_mean.test | 2 | 0.017209s | 0.019468s | 0.017368s | byte equality observed |
| tail_quantile.test | 1 | 0.019806s | 0.023290s | 0.018927s | byte equality observed |
| tail_variate_means.test | 10 | 0.001882s | 0.001857s | 0.001772s | byte equality observed |
| valarray.test | 10 | 0.001836s | 0.001851s | 0.001816s | byte equality observed |
| variance.test | 8 | 0.001907s | 0.001965s | 0.001914s | byte equality observed |
| vector.test | 10 | 0.001841s | 0.001831s | 0.001761s | byte equality observed |
| weighted_covariance.test | 8 | 0.001838s | 0.001837s | 0.001749s | byte equality observed |
| weighted_extended_p_square.test | 2 | 0.016146s | 0.019604s | 0.015193s | byte equality observed |
| weighted_kurtosis.test | 5 | 0.002596s | 0.003820s | 0.002510s | byte equality observed |
| weighted_mean.test | 9 | 0.001828s | 0.001888s | 0.001749s | byte equality observed |
| weighted_median.test | 1 | 0.809943s | 0.879998s | 0.782573s | byte equality observed |
| weighted_moment.test | 5 | 0.001847s | 0.001879s | 0.001735s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.096321s | 0.128873s | 0.088604s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.020539s | 0.025551s | 0.019689s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.021113s | 0.022891s | 0.020021s | byte equality observed |
| weighted_skewness.test | 6 | 0.002848s | 0.004102s | 0.002784s | byte equality observed |
| weighted_sum.test | 10 | 0.001874s | 0.001847s | 0.001766s | byte equality observed |
| weighted_sum_kahan.test | 2 | 0.006434s | 0.011216s | 0.005665s | byte equality observed |
| weighted_tail_mean.test | 2 | 0.017785s | 0.020025s | 0.018020s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.018598s | 0.021754s | 0.018374s | byte equality observed |
| weighted_tail_variate_means.test | 9 | 0.001915s | 0.001978s | 0.001840s | byte equality observed |
| weighted_variance.test | 9 | 0.001957s | 0.002169s | 0.001880s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52977589836).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
