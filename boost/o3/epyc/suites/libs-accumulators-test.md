# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.722029 | 2.031517 | 2.378942 | 0.003455 | 0.003589 | 0.003395 |
| covariance.test | RUN | 1.383321 | 5.184515 | 6.073263 | 0.003496 | 0.003532 | 0.003716 |
| droppable.test | RUN | 0.879927 | 2.747352 | 3.222909 | 0.003255 | 0.003449 | 0.003533 |
| error_of.test | RUN | 0.966122 | 2.726239 | 3.501925 | 0.003162 | 0.003265 | 0.003373 |
| extended_p_square.test | RUN | 1.038925 | 3.324467 | 3.531703 | 0.004928 | 0.005177 | 0.004245 |
| extended_p_square_quantile.test | RUN | 1.348829 | 5.424155 | 5.104520 | 0.008887 | 0.009416 | 0.007371 |
| external_accumulator.test | RUN | 0.909452 | 2.679809 | 3.136425 | 0.003061 | 0.003453 | 0.003019 |
| external_weights.test | RUN | 0.755114 | 1.953957 | 2.528244 | 0.002925 | 0.003305 | 0.003268 |
| kurtosis.test | RUN | 1.180083 | 3.330131 | 4.251100 | 0.005034 | 0.005090 | 0.004566 |
| max.test | RUN | 0.735930 | 2.032565 | 2.380224 | 0.004573 | 0.003293 | 0.003490 |
| mean.test | RUN | 0.960083 | 2.744069 | 3.451014 | 0.003494 | 0.003635 | 0.003523 |
| median.test | RUN | 1.353777 | 5.526106 | 5.182389 | 0.123285 | 0.159268 | 0.113200 |
| min.test | RUN | 0.750957 | 1.966212 | 2.341501 | 0.003272 | 0.003437 | 0.003489 |
| moment.test | RUN | 0.834595 | 2.277436 | 2.760879 | 0.003495 | 0.003392 | 0.002908 |
| p_square_cumul_dist.test | RUN | 1.081806 | 3.895316 | 3.866991 | 0.912135 | 1.063217 | 0.805080 |
| p_square_quantile.test | RUN | 0.934129 | 3.531910 | 3.230562 | 0.026789 | 0.027103 | 0.024787 |
| reference.test | RUN | 0.819957 | 2.298423 | 2.796498 | 0.003335 | 0.003257 | 0.003416 |
| rolling_count.test | RUN | 0.845144 | 2.522481 | 2.658178 | 0.003521 | 0.003557 | 0.003698 |
| rolling_sum.test | RUN | 0.838688 | 2.474560 | 2.829173 | 0.003625 | 0.003617 | 0.003262 |
| rolling_mean.test | RUN | 1.182195 | 4.554153 | 4.644740 | 0.003691 | 0.003574 | 0.003547 |
| rolling_variance.test | RUN | 1.316957 | 5.301493 | 5.248595 | 0.003583 | 0.003567 | 0.003394 |
| rolling_moment.test | RUN | 1.058415 | 3.098236 | 3.492735 | 0.003774 | 0.003612 | 0.003639 |
| skewness.test | RUN | 1.110716 | 3.129812 | 3.886431 | 0.005007 | 0.005069 | 0.004435 |
| sum.test | RUN | 0.771733 | 2.213370 | 2.528513 | 0.003272 | 0.003564 | 0.003190 |
| sum_kahan.test | RUN | 0.837429 | 2.322422 | 2.701776 | 0.017349 | 0.028112 | 0.017032 |
| tail.test | RUN | 0.896849 | 3.235897 | 3.048088 | 0.003510 | 0.003378 | 0.003229 |
| tail_mean.test | RUN | 1.242734 | 3.785363 | 4.469078 | 0.021944 | 0.027864 | 0.022398 |
| tail_quantile.test | RUN | 1.026815 | 3.109076 | 3.455806 | 0.022532 | 0.031733 | 0.023803 |
| variance.test | RUN | 0.986975 | 2.694642 | 3.364005 | 0.003464 | 0.003280 | 0.003493 |
| vector.test | RUN | 1.071510 | 3.488302 | 4.107306 | 0.003300 | 0.003459 | 0.003131 |
| weighted_covariance.test | RUN | 1.466034 | 5.290720 | 6.205319 | 0.003208 | 0.003465 | 0.003237 |
| weighted_extended_p_square.test | RUN | 0.986678 | 3.118887 | 3.112173 | 0.022245 | 0.025110 | 0.019830 |
| weighted_kurtosis.test | RUN | 1.119536 | 3.194712 | 3.907856 | 0.004478 | 0.005640 | 0.004353 |
| weighted_mean.test | RUN | 0.982611 | 2.707072 | 3.391443 | 0.002911 | 0.003242 | 0.003050 |
| weighted_median.test | RUN | 1.248639 | 3.783412 | 4.409447 | 1.068877 | 1.180239 | 1.099145 |
| weighted_moment.test | RUN | 0.781151 | 2.106627 | 2.552351 | 0.003007 | 0.003247 | 0.003069 |
| weighted_p_square_cumul_dist.test | RUN | 0.955351 | 3.198126 | 3.122333 | 0.117918 | 0.137608 | 0.110305 |
| weighted_p_square_quantile.test | RUN | 0.891521 | 3.127486 | 2.600619 | 0.028298 | 0.031034 | 0.025719 |
| weighted_skewness.test | RUN | 1.080679 | 2.887544 | 3.725320 | 0.004658 | 0.005430 | 0.004278 |
| weighted_sum.test | RUN | 0.609698 | 1.755461 | 2.025154 | 0.003235 | 0.003407 | 0.003015 |
| weighted_sum_kahan.test | RUN | 0.716152 | 1.857241 | 2.144366 | 0.009744 | 0.015631 | 0.009990 |
| weighted_variance.test | RUN | 1.179675 | 3.402381 | 4.318466 | 0.003081 | 0.003653 | 0.003254 |
| valarray.test | RUN | 1.086576 | 3.320737 | 3.948444 | 0.003246 | 0.003380 | 0.003097 |
| tail_variate_means.test | RUN | 1.390727 | 5.322802 | 5.385506 | 0.003216 | 0.003143 | 0.002997 |
| pot_quantile.test | RUN | 1.739966 | 5.827781 | 6.588149 | 0.013166 | 0.013269 | 0.010860 |
| weighted_pot_quantile.test | RUN | 1.730667 | 5.744053 | 6.648029 | 0.027547 | 0.031237 | 0.025550 |
| weighted_tail_mean.test | RUN | 1.555918 | 4.555626 | 5.602374 | 0.021981 | 0.026674 | 0.019666 |
| weighted_tail_quantile.test | RUN | 1.585971 | 4.043751 | 5.159990 | 0.020096 | 0.023169 | 0.019546 |
| weighted_tail_variate_means.test | RUN | 1.672613 | 4.972181 | 5.853969 | 0.002491 | 0.002422 | 0.002207 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.154× | 1.144×, 1.164× | 0.994× |
| clang | 0.939× | 0.925×, 0.952× | 0.992× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53202787784).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.002632s | 0.002641s | 0.002657s | byte equality observed |
| covariance.test | 1 | 0.002731s | 0.002595s | 0.002645s | byte equality observed |
| droppable.test | 1 | 0.002775s | 0.002638s | 0.002594s | byte equality observed |
| error_of.test | 1 | 0.002570s | 0.002420s | 0.002543s | byte equality observed |
| extended_p_square.test | 4 | 0.003700s | 0.003583s | 0.003447s | byte equality observed |
| extended_p_square_quantile.test | 3 | 0.007448s | 0.007623s | 0.006338s | byte equality observed |
| external_accumulator.test | 4 | 0.002277s | 0.002154s | 0.002245s | byte equality observed |
| external_weights.test | 5 | 0.002118s | 0.002069s | 0.002034s | byte equality observed |
| kurtosis.test | 5 | 0.003734s | 0.003851s | 0.002930s | byte equality observed |
| max.test | 7 | 0.002260s | 0.002040s | 0.002147s | byte equality observed |
| mean.test | 6 | 0.002262s | 0.002172s | 0.002174s | byte equality observed |
| median.test | 1 | 0.113504s | 0.124950s | 0.097584s | byte equality observed |
| min.test | 7 | 0.002239s | 0.002095s | 0.002127s | byte equality observed |
| moment.test | 5 | 0.002223s | 0.002141s | 0.002107s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.819679s | 0.980001s | 0.735519s | byte equality observed |
| p_square_quantile.test | 1 | 0.024603s | 0.027168s | 0.024160s | byte equality observed |
| pot_quantile.test | 2 | 0.011759s | 0.011677s | 0.009930s | byte equality observed |
| reference.test | 8 | 0.002365s | 0.002209s | 0.002264s | byte equality observed |
| rolling_count.test | 8 | 0.002237s | 0.002203s | 0.002206s | byte equality observed |
| rolling_mean.test | 7 | 0.002415s | 0.002211s | 0.002230s | byte equality observed |
| rolling_moment.test | 8 | 0.002336s | 0.002308s | 0.002300s | byte equality observed |
| rolling_sum.test | 5 | 0.002254s | 0.002148s | 0.002161s | byte equality observed |
| rolling_variance.test | 3 | 0.002374s | 0.002247s | 0.002273s | byte equality observed |
| skewness.test | 5 | 0.003727s | 0.003876s | 0.003266s | byte equality observed |
| sum.test | 8 | 0.002296s | 0.002127s | 0.002148s | byte equality observed |
| sum_kahan.test | 1 | 0.015951s | 0.026820s | 0.015749s | byte equality observed |
| tail.test | 7 | 0.002261s | 0.002117s | 0.002261s | byte equality observed |
| tail_mean.test | 1 | 0.020150s | 0.022538s | 0.020521s | byte equality observed |
| tail_quantile.test | 1 | 0.023135s | 0.029159s | 0.022440s | byte equality observed |
| tail_variate_means.test | 5 | 0.002254s | 0.002085s | 0.002051s | byte equality observed |
| valarray.test | 6 | 0.002123s | 0.002071s | 0.002084s | byte equality observed |
| variance.test | 8 | 0.002240s | 0.002219s | 0.002133s | byte equality observed |
| vector.test | 8 | 0.002094s | 0.002115s | 0.002080s | byte equality observed |
| weighted_covariance.test | 8 | 0.002135s | 0.002011s | 0.002071s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.020663s | 0.022449s | 0.019942s | byte equality observed |
| weighted_kurtosis.test | 4 | 0.003729s | 0.004252s | 0.003152s | byte equality observed |
| weighted_mean.test | 8 | 0.002126s | 0.002023s | 0.002027s | byte equality observed |
| weighted_median.test | 1 | 1.002750s | 1.116934s | 1.002711s | byte equality observed |
| weighted_moment.test | 7 | 0.002123s | 0.001988s | 0.002040s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.126405s | 0.156327s | 0.112604s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.029185s | 0.033579s | 0.025952s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.026981s | 0.027653s | 0.024032s | byte equality observed |
| weighted_skewness.test | 4 | 0.004093s | 0.004709s | 0.003416s | byte equality observed |
| weighted_sum.test | 8 | 0.002300s | 0.002179s | 0.002040s | byte equality observed |
| weighted_sum_kahan.test | 2 | 0.009104s | 0.014469s | 0.008913s | byte equality observed |
| weighted_tail_mean.test | 1 | 0.020469s | 0.023228s | 0.020787s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.022839s | 0.026402s | 0.021847s | byte equality observed |
| weighted_tail_variate_means.test | 6 | 0.002308s | 0.002207s | 0.002143s | byte equality observed |
| weighted_variance.test | 7 | 0.002482s | 0.002469s | 0.002282s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53202787784).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
