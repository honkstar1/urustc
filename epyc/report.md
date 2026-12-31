# Public benchmarks: AMD EPYC

Measured compiler: [`9233eccba`](https://github.com/urustc/urustc/commit/9233eccba31be30efe61d23000717567184e03f4) · [CI run](https://github.com/urustc/urustc/actions/runs/52910826791) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: AMD EPYC 9V74 80-Core Processor.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.21× | 79 | 2.91× | 79 |
| Compile CPU, `-O0` | 2.98× | 79 | 3.14× | 79 |
| Compile CPU, `-O3` | 4.08× | 80 | 3.75× | 80 |
| Compile peak RSS, `-O0` | 1.42× | 81 | 2.28× | 81 |
| Compile peak RSS, `-O3` | 1.68× | 81 | 2.40× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 1.00× | 81 | 0.95× | 81 |
| Run CPU, `-O0` | 1.21× | 81 | 1.24× | 81 |
| Run CPU, `-O3` | 1.02× | 80 | 1.02× | 80 |
| Run instructions, `-O3` | 1.05× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.910 to 1.095; raw observations and block ratios are retained in the artifact.

## Slowest generated code, by run-time instructions

| Program | vs g++ |
| --- | ---: |
| tramp3d-v4 | 0.83× |
| bg/spectralnorm/1 | 0.83× |
| bg/nbody/1 | 0.84× |
| bg/mandelbrot/7 | 0.86× |
| bg/mandelbrot/9 | 0.87× |
| bg/nbody/2 | 0.88× |
| bg/mandelbrot/5 | 0.88× |
| bg/nbody/3 | 0.89× |
| CoyoteBench/fftbench | 0.90× |
| bg/mandelbrot/2 | 0.91× |

## Compile CPU times

Times are CPU seconds, excluding linking. Speed is reference time divided by cppgm time; higher is better. Every program is listed. Missing times show a dash. Ratios are omitted for failed programs or when either time is below 10 ms.

Compilation is measured once per compiler and level; the ABBA/BAAB repetitions apply to generated-program execution and self-built compiler speed.

### O0 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.086 | 0.292 | 3.40× | 0.223 | 2.59× | ok |
| Adobe-C++/loop_unroll | 0.064 | 0.608 | 9.50× | 0.235 | 3.67× | ok |
| Adobe-C++/simple_types_constant_folding | 0.077 | 0.710 | 9.22× | 0.295 | 3.83× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.060 | 0.509 | 8.48× | 0.321 | 5.35× | ok |
| Adobe-C++/stepanov_abstraction | 0.056 | 0.221 | 3.95× | 0.153 | 2.73× | ok |
| Adobe-C++/stepanov_vector | 0.084 | 0.332 | 3.95× | 0.253 | 3.01× | ok |
| Bullet | 6.758 | 21.015 | 3.11× | 19.283 | 2.85× | ok |
| CLAMR | 2.861 | 10.635 | 3.72× | 8.880 | 3.10× | ok |
| CoyoteBench/almabench | 0.035 | 0.085 | 2.43× | 0.096 | 2.74× | ok |
| CoyoteBench/fftbench | 0.128 | 0.292 | 2.28× | 0.386 | 3.02× | ok |
| CoyoteBench/huffbench | 0.041 | 0.083 | 2.02× | 0.093 | 2.27× | ok |
| CoyoteBench/lpbench | 0.035 | 0.083 | 2.37× | 0.094 | 2.69× | ok |
| DOE/HACCKernels | 0.132 | 0.322 | 2.44× | 0.384 | 2.91× | ok |
| DOE/HPCCG | 0.906 | 1.832 | 2.02× | 3.023 | 3.34× | ok |
| DOE/PENNANT | 1.674 | 4.659 | 2.78× | 5.073 | 3.03× | ok |
| DOE/miniFE | 0.851 | 2.444 | 2.87× | 2.317 | 2.72× | ok |
| Misc-C++-EH/spirit | 0.511 | 2.763 | 5.41× | 2.529 | 4.95× | ok |
| Misc-C++-Large/ray | 0.132 | 0.334 | 2.53× | 0.344 | 2.61× | ok |
| Misc-C++-Large/sphereflake | 0.106 | 0.269 | 2.54× | 0.394 | 3.72× | ok |
| Misc-C++/bigfib | 0.144 | 0.427 | 2.97× | 0.481 | 3.34× | ok |
| Misc-C++/oopack_v1p8 | 0.040 | 0.110 | 2.75× | 0.117 | 2.92× | ok |
| Misc-C++/stepanov_container | 0.205 | 0.671 | 3.27× | 0.695 | 3.39× | ok |
| Misc-C++/stepanov_v1p2 | 0.040 | 0.136 | 3.40× | 0.111 | 2.77× | ok |
| PAQ8p | 0.080 | 0.514 | 6.42× | 0.256 | 3.20× | ok |
| Prolangs-C++/life | 0.004 | 0.035 | — | 0.031 | — | ok |
| Prolangs-C++/ocean | 0.012 | 0.071 | 5.92× | 0.054 | 4.50× | ok |
| Prolangs-C++/primes | 0.007 | 0.027 | — | 0.031 | — | ok |
| Shootout-C++-EH/except | 0.085 | 0.184 | 2.16× | 0.255 | 3.00× | ok |
| Shootout-C++/ackermann | 0.086 | 0.179 | 2.08× | 0.253 | 2.94× | ok |
| Shootout-C++/ary3 | 0.106 | 0.258 | 2.43× | 0.302 | 2.85× | ok |
| Shootout-C++/fibo | 0.100 | 0.181 | 1.81× | 0.320 | 3.20× | ok |
| Shootout-C++/hash | 0.119 | 0.333 | 2.80× | 0.349 | 2.93× | ok |
| Shootout-C++/hash2 | 0.123 | 0.388 | 3.15× | 0.363 | 2.95× | ok |
| Shootout-C++/heapsort | 0.106 | 0.217 | 2.05× | 0.292 | 2.75× | ok |
| Shootout-C++/lists | 0.093 | 0.233 | 2.51× | 0.300 | 3.23× | ok |
| Shootout-C++/lists1 | 0.106 | 0.257 | 2.42× | 0.304 | 2.87× | ok |
| Shootout-C++/matrix | 0.085 | 0.173 | 2.04× | 0.251 | 2.95× | ok |
| Shootout-C++/methcall | 0.092 | 0.182 | 1.98× | 0.246 | 2.67× | ok |
| Shootout-C++/moments | 0.119 | 0.301 | 2.53× | 0.323 | 2.71× | ok |
| Shootout-C++/random | 0.098 | 0.214 | 2.18× | 0.303 | 3.09× | ok |
| Shootout-C++/sieve | 0.106 | 0.264 | 2.49× | 0.336 | 3.17× | ok |
| SmallPT | 0.033 | 0.109 | 3.30× | 0.098 | 2.97× | ok |
| Stanford/Bubblesort | 0.011 | 0.032 | 2.91× | 0.039 | 3.55× | ok |
| Stanford/FloatMM | 0.011 | 0.033 | 3.00× | 0.038 | 3.45× | ok |
| Stanford/Puzzle | 0.014 | 0.042 | 3.00× | 0.041 | 2.93× | ok |
| Stanford/Treesort | 0.011 | 0.036 | 3.27× | 0.039 | 3.55× | ok |
| bg/binarytrees/2 | 0.082 | 0.171 | 2.09× | 0.257 | 3.13× | ok |
| bg/fannkuchredux/3 | 0.041 | 0.083 | 2.02× | 0.121 | 2.95× | ok |
| bg/fasta/1 | 0.062 | 0.145 | 2.34× | 0.171 | 2.76× | ok |
| bg/fasta/2 | 0.063 | 0.149 | 2.37× | 0.160 | 2.54× | ok |
| bg/fasta/3 | 0.094 | 0.208 | 2.21× | 0.281 | 2.99× | ok |
| bg/fasta/4 | 0.089 | 0.176 | 1.98× | 0.228 | 2.56× | ok |
| bg/fasta/6 | 0.161 | 0.443 | 2.75× | 0.495 | 3.07× | ok |
| bg/mandelbrot/0 | 0.176 | 0.499 | 2.84× | 0.526 | 2.99× | ok |
| bg/mandelbrot/2 | 0.105 | 0.263 | 2.50× | 0.372 | 3.54× | ok |
| bg/mandelbrot/3 | 0.114 | 0.243 | 2.13× | 0.320 | 2.81× | ok |
| bg/mandelbrot/5 | 0.055 | 0.146 | 2.65× | 0.146 | 2.65× | ok |
| bg/mandelbrot/7 | 0.056 | 0.143 | 2.55× | 0.172 | 3.07× | ok |
| bg/mandelbrot/9 | 0.056 | 0.130 | 2.32× | 0.151 | 2.70× | ok |
| bg/nbody/1 | 0.033 | 0.114 | 3.45× | 0.105 | 3.18× | ok |
| bg/nbody/2 | 0.032 | 0.078 | 2.44× | 0.091 | 2.84× | ok |
| bg/nbody/3 | 0.033 | 0.080 | 2.42× | 0.092 | 2.79× | ok |
| bg/nbody/6 | 0.034 | 0.115 | 3.38× | 0.107 | 3.15× | ok |
| bg/pidigits/4 | 0.133 | 0.360 | 2.71× | 0.502 | 3.77× | ok |
| bg/pidigits/5 | 0.109 | 0.200 | 1.83× | 0.296 | 2.72× | ok |
| bg/revcomp/1 | 0.103 | 0.251 | 2.44× | 0.298 | 2.89× | ok |
| bg/revcomp/5 | 0.099 | 0.227 | 2.29× | 0.333 | 3.36× | ok |
| bg/spectralnorm/1 | 0.135 | 0.297 | 2.20× | 0.472 | 3.50× | ok |
| box2d | 1.816 | 4.847 | 2.67× | 6.675 | 3.68× | ok |
| fmt | 0.602 | 2.793 | 4.64× | 2.537 | 4.21× | ok |
| hexxagon | 0.320 | 0.824 | 2.57× | 1.036 | 3.24× | ok |
| lambda | 0.071 | 0.345 | 4.86× | 0.308 | 4.34× | ok |
| minisat | 0.072 | 0.332 | 4.61× | 0.324 | 4.50× | ok |
| nlohmann-json | 0.518 | 1.886 | 3.64× | 1.853 | 3.58× | ok |
| pugixml | 0.340 | 1.555 | 4.57× | 1.262 | 3.71× | ok |
| pugixml-tests | 4.621 | 17.204 | 3.72× | 16.658 | 3.60× | ok |
| rapidjson | 0.143 | 0.530 | 3.71× | 0.454 | 3.17× | ok |
| re2 | 4.014 | 11.795 | 2.94× | 8.198 | 2.04× | ok |
| re2-test-re2 | 5.875 | 17.469 | 2.97× | 20.229 | 3.44× | ok |
| re2-test-search | 5.917 | 16.610 | 2.81× | 18.658 | 3.15× | ok |
| tramp3d-v4 | 0.834 | 9.766 | 11.71× | 3.141 | 3.77× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.134 | 1.000 | 7.46× | 0.611 | 4.56× | ok |
| Adobe-C++/loop_unroll | 0.570 | 5.819 | 10.21× | 4.888 | 8.58× | ok |
| Adobe-C++/simple_types_constant_folding | 0.315 | 3.127 | 9.93× | 2.490 | 7.90× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.308 | 2.518 | 8.18× | 2.057 | 6.68× | ok |
| Adobe-C++/stepanov_abstraction | 0.136 | 1.302 | 9.57× | 0.506 | 3.72× | ok |
| Adobe-C++/stepanov_vector | 0.169 | 1.547 | 9.15× | 0.713 | 4.22× | ok |
| Bullet | 7.453 | 41.112 | 5.52× | 32.812 | 4.40× | ok |
| CLAMR | 4.725 | 26.647 | 5.64× | 20.606 | 4.36× | ok |
| CoyoteBench/almabench | 0.039 | 0.174 | 4.46× | 0.131 | 3.36× | ok |
| CoyoteBench/fftbench | 0.153 | 0.474 | 3.10× | 0.503 | 3.29× | ok |
| CoyoteBench/huffbench | 0.049 | 0.271 | 5.53× | 0.146 | 2.98× | ok |
| CoyoteBench/lpbench | 0.043 | 0.188 | 4.37× | 0.212 | 4.93× | ok |
| DOE/HACCKernels | 0.139 | 0.428 | 3.08× | 0.450 | 3.24× | ok |
| DOE/HPCCG | 0.971 | 2.565 | 2.64× | 3.317 | 3.42× | ok |
| DOE/PENNANT | 2.105 | 6.987 | 3.32× | 7.090 | 3.37× | ok |
| DOE/miniFE | 0.999 | 4.564 | 4.57× | 3.736 | 3.74× | ok |
| Misc-C++-EH/spirit | 0.707 | 4.115 | 5.82× | 4.171 | 5.90× | ok |
| Misc-C++-Large/ray | 0.139 | 0.602 | 4.33× | 0.531 | 3.82× | ok |
| Misc-C++-Large/sphereflake | 0.124 | 0.812 | 6.55× | 0.545 | 4.40× | ok |
| Misc-C++/bigfib | 0.176 | 0.608 | 3.45× | 0.614 | 3.49× | ok |
| Misc-C++/oopack_v1p8 | 0.048 | 0.201 | 4.19× | 0.190 | 3.96× | ok |
| Misc-C++/stepanov_container | 0.275 | 1.034 | 3.76× | 0.971 | 3.53× | ok |
| Misc-C++/stepanov_v1p2 | 0.048 | 0.244 | 5.08× | 0.250 | 5.21× | ok |
| PAQ8p | 0.343 | 4.217 | 12.29× | 1.773 | 5.17× | ok |
| Prolangs-C++/life | 0.011 | 0.107 | 9.73× | 0.071 | 6.45× | ok |
| Prolangs-C++/ocean | 0.025 | 0.214 | 8.56× | 0.123 | 4.92× | ok |
| Prolangs-C++/primes | 0.008 | 0.039 | — | 0.039 | — | ok |
| Shootout-C++-EH/except | 0.088 | 0.215 | 2.44× | 0.266 | 3.02× | ok |
| Shootout-C++/ackermann | 0.087 | 0.225 | 2.59× | 0.261 | 3.00× | ok |
| Shootout-C++/ary3 | 0.102 | 0.280 | 2.75× | 0.358 | 3.51× | ok |
| Shootout-C++/fibo | 0.110 | 0.267 | 2.43× | 0.264 | 2.40× | ok |
| Shootout-C++/hash | 0.127 | 0.502 | 3.95× | 0.453 | 3.57× | ok |
| Shootout-C++/hash2 | 0.161 | 0.474 | 2.94× | 0.502 | 3.12× | ok |
| Shootout-C++/heapsort | 0.114 | 0.256 | 2.25× | 0.308 | 2.70× | ok |
| Shootout-C++/lists | 0.115 | 0.260 | 2.26× | 0.316 | 2.75× | ok |
| Shootout-C++/lists1 | 0.117 | 0.311 | 2.66× | 0.349 | 2.98× | ok |
| Shootout-C++/matrix | 0.091 | 0.231 | 2.54× | 0.361 | 3.97× | ok |
| Shootout-C++/methcall | 0.085 | 0.215 | 2.53× | 0.266 | 3.13× | ok |
| Shootout-C++/moments | 0.130 | 0.364 | 2.80× | 0.390 | 3.00× | ok |
| Shootout-C++/random | 0.111 | 0.237 | 2.14× | 0.316 | 2.85× | ok |
| Shootout-C++/sieve | 0.103 | 0.283 | 2.75× | 0.349 | 3.39× | ok |
| SmallPT | 0.044 | 0.338 | 7.68× | 0.178 | 4.05× | ok |
| Stanford/Bubblesort | 0.014 | 0.061 | 4.36× | 0.055 | 3.93× | ok |
| Stanford/FloatMM | 0.016 | 0.070 | 4.38× | 0.077 | 4.81× | ok |
| Stanford/Puzzle | 0.025 | 0.139 | 5.56× | 0.131 | 5.24× | ok |
| Stanford/Treesort | 0.016 | 0.096 | 6.00× | 0.059 | 3.69× | ok |
| bg/binarytrees/2 | 0.100 | 0.444 | 4.44× | 0.285 | 2.85× | ok |
| bg/fannkuchredux/3 | 0.045 | 0.131 | 2.91× | 0.132 | 2.93× | ok |
| bg/fasta/1 | 0.065 | 0.182 | 2.80× | 0.211 | 3.25× | ok |
| bg/fasta/2 | 0.068 | 0.193 | 2.84× | 0.208 | 3.06× | ok |
| bg/fasta/3 | 0.099 | 0.249 | 2.52× | 0.320 | 3.23× | ok |
| bg/fasta/4 | 0.094 | 0.211 | 2.24× | 0.252 | 2.68× | ok |
| bg/fasta/6 | 0.178 | 0.501 | 2.81× | 0.615 | 3.46× | ok |
| bg/mandelbrot/0 | 0.204 | 0.699 | 3.43× | 0.760 | 3.73× | ok |
| bg/mandelbrot/2 | 0.113 | 0.300 | 2.65× | 0.381 | 3.37× | ok |
| bg/mandelbrot/3 | 0.113 | 0.275 | 2.43× | 0.334 | 2.96× | ok |
| bg/mandelbrot/5 | 0.060 | 0.176 | 2.93× | 0.176 | 2.93× | ok |
| bg/mandelbrot/7 | 0.065 | 0.218 | 3.35× | 0.199 | 3.06× | ok |
| bg/mandelbrot/9 | 0.061 | 0.200 | 3.28× | 0.194 | 3.18× | ok |
| bg/nbody/1 | 0.043 | 0.171 | 3.98× | 0.187 | 4.35× | ok |
| bg/nbody/2 | 0.041 | 0.143 | 3.49× | 0.138 | 3.37× | ok |
| bg/nbody/3 | 0.043 | 0.137 | 3.19× | 0.128 | 2.98× | ok |
| bg/nbody/6 | 0.044 | 0.185 | 4.20× | 0.190 | 4.32× | ok |
| bg/pidigits/4 | 0.144 | 0.378 | 2.62× | 0.544 | 3.78× | ok |
| bg/pidigits/5 | 0.098 | 0.243 | 2.48× | 0.303 | 3.09× | ok |
| bg/revcomp/1 | 0.108 | 0.284 | 2.63× | 0.331 | 3.06× | ok |
| bg/revcomp/5 | 0.110 | 0.268 | 2.44× | 0.408 | 3.71× | ok |
| bg/spectralnorm/1 | 0.140 | 0.388 | 2.77× | 0.469 | 3.35× | ok |
| box2d | 2.274 | 8.306 | 3.65× | 7.329 | 3.22× | ok |
| fmt | 1.083 | 5.853 | 5.40× | 4.840 | 4.47× | ok |
| hexxagon | 0.375 | 1.287 | 3.43× | 1.252 | 3.34× | ok |
| lambda | 0.152 | 1.312 | 8.63× | 0.608 | 4.00× | ok |
| minisat | 0.178 | 1.073 | 6.03× | 0.825 | 4.63× | ok |
| nlohmann-json | 0.767 | 3.335 | 4.35× | 3.604 | 4.70× | ok |
| pugixml | 0.770 | 6.062 | 7.87× | 4.282 | 5.56× | ok |
| pugixml-tests | 6.540 | 38.187 | 5.84× | 28.748 | 4.40× | ok |
| rapidjson | 0.253 | 1.397 | 5.52× | 0.838 | 3.31× | ok |
| re2 | 3.731 | 19.809 | 5.31× | 11.622 | 3.11× | ok |
| re2-test-re2 | 7.200 | 29.883 | 4.15× | 26.937 | 3.74× | ok |
| re2-test-search | 7.378 | 26.649 | 3.61× | 19.091 | 2.59× | ok |
| tramp3d-v4 | 2.458 | 20.225 | 8.23× | 15.158 | 6.17× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.080 | 0.165 | 2.06× | 0.188 | 2.35× | ok |
| Adobe-C++/loop_unroll | 0.045 | 0.120 | 2.67× | 0.136 | 3.02× | ok |
| Adobe-C++/simple_types_constant_folding | 0.049 | 0.129 | 2.63× | 0.147 | 3.00× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.045 | 0.112 | 2.49× | 0.173 | 3.84× | ok |
| Adobe-C++/stepanov_abstraction | 0.042 | 0.092 | 2.19× | 0.117 | 2.79× | ok |
| Adobe-C++/stepanov_vector | 0.073 | 0.137 | 1.88× | 0.200 | 2.74× | ok |
| Bullet | 5.757 | 12.571 | 2.18× | 16.188 | 2.81× | ok |
| CLAMR | 2.524 | 5.710 | 2.26× | 7.817 | 3.10× | ok |
| CoyoteBench/almabench | 0.034 | 0.072 | 2.12× | 0.087 | 2.56× | ok |
| CoyoteBench/fftbench | 0.128 | 0.264 | 2.06× | 0.351 | 2.74× | ok |
| CoyoteBench/huffbench | 0.040 | 0.072 | 1.80× | 0.088 | 2.20× | ok |
| CoyoteBench/lpbench | 0.034 | 0.069 | 2.03× | 0.091 | 2.68× | ok |
| DOE/HACCKernels | 0.128 | 0.291 | 2.27× | 0.359 | 2.80× | ok |
| DOE/HPCCG | 0.885 | 1.612 | 1.82× | 2.842 | 3.21× | ok |
| DOE/PENNANT | 1.733 | 3.593 | 2.07× | 4.508 | 2.60× | ok |
| DOE/miniFE | 0.731 | 1.632 | 2.23× | 1.964 | 2.69× | ok |
| Misc-C++-EH/spirit | 0.378 | 0.980 | 2.59× | 1.559 | 4.12× | ok |
| Misc-C++-Large/ray | 0.123 | 0.280 | 2.28× | 0.319 | 2.59× | ok |
| Misc-C++-Large/sphereflake | 0.103 | 0.221 | 2.15× | 0.385 | 3.74× | ok |
| Misc-C++/bigfib | 0.130 | 0.288 | 2.22× | 0.419 | 3.22× | ok |
| Misc-C++/oopack_v1p8 | 0.037 | 0.080 | 2.16× | 0.104 | 2.81× | ok |
| Misc-C++/stepanov_container | 0.185 | 0.440 | 2.38× | 0.615 | 3.32× | ok |
| Misc-C++/stepanov_v1p2 | 0.039 | 0.076 | 1.95× | 0.094 | 2.41× | ok |
| PAQ8p | 0.078 | 0.151 | 1.94× | 0.152 | 1.95× | ok |
| Prolangs-C++/life | 0.003 | 0.011 | — | 0.023 | — | ok |
| Prolangs-C++/ocean | 0.011 | 0.027 | 2.45× | 0.037 | 3.36× | ok |
| Prolangs-C++/primes | 0.007 | 0.020 | — | 0.027 | — | ok |
| Shootout-C++-EH/except | 0.084 | 0.181 | 2.15× | 0.242 | 2.88× | ok |
| Shootout-C++/ackermann | 0.087 | 0.182 | 2.09× | 0.242 | 2.78× | ok |
| Shootout-C++/ary3 | 0.098 | 0.238 | 2.43× | 0.283 | 2.89× | ok |
| Shootout-C++/fibo | 0.104 | 0.183 | 1.76× | 0.310 | 2.98× | ok |
| Shootout-C++/hash | 0.111 | 0.257 | 2.32× | 0.314 | 2.83× | ok |
| Shootout-C++/hash2 | 0.118 | 0.298 | 2.53× | 0.323 | 2.74× | ok |
| Shootout-C++/heapsort | 0.106 | 0.219 | 2.07× | 0.282 | 2.66× | ok |
| Shootout-C++/lists | 0.092 | 0.180 | 1.96× | 0.274 | 2.98× | ok |
| Shootout-C++/lists1 | 0.102 | 0.213 | 2.09× | 0.273 | 2.68× | ok |
| Shootout-C++/matrix | 0.084 | 0.172 | 2.05× | 0.234 | 2.79× | ok |
| Shootout-C++/methcall | 0.089 | 0.181 | 2.03× | 0.231 | 2.60× | ok |
| Shootout-C++/moments | 0.115 | 0.252 | 2.19× | 0.294 | 2.56× | ok |
| Shootout-C++/random | 0.098 | 0.217 | 2.21× | 0.292 | 2.98× | ok |
| Shootout-C++/sieve | 0.102 | 0.218 | 2.14× | 0.294 | 2.88× | ok |
| SmallPT | 0.032 | 0.072 | 2.25× | 0.090 | 2.81× | ok |
| Stanford/Bubblesort | 0.011 | 0.029 | 2.64× | 0.036 | 3.27× | ok |
| Stanford/FloatMM | 0.011 | 0.029 | 2.64× | 0.036 | 3.27× | ok |
| Stanford/Puzzle | 0.014 | 0.031 | 2.21× | 0.038 | 2.71× | ok |
| Stanford/Treesort | 0.012 | 0.030 | 2.50× | 0.037 | 3.08× | ok |
| bg/binarytrees/2 | 0.082 | 0.177 | 2.16× | 0.243 | 2.96× | ok |
| bg/fannkuchredux/3 | 0.040 | 0.073 | 1.82× | 0.103 | 2.57× | ok |
| bg/fasta/1 | 0.060 | 0.117 | 1.95× | 0.157 | 2.62× | ok |
| bg/fasta/2 | 0.060 | 0.120 | 2.00× | 0.148 | 2.47× | ok |
| bg/fasta/3 | 0.092 | 0.196 | 2.13× | 0.265 | 2.88× | ok |
| bg/fasta/4 | 0.087 | 0.171 | 1.97× | 0.216 | 2.48× | ok |
| bg/fasta/6 | 0.152 | 0.323 | 2.12× | 0.434 | 2.86× | ok |
| bg/mandelbrot/0 | 0.158 | 0.340 | 2.15× | 0.467 | 2.96× | ok |
| bg/mandelbrot/2 | 0.102 | 0.229 | 2.25× | 0.350 | 3.43× | ok |
| bg/mandelbrot/3 | 0.110 | 0.236 | 2.15× | 0.307 | 2.79× | ok |
| bg/mandelbrot/5 | 0.053 | 0.123 | 2.32× | 0.133 | 2.51× | ok |
| bg/mandelbrot/7 | 0.053 | 0.107 | 2.02× | 0.153 | 2.89× | ok |
| bg/mandelbrot/9 | 0.048 | 0.096 | 2.00× | 0.133 | 2.77× | ok |
| bg/nbody/1 | 0.032 | 0.069 | 2.16× | 0.090 | 2.81× | ok |
| bg/nbody/2 | 0.032 | 0.066 | 2.06× | 0.087 | 2.72× | ok |
| bg/nbody/3 | 0.033 | 0.065 | 1.97× | 0.088 | 2.67× | ok |
| bg/nbody/6 | 0.033 | 0.070 | 2.12× | 0.090 | 2.73× | ok |
| bg/pidigits/4 | 0.128 | 0.312 | 2.44× | 0.430 | 3.36× | ok |
| bg/pidigits/5 | 0.110 | 0.198 | 1.80× | 0.265 | 2.41× | ok |
| bg/revcomp/1 | 0.098 | 0.203 | 2.07× | 0.270 | 2.76× | ok |
| bg/revcomp/5 | 0.093 | 0.193 | 2.08× | 0.289 | 3.11× | ok |
| bg/spectralnorm/1 | 0.128 | 0.274 | 2.14× | 0.429 | 3.35× | ok |
| box2d | 1.761 | 3.416 | 1.94× | 5.632 | 3.20× | ok |
| fmt | 0.536 | 1.361 | 2.54× | 2.046 | 3.82× | ok |
| hexxagon | 0.323 | 0.734 | 2.27× | 0.999 | 3.09× | ok |
| lambda | 0.056 | 0.163 | 2.91× | 0.221 | 3.95× | ok |
| minisat | 0.060 | 0.165 | 2.75× | 0.241 | 4.02× | ok |
| nlohmann-json | 0.357 | 0.854 | 2.39× | 1.401 | 3.92× | ok |
| pugixml | 0.279 | 0.660 | 2.37× | 0.794 | 2.85× | ok |
| pugixml-tests | 3.868 | 8.889 | 2.30× | 12.199 | 3.15× | ok |
| rapidjson | 0.119 | 0.281 | 2.36× | 0.353 | 2.97× | ok |
| re2 | 3.744 | 7.658 | 2.05× | 7.143 | 1.91× | ok |
| re2-test-re2 | 5.147 | 11.135 | 2.16× | 17.104 | 3.32× | ok |
| re2-test-search | 5.220 | 11.263 | 2.16× | 16.989 | 3.25× | ok |
| tramp3d-v4 | 0.520 | 2.784 | 5.35× | 1.850 | 3.56× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
