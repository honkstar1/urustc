# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.565200 | 1.724776 | 1.907752 | 0.002392 | 0.002302 | 0.002126 |
| covariance.test | RUN | 1.099804 | 4.650364 | 5.010216 | 0.002270 | 0.002236 | 0.002393 |
| droppable.test | RUN | 0.698373 | 2.323745 | 2.525423 | 0.002181 | 0.002195 | 0.002210 |
| error_of.test | RUN | 0.764841 | 2.325323 | 2.775095 | 0.002018 | 0.002241 | 0.001825 |
| extended_p_square.test | RUN | 0.827371 | 2.944668 | 2.902576 | 0.003621 | 0.003714 | 0.003446 |
| extended_p_square_quantile.test | RUN | 1.065018 | 4.719807 | 4.216462 | 0.007186 | 0.007687 | 0.006378 |
| external_accumulator.test | RUN | 0.691344 | 2.270056 | 2.473095 | 0.002257 | 0.002337 | 0.001972 |
| external_weights.test | RUN | 0.592233 | 1.699495 | 2.042490 | 0.002309 | 0.002298 | 0.002144 |
| kurtosis.test | RUN | 0.906589 | 2.897094 | 3.346951 | 0.003005 | 0.004228 | 0.003049 |
| max.test | RUN | 0.565318 | 1.727989 | 1.892089 | 0.002116 | 0.002077 | 0.002125 |
| mean.test | RUN | 0.758932 | 2.454019 | 2.783189 | 0.002111 | 0.002467 | 0.002105 |
| median.test | RUN | 1.051974 | 4.955979 | 4.263452 | 0.111921 | 0.124899 | 0.106319 |
| min.test | RUN | 0.574471 | 1.726803 | 1.924003 | 0.001881 | 0.002342 | 0.002143 |
| moment.test | RUN | 0.644130 | 1.979404 | 2.196713 | 0.002223 | 0.002571 | 0.002172 |
| p_square_cumul_dist.test | RUN | 0.862804 | 3.452285 | 3.151879 | 0.817518 | 0.908806 | 0.704511 |
| p_square_quantile.test | RUN | 0.755686 | 3.033292 | 2.722732 | 0.021003 | 0.024503 | 0.021180 |
| reference.test | RUN | 0.638943 | 1.917532 | 2.122927 | 0.002230 | 0.002355 | 0.001902 |
| rolling_count.test | RUN | 0.661006 | 2.175055 | 2.352746 | 0.001940 | 0.002453 | 0.002151 |
| rolling_sum.test | RUN | 0.675326 | 2.099668 | 2.356226 | 0.002310 | 0.002536 | 0.002061 |
| rolling_mean.test | RUN | 0.935671 | 3.988099 | 3.802152 | 0.002403 | 0.002604 | 0.002384 |
| rolling_variance.test | RUN | 0.960917 | 4.647621 | 4.313691 | 0.002309 | 0.002446 | 0.002079 |
| rolling_moment.test | RUN | 0.820925 | 2.639292 | 2.897153 | 0.002477 | 0.002417 | 0.002214 |
| skewness.test | RUN | 0.861287 | 2.728802 | 3.224124 | 0.003190 | 0.004248 | 0.003003 |
| sum.test | RUN | 0.603979 | 1.913034 | 2.048594 | 0.002043 | 0.002225 | 0.002058 |
| sum_kahan.test | RUN | 0.643957 | 2.008700 | 2.188493 | 0.011209 | 0.018704 | 0.011293 |
| tail.test | RUN | 0.706986 | 2.836276 | 2.492849 | 0.002227 | 0.002478 | 0.002083 |
| tail_mean.test | RUN | 0.980036 | 3.264089 | 3.645793 | 0.019281 | 0.023047 | 0.019313 |
| tail_quantile.test | RUN | 0.806561 | 2.644664 | 2.842604 | 0.022141 | 0.029046 | 0.021026 |
| variance.test | RUN | 0.755377 | 2.396240 | 2.756536 | 0.002366 | 0.002224 | 0.002338 |
| vector.test | RUN | 0.840141 | 2.997905 | 3.399358 | 0.002216 | 0.002352 | 0.002045 |
| weighted_covariance.test | RUN | 1.135561 | 4.786293 | 4.996898 | 0.002186 | 0.002242 | 0.002018 |
| weighted_extended_p_square.test | RUN | 0.758193 | 2.716606 | 2.631747 | 0.018343 | 0.022003 | 0.017749 |
| weighted_kurtosis.test | RUN | 0.874222 | 2.709953 | 3.143362 | 0.003151 | 0.004316 | 0.002900 |
| weighted_mean.test | RUN | 0.751128 | 2.442238 | 2.743666 | 0.002170 | 0.002110 | 0.002026 |
| weighted_median.test | RUN | 0.981036 | 3.264486 | 3.604679 | 1.003815 | 1.051359 | 0.978814 |
| weighted_moment.test | RUN | 0.615265 | 1.788420 | 2.111268 | 0.002121 | 0.002257 | 0.002178 |
| weighted_p_square_cumul_dist.test | RUN | 0.764911 | 2.571166 | 2.433444 | 0.104623 | 0.118746 | 0.103926 |
| weighted_p_square_quantile.test | RUN | 0.708432 | 2.730558 | 2.334790 | 0.023817 | 0.026897 | 0.022617 |
| weighted_skewness.test | RUN | 0.733068 | 2.644831 | 3.047963 | 0.002697 | 0.004594 | 0.002691 |
| weighted_sum.test | RUN | 0.509066 | 1.474274 | 1.583699 | 0.002150 | 0.002341 | 0.002153 |
| weighted_sum_kahan.test | RUN | 0.541520 | 1.628818 | 1.748356 | 0.006482 | 0.010956 | 0.006616 |
| weighted_variance.test | RUN | 0.915860 | 2.949346 | 3.481042 | 0.002291 | 0.002569 | 0.002185 |
| valarray.test | RUN | 0.846724 | 2.845669 | 3.233517 | 0.002136 | 0.002165 | 0.002130 |
| tail_variate_means.test | RUN | 1.120510 | 4.491339 | 4.602314 | 0.001996 | 0.002267 | 0.002297 |
| pot_quantile.test | RUN | 1.349438 | 4.960635 | 5.416228 | 0.009326 | 0.011160 | 0.008754 |
| weighted_pot_quantile.test | RUN | 1.337771 | 4.677873 | 5.445507 | 0.022553 | 0.019154 | 0.021857 |
| weighted_tail_mean.test | RUN | 1.160441 | 3.894115 | 4.487142 | 0.019556 | 0.021840 | 0.015595 |
| weighted_tail_quantile.test | RUN | 1.183670 | 3.417083 | 4.077544 | 0.015745 | 0.018369 | 0.015518 |
| weighted_tail_variate_means.test | RUN | 1.286588 | 4.185521 | 4.712669 | 0.001605 | 0.001519 | 0.001463 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.108× | 1.100×, 1.116× | 1.014× |
| clang | 0.946× | 0.942×, 0.951× | 0.994× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53260633985).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.001869s | 0.001867s | 0.001979s | byte equality observed |
| covariance.test | 3 | 0.001754s | 0.001681s | 0.001742s | byte equality observed |
| droppable.test | 1 | 0.001864s | 0.001882s | 0.001861s | byte equality observed |
| error_of.test | 1 | 0.001930s | 0.001797s | 0.001875s | byte equality observed |
| extended_p_square.test | 5 | 0.002909s | 0.003035s | 0.002746s | byte equality observed |
| extended_p_square_quantile.test | 3 | 0.006261s | 0.006654s | 0.005630s | byte equality observed |
| external_accumulator.test | 6 | 0.001606s | 0.001571s | 0.001597s | byte equality observed |
| external_weights.test | 10 | 0.001522s | 0.001523s | 0.001494s | byte equality observed |
| kurtosis.test | 6 | 0.002329s | 0.003096s | 0.002302s | byte equality observed |
| max.test | 10 | 0.001578s | 0.001559s | 0.001548s | byte equality observed |
| mean.test | 6 | 0.001619s | 0.001623s | 0.001577s | byte equality observed |
| median.test | 1 | 0.107201s | 0.122170s | 0.099292s | byte equality observed |
| min.test | 9 | 0.001575s | 0.001571s | 0.001536s | byte equality observed |
| moment.test | 8 | 0.001564s | 0.001556s | 0.001561s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.693515s | 0.786650s | 0.618764s | byte equality observed |
| p_square_quantile.test | 1 | 0.020980s | 0.023671s | 0.020517s | byte equality observed |
| pot_quantile.test | 2 | 0.008390s | 0.009638s | 0.008237s | byte equality observed |
| reference.test | 9 | 0.001569s | 0.001545s | 0.001520s | byte equality observed |
| rolling_count.test | 10 | 0.001606s | 0.001561s | 0.001549s | byte equality observed |
| rolling_mean.test | 10 | 0.001658s | 0.001634s | 0.001606s | byte equality observed |
| rolling_moment.test | 10 | 0.001639s | 0.001602s | 0.001578s | byte equality observed |
| rolling_sum.test | 10 | 0.001602s | 0.001585s | 0.001566s | byte equality observed |
| rolling_variance.test | 8 | 0.001663s | 0.001654s | 0.001656s | byte equality observed |
| skewness.test | 6 | 0.002284s | 0.003018s | 0.002355s | byte equality observed |
| sum.test | 10 | 0.001563s | 0.001539s | 0.001527s | byte equality observed |
| sum_kahan.test | 2 | 0.010453s | 0.017384s | 0.010581s | byte equality observed |
| tail.test | 10 | 0.001563s | 0.001572s | 0.001558s | byte equality observed |
| tail_mean.test | 2 | 0.017891s | 0.019777s | 0.018276s | byte equality observed |
| tail_quantile.test | 1 | 0.020832s | 0.023779s | 0.020019s | byte equality observed |
| tail_variate_means.test | 10 | 0.001560s | 0.001502s | 0.001565s | byte equality observed |
| valarray.test | 10 | 0.001559s | 0.001537s | 0.001496s | byte equality observed |
| variance.test | 10 | 0.001590s | 0.001544s | 0.001559s | byte equality observed |
| vector.test | 10 | 0.001521s | 0.001537s | 0.001500s | byte equality observed |
| weighted_covariance.test | 10 | 0.001500s | 0.001469s | 0.001494s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.017389s | 0.019725s | 0.015970s | byte equality observed |
| weighted_kurtosis.test | 6 | 0.002418s | 0.003602s | 0.002424s | byte equality observed |
| weighted_mean.test | 8 | 0.001512s | 0.001478s | 0.001480s | byte equality observed |
| weighted_median.test | 1 | 0.876020s | 0.929014s | 0.861226s | byte equality observed |
| weighted_moment.test | 6 | 0.001482s | 0.001465s | 0.001436s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.105969s | 0.143074s | 0.101128s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.023671s | 0.026800s | 0.021676s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.021716s | 0.023253s | 0.020911s | byte equality observed |
| weighted_skewness.test | 5 | 0.002394s | 0.003576s | 0.002380s | byte equality observed |
| weighted_sum.test | 10 | 0.001469s | 0.001452s | 0.001411s | byte equality observed |
| weighted_sum_kahan.test | 3 | 0.005771s | 0.009330s | 0.005697s | byte equality observed |
| weighted_tail_mean.test | 1 | 0.018097s | 0.019417s | 0.018568s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.018881s | 0.021878s | 0.018944s | byte equality observed |
| weighted_tail_variate_means.test | 10 | 0.001541s | 0.001509s | 0.001490s | byte equality observed |
| weighted_variance.test | 8 | 0.001663s | 0.001804s | 0.001643s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53260633985).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
