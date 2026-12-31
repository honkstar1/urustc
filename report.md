# Public benchmarks: AMD EPYC

Measured compiler: [`f24d6f61b`](https://github.com/urustc/urustc/commit/f24d6f61b54be51c22a403e8332cc04c1bddbc4c) · [CI run](https://github.com/urustc/urustc/actions/runs/52977589836) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: AMD EPYC 7763 64-Core Processor.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.26× | 79 | 3.31× | 79 |
| Compile CPU, `-O0` | 2.98× | 79 | 3.53× | 79 |
| Compile CPU, `-O3` | 4.26× | 81 | 4.33× | 81 |
| Compile peak RSS, `-O0` | 1.39× | 81 | 2.11× | 81 |
| Compile peak RSS, `-O3` | 1.67× | 81 | 2.24× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 1.00× | 81 | 0.95× | 81 |
| Run CPU, `-O0` | 1.18× | 81 | 1.22× | 81 |
| Run CPU, `-O3` | 1.04× | 81 | 1.03× | 80 |
| Run instructions, `-O3` | 1.05× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.867 to 1.032; raw observations and block ratios are retained in the artifact.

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
| Adobe-C++/functionobjects | 0.106 | 0.404 | 3.81× | 0.344 | 3.25× | ok |
| Adobe-C++/loop_unroll | 0.088 | 0.816 | 9.27× | 0.356 | 4.05× | ok |
| Adobe-C++/simple_types_constant_folding | 0.121 | 0.926 | 7.65× | 0.460 | 3.80× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.081 | 0.704 | 8.69× | 0.474 | 5.85× | ok |
| Adobe-C++/stepanov_abstraction | 0.079 | 0.259 | 3.28× | 0.220 | 2.78× | ok |
| Adobe-C++/stepanov_vector | 0.107 | 0.440 | 4.11× | 0.478 | 4.47× | ok |
| Bullet | 9.659 | 27.941 | 2.89× | 28.099 | 2.91× | ok |
| CLAMR | 3.839 | 13.414 | 3.49× | 13.606 | 3.54× | ok |
| CoyoteBench/almabench | 0.044 | 0.110 | 2.50× | 0.140 | 3.18× | ok |
| CoyoteBench/fftbench | 0.197 | 0.374 | 1.90× | 0.546 | 2.77× | ok |
| CoyoteBench/huffbench | 0.060 | 0.106 | 1.77× | 0.136 | 2.27× | ok |
| CoyoteBench/lpbench | 0.046 | 0.108 | 2.35× | 0.134 | 2.91× | ok |
| DOE/HACCKernels | 0.166 | 0.395 | 2.38× | 0.602 | 3.63× | ok |
| DOE/HPCCG | 1.276 | 2.490 | 1.95× | 4.714 | 3.69× | ok |
| DOE/PENNANT | 2.523 | 6.110 | 2.42× | 7.741 | 3.07× | ok |
| DOE/miniFE | 1.159 | 3.341 | 2.88× | 3.523 | 3.04× | ok |
| Misc-C++-EH/spirit | 0.787 | 3.627 | 4.61× | 3.021 | 3.84× | ok |
| Misc-C++-Large/ray | 0.213 | 0.386 | 1.81× | 0.520 | 2.44× | ok |
| Misc-C++-Large/sphereflake | 0.155 | 0.418 | 2.70× | 0.530 | 3.42× | ok |
| Misc-C++/bigfib | 0.225 | 0.594 | 2.64× | 0.722 | 3.21× | ok |
| Misc-C++/oopack_v1p8 | 0.046 | 0.163 | 3.54× | 0.205 | 4.46× | ok |
| Misc-C++/stepanov_container | 0.274 | 0.935 | 3.41× | 1.060 | 3.87× | ok |
| Misc-C++/stepanov_v1p2 | 0.053 | 0.178 | 3.36× | 0.238 | 4.49× | ok |
| PAQ8p | 0.109 | 0.690 | 6.33× | 0.429 | 3.94× | ok |
| Prolangs-C++/life | 0.006 | 0.045 | — | 0.042 | — | ok |
| Prolangs-C++/ocean | 0.017 | 0.094 | 5.53× | 0.077 | 4.53× | ok |
| Prolangs-C++/primes | 0.009 | 0.036 | — | 0.042 | — | ok |
| Shootout-C++-EH/except | 0.108 | 0.261 | 2.42× | 0.512 | 4.74× | ok |
| Shootout-C++/ackermann | 0.112 | 0.238 | 2.12× | 0.371 | 3.31× | ok |
| Shootout-C++/ary3 | 0.127 | 0.371 | 2.92× | 0.476 | 3.75× | ok |
| Shootout-C++/fibo | 0.135 | 0.234 | 1.73× | 0.369 | 2.73× | ok |
| Shootout-C++/hash | 0.167 | 0.441 | 2.64× | 0.538 | 3.22× | ok |
| Shootout-C++/hash2 | 0.222 | 0.507 | 2.28× | 0.758 | 3.41× | ok |
| Shootout-C++/heapsort | 0.130 | 0.275 | 2.12× | 0.426 | 3.28× | ok |
| Shootout-C++/lists | 0.123 | 0.356 | 2.89× | 0.433 | 3.52× | ok |
| Shootout-C++/lists1 | 0.140 | 0.391 | 2.79× | 0.470 | 3.36× | ok |
| Shootout-C++/matrix | 0.107 | 0.240 | 2.24× | 0.362 | 3.38× | ok |
| Shootout-C++/methcall | 0.111 | 0.241 | 2.17× | 0.488 | 4.40× | ok |
| Shootout-C++/moments | 0.149 | 0.375 | 2.52× | 0.478 | 3.21× | ok |
| Shootout-C++/random | 0.127 | 0.278 | 2.19× | 0.466 | 3.67× | ok |
| Shootout-C++/sieve | 0.142 | 0.359 | 2.53× | 0.475 | 3.35× | ok |
| SmallPT | 0.049 | 0.132 | 2.69× | 0.140 | 2.86× | ok |
| Stanford/Bubblesort | 0.015 | 0.042 | 2.80× | 0.052 | 3.47× | ok |
| Stanford/FloatMM | 0.014 | 0.043 | 3.07× | 0.050 | 3.57× | ok |
| Stanford/Puzzle | 0.016 | 0.054 | 3.38× | 0.055 | 3.44× | ok |
| Stanford/Treesort | 0.015 | 0.045 | 3.00× | 0.057 | 3.80× | ok |
| bg/binarytrees/2 | 0.112 | 0.250 | 2.23× | 0.376 | 3.36× | ok |
| bg/fannkuchredux/3 | 0.058 | 0.119 | 2.05× | 0.161 | 2.78× | ok |
| bg/fasta/1 | 0.083 | 0.199 | 2.40× | 0.241 | 2.90× | ok |
| bg/fasta/2 | 0.083 | 0.190 | 2.29× | 0.246 | 2.96× | ok |
| bg/fasta/3 | 0.126 | 0.285 | 2.26× | 0.418 | 3.32× | ok |
| bg/fasta/4 | 0.122 | 0.242 | 1.98× | 0.389 | 3.19× | ok |
| bg/fasta/6 | 0.210 | 0.683 | 3.25× | 0.739 | 3.52× | ok |
| bg/mandelbrot/0 | 0.243 | 0.689 | 2.84× | 0.904 | 3.72× | ok |
| bg/mandelbrot/2 | 0.139 | 0.339 | 2.44× | 0.469 | 3.37× | ok |
| bg/mandelbrot/3 | 0.143 | 0.310 | 2.17× | 0.552 | 3.86× | ok |
| bg/mandelbrot/5 | 0.067 | 0.165 | 2.46× | 0.212 | 3.16× | ok |
| bg/mandelbrot/7 | 0.071 | 0.178 | 2.51× | 0.297 | 4.18× | ok |
| bg/mandelbrot/9 | 0.066 | 0.170 | 2.58× | 0.237 | 3.59× | ok |
| bg/nbody/1 | 0.045 | 0.165 | 3.67× | 0.155 | 3.44× | ok |
| bg/nbody/2 | 0.041 | 0.101 | 2.46× | 0.139 | 3.39× | ok |
| bg/nbody/3 | 0.043 | 0.116 | 2.70× | 0.153 | 3.56× | ok |
| bg/nbody/6 | 0.046 | 0.157 | 3.41× | 0.172 | 3.74× | ok |
| bg/pidigits/4 | 0.197 | 0.486 | 2.47× | 0.848 | 4.30× | ok |
| bg/pidigits/5 | 0.116 | 0.280 | 2.41× | 0.418 | 3.60× | ok |
| bg/revcomp/1 | 0.126 | 0.351 | 2.79× | 0.440 | 3.49× | ok |
| bg/revcomp/5 | 0.145 | 0.319 | 2.20× | 0.528 | 3.64× | ok |
| bg/spectralnorm/1 | 0.176 | 0.495 | 2.81× | 0.789 | 4.48× | ok |
| box2d | 2.435 | 6.981 | 2.87× | 10.493 | 4.31× | ok |
| fmt | 0.770 | 3.809 | 4.95× | 3.627 | 4.71× | ok |
| hexxagon | 0.421 | 1.096 | 2.60× | 1.587 | 3.77× | ok |
| lambda | 0.094 | 0.447 | 4.76× | 0.335 | 3.56× | ok |
| minisat | 0.105 | 0.482 | 4.59× | 0.388 | 3.70× | ok |
| nlohmann-json | 0.705 | 2.927 | 4.15× | 2.769 | 3.93× | ok |
| pugixml | 0.457 | 1.938 | 4.24× | 1.633 | 3.57× | ok |
| pugixml-tests | 6.042 | 22.781 | 3.77× | 23.773 | 3.93× | ok |
| rapidjson | 0.195 | 0.697 | 3.57× | 0.720 | 3.69× | ok |
| re2 | 5.439 | 15.952 | 2.93× | 12.289 | 2.26× | ok |
| re2-test-re2 | 7.955 | 23.812 | 2.99× | 29.615 | 3.72× | ok |
| re2-test-search | 8.942 | 22.191 | 2.48× | 30.889 | 3.45× | ok |
| tramp3d-v4 | 1.053 | 12.287 | 11.67× | 4.769 | 4.53× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.180 | 1.292 | 7.18× | 0.821 | 4.56× | ok |
| Adobe-C++/loop_unroll | 0.705 | 8.079 | 11.46× | 6.287 | 8.92× | ok |
| Adobe-C++/simple_types_constant_folding | 0.405 | 3.993 | 9.86× | 3.329 | 8.22× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.338 | 3.176 | 9.40× | 2.946 | 8.72× | ok |
| Adobe-C++/stepanov_abstraction | 0.165 | 1.699 | 10.30× | 0.804 | 4.87× | ok |
| Adobe-C++/stepanov_vector | 0.200 | 2.172 | 10.86× | 0.843 | 4.21× | ok |
| Bullet | 10.124 | 55.147 | 5.45× | 48.407 | 4.78× | ok |
| CLAMR | 6.931 | 33.485 | 4.83× | 31.092 | 4.49× | ok |
| CoyoteBench/almabench | 0.049 | 0.225 | 4.59× | 0.246 | 5.02× | ok |
| CoyoteBench/fftbench | 0.203 | 0.601 | 2.96× | 0.700 | 3.45× | ok |
| CoyoteBench/huffbench | 0.055 | 0.386 | 7.02× | 0.206 | 3.75× | ok |
| CoyoteBench/lpbench | 0.056 | 0.257 | 4.59× | 0.286 | 5.11× | ok |
| DOE/HACCKernels | 0.190 | 0.542 | 2.85× | 0.695 | 3.66× | ok |
| DOE/HPCCG | 1.384 | 3.899 | 2.82× | 5.145 | 3.72× | ok |
| DOE/PENNANT | 2.750 | 8.648 | 3.14× | 10.671 | 3.88× | ok |
| DOE/miniFE | 1.259 | 5.769 | 4.58× | 6.134 | 4.87× | ok |
| Misc-C++-EH/spirit | 0.942 | 5.498 | 5.84× | 6.154 | 6.53× | ok |
| Misc-C++-Large/ray | 0.165 | 0.847 | 5.13× | 0.811 | 4.92× | ok |
| Misc-C++-Large/sphereflake | 0.171 | 1.273 | 7.44× | 0.667 | 3.90× | ok |
| Misc-C++/bigfib | 0.239 | 0.851 | 3.56× | 1.068 | 4.47× | ok |
| Misc-C++/oopack_v1p8 | 0.058 | 0.300 | 5.17× | 0.331 | 5.71× | ok |
| Misc-C++/stepanov_container | 0.349 | 1.464 | 4.19× | 1.640 | 4.70× | ok |
| Misc-C++/stepanov_v1p2 | 0.061 | 0.357 | 5.85× | 0.287 | 4.70× | ok |
| PAQ8p | 0.464 | 6.293 | 13.56× | 2.674 | 5.76× | ok |
| Prolangs-C++/life | 0.014 | 0.145 | 10.36× | 0.097 | 6.93× | ok |
| Prolangs-C++/ocean | 0.034 | 0.285 | 8.38× | 0.175 | 5.15× | ok |
| Prolangs-C++/primes | 0.011 | 0.052 | 4.73× | 0.052 | 4.73× | ok |
| Shootout-C++-EH/except | 0.125 | 0.282 | 2.26× | 0.407 | 3.26× | ok |
| Shootout-C++/ackermann | 0.117 | 0.290 | 2.48× | 0.389 | 3.32× | ok |
| Shootout-C++/ary3 | 0.133 | 0.359 | 2.70× | 0.495 | 3.72× | ok |
| Shootout-C++/fibo | 0.116 | 0.293 | 2.53× | 0.391 | 3.37× | ok |
| Shootout-C++/hash | 0.184 | 0.571 | 3.10× | 0.654 | 3.55× | ok |
| Shootout-C++/hash2 | 0.191 | 0.803 | 4.20× | 1.000 | 5.24× | ok |
| Shootout-C++/heapsort | 0.136 | 0.329 | 2.42× | 0.461 | 3.39× | ok |
| Shootout-C++/lists | 0.138 | 0.357 | 2.59× | 0.454 | 3.29× | ok |
| Shootout-C++/lists1 | 0.152 | 0.404 | 2.66× | 0.528 | 3.47× | ok |
| Shootout-C++/matrix | 0.115 | 0.318 | 2.77× | 0.496 | 4.31× | ok |
| Shootout-C++/methcall | 0.104 | 0.289 | 2.78× | 0.397 | 3.82× | ok |
| Shootout-C++/moments | 0.159 | 0.455 | 2.86× | 0.574 | 3.61× | ok |
| Shootout-C++/random | 0.147 | 0.313 | 2.13× | 0.470 | 3.20× | ok |
| Shootout-C++/sieve | 0.148 | 0.379 | 2.56× | 0.578 | 3.91× | ok |
| SmallPT | 0.057 | 0.466 | 8.18× | 0.266 | 4.67× | ok |
| Stanford/Bubblesort | 0.018 | 0.080 | 4.44× | 0.073 | 4.06× | ok |
| Stanford/FloatMM | 0.020 | 0.090 | 4.50× | 0.101 | 5.05× | ok |
| Stanford/Puzzle | 0.032 | 0.182 | 5.69× | 0.175 | 5.47× | ok |
| Stanford/Treesort | 0.021 | 0.123 | 5.86× | 0.089 | 4.24× | ok |
| bg/binarytrees/2 | 0.117 | 0.606 | 5.18× | 0.406 | 3.47× | ok |
| bg/fannkuchredux/3 | 0.064 | 0.189 | 2.95× | 0.202 | 3.16× | ok |
| bg/fasta/1 | 0.093 | 0.250 | 2.69× | 0.296 | 3.18× | ok |
| bg/fasta/2 | 0.090 | 0.244 | 2.71× | 0.328 | 3.64× | ok |
| bg/fasta/3 | 0.132 | 0.338 | 2.56× | 0.587 | 4.45× | ok |
| bg/fasta/4 | 0.126 | 0.323 | 2.56× | 0.466 | 3.70× | ok |
| bg/fasta/6 | 0.245 | 0.669 | 2.73× | 1.016 | 4.15× | ok |
| bg/mandelbrot/0 | 0.267 | 0.946 | 3.54× | 1.105 | 4.14× | ok |
| bg/mandelbrot/2 | 0.146 | 0.406 | 2.78× | 0.525 | 3.60× | ok |
| bg/mandelbrot/3 | 0.154 | 0.473 | 3.07× | 0.585 | 3.80× | ok |
| bg/mandelbrot/5 | 0.077 | 0.221 | 2.87× | 0.352 | 4.57× | ok |
| bg/mandelbrot/7 | 0.081 | 0.310 | 3.83× | 0.318 | 3.93× | ok |
| bg/mandelbrot/9 | 0.085 | 0.257 | 3.02× | 0.300 | 3.53× | ok |
| bg/nbody/1 | 0.058 | 0.248 | 4.28× | 0.289 | 4.98× | ok |
| bg/nbody/2 | 0.050 | 0.183 | 3.66× | 0.205 | 4.10× | ok |
| bg/nbody/3 | 0.049 | 0.173 | 3.53× | 0.196 | 4.00× | ok |
| bg/nbody/6 | 0.057 | 0.250 | 4.39× | 0.318 | 5.58× | ok |
| bg/pidigits/4 | 0.202 | 0.579 | 2.87× | 0.800 | 3.96× | ok |
| bg/pidigits/5 | 0.142 | 0.358 | 2.52× | 0.579 | 4.08× | ok |
| bg/revcomp/1 | 0.168 | 0.391 | 2.33× | 0.616 | 3.67× | ok |
| bg/revcomp/5 | 0.140 | 0.365 | 2.61× | 0.563 | 4.02× | ok |
| bg/spectralnorm/1 | 0.218 | 0.601 | 2.76× | 0.793 | 3.64× | ok |
| box2d | 3.112 | 11.268 | 3.62× | 12.842 | 4.13× | ok |
| fmt | 1.448 | 8.026 | 5.54× | 6.986 | 4.82× | ok |
| hexxagon | 0.515 | 1.731 | 3.36× | 1.767 | 3.43× | ok |
| lambda | 0.203 | 1.715 | 8.45× | 0.886 | 4.36× | ok |
| minisat | 0.229 | 1.502 | 6.56× | 1.057 | 4.62× | ok |
| nlohmann-json | 1.134 | 5.673 | 5.00× | 5.000 | 4.41× | ok |
| pugixml | 1.060 | 8.654 | 8.16× | 5.697 | 5.37× | ok |
| pugixml-tests | 8.522 | 51.171 | 6.00× | 41.886 | 4.92× | ok |
| rapidjson | 0.338 | 1.933 | 5.72× | 1.176 | 3.48× | ok |
| re2 | 4.817 | 26.349 | 5.47× | 16.922 | 3.51× | ok |
| re2-test-re2 | 9.524 | 42.038 | 4.41× | 43.405 | 4.56× | ok |
| re2-test-search | 8.014 | 36.066 | 4.50× | 34.112 | 4.26× | ok |
| tramp3d-v4 | 3.055 | 23.463 | 7.68× | 20.712 | 6.78× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.098 | 0.234 | 2.39× | 0.312 | 3.18× | ok |
| Adobe-C++/loop_unroll | 0.056 | 0.170 | 3.04× | 0.211 | 3.77× | ok |
| Adobe-C++/simple_types_constant_folding | 0.074 | 0.190 | 2.57× | 0.231 | 3.12× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.059 | 0.160 | 2.71× | 0.294 | 4.98× | ok |
| Adobe-C++/stepanov_abstraction | 0.062 | 0.110 | 1.77× | 0.170 | 2.74× | ok |
| Adobe-C++/stepanov_vector | 0.120 | 0.206 | 1.72× | 0.407 | 3.39× | ok |
| Bullet | 8.125 | 16.370 | 2.01× | 24.039 | 2.96× | ok |
| CLAMR | 3.688 | 7.979 | 2.16× | 12.150 | 3.29× | ok |
| CoyoteBench/almabench | 0.043 | 0.092 | 2.14× | 0.127 | 2.95× | ok |
| CoyoteBench/fftbench | 0.190 | 0.340 | 1.79× | 0.514 | 2.71× | ok |
| CoyoteBench/huffbench | 0.060 | 0.091 | 1.52× | 0.130 | 2.17× | ok |
| CoyoteBench/lpbench | 0.045 | 0.090 | 2.00× | 0.127 | 2.82× | ok |
| DOE/HACCKernels | 0.162 | 0.357 | 2.20× | 0.553 | 3.41× | ok |
| DOE/HPCCG | 1.304 | 2.214 | 1.70× | 4.434 | 3.40× | ok |
| DOE/PENNANT | 2.287 | 4.974 | 2.17× | 6.608 | 2.89× | ok |
| DOE/miniFE | 0.963 | 2.284 | 2.37× | 3.148 | 3.27× | ok |
| Misc-C++-EH/spirit | 0.604 | 1.422 | 2.35× | 1.939 | 3.21× | ok |
| Misc-C++-Large/ray | 0.210 | 0.321 | 1.53× | 0.489 | 2.33× | ok |
| Misc-C++-Large/sphereflake | 0.150 | 0.387 | 2.58× | 0.506 | 3.37× | ok |
| Misc-C++/bigfib | 0.199 | 0.416 | 2.09× | 0.695 | 3.49× | ok |
| Misc-C++/oopack_v1p8 | 0.051 | 0.124 | 2.43× | 0.189 | 3.71× | ok |
| Misc-C++/stepanov_container | 0.220 | 0.614 | 2.79× | 0.878 | 3.99× | ok |
| Misc-C++/stepanov_v1p2 | 0.049 | 0.106 | 2.16× | 0.212 | 4.33× | ok |
| PAQ8p | 0.078 | 0.202 | 2.59× | 0.268 | 3.44× | ok |
| Prolangs-C++/life | 0.004 | 0.015 | — | 0.029 | — | ok |
| Prolangs-C++/ocean | 0.014 | 0.037 | 2.64× | 0.052 | 3.71× | ok |
| Prolangs-C++/primes | 0.009 | 0.026 | — | 0.037 | — | ok |
| Shootout-C++-EH/except | 0.107 | 0.263 | 2.46× | 0.497 | 4.64× | ok |
| Shootout-C++/ackermann | 0.111 | 0.247 | 2.23× | 0.357 | 3.22× | ok |
| Shootout-C++/ary3 | 0.123 | 0.341 | 2.77× | 0.394 | 3.20× | ok |
| Shootout-C++/fibo | 0.149 | 0.241 | 1.62× | 0.364 | 2.44× | ok |
| Shootout-C++/hash | 0.158 | 0.339 | 2.15× | 0.477 | 3.02× | ok |
| Shootout-C++/hash2 | 0.213 | 0.396 | 1.86× | 0.693 | 3.25× | ok |
| Shootout-C++/heapsort | 0.132 | 0.282 | 2.14× | 0.423 | 3.20× | ok |
| Shootout-C++/lists | 0.126 | 0.306 | 2.43× | 0.384 | 3.05× | ok |
| Shootout-C++/lists1 | 0.136 | 0.332 | 2.44× | 0.435 | 3.20× | ok |
| Shootout-C++/matrix | 0.106 | 0.242 | 2.28× | 0.334 | 3.15× | ok |
| Shootout-C++/methcall | 0.110 | 0.241 | 2.19× | 0.343 | 3.12× | ok |
| Shootout-C++/moments | 0.139 | 0.303 | 2.18× | 0.436 | 3.14× | ok |
| Shootout-C++/random | 0.132 | 0.283 | 2.14× | 0.446 | 3.38× | ok |
| Shootout-C++/sieve | 0.136 | 0.299 | 2.20× | 0.432 | 3.18× | ok |
| SmallPT | 0.047 | 0.091 | 1.94× | 0.127 | 2.70× | ok |
| Stanford/Bubblesort | 0.015 | 0.038 | 2.53× | 0.048 | 3.20× | ok |
| Stanford/FloatMM | 0.014 | 0.038 | 2.71× | 0.048 | 3.43× | ok |
| Stanford/Puzzle | 0.015 | 0.040 | 2.67× | 0.049 | 3.27× | ok |
| Stanford/Treesort | 0.014 | 0.039 | 2.79× | 0.048 | 3.43× | ok |
| bg/binarytrees/2 | 0.110 | 0.262 | 2.38× | 0.355 | 3.23× | ok |
| bg/fannkuchredux/3 | 0.058 | 0.105 | 1.81× | 0.154 | 2.66× | ok |
| bg/fasta/1 | 0.080 | 0.164 | 2.05× | 0.226 | 2.83× | ok |
| bg/fasta/2 | 0.078 | 0.157 | 2.01× | 0.231 | 2.96× | ok |
| bg/fasta/3 | 0.124 | 0.273 | 2.20× | 0.393 | 3.17× | ok |
| bg/fasta/4 | 0.120 | 0.236 | 1.97× | 0.391 | 3.26× | ok |
| bg/fasta/6 | 0.199 | 0.424 | 2.13× | 0.684 | 3.44× | ok |
| bg/mandelbrot/0 | 0.215 | 0.488 | 2.27× | 0.705 | 3.28× | ok |
| bg/mandelbrot/2 | 0.133 | 0.396 | 2.98× | 0.440 | 3.31× | ok |
| bg/mandelbrot/3 | 0.140 | 0.301 | 2.15× | 0.542 | 3.87× | ok |
| bg/mandelbrot/5 | 0.063 | 0.138 | 2.19× | 0.198 | 3.14× | ok |
| bg/mandelbrot/7 | 0.069 | 0.135 | 1.96× | 0.202 | 2.93× | ok |
| bg/mandelbrot/9 | 0.062 | 0.153 | 2.47× | 0.213 | 3.44× | ok |
| bg/nbody/1 | 0.043 | 0.095 | 2.21× | 0.130 | 3.02× | ok |
| bg/nbody/2 | 0.040 | 0.086 | 2.15× | 0.133 | 3.33× | ok |
| bg/nbody/3 | 0.043 | 0.094 | 2.19× | 0.144 | 3.35× | ok |
| bg/nbody/6 | 0.043 | 0.097 | 2.26× | 0.163 | 3.79× | ok |
| bg/pidigits/4 | 0.206 | 0.468 | 2.27× | 0.796 | 3.86× | ok |
| bg/pidigits/5 | 0.116 | 0.287 | 2.47× | 0.393 | 3.39× | ok |
| bg/revcomp/1 | 0.146 | 0.289 | 1.98× | 0.484 | 3.32× | ok |
| bg/revcomp/5 | 0.131 | 0.250 | 1.91× | 0.499 | 3.81× | ok |
| bg/spectralnorm/1 | 0.192 | 0.486 | 2.53× | 0.762 | 3.97× | ok |
| box2d | 2.257 | 5.053 | 2.24× | 8.650 | 3.83× | ok |
| fmt | 0.709 | 1.765 | 2.49× | 3.006 | 4.24× | ok |
| hexxagon | 0.412 | 1.027 | 2.49× | 1.547 | 3.75× | ok |
| lambda | 0.084 | 0.204 | 2.43× | 0.249 | 2.96× | ok |
| minisat | 0.100 | 0.224 | 2.24× | 0.325 | 3.25× | ok |
| nlohmann-json | 0.580 | 1.463 | 2.52× | 2.100 | 3.62× | ok |
| pugixml | 0.352 | 0.782 | 2.22× | 1.219 | 3.46× | ok |
| pugixml-tests | 5.095 | 11.686 | 2.29× | 18.512 | 3.63× | ok |
| rapidjson | 0.147 | 0.408 | 2.78× | 0.613 | 4.17× | ok |
| re2 | 5.021 | 10.844 | 2.16× | 10.775 | 2.15× | ok |
| re2-test-re2 | 7.377 | 16.307 | 2.21× | 26.116 | 3.54× | ok |
| re2-test-search | 6.912 | 15.746 | 2.28× | 27.387 | 3.96× | ok |
| tramp3d-v4 | 0.628 | 3.808 | 6.06× | 2.951 | 4.70× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
