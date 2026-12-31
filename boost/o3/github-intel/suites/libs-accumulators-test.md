# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.559704 | 1.704593 | 1.844153 | 0.002383 | 0.002285 | 0.001814 |
| covariance.test | RUN | 1.127938 | 4.575695 | 4.779204 | 0.002504 | 0.002554 | 0.002167 |
| droppable.test | RUN | 0.696815 | 2.354959 | 2.522021 | 0.002216 | 0.002512 | 0.001972 |
| error_of.test | RUN | 0.764506 | 2.288587 | 2.747901 | 0.002100 | 0.002206 | 0.001819 |
| extended_p_square.test | RUN | 0.838548 | 2.969542 | 2.788696 | 0.003518 | 0.003859 | 0.003373 |
| extended_p_square_quantile.test | RUN | 1.061204 | 4.647644 | 4.073538 | 0.007171 | 0.007890 | 0.006764 |
| external_accumulator.test | RUN | 0.685622 | 2.249299 | 2.425941 | 0.002268 | 0.002266 | 0.002303 |
| external_weights.test | RUN | 0.593936 | 1.693079 | 1.983272 | 0.002266 | 0.002269 | 0.001720 |
| kurtosis.test | RUN | 0.909477 | 2.847307 | 3.222327 | 0.003154 | 0.003755 | 0.002794 |
| max.test | RUN | 0.557941 | 1.735242 | 1.817315 | 0.002482 | 0.002238 | 0.001997 |
| mean.test | RUN | 0.750431 | 2.397745 | 2.639388 | 0.002351 | 0.002540 | 0.002038 |
| median.test | RUN | 1.078157 | 4.868478 | 4.099683 | 0.113209 | 0.129438 | 0.101223 |
| min.test | RUN | 0.568519 | 1.704839 | 1.864622 | 0.002286 | 0.002194 | 0.001971 |
| moment.test | RUN | 0.648569 | 1.954464 | 2.141974 | 0.002317 | 0.002239 | 0.001945 |
| p_square_cumul_dist.test | RUN | 0.845638 | 3.386593 | 3.043920 | 0.794709 | 0.912714 | 0.705018 |
| p_square_quantile.test | RUN | 0.761354 | 2.998260 | 2.649472 | 0.022911 | 0.025271 | 0.021093 |
| reference.test | RUN | 0.643381 | 1.888244 | 2.163056 | 0.002151 | 0.002375 | 0.001943 |
| rolling_count.test | RUN | 0.655282 | 2.171648 | 2.099673 | 0.001906 | 0.002479 | 0.001908 |
| rolling_sum.test | RUN | 0.625121 | 2.098558 | 2.256314 | 0.002336 | 0.002328 | 0.002056 |
| rolling_mean.test | RUN | 0.935978 | 3.945219 | 3.646942 | 0.002605 | 0.002753 | 0.002224 |
| rolling_variance.test | RUN | 1.029116 | 4.624655 | 4.174734 | 0.002411 | 0.002378 | 0.002121 |
| rolling_moment.test | RUN | 0.805884 | 2.655544 | 2.799434 | 0.002511 | 0.002437 | 0.002172 |
| skewness.test | RUN | 0.882330 | 2.699730 | 3.091065 | 0.003305 | 0.004117 | 0.002889 |
| sum.test | RUN | 0.598188 | 1.893306 | 2.013719 | 0.002327 | 0.002320 | 0.002016 |
| sum_kahan.test | RUN | 0.651377 | 1.988549 | 2.089164 | 0.011354 | 0.018694 | 0.010976 |
| tail.test | RUN | 0.709399 | 2.780415 | 2.404397 | 0.002083 | 0.002444 | 0.001964 |
| tail_mean.test | RUN | 1.018977 | 3.214855 | 3.499311 | 0.019930 | 0.021133 | 0.019328 |
| tail_quantile.test | RUN | 0.807727 | 2.645889 | 2.683786 | 0.021838 | 0.025353 | 0.020516 |
| variance.test | RUN | 0.701342 | 2.389806 | 2.632506 | 0.002075 | 0.002326 | 0.001982 |
| vector.test | RUN | 0.859217 | 2.913688 | 3.241946 | 0.002274 | 0.002188 | 0.001926 |
| weighted_covariance.test | RUN | 1.122661 | 4.596063 | 4.798968 | 0.002246 | 0.002233 | 0.002000 |
| weighted_extended_p_square.test | RUN | 0.768491 | 2.681130 | 2.495088 | 0.018860 | 0.020826 | 0.017057 |
| weighted_kurtosis.test | RUN | 0.900706 | 2.657615 | 3.088396 | 0.002806 | 0.004169 | 0.002695 |
| weighted_mean.test | RUN | 0.762567 | 2.348427 | 2.664082 | 0.002294 | 0.001629 | 0.001861 |
| weighted_median.test | RUN | 0.994899 | 3.200762 | 3.468517 | 1.004331 | 1.055856 | 0.974699 |
| weighted_moment.test | RUN | 0.610448 | 1.768835 | 1.969159 | 0.002350 | 0.002224 | 0.002000 |
| weighted_p_square_cumul_dist.test | RUN | 0.758526 | 2.719948 | 2.319501 | 0.101425 | 0.118952 | 0.100897 |
| weighted_p_square_quantile.test | RUN | 0.707718 | 2.643834 | 2.263238 | 0.024564 | 0.026210 | 0.021929 |
| weighted_skewness.test | RUN | 0.764632 | 2.304867 | 2.891543 | 0.002648 | 0.004299 | 0.002700 |
| weighted_sum.test | RUN | 0.504700 | 1.466933 | 1.618210 | 0.002118 | 0.002232 | 0.001806 |
| weighted_sum_kahan.test | RUN | 0.551138 | 1.592315 | 1.695153 | 0.006812 | 0.010323 | 0.006414 |
| weighted_variance.test | RUN | 0.865582 | 2.919423 | 3.389553 | 0.002336 | 0.002247 | 0.002210 |
| valarray.test | RUN | 0.859036 | 2.787573 | 3.165540 | 0.002294 | 0.002159 | 0.001928 |
| tail_variate_means.test | RUN | 1.132777 | 4.422349 | 4.410953 | 0.002292 | 0.002361 | 0.002181 |
| pot_quantile.test | RUN | 1.351769 | 4.975036 | 5.258554 | 0.008603 | 0.010334 | 0.008700 |
| weighted_pot_quantile.test | RUN | 1.341452 | 4.885561 | 5.275077 | 0.022603 | 0.026669 | 0.022091 |
| weighted_tail_mean.test | RUN | 1.163314 | 3.810549 | 4.273794 | 0.019755 | 0.021807 | 0.015489 |
| weighted_tail_quantile.test | RUN | 1.117843 | 3.486372 | 4.008067 | 0.015743 | 0.018343 | 0.015317 |
| weighted_tail_variate_means.test | RUN | 1.227780 | 3.891108 | 4.637791 | 0.001576 | 0.001654 | 0.001434 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.118× | 1.112×, 1.123× | 1.009× |
| clang | 0.952× | 0.952×, 0.952× | 1.005× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52910826791).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.002008s | 0.001841s | 0.001719s | byte equality observed |
| covariance.test | 1 | 0.001936s | 0.001850s | 0.001724s | byte equality observed |
| droppable.test | 1 | 0.002010s | 0.001992s | 0.001948s | byte equality observed |
| error_of.test | 1 | 0.001967s | 0.001870s | 0.001765s | byte equality observed |
| extended_p_square.test | 5 | 0.002909s | 0.003044s | 0.002773s | byte equality observed |
| extended_p_square_quantile.test | 3 | 0.006265s | 0.006524s | 0.005933s | byte equality observed |
| external_accumulator.test | 7 | 0.001591s | 0.001561s | 0.001518s | byte equality observed |
| external_weights.test | 9 | 0.001515s | 0.001475s | 0.001481s | byte equality observed |
| kurtosis.test | 6 | 0.002351s | 0.003054s | 0.002328s | byte equality observed |
| max.test | 9 | 0.001571s | 0.001554s | 0.001514s | byte equality observed |
| mean.test | 8 | 0.001588s | 0.001579s | 0.001539s | byte equality observed |
| median.test | 1 | 0.107566s | 0.114289s | 0.098717s | byte equality observed |
| min.test | 10 | 0.001565s | 0.001531s | 0.001515s | byte equality observed |
| moment.test | 7 | 0.001568s | 0.001541s | 0.001534s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.685993s | 0.818866s | 0.622519s | byte equality observed |
| p_square_quantile.test | 1 | 0.021975s | 0.023946s | 0.020605s | byte equality observed |
| pot_quantile.test | 3 | 0.008090s | 0.009408s | 0.008085s | byte equality observed |
| reference.test | 10 | 0.001525s | 0.001521s | 0.001499s | byte equality observed |
| rolling_count.test | 10 | 0.001561s | 0.001526s | 0.001530s | byte equality observed |
| rolling_mean.test | 10 | 0.001625s | 0.001621s | 0.001606s | byte equality observed |
| rolling_moment.test | 8 | 0.001612s | 0.001603s | 0.001553s | byte equality observed |
| rolling_sum.test | 10 | 0.001571s | 0.001545s | 0.001530s | byte equality observed |
| rolling_variance.test | 8 | 0.001632s | 0.001618s | 0.001609s | byte equality observed |
| skewness.test | 6 | 0.002238s | 0.003021s | 0.002285s | byte equality observed |
| sum.test | 10 | 0.001539s | 0.001518s | 0.001506s | byte equality observed |
| sum_kahan.test | 2 | 0.010557s | 0.017520s | 0.010212s | byte equality observed |
| tail.test | 10 | 0.001528s | 0.001495s | 0.001490s | byte equality observed |
| tail_mean.test | 2 | 0.017808s | 0.017667s | 0.018017s | byte equality observed |
| tail_quantile.test | 1 | 0.020506s | 0.023839s | 0.020183s | byte equality observed |
| tail_variate_means.test | 8 | 0.001564s | 0.001533s | 0.001523s | byte equality observed |
| valarray.test | 10 | 0.001506s | 0.001508s | 0.001480s | byte equality observed |
| variance.test | 10 | 0.001567s | 0.001536s | 0.001550s | byte equality observed |
| vector.test | 10 | 0.001504s | 0.001484s | 0.001462s | byte equality observed |
| weighted_covariance.test | 10 | 0.001526s | 0.001443s | 0.001465s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.016970s | 0.022070s | 0.015889s | byte equality observed |
| weighted_kurtosis.test | 6 | 0.002255s | 0.003555s | 0.002293s | byte equality observed |
| weighted_mean.test | 10 | 0.001488s | 0.001469s | 0.001428s | byte equality observed |
| weighted_median.test | 1 | 0.874008s | 0.937023s | 0.860022s | byte equality observed |
| weighted_moment.test | 10 | 0.001463s | 0.001431s | 0.001414s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.106010s | 0.118627s | 0.099534s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.023065s | 0.027307s | 0.021721s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.021125s | 0.023465s | 0.020977s | byte equality observed |
| weighted_skewness.test | 5 | 0.002293s | 0.003543s | 0.002330s | byte equality observed |
| weighted_sum.test | 10 | 0.001430s | 0.001416s | 0.001400s | byte equality observed |
| weighted_sum_kahan.test | 3 | 0.005737s | 0.009321s | 0.005716s | byte equality observed |
| weighted_tail_mean.test | 2 | 0.017838s | 0.020756s | 0.018557s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.018777s | 0.024023s | 0.019547s | byte equality observed |
| weighted_tail_variate_means.test | 10 | 0.001487s | 0.001522s | 0.001465s | byte equality observed |
| weighted_variance.test | 10 | 0.001607s | 0.001783s | 0.001602s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52910826791).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
