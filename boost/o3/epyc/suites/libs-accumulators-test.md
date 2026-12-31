# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.923429 | 2.743685 | 3.456976 | 0.004209 | 0.003918 | 0.004090 |
| covariance.test | RUN | 1.845940 | 7.164060 | 8.896647 | 0.004298 | 0.004469 | 0.004251 |
| droppable.test | RUN | 1.148264 | 3.733384 | 4.546585 | 0.004056 | 0.004603 | 0.004194 |
| error_of.test | RUN | 1.278891 | 3.707074 | 4.942530 | 0.003799 | 0.004170 | 0.003738 |
| extended_p_square.test | RUN | 1.332157 | 4.603287 | 5.277411 | 0.005766 | 0.006259 | 0.005950 |
| extended_p_square_quantile.test | RUN | 1.721238 | 7.111209 | 7.187096 | 0.012206 | 0.012128 | 0.010837 |
| external_accumulator.test | RUN | 1.124788 | 3.510770 | 4.486221 | 0.004103 | 0.004018 | 0.004010 |
| external_weights.test | RUN | 1.004495 | 2.862371 | 3.636205 | 0.003777 | 0.003886 | 0.003971 |
| kurtosis.test | RUN | 1.523446 | 4.582373 | 5.899864 | 0.005873 | 0.005806 | 0.005116 |
| max.test | RUN | 0.921162 | 2.751456 | 3.355177 | 0.004013 | 0.003899 | 0.003945 |
| mean.test | RUN | 1.224849 | 3.815382 | 4.797163 | 0.004064 | 0.004399 | 0.003211 |
| median.test | RUN | 1.737462 | 7.525970 | 7.206856 | 0.172756 | 0.163716 | 0.149078 |
| min.test | RUN | 0.956062 | 2.688318 | 3.427493 | 0.003738 | 0.004229 | 0.003993 |
| moment.test | RUN | 1.107019 | 3.089315 | 4.046247 | 0.003791 | 0.003981 | 0.003743 |
| p_square_cumul_dist.test | RUN | 1.427167 | 5.327276 | 5.551256 | 1.181837 | 1.287587 | 1.064691 |
| p_square_quantile.test | RUN | 1.233063 | 4.780960 | 4.727216 | 0.036966 | 0.037042 | 0.032286 |
| reference.test | RUN | 1.065513 | 3.139195 | 3.747169 | 0.003781 | 0.004007 | 0.003704 |
| rolling_count.test | RUN | 1.096011 | 3.271771 | 4.140785 | 0.003276 | 0.004335 | 0.004135 |
| rolling_sum.test | RUN | 1.027162 | 3.409165 | 4.113507 | 0.003849 | 0.004465 | 0.003669 |
| rolling_mean.test | RUN | 1.485800 | 6.323451 | 6.662918 | 0.004013 | 0.004053 | 0.004140 |
| rolling_variance.test | RUN | 1.625783 | 7.250959 | 7.518981 | 0.004055 | 0.004219 | 0.004175 |
| rolling_moment.test | RUN | 1.338500 | 4.292787 | 5.115313 | 0.004312 | 0.004777 | 0.004462 |
| skewness.test | RUN | 1.475357 | 4.461824 | 5.695157 | 0.005153 | 0.006045 | 0.005633 |
| sum.test | RUN | 0.970796 | 2.950166 | 3.682682 | 0.004115 | 0.004368 | 0.004066 |
| sum_kahan.test | RUN | 1.116793 | 3.118682 | 3.908674 | 0.019396 | 0.031940 | 0.019868 |
| tail.test | RUN | 1.167141 | 4.509978 | 4.379262 | 0.004048 | 0.004011 | 0.003914 |
| tail_mean.test | RUN | 1.564969 | 5.102885 | 6.432629 | 0.027118 | 0.039920 | 0.028120 |
| tail_quantile.test | RUN | 1.308367 | 4.221832 | 5.081716 | 0.029371 | 0.038578 | 0.029992 |
| variance.test | RUN | 1.223260 | 3.770192 | 4.902349 | 0.003942 | 0.004185 | 0.004213 |
| vector.test | RUN | 1.343374 | 4.733144 | 5.837980 | 0.003564 | 0.004204 | 0.003571 |
| weighted_covariance.test | RUN | 1.817457 | 7.267692 | 8.816399 | 0.003274 | 0.004143 | 0.003645 |
| weighted_extended_p_square.test | RUN | 1.234452 | 4.160847 | 4.799273 | 0.027877 | 0.030841 | 0.025213 |
| weighted_kurtosis.test | RUN | 1.442868 | 4.197589 | 5.686148 | 0.005237 | 0.006405 | 0.005056 |
| weighted_mean.test | RUN | 1.224492 | 3.828991 | 4.894759 | 0.003714 | 0.003928 | 0.003879 |
| weighted_median.test | RUN | 1.598328 | 5.095131 | 6.361355 | 1.333160 | 1.392704 | 1.295099 |
| weighted_moment.test | RUN | 0.981295 | 2.807716 | 3.812207 | 0.003452 | 0.003673 | 0.003726 |
| weighted_p_square_cumul_dist.test | RUN | 1.268543 | 4.190303 | 4.437990 | 0.155374 | 0.202475 | 0.138499 |
| weighted_p_square_quantile.test | RUN | 1.137080 | 4.200660 | 4.064785 | 0.033462 | 0.038713 | 0.035458 |
| weighted_skewness.test | RUN | 1.365427 | 4.056787 | 5.427125 | 0.004635 | 0.006545 | 0.004558 |
| weighted_sum.test | RUN | 0.848782 | 2.315293 | 2.880538 | 0.003174 | 0.004041 | 0.003466 |
| weighted_sum_kahan.test | RUN | 0.800189 | 2.512364 | 3.218463 | 0.011092 | 0.017324 | 0.011618 |
| weighted_variance.test | RUN | 1.551936 | 4.527557 | 6.182823 | 0.003931 | 0.003909 | 0.004138 |
| valarray.test | RUN | 1.349196 | 4.286494 | 5.801851 | 0.003797 | 0.003931 | 0.003836 |
| tail_variate_means.test | RUN | 1.800570 | 6.698489 | 7.997967 | 0.003591 | 0.003806 | 0.003904 |
| pot_quantile.test | RUN | 2.206479 | 7.540823 | 9.423723 | 0.014089 | 0.015418 | 0.014042 |
| weighted_pot_quantile.test | RUN | 2.270091 | 6.788984 | 9.642830 | 0.032377 | 0.027677 | 0.033789 |
| weighted_tail_mean.test | RUN | 2.001943 | 5.756700 | 8.239383 | 0.024964 | 0.035878 | 0.028109 |
| weighted_tail_quantile.test | RUN | 2.006946 | 5.076127 | 7.261926 | 0.022254 | 0.028662 | 0.022862 |
| weighted_tail_variate_means.test | RUN | 2.150459 | 6.082983 | 7.996286 | 0.002701 | 0.002557 | 0.002394 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.146× | 1.144×, 1.147× | 0.999× |
| clang | 0.959× | 0.959×, 0.958× | 1.000× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52942221194).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.003005s | 0.002963s | 0.002916s | byte equality observed |
| covariance.test | 1 | 0.002998s | 0.003025s | 0.003044s | byte equality observed |
| droppable.test | 1 | 0.003060s | 0.002987s | 0.003051s | byte equality observed |
| error_of.test | 1 | 0.002816s | 0.002824s | 0.002764s | byte equality observed |
| extended_p_square.test | 4 | 0.004521s | 0.004684s | 0.004284s | byte equality observed |
| extended_p_square_quantile.test | 2 | 0.010544s | 0.010255s | 0.009217s | byte equality observed |
| external_accumulator.test | 3 | 0.002697s | 0.002697s | 0.002742s | byte equality observed |
| external_weights.test | 5 | 0.002502s | 0.002508s | 0.002477s | byte equality observed |
| kurtosis.test | 3 | 0.004116s | 0.004683s | 0.003970s | byte equality observed |
| max.test | 6 | 0.002635s | 0.002677s | 0.002540s | byte equality observed |
| mean.test | 5 | 0.002727s | 0.002705s | 0.002638s | byte equality observed |
| median.test | 1 | 0.164824s | 0.177391s | 0.142498s | byte equality observed |
| min.test | 7 | 0.002600s | 0.002637s | 0.002561s | byte equality observed |
| moment.test | 5 | 0.002599s | 0.002583s | 0.002496s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.968488s | 1.157312s | 0.907804s | byte equality observed |
| p_square_quantile.test | 1 | 0.034481s | 0.034270s | 0.030829s | byte equality observed |
| pot_quantile.test | 2 | 0.011708s | 0.013521s | 0.011878s | byte equality observed |
| reference.test | 7 | 0.002627s | 0.002658s | 0.002533s | byte equality observed |
| rolling_count.test | 7 | 0.002660s | 0.002629s | 0.002505s | byte equality observed |
| rolling_mean.test | 7 | 0.002705s | 0.002678s | 0.002610s | byte equality observed |
| rolling_moment.test | 7 | 0.002718s | 0.002693s | 0.002619s | byte equality observed |
| rolling_sum.test | 7 | 0.002596s | 0.002579s | 0.002515s | byte equality observed |
| rolling_variance.test | 5 | 0.002757s | 0.002647s | 0.002660s | byte equality observed |
| skewness.test | 4 | 0.003932s | 0.004630s | 0.004016s | byte equality observed |
| sum.test | 7 | 0.002584s | 0.002586s | 0.002451s | byte equality observed |
| sum_kahan.test | 1 | 0.018167s | 0.029475s | 0.018166s | byte equality observed |
| tail.test | 3 | 0.002534s | 0.002438s | 0.002409s | byte equality observed |
| tail_mean.test | 1 | 0.024435s | 0.028460s | 0.025667s | byte equality observed |
| tail_quantile.test | 1 | 0.028123s | 0.035013s | 0.027272s | byte equality observed |
| tail_variate_means.test | 6 | 0.002528s | 0.002411s | 0.002568s | byte equality observed |
| valarray.test | 7 | 0.002576s | 0.002455s | 0.002481s | byte equality observed |
| variance.test | 7 | 0.002691s | 0.002581s | 0.002597s | byte equality observed |
| vector.test | 7 | 0.002481s | 0.002521s | 0.002458s | byte equality observed |
| weighted_covariance.test | 7 | 0.002463s | 0.002421s | 0.002405s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.026534s | 0.032187s | 0.024900s | byte equality observed |
| weighted_kurtosis.test | 4 | 0.003876s | 0.005211s | 0.003864s | byte equality observed |
| weighted_mean.test | 6 | 0.002452s | 0.002414s | 0.002474s | byte equality observed |
| weighted_median.test | 1 | 1.146672s | 1.262878s | 1.138279s | byte equality observed |
| weighted_moment.test | 7 | 0.002405s | 0.002335s | 0.002390s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.151691s | 0.199935s | 0.139086s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.032975s | 0.038968s | 0.033129s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.029587s | 0.032148s | 0.029199s | byte equality observed |
| weighted_skewness.test | 4 | 0.003847s | 0.005050s | 0.003792s | byte equality observed |
| weighted_sum.test | 7 | 0.002381s | 0.002332s | 0.002311s | byte equality observed |
| weighted_sum_kahan.test | 2 | 0.010073s | 0.015849s | 0.009949s | byte equality observed |
| weighted_tail_mean.test | 1 | 0.023100s | 0.027191s | 0.025629s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.025948s | 0.032414s | 0.027888s | byte equality observed |
| weighted_tail_variate_means.test | 5 | 0.002427s | 0.002380s | 0.002464s | byte equality observed |
| weighted_variance.test | 6 | 0.002639s | 0.002769s | 0.002613s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52942221194).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
