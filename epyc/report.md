# Public benchmarks: AMD EPYC

Measured compiler: [`4a37bb15d`](https://github.com/urustc/urustc/commit/4a37bb15dc7ce8da8ae8d85e2afbed26c6f2bfdf) · [CI run](https://github.com/urustc/urustc/actions/runs/52942221194) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: AMD EPYC 7763 64-Core Processor.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.34× | 79 | 3.37× | 79 |
| Compile CPU, `-O0` | 3.09× | 79 | 3.57× | 79 |
| Compile CPU, `-O3` | 4.20× | 81 | 4.20× | 81 |
| Compile peak RSS, `-O0` | 1.44× | 81 | 2.34× | 81 |
| Compile peak RSS, `-O3` | 1.70× | 81 | 2.44× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 1.00× | 81 | 0.95× | 81 |
| Run CPU, `-O0` | 1.20× | 81 | 1.23× | 81 |
| Run CPU, `-O3` | 1.04× | 81 | 1.03× | 80 |
| Run instructions, `-O3` | 1.05× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.958 to 1.032; raw observations and block ratios are retained in the artifact.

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
| Adobe-C++/functionobjects | 0.098 | 0.397 | 4.05× | 0.440 | 4.49× | ok |
| Adobe-C++/loop_unroll | 0.095 | 0.805 | 8.47× | 0.375 | 3.95× | ok |
| Adobe-C++/simple_types_constant_folding | 0.114 | 0.918 | 8.05× | 0.456 | 4.00× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.076 | 0.693 | 9.12× | 0.354 | 4.66× | ok |
| Adobe-C++/stepanov_abstraction | 0.066 | 0.254 | 3.85× | 0.206 | 3.12× | ok |
| Adobe-C++/stepanov_vector | 0.138 | 0.387 | 2.80× | 0.360 | 2.61× | ok |
| Bullet | 7.541 | 26.342 | 3.49× | 29.151 | 3.87× | ok |
| CLAMR | 4.332 | 13.652 | 3.15× | 13.064 | 3.02× | ok |
| CoyoteBench/almabench | 0.044 | 0.139 | 3.16× | 0.137 | 3.11× | ok |
| CoyoteBench/fftbench | 0.177 | 0.453 | 2.56× | 0.540 | 3.05× | ok |
| CoyoteBench/huffbench | 0.060 | 0.132 | 2.20× | 0.131 | 2.18× | ok |
| CoyoteBench/lpbench | 0.059 | 0.137 | 2.32× | 0.203 | 3.44× | ok |
| DOE/HACCKernels | 0.165 | 0.392 | 2.38× | 0.557 | 3.38× | ok |
| DOE/HPCCG | 0.964 | 2.377 | 2.47× | 3.346 | 3.47× | ok |
| DOE/PENNANT | 2.323 | 6.126 | 2.64× | 8.670 | 3.73× | ok |
| DOE/miniFE | 0.931 | 3.305 | 3.55× | 3.404 | 3.66× | ok |
| Misc-C++-EH/spirit | 0.654 | 4.022 | 6.15× | 3.678 | 5.62× | ok |
| Misc-C++-Large/ray | 0.167 | 0.462 | 2.77× | 0.630 | 3.77× | ok |
| Misc-C++-Large/sphereflake | 0.150 | 0.395 | 2.63× | 0.542 | 3.61× | ok |
| Misc-C++/bigfib | 0.179 | 0.643 | 3.59× | 0.624 | 3.49× | ok |
| Misc-C++/oopack_v1p8 | 0.053 | 0.130 | 2.45× | 0.200 | 3.77× | ok |
| Misc-C++/stepanov_container | 0.235 | 0.806 | 3.43× | 0.886 | 3.77× | ok |
| Misc-C++/stepanov_v1p2 | 0.047 | 0.178 | 3.79× | 0.164 | 3.49× | ok |
| PAQ8p | 0.099 | 0.691 | 6.98× | 0.456 | 4.61× | ok |
| Prolangs-C++/life | 0.005 | 0.043 | — | 0.037 | — | ok |
| Prolangs-C++/ocean | 0.015 | 0.088 | 5.87× | 0.068 | 4.53× | ok |
| Prolangs-C++/primes | 0.008 | 0.034 | — | 0.037 | — | ok |
| Shootout-C++-EH/except | 0.108 | 0.244 | 2.26× | 0.368 | 3.41× | ok |
| Shootout-C++/ackermann | 0.122 | 0.293 | 2.40× | 0.496 | 4.07× | ok |
| Shootout-C++/ary3 | 0.114 | 0.293 | 2.57× | 0.428 | 3.75× | ok |
| Shootout-C++/fibo | 0.124 | 0.271 | 2.19× | 0.379 | 3.06× | ok |
| Shootout-C++/hash | 0.219 | 0.538 | 2.46× | 0.746 | 3.41× | ok |
| Shootout-C++/hash2 | 0.155 | 0.426 | 2.75× | 0.518 | 3.34× | ok |
| Shootout-C++/heapsort | 0.137 | 0.366 | 2.67× | 0.443 | 3.23× | ok |
| Shootout-C++/lists | 0.122 | 0.325 | 2.66× | 0.415 | 3.40× | ok |
| Shootout-C++/lists1 | 0.137 | 0.341 | 2.49× | 0.462 | 3.37× | ok |
| Shootout-C++/matrix | 0.114 | 0.243 | 2.13× | 0.358 | 3.14× | ok |
| Shootout-C++/methcall | 0.112 | 0.252 | 2.25× | 0.366 | 3.27× | ok |
| Shootout-C++/moments | 0.145 | 0.370 | 2.55× | 0.478 | 3.30× | ok |
| Shootout-C++/random | 0.133 | 0.283 | 2.13× | 0.462 | 3.47× | ok |
| Shootout-C++/sieve | 0.142 | 0.382 | 2.69× | 0.472 | 3.32× | ok |
| SmallPT | 0.044 | 0.139 | 3.16× | 0.151 | 3.43× | ok |
| Stanford/Bubblesort | 0.014 | 0.042 | 3.00× | 0.048 | 3.43× | ok |
| Stanford/FloatMM | 0.014 | 0.044 | 3.14× | 0.049 | 3.50× | ok |
| Stanford/Puzzle | 0.015 | 0.053 | 3.53× | 0.052 | 3.47× | ok |
| Stanford/Treesort | 0.014 | 0.044 | 3.14× | 0.049 | 3.50× | ok |
| bg/binarytrees/2 | 0.107 | 0.244 | 2.28× | 0.370 | 3.46× | ok |
| bg/fannkuchredux/3 | 0.054 | 0.114 | 2.11× | 0.152 | 2.81× | ok |
| bg/fasta/1 | 0.080 | 0.193 | 2.41× | 0.245 | 3.06× | ok |
| bg/fasta/2 | 0.082 | 0.190 | 2.32× | 0.252 | 3.07× | ok |
| bg/fasta/3 | 0.124 | 0.279 | 2.25× | 0.422 | 3.40× | ok |
| bg/fasta/4 | 0.114 | 0.236 | 2.07× | 0.326 | 2.86× | ok |
| bg/fasta/6 | 0.210 | 0.578 | 2.75× | 0.739 | 3.52× | ok |
| bg/mandelbrot/0 | 0.230 | 0.664 | 2.89× | 0.810 | 3.52× | ok |
| bg/mandelbrot/2 | 0.134 | 0.325 | 2.43× | 0.498 | 3.72× | ok |
| bg/mandelbrot/3 | 0.143 | 0.360 | 2.52× | 0.475 | 3.32× | ok |
| bg/mandelbrot/5 | 0.068 | 0.172 | 2.53× | 0.213 | 3.13× | ok |
| bg/mandelbrot/7 | 0.072 | 0.193 | 2.68× | 0.229 | 3.18× | ok |
| bg/mandelbrot/9 | 0.066 | 0.171 | 2.59× | 0.215 | 3.26× | ok |
| bg/nbody/1 | 0.043 | 0.143 | 3.33× | 0.166 | 3.86× | ok |
| bg/nbody/2 | 0.042 | 0.104 | 2.48× | 0.184 | 4.38× | ok |
| bg/nbody/3 | 0.041 | 0.108 | 2.63× | 0.181 | 4.41× | ok |
| bg/nbody/6 | 0.046 | 0.162 | 3.52× | 0.236 | 5.13× | ok |
| bg/pidigits/4 | 0.203 | 0.500 | 2.46× | 0.656 | 3.23× | ok |
| bg/pidigits/5 | 0.118 | 0.265 | 2.25× | 0.450 | 3.81× | ok |
| bg/revcomp/1 | 0.140 | 0.335 | 2.39× | 0.435 | 3.11× | ok |
| bg/revcomp/5 | 0.142 | 0.347 | 2.44× | 0.484 | 3.41× | ok |
| bg/spectralnorm/1 | 0.175 | 0.393 | 2.25× | 0.706 | 4.03× | ok |
| box2d | 2.502 | 7.112 | 2.84× | 9.951 | 3.98× | ok |
| fmt | 0.790 | 3.640 | 4.61× | 3.706 | 4.69× | ok |
| hexxagon | 0.405 | 1.027 | 2.54× | 1.597 | 3.94× | ok |
| lambda | 0.079 | 0.496 | 6.28× | 0.377 | 4.77× | ok |
| minisat | 0.105 | 0.399 | 3.80× | 0.388 | 3.70× | ok |
| nlohmann-json | 0.634 | 2.912 | 4.59× | 2.749 | 4.34× | ok |
| pugixml | 0.392 | 2.212 | 5.64× | 1.630 | 4.16× | ok |
| pugixml-tests | 6.138 | 22.818 | 3.72× | 24.767 | 4.04× | ok |
| rapidjson | 0.195 | 0.702 | 3.60× | 0.675 | 3.46× | ok |
| re2 | 6.312 | 16.563 | 2.62× | 12.343 | 1.96× | ok |
| re2-test-re2 | 7.922 | 24.559 | 3.10× | 30.033 | 3.79× | ok |
| re2-test-search | 8.006 | 22.296 | 2.78× | 28.502 | 3.56× | ok |
| tramp3d-v4 | 1.079 | 13.156 | 12.19× | 4.744 | 4.40× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.177 | 1.283 | 7.25× | 1.037 | 5.86× | ok |
| Adobe-C++/loop_unroll | 0.787 | 7.760 | 9.86× | 6.389 | 8.12× | ok |
| Adobe-C++/simple_types_constant_folding | 0.409 | 4.045 | 9.89× | 3.374 | 8.25× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.344 | 3.131 | 9.10× | 2.779 | 8.08× | ok |
| Adobe-C++/stepanov_abstraction | 0.161 | 1.704 | 10.58× | 0.733 | 4.55× | ok |
| Adobe-C++/stepanov_vector | 0.198 | 1.798 | 9.08× | 1.097 | 5.54× | ok |
| Bullet | 10.246 | 55.442 | 5.41× | 41.780 | 4.08× | ok |
| CLAMR | 5.971 | 32.956 | 5.52× | 28.028 | 4.69× | ok |
| CoyoteBench/almabench | 0.049 | 0.223 | 4.55× | 0.185 | 3.78× | ok |
| CoyoteBench/fftbench | 0.182 | 0.716 | 3.93× | 0.688 | 3.78× | ok |
| CoyoteBench/huffbench | 0.055 | 0.316 | 5.75× | 0.231 | 4.20× | ok |
| CoyoteBench/lpbench | 0.072 | 0.314 | 4.36× | 0.280 | 3.89× | ok |
| DOE/HACCKernels | 0.179 | 0.537 | 3.00× | 0.635 | 3.55× | ok |
| DOE/HPCCG | 1.027 | 3.330 | 3.24× | 3.816 | 3.72× | ok |
| DOE/PENNANT | 2.728 | 8.556 | 3.14× | 10.814 | 3.96× | ok |
| DOE/miniFE | 1.160 | 5.645 | 4.87× | 5.550 | 4.78× | ok |
| Misc-C++-EH/spirit | 1.117 | 5.606 | 5.02× | 4.975 | 4.45× | ok |
| Misc-C++-Large/ray | 0.201 | 0.679 | 3.38× | 0.706 | 3.51× | ok |
| Misc-C++-Large/sphereflake | 0.169 | 1.015 | 6.01× | 0.664 | 3.93× | ok |
| Misc-C++/bigfib | 0.208 | 0.870 | 4.18× | 0.791 | 3.80× | ok |
| Misc-C++/oopack_v1p8 | 0.065 | 0.282 | 4.34× | 0.280 | 4.31× | ok |
| Misc-C++/stepanov_container | 0.306 | 1.358 | 4.44× | 1.808 | 5.91× | ok |
| Misc-C++/stepanov_v1p2 | 0.063 | 0.305 | 4.84× | 0.305 | 4.84× | ok |
| PAQ8p | 0.436 | 5.401 | 12.39× | 2.450 | 5.62× | ok |
| Prolangs-C++/life | 0.013 | 0.135 | 10.38× | 0.089 | 6.85× | ok |
| Prolangs-C++/ocean | 0.031 | 0.267 | 8.61× | 0.156 | 5.03× | ok |
| Prolangs-C++/primes | 0.010 | 0.048 | 4.80× | 0.046 | 4.60× | ok |
| Shootout-C++-EH/except | 0.111 | 0.283 | 2.55× | 0.378 | 3.41× | ok |
| Shootout-C++/ackermann | 0.144 | 0.330 | 2.29× | 0.454 | 3.15× | ok |
| Shootout-C++/ary3 | 0.122 | 0.323 | 2.65× | 0.447 | 3.66× | ok |
| Shootout-C++/fibo | 0.116 | 0.349 | 3.01× | 0.364 | 3.14× | ok |
| Shootout-C++/hash | 0.242 | 0.730 | 3.02× | 0.909 | 3.76× | ok |
| Shootout-C++/hash2 | 0.179 | 0.607 | 3.39× | 0.725 | 4.05× | ok |
| Shootout-C++/heapsort | 0.135 | 0.422 | 3.13× | 0.456 | 3.38× | ok |
| Shootout-C++/lists | 0.128 | 0.350 | 2.73× | 0.458 | 3.58× | ok |
| Shootout-C++/lists1 | 0.149 | 0.403 | 2.70× | 0.529 | 3.55× | ok |
| Shootout-C++/matrix | 0.123 | 0.312 | 2.54× | 0.487 | 3.96× | ok |
| Shootout-C++/methcall | 0.132 | 0.291 | 2.20× | 0.415 | 3.14× | ok |
| Shootout-C++/moments | 0.159 | 0.455 | 2.86× | 0.558 | 3.51× | ok |
| Shootout-C++/random | 0.136 | 0.313 | 2.30× | 0.464 | 3.41× | ok |
| Shootout-C++/sieve | 0.143 | 0.378 | 2.64× | 0.517 | 3.62× | ok |
| SmallPT | 0.057 | 0.448 | 7.86× | 0.251 | 4.40× | ok |
| Stanford/Bubblesort | 0.017 | 0.079 | 4.65× | 0.071 | 4.18× | ok |
| Stanford/FloatMM | 0.019 | 0.089 | 4.68× | 0.099 | 5.21× | ok |
| Stanford/Puzzle | 0.031 | 0.179 | 5.77× | 0.174 | 5.61× | ok |
| Stanford/Treesort | 0.021 | 0.121 | 5.76× | 0.075 | 3.57× | ok |
| bg/binarytrees/2 | 0.115 | 0.600 | 5.22× | 0.383 | 3.33× | ok |
| bg/fannkuchredux/3 | 0.058 | 0.177 | 3.05× | 0.191 | 3.29× | ok |
| bg/fasta/1 | 0.087 | 0.244 | 2.80× | 0.294 | 3.38× | ok |
| bg/fasta/2 | 0.089 | 0.243 | 2.73× | 0.290 | 3.26× | ok |
| bg/fasta/3 | 0.130 | 0.331 | 2.55× | 0.475 | 3.65× | ok |
| bg/fasta/4 | 0.121 | 0.282 | 2.33× | 0.501 | 4.14× | ok |
| bg/fasta/6 | 0.236 | 0.663 | 2.81× | 1.030 | 4.36× | ok |
| bg/mandelbrot/0 | 0.261 | 1.049 | 4.02× | 1.111 | 4.26× | ok |
| bg/mandelbrot/2 | 0.159 | 0.399 | 2.51× | 0.525 | 3.30× | ok |
| bg/mandelbrot/3 | 0.148 | 0.351 | 2.37× | 0.504 | 3.41× | ok |
| bg/mandelbrot/5 | 0.074 | 0.238 | 3.22× | 0.250 | 3.38× | ok |
| bg/mandelbrot/7 | 0.080 | 0.287 | 3.59× | 0.285 | 3.56× | ok |
| bg/mandelbrot/9 | 0.085 | 0.263 | 3.09× | 0.268 | 3.15× | ok |
| bg/nbody/1 | 0.055 | 0.216 | 3.93× | 0.282 | 5.13× | ok |
| bg/nbody/2 | 0.062 | 0.195 | 3.15× | 0.269 | 4.34× | ok |
| bg/nbody/3 | 0.053 | 0.197 | 3.72× | 0.173 | 3.26× | ok |
| bg/nbody/6 | 0.073 | 0.262 | 3.59× | 0.322 | 4.41× | ok |
| bg/pidigits/4 | 0.214 | 0.564 | 2.64× | 0.899 | 4.20× | ok |
| bg/pidigits/5 | 0.121 | 0.314 | 2.60× | 0.521 | 4.31× | ok |
| bg/revcomp/1 | 0.150 | 0.396 | 2.64× | 0.599 | 3.99× | ok |
| bg/revcomp/5 | 0.149 | 0.345 | 2.32× | 0.574 | 3.85× | ok |
| bg/spectralnorm/1 | 0.186 | 0.532 | 2.86× | 0.811 | 4.36× | ok |
| box2d | 3.088 | 11.736 | 3.80× | 11.494 | 3.72× | ok |
| fmt | 1.304 | 7.611 | 5.84× | 6.616 | 5.07× | ok |
| hexxagon | 0.430 | 1.623 | 3.77× | 1.969 | 4.58× | ok |
| lambda | 0.186 | 1.738 | 9.34× | 0.765 | 4.11× | ok |
| minisat | 0.201 | 1.573 | 7.83× | 1.045 | 5.20× | ok |
| nlohmann-json | 1.127 | 4.920 | 4.37× | 5.198 | 4.61× | ok |
| pugixml | 0.959 | 8.466 | 8.83× | 6.171 | 6.43× | ok |
| pugixml-tests | 8.826 | 54.625 | 6.19× | 42.265 | 4.79× | ok |
| rapidjson | 0.322 | 1.770 | 5.50× | 1.143 | 3.55× | ok |
| re2 | 5.103 | 27.602 | 5.41× | 17.014 | 3.33× | ok |
| re2-test-re2 | 9.868 | 42.740 | 4.33× | 40.372 | 4.09× | ok |
| re2-test-search | 9.723 | 38.170 | 3.93× | 34.142 | 3.51× | ok |
| tramp3d-v4 | 3.122 | 25.249 | 8.09× | 20.533 | 6.58× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.094 | 0.230 | 2.45× | 0.394 | 4.19× | ok |
| Adobe-C++/loop_unroll | 0.060 | 0.177 | 2.95× | 0.219 | 3.65× | ok |
| Adobe-C++/simple_types_constant_folding | 0.067 | 0.174 | 2.60× | 0.226 | 3.37× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.056 | 0.153 | 2.73× | 0.191 | 3.41× | ok |
| Adobe-C++/stepanov_abstraction | 0.054 | 0.108 | 2.00× | 0.158 | 2.93× | ok |
| Adobe-C++/stepanov_vector | 0.109 | 0.187 | 1.72× | 0.294 | 2.70× | ok |
| Bullet | 6.609 | 16.950 | 2.56× | 24.442 | 3.70× | ok |
| CLAMR | 3.832 | 8.447 | 2.20× | 12.334 | 3.22× | ok |
| CoyoteBench/almabench | 0.042 | 0.120 | 2.86× | 0.127 | 3.02× | ok |
| CoyoteBench/fftbench | 0.168 | 0.416 | 2.48× | 0.499 | 2.97× | ok |
| CoyoteBench/huffbench | 0.059 | 0.123 | 2.08× | 0.129 | 2.19× | ok |
| CoyoteBench/lpbench | 0.054 | 0.113 | 2.09× | 0.181 | 3.35× | ok |
| DOE/HACCKernels | 0.159 | 0.355 | 2.23× | 0.519 | 3.26× | ok |
| DOE/HPCCG | 0.930 | 2.107 | 2.27× | 3.130 | 3.37× | ok |
| DOE/PENNANT | 2.277 | 4.707 | 2.07× | 8.014 | 3.52× | ok |
| DOE/miniFE | 0.863 | 2.262 | 2.62× | 2.966 | 3.44× | ok |
| Misc-C++-EH/spirit | 0.510 | 1.485 | 2.91× | 2.565 | 5.03× | ok |
| Misc-C++-Large/ray | 0.160 | 0.399 | 2.49× | 0.578 | 3.61× | ok |
| Misc-C++-Large/sphereflake | 0.153 | 0.362 | 2.37× | 0.516 | 3.37× | ok |
| Misc-C++/bigfib | 0.164 | 0.431 | 2.63× | 0.551 | 3.36× | ok |
| Misc-C++/oopack_v1p8 | 0.054 | 0.096 | 1.78× | 0.189 | 3.50× | ok |
| Misc-C++/stepanov_container | 0.215 | 0.496 | 2.31× | 0.728 | 3.39× | ok |
| Misc-C++/stepanov_v1p2 | 0.044 | 0.102 | 2.32× | 0.138 | 3.14× | ok |
| PAQ8p | 0.069 | 0.207 | 3.00× | 0.287 | 4.16× | ok |
| Prolangs-C++/life | 0.004 | 0.014 | — | 0.026 | — | ok |
| Prolangs-C++/ocean | 0.013 | 0.033 | 2.54× | 0.045 | 3.46× | ok |
| Prolangs-C++/primes | 0.008 | 0.024 | — | 0.033 | — | ok |
| Shootout-C++-EH/except | 0.108 | 0.242 | 2.24× | 0.346 | 3.20× | ok |
| Shootout-C++/ackermann | 0.122 | 0.312 | 2.56× | 0.460 | 3.77× | ok |
| Shootout-C++/ary3 | 0.111 | 0.274 | 2.47× | 0.420 | 3.78× | ok |
| Shootout-C++/fibo | 0.124 | 0.272 | 2.19× | 0.369 | 2.98× | ok |
| Shootout-C++/hash | 0.198 | 0.394 | 1.99× | 0.547 | 2.76× | ok |
| Shootout-C++/hash2 | 0.148 | 0.327 | 2.21× | 0.474 | 3.20× | ok |
| Shootout-C++/heapsort | 0.138 | 0.340 | 2.46× | 0.434 | 3.14× | ok |
| Shootout-C++/lists | 0.118 | 0.274 | 2.32× | 0.383 | 3.25× | ok |
| Shootout-C++/lists1 | 0.132 | 0.285 | 2.16× | 0.423 | 3.20× | ok |
| Shootout-C++/matrix | 0.116 | 0.243 | 2.09× | 0.336 | 2.90× | ok |
| Shootout-C++/methcall | 0.109 | 0.252 | 2.31× | 0.359 | 3.29× | ok |
| Shootout-C++/moments | 0.139 | 0.297 | 2.14× | 0.436 | 3.14× | ok |
| Shootout-C++/random | 0.132 | 0.285 | 2.16× | 0.438 | 3.32× | ok |
| Shootout-C++/sieve | 0.137 | 0.300 | 2.19× | 0.422 | 3.08× | ok |
| SmallPT | 0.042 | 0.093 | 2.21× | 0.136 | 3.24× | ok |
| Stanford/Bubblesort | 0.014 | 0.037 | 2.64× | 0.046 | 3.29× | ok |
| Stanford/FloatMM | 0.014 | 0.038 | 2.71× | 0.047 | 3.36× | ok |
| Stanford/Puzzle | 0.015 | 0.039 | 2.60× | 0.048 | 3.20× | ok |
| Stanford/Treesort | 0.014 | 0.038 | 2.71× | 0.046 | 3.29× | ok |
| bg/binarytrees/2 | 0.106 | 0.241 | 2.27× | 0.355 | 3.35× | ok |
| bg/fannkuchredux/3 | 0.052 | 0.099 | 1.90× | 0.145 | 2.79× | ok |
| bg/fasta/1 | 0.077 | 0.158 | 2.05× | 0.228 | 2.96× | ok |
| bg/fasta/2 | 0.078 | 0.155 | 1.99× | 0.228 | 2.92× | ok |
| bg/fasta/3 | 0.122 | 0.262 | 2.15× | 0.397 | 3.25× | ok |
| bg/fasta/4 | 0.113 | 0.227 | 2.01× | 0.325 | 2.88× | ok |
| bg/fasta/6 | 0.193 | 0.425 | 2.20× | 0.672 | 3.48× | ok |
| bg/mandelbrot/0 | 0.207 | 0.466 | 2.25× | 0.761 | 3.68× | ok |
| bg/mandelbrot/2 | 0.130 | 0.297 | 2.28× | 0.469 | 3.61× | ok |
| bg/mandelbrot/3 | 0.140 | 0.355 | 2.54× | 0.465 | 3.32× | ok |
| bg/mandelbrot/5 | 0.065 | 0.143 | 2.20× | 0.198 | 3.05× | ok |
| bg/mandelbrot/7 | 0.067 | 0.144 | 2.15× | 0.201 | 3.00× | ok |
| bg/mandelbrot/9 | 0.062 | 0.127 | 2.05× | 0.189 | 3.05× | ok |
| bg/nbody/1 | 0.040 | 0.088 | 2.20× | 0.140 | 3.50× | ok |
| bg/nbody/2 | 0.041 | 0.087 | 2.12× | 0.175 | 4.27× | ok |
| bg/nbody/3 | 0.041 | 0.091 | 2.22× | 0.176 | 4.29× | ok |
| bg/nbody/6 | 0.044 | 0.096 | 2.18× | 0.202 | 4.59× | ok |
| bg/pidigits/4 | 0.198 | 0.445 | 2.25× | 0.762 | 3.85× | ok |
| bg/pidigits/5 | 0.117 | 0.316 | 2.70× | 0.502 | 4.29× | ok |
| bg/revcomp/1 | 0.134 | 0.264 | 1.97× | 0.404 | 3.01× | ok |
| bg/revcomp/5 | 0.124 | 0.330 | 2.66× | 0.455 | 3.67× | ok |
| bg/spectralnorm/1 | 0.168 | 0.362 | 2.15× | 0.680 | 4.05× | ok |
| box2d | 2.274 | 5.301 | 2.33× | 8.920 | 3.92× | ok |
| fmt | 0.686 | 1.756 | 2.56× | 3.112 | 4.54× | ok |
| hexxagon | 0.418 | 1.030 | 2.46× | 1.532 | 3.67× | ok |
| lambda | 0.063 | 0.195 | 3.10× | 0.279 | 4.43× | ok |
| minisat | 0.090 | 0.192 | 2.13× | 0.265 | 2.94× | ok |
| nlohmann-json | 0.647 | 1.467 | 2.27× | 2.062 | 3.19× | ok |
| pugixml | 0.311 | 0.943 | 3.03× | 1.219 | 3.92× | ok |
| pugixml-tests | 5.621 | 11.898 | 2.12× | 18.837 | 3.35× | ok |
| rapidjson | 0.155 | 0.384 | 2.48× | 0.505 | 3.26× | ok |
| re2 | 5.065 | 11.399 | 2.25× | 10.537 | 2.08× | ok |
| re2-test-re2 | 7.632 | 16.110 | 2.11× | 25.650 | 3.36× | ok |
| re2-test-search | 8.300 | 16.189 | 1.95× | 24.767 | 2.98× | ok |
| tramp3d-v4 | 0.653 | 3.856 | 5.91× | 2.771 | 4.24× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
