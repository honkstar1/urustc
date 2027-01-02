# Public benchmarks: AMD EPYC

Measured compiler: [`292905280`](https://github.com/honkstar1/urustc/commit/2929052809dd249474aef091b7b8956edd5c3ac0) · [CI run](https://github.com/honkstar1/urustc/actions/runs/53260633985) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: AMD EPYC 7763 64-Core Processor.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.23× | 79 | 3.29× | 79 |
| Compile CPU, `-O0` | 2.95× | 79 | 3.51× | 79 |
| Compile CPU, `-O3` | 4.17× | 81 | 4.21× | 81 |
| Compile peak RSS, `-O0` | 1.38× | 81 | 2.08× | 81 |
| Compile peak RSS, `-O3` | 1.66× | 81 | 2.21× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 1.00× | 81 | 0.95× | 81 |
| Run CPU, `-O0` | 1.20× | 81 | 1.23× | 81 |
| Run CPU, `-O3` | 1.04× | 81 | 1.03× | 80 |
| Run instructions, `-O3` | 1.05× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.937 to 1.031; raw observations and block ratios are retained in the artifact.

## Slowest generated code, by run-time instructions

| Program | vs g++ |
| --- | ---: |
| tramp3d-v4 | 0.83× |
| bg/spectralnorm/1 | 0.83× |
| bg/nbody/1 | 0.84× |
| bg/mandelbrot/7 | 0.86× |
| bg/mandelbrot/9 | 0.87× |
| bg/mandelbrot/5 | 0.88× |
| bg/nbody/3 | 0.89× |
| bg/nbody/2 | 0.89× |
| CoyoteBench/fftbench | 0.90× |
| bg/mandelbrot/2 | 0.91× |

## Compile CPU times

Times are CPU seconds, excluding linking. Speed is reference time divided by cppgm time; higher is better. Every program is listed. Missing times show a dash. Ratios are omitted for failed programs or when either time is below 10 ms.

Compilation is measured once per compiler and level; the ABBA/BAAB repetitions apply to generated-program execution and self-built compiler speed.

### O0 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.097 | 0.404 | 4.16× | 0.351 | 3.62× | ok |
| Adobe-C++/loop_unroll | 0.089 | 0.803 | 9.02× | 0.358 | 4.02× | ok |
| Adobe-C++/simple_types_constant_folding | 0.121 | 0.926 | 7.65× | 0.438 | 3.62× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.076 | 0.689 | 9.07× | 0.352 | 4.63× | ok |
| Adobe-C++/stepanov_abstraction | 0.058 | 0.263 | 4.53× | 0.297 | 5.12× | ok |
| Adobe-C++/stepanov_vector | 0.106 | 0.401 | 3.78× | 0.379 | 3.58× | ok |
| Bullet | 9.088 | 26.723 | 2.94× | 29.628 | 3.26× | ok |
| CLAMR | 3.568 | 13.757 | 3.86× | 14.666 | 4.11× | ok |
| CoyoteBench/almabench | 0.043 | 0.107 | 2.49× | 0.133 | 3.09× | ok |
| CoyoteBench/fftbench | 0.189 | 0.451 | 2.39× | 0.557 | 2.95× | ok |
| CoyoteBench/huffbench | 0.055 | 0.104 | 1.89× | 0.133 | 2.42× | ok |
| CoyoteBench/lpbench | 0.054 | 0.110 | 2.04× | 0.201 | 3.72× | ok |
| DOE/HACCKernels | 0.163 | 0.394 | 2.42× | 0.555 | 3.40× | ok |
| DOE/HPCCG | 1.307 | 2.461 | 1.88× | 4.618 | 3.53× | ok |
| DOE/PENNANT | 2.346 | 5.668 | 2.42× | 7.070 | 3.01× | ok |
| DOE/miniFE | 1.083 | 2.865 | 2.65× | 4.271 | 3.94× | ok |
| Misc-C++-EH/spirit | 0.629 | 3.681 | 5.85× | 3.555 | 5.65× | ok |
| Misc-C++-Large/ray | 0.176 | 0.381 | 2.16× | 0.616 | 3.50× | ok |
| Misc-C++-Large/sphereflake | 0.174 | 0.403 | 2.32× | 0.530 | 3.05× | ok |
| Misc-C++/bigfib | 0.214 | 0.654 | 3.06× | 0.805 | 3.76× | ok |
| Misc-C++/oopack_v1p8 | 0.054 | 0.148 | 2.74× | 0.178 | 3.30× | ok |
| Misc-C++/stepanov_container | 0.260 | 0.832 | 3.20× | 1.169 | 4.50× | ok |
| Misc-C++/stepanov_v1p2 | 0.047 | 0.169 | 3.60× | 0.166 | 3.53× | ok |
| PAQ8p | 0.098 | 0.730 | 7.45× | 0.361 | 3.68× | ok |
| Prolangs-C++/life | 0.005 | 0.044 | — | 0.038 | — | ok |
| Prolangs-C++/ocean | 0.017 | 0.093 | 5.47× | 0.074 | 4.35× | ok |
| Prolangs-C++/primes | 0.008 | 0.035 | — | 0.039 | — | ok |
| Shootout-C++-EH/except | 0.128 | 0.261 | 2.04× | 0.473 | 3.70× | ok |
| Shootout-C++/ackermann | 0.133 | 0.266 | 2.00× | 0.438 | 3.29× | ok |
| Shootout-C++/ary3 | 0.123 | 0.293 | 2.38× | 0.417 | 3.39× | ok |
| Shootout-C++/fibo | 0.121 | 0.265 | 2.19× | 0.433 | 3.58× | ok |
| Shootout-C++/hash | 0.206 | 0.427 | 2.07× | 0.526 | 2.55× | ok |
| Shootout-C++/hash2 | 0.209 | 0.491 | 2.35× | 0.576 | 2.76× | ok |
| Shootout-C++/heapsort | 0.124 | 0.279 | 2.25× | 0.409 | 3.30× | ok |
| Shootout-C++/lists | 0.138 | 0.309 | 2.24× | 0.425 | 3.08× | ok |
| Shootout-C++/lists1 | 0.139 | 0.345 | 2.48× | 0.453 | 3.26× | ok |
| Shootout-C++/matrix | 0.107 | 0.242 | 2.26× | 0.350 | 3.27× | ok |
| Shootout-C++/methcall | 0.103 | 0.233 | 2.26× | 0.344 | 3.34× | ok |
| Shootout-C++/moments | 0.149 | 0.381 | 2.56× | 0.478 | 3.21× | ok |
| Shootout-C++/random | 0.131 | 0.280 | 2.14× | 0.560 | 4.27× | ok |
| Shootout-C++/sieve | 0.139 | 0.372 | 2.68× | 0.486 | 3.50× | ok |
| SmallPT | 0.045 | 0.153 | 3.40× | 0.139 | 3.09× | ok |
| Stanford/Bubblesort | 0.014 | 0.039 | 2.79× | 0.045 | 3.21× | ok |
| Stanford/FloatMM | 0.013 | 0.041 | 3.15× | 0.046 | 3.54× | ok |
| Stanford/Puzzle | 0.014 | 0.051 | 3.64× | 0.051 | 3.64× | ok |
| Stanford/Treesort | 0.014 | 0.043 | 3.07× | 0.047 | 3.36× | ok |
| bg/binarytrees/2 | 0.105 | 0.238 | 2.27× | 0.378 | 3.60× | ok |
| bg/fannkuchredux/3 | 0.050 | 0.112 | 2.24× | 0.149 | 2.98× | ok |
| bg/fasta/1 | 0.078 | 0.188 | 2.41× | 0.237 | 3.04× | ok |
| bg/fasta/2 | 0.082 | 0.189 | 2.30× | 0.231 | 2.82× | ok |
| bg/fasta/3 | 0.128 | 0.276 | 2.16× | 0.417 | 3.26× | ok |
| bg/fasta/4 | 0.115 | 0.241 | 2.10× | 0.368 | 3.20× | ok |
| bg/fasta/6 | 0.211 | 0.566 | 2.68× | 0.892 | 4.23× | ok |
| bg/mandelbrot/0 | 0.236 | 0.650 | 2.75× | 0.836 | 3.54× | ok |
| bg/mandelbrot/2 | 0.164 | 0.347 | 2.12× | 0.443 | 2.70× | ok |
| bg/mandelbrot/3 | 0.143 | 0.310 | 2.17× | 0.534 | 3.73× | ok |
| bg/mandelbrot/5 | 0.068 | 0.161 | 2.37× | 0.210 | 3.09× | ok |
| bg/mandelbrot/7 | 0.070 | 0.178 | 2.54× | 0.225 | 3.21× | ok |
| bg/mandelbrot/9 | 0.065 | 0.167 | 2.57× | 0.204 | 3.14× | ok |
| bg/nbody/1 | 0.049 | 0.147 | 3.00× | 0.158 | 3.22× | ok |
| bg/nbody/2 | 0.045 | 0.109 | 2.42× | 0.149 | 3.31× | ok |
| bg/nbody/3 | 0.041 | 0.102 | 2.49× | 0.129 | 3.15× | ok |
| bg/nbody/6 | 0.049 | 0.148 | 3.02× | 0.160 | 3.27× | ok |
| bg/pidigits/4 | 0.171 | 0.462 | 2.70× | 0.776 | 4.54× | ok |
| bg/pidigits/5 | 0.112 | 0.275 | 2.46× | 0.425 | 3.79× | ok |
| bg/revcomp/1 | 0.170 | 0.325 | 1.91× | 0.526 | 3.09× | ok |
| bg/revcomp/5 | 0.142 | 0.293 | 2.06× | 0.459 | 3.23× | ok |
| bg/spectralnorm/1 | 0.169 | 0.391 | 2.31× | 0.703 | 4.16× | ok |
| box2d | 2.493 | 7.097 | 2.85× | 10.249 | 4.11× | ok |
| fmt | 0.759 | 3.594 | 4.74× | 2.988 | 3.94× | ok |
| hexxagon | 0.461 | 1.072 | 2.33× | 1.568 | 3.40× | ok |
| lambda | 0.086 | 0.475 | 5.52× | 0.380 | 4.42× | ok |
| minisat | 0.111 | 0.470 | 4.23× | 0.409 | 3.68× | ok |
| nlohmann-json | 0.654 | 2.794 | 4.27× | 3.008 | 4.60× | ok |
| pugixml | 0.480 | 1.881 | 3.92× | 1.876 | 3.91× | ok |
| pugixml-tests | 5.489 | 22.589 | 4.12× | 25.262 | 4.60× | ok |
| rapidjson | 0.217 | 0.690 | 3.18× | 0.720 | 3.32× | ok |
| re2 | 5.264 | 15.040 | 2.86× | 11.992 | 2.28× | ok |
| re2-test-re2 | 7.587 | 24.871 | 3.28× | 29.181 | 3.85× | ok |
| re2-test-search | 8.891 | 22.503 | 2.53× | 30.191 | 3.40× | ok |
| tramp3d-v4 | 1.054 | 12.359 | 11.73× | 4.556 | 4.32× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.183 | 1.295 | 7.08× | 0.834 | 4.56× | ok |
| Adobe-C++/loop_unroll | 0.711 | 7.761 | 10.92× | 6.216 | 8.74× | ok |
| Adobe-C++/simple_types_constant_folding | 0.403 | 3.719 | 9.23× | 3.252 | 8.07× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.341 | 3.078 | 9.03× | 2.660 | 7.80× | ok |
| Adobe-C++/stepanov_abstraction | 0.189 | 1.429 | 7.56× | 0.864 | 4.57× | ok |
| Adobe-C++/stepanov_vector | 0.186 | 1.803 | 9.69× | 0.843 | 4.53× | ok |
| Bullet | 10.210 | 56.543 | 5.54× | 46.708 | 4.57× | ok |
| CLAMR | 6.063 | 34.383 | 5.67× | 29.661 | 4.89× | ok |
| CoyoteBench/almabench | 0.051 | 0.225 | 4.41× | 0.186 | 3.65× | ok |
| CoyoteBench/fftbench | 0.247 | 0.714 | 2.89× | 0.706 | 2.86× | ok |
| CoyoteBench/huffbench | 0.055 | 0.296 | 5.38× | 0.217 | 3.95× | ok |
| CoyoteBench/lpbench | 0.072 | 0.274 | 3.81× | 0.281 | 3.90× | ok |
| DOE/HACCKernels | 0.178 | 0.540 | 3.03× | 0.649 | 3.65× | ok |
| DOE/HPCCG | 1.373 | 4.103 | 2.99× | 3.863 | 2.81× | ok |
| DOE/PENNANT | 2.668 | 8.591 | 3.22× | 9.392 | 3.52× | ok |
| DOE/miniFE | 1.439 | 5.710 | 3.97× | 6.555 | 4.56× | ok |
| Misc-C++-EH/spirit | 0.963 | 5.141 | 5.34× | 4.835 | 5.02× | ok |
| Misc-C++-Large/ray | 0.186 | 0.726 | 3.90× | 0.697 | 3.75× | ok |
| Misc-C++-Large/sphereflake | 0.173 | 1.209 | 6.99× | 0.730 | 4.22× | ok |
| Misc-C++/bigfib | 0.265 | 0.856 | 3.23× | 1.010 | 3.81× | ok |
| Misc-C++/oopack_v1p8 | 0.064 | 0.279 | 4.36× | 0.280 | 4.38× | ok |
| Misc-C++/stepanov_container | 0.341 | 1.317 | 3.86× | 1.606 | 4.71× | ok |
| Misc-C++/stepanov_v1p2 | 0.060 | 0.301 | 5.02× | 0.314 | 5.23× | ok |
| PAQ8p | 0.427 | 5.883 | 13.78× | 2.353 | 5.51× | ok |
| Prolangs-C++/life | 0.014 | 0.140 | 10.00× | 0.093 | 6.64× | ok |
| Prolangs-C++/ocean | 0.033 | 0.281 | 8.52× | 0.168 | 5.09× | ok |
| Prolangs-C++/primes | 0.011 | 0.050 | 4.55× | 0.049 | 4.45× | ok |
| Shootout-C++-EH/except | 0.124 | 0.322 | 2.60× | 0.521 | 4.20× | ok |
| Shootout-C++/ackermann | 0.124 | 0.322 | 2.60× | 0.495 | 3.99× | ok |
| Shootout-C++/ary3 | 0.131 | 0.344 | 2.63× | 0.536 | 4.09× | ok |
| Shootout-C++/fibo | 0.137 | 0.341 | 2.49× | 0.449 | 3.28× | ok |
| Shootout-C++/hash | 0.180 | 0.564 | 3.13× | 0.664 | 3.69× | ok |
| Shootout-C++/hash2 | 0.190 | 0.697 | 3.67× | 0.726 | 3.82× | ok |
| Shootout-C++/heapsort | 0.131 | 0.362 | 2.76× | 0.435 | 3.32× | ok |
| Shootout-C++/lists | 0.129 | 0.348 | 2.70× | 0.569 | 4.41× | ok |
| Shootout-C++/lists1 | 0.150 | 0.403 | 2.69× | 0.509 | 3.39× | ok |
| Shootout-C++/matrix | 0.114 | 0.344 | 3.02× | 0.492 | 4.32× | ok |
| Shootout-C++/methcall | 0.109 | 0.276 | 2.53× | 0.371 | 3.40× | ok |
| Shootout-C++/moments | 0.163 | 0.465 | 2.85× | 0.566 | 3.47× | ok |
| Shootout-C++/random | 0.136 | 0.312 | 2.29× | 0.447 | 3.29× | ok |
| Shootout-C++/sieve | 0.164 | 0.385 | 2.35× | 0.516 | 3.15× | ok |
| SmallPT | 0.057 | 0.433 | 7.60× | 0.247 | 4.33× | ok |
| Stanford/Bubblesort | 0.017 | 0.076 | 4.47× | 0.068 | 4.00× | ok |
| Stanford/FloatMM | 0.019 | 0.088 | 4.63× | 0.095 | 5.00× | ok |
| Stanford/Puzzle | 0.030 | 0.173 | 5.77× | 0.167 | 5.57× | ok |
| Stanford/Treesort | 0.020 | 0.116 | 5.80× | 0.075 | 3.75× | ok |
| bg/binarytrees/2 | 0.113 | 0.590 | 5.22× | 0.399 | 3.53× | ok |
| bg/fannkuchredux/3 | 0.056 | 0.168 | 3.00× | 0.189 | 3.38× | ok |
| bg/fasta/1 | 0.087 | 0.237 | 2.72× | 0.287 | 3.30× | ok |
| bg/fasta/2 | 0.090 | 0.239 | 2.66× | 0.292 | 3.24× | ok |
| bg/fasta/3 | 0.133 | 0.329 | 2.47× | 0.474 | 3.56× | ok |
| bg/fasta/4 | 0.116 | 0.285 | 2.46× | 0.530 | 4.57× | ok |
| bg/fasta/6 | 0.231 | 0.677 | 2.93× | 1.027 | 4.45× | ok |
| bg/mandelbrot/0 | 0.258 | 0.918 | 3.56× | 1.038 | 4.02× | ok |
| bg/mandelbrot/2 | 0.146 | 0.394 | 2.70× | 0.490 | 3.36× | ok |
| bg/mandelbrot/3 | 0.145 | 0.350 | 2.41× | 0.487 | 3.36× | ok |
| bg/mandelbrot/5 | 0.074 | 0.215 | 2.91× | 0.249 | 3.36× | ok |
| bg/mandelbrot/7 | 0.080 | 0.264 | 3.30× | 0.283 | 3.54× | ok |
| bg/mandelbrot/9 | 0.074 | 0.333 | 4.50× | 0.263 | 3.55× | ok |
| bg/nbody/1 | 0.062 | 0.215 | 3.47× | 0.300 | 4.84× | ok |
| bg/nbody/2 | 0.051 | 0.198 | 3.88× | 0.214 | 4.20× | ok |
| bg/nbody/3 | 0.047 | 0.173 | 3.68× | 0.168 | 3.57× | ok |
| bg/nbody/6 | 0.070 | 0.234 | 3.34× | 0.291 | 4.16× | ok |
| bg/pidigits/4 | 0.175 | 0.554 | 3.17× | 0.811 | 4.63× | ok |
| bg/pidigits/5 | 0.115 | 0.320 | 2.78× | 0.457 | 3.97× | ok |
| bg/revcomp/1 | 0.183 | 0.363 | 1.98× | 0.602 | 3.29× | ok |
| bg/revcomp/5 | 0.155 | 0.429 | 2.77× | 0.551 | 3.55× | ok |
| bg/spectralnorm/1 | 0.179 | 0.508 | 2.84× | 0.799 | 4.46× | ok |
| box2d | 3.017 | 11.723 | 3.89× | 12.592 | 4.17× | ok |
| fmt | 1.297 | 8.097 | 6.24× | 6.835 | 5.27× | ok |
| hexxagon | 0.487 | 1.783 | 3.66× | 1.917 | 3.94× | ok |
| lambda | 0.177 | 1.608 | 9.08× | 0.867 | 4.90× | ok |
| minisat | 0.203 | 1.496 | 7.37× | 1.191 | 5.87× | ok |
| nlohmann-json | 1.110 | 5.338 | 4.81× | 5.170 | 4.66× | ok |
| pugixml | 1.021 | 8.449 | 8.28× | 6.103 | 5.98× | ok |
| pugixml-tests | 7.965 | 51.748 | 6.50× | 40.036 | 5.03× | ok |
| rapidjson | 0.340 | 1.924 | 5.66× | 1.334 | 3.92× | ok |
| re2 | 4.851 | 26.568 | 5.48× | 16.506 | 3.40× | ok |
| re2-test-re2 | 9.186 | 40.139 | 4.37× | 42.878 | 4.67× | ok |
| re2-test-search | 8.874 | 38.021 | 4.28× | 37.082 | 4.18× | ok |
| tramp3d-v4 | 2.995 | 22.122 | 7.39× | 19.605 | 6.55× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.093 | 0.232 | 2.49× | 0.287 | 3.09× | ok |
| Adobe-C++/loop_unroll | 0.058 | 0.170 | 2.93× | 0.207 | 3.57× | ok |
| Adobe-C++/simple_types_constant_folding | 0.077 | 0.190 | 2.47× | 0.226 | 2.94× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.055 | 0.155 | 2.82× | 0.195 | 3.55× | ok |
| Adobe-C++/stepanov_abstraction | 0.048 | 0.106 | 2.21× | 0.226 | 4.71× | ok |
| Adobe-C++/stepanov_vector | 0.114 | 0.192 | 1.68× | 0.311 | 2.73× | ok |
| Bullet | 7.414 | 16.138 | 2.18× | 23.732 | 3.20× | ok |
| CLAMR | 3.192 | 7.889 | 2.47× | 13.114 | 4.11× | ok |
| CoyoteBench/almabench | 0.042 | 0.090 | 2.14× | 0.128 | 3.05× | ok |
| CoyoteBench/fftbench | 0.188 | 0.415 | 2.21× | 0.520 | 2.77× | ok |
| CoyoteBench/huffbench | 0.060 | 0.090 | 1.50× | 0.126 | 2.10× | ok |
| CoyoteBench/lpbench | 0.057 | 0.092 | 1.61× | 0.182 | 3.19× | ok |
| DOE/HACCKernels | 0.159 | 0.356 | 2.24× | 0.520 | 3.27× | ok |
| DOE/HPCCG | 1.227 | 2.115 | 1.72× | 4.319 | 3.52× | ok |
| DOE/PENNANT | 2.340 | 4.409 | 1.88× | 6.340 | 2.71× | ok |
| DOE/miniFE | 0.888 | 1.930 | 2.17× | 3.954 | 4.45× | ok |
| Misc-C++-EH/spirit | 0.457 | 1.477 | 3.23× | 2.248 | 4.92× | ok |
| Misc-C++-Large/ray | 0.172 | 0.318 | 1.85× | 0.576 | 3.35× | ok |
| Misc-C++-Large/sphereflake | 0.173 | 0.353 | 2.04× | 0.551 | 3.18× | ok |
| Misc-C++/bigfib | 0.196 | 0.476 | 2.43× | 0.722 | 3.68× | ok |
| Misc-C++/oopack_v1p8 | 0.055 | 0.112 | 2.04× | 0.163 | 2.96× | ok |
| Misc-C++/stepanov_container | 0.238 | 0.518 | 2.18× | 1.011 | 4.25× | ok |
| Misc-C++/stepanov_v1p2 | 0.044 | 0.096 | 2.18× | 0.138 | 3.14× | ok |
| PAQ8p | 0.067 | 0.220 | 3.28× | 0.221 | 3.30× | ok |
| Prolangs-C++/life | 0.004 | 0.015 | — | 0.027 | — | ok |
| Prolangs-C++/ocean | 0.014 | 0.036 | 2.57× | 0.050 | 3.57× | ok |
| Prolangs-C++/primes | 0.008 | 0.025 | — | 0.036 | — | ok |
| Shootout-C++-EH/except | 0.125 | 0.260 | 2.08× | 0.434 | 3.47× | ok |
| Shootout-C++/ackermann | 0.131 | 0.303 | 2.31× | 0.414 | 3.16× | ok |
| Shootout-C++/ary3 | 0.121 | 0.268 | 2.21× | 0.397 | 3.28× | ok |
| Shootout-C++/fibo | 0.122 | 0.271 | 2.22× | 0.423 | 3.47× | ok |
| Shootout-C++/hash | 0.175 | 0.344 | 1.97× | 0.539 | 3.08× | ok |
| Shootout-C++/hash2 | 0.154 | 0.345 | 2.24× | 0.510 | 3.31× | ok |
| Shootout-C++/heapsort | 0.128 | 0.280 | 2.19× | 0.411 | 3.21× | ok |
| Shootout-C++/lists | 0.153 | 0.263 | 1.72× | 0.388 | 2.54× | ok |
| Shootout-C++/lists1 | 0.132 | 0.290 | 2.20× | 0.423 | 3.20× | ok |
| Shootout-C++/matrix | 0.105 | 0.241 | 2.30× | 0.336 | 3.20× | ok |
| Shootout-C++/methcall | 0.102 | 0.232 | 2.27× | 0.336 | 3.29× | ok |
| Shootout-C++/moments | 0.145 | 0.308 | 2.12× | 0.442 | 3.05× | ok |
| Shootout-C++/random | 0.132 | 0.284 | 2.15× | 0.420 | 3.18× | ok |
| Shootout-C++/sieve | 0.135 | 0.266 | 1.97× | 0.450 | 3.33× | ok |
| SmallPT | 0.043 | 0.107 | 2.49× | 0.130 | 3.02× | ok |
| Stanford/Bubblesort | 0.014 | 0.035 | 2.50× | 0.046 | 3.29× | ok |
| Stanford/FloatMM | 0.014 | 0.036 | 2.57× | 0.045 | 3.21× | ok |
| Stanford/Puzzle | 0.014 | 0.037 | 2.64× | 0.047 | 3.36× | ok |
| Stanford/Treesort | 0.014 | 0.036 | 2.57× | 0.045 | 3.21× | ok |
| bg/binarytrees/2 | 0.104 | 0.238 | 2.29× | 0.355 | 3.41× | ok |
| bg/fannkuchredux/3 | 0.049 | 0.099 | 2.02× | 0.144 | 2.94× | ok |
| bg/fasta/1 | 0.076 | 0.154 | 2.03× | 0.214 | 2.82× | ok |
| bg/fasta/2 | 0.078 | 0.153 | 1.96× | 0.220 | 2.82× | ok |
| bg/fasta/3 | 0.124 | 0.261 | 2.10× | 0.382 | 3.08× | ok |
| bg/fasta/4 | 0.117 | 0.237 | 2.03× | 0.316 | 2.70× | ok |
| bg/fasta/6 | 0.201 | 0.422 | 2.10× | 0.703 | 3.50× | ok |
| bg/mandelbrot/0 | 0.265 | 0.457 | 1.72× | 0.679 | 2.56× | ok |
| bg/mandelbrot/2 | 0.179 | 0.332 | 1.85× | 0.417 | 2.33× | ok |
| bg/mandelbrot/3 | 0.141 | 0.295 | 2.09× | 0.479 | 3.40× | ok |
| bg/mandelbrot/5 | 0.065 | 0.134 | 2.06× | 0.194 | 2.98× | ok |
| bg/mandelbrot/7 | 0.067 | 0.134 | 2.00× | 0.203 | 3.03× | ok |
| bg/mandelbrot/9 | 0.062 | 0.126 | 2.03× | 0.184 | 2.97× | ok |
| bg/nbody/1 | 0.047 | 0.088 | 1.87× | 0.132 | 2.81× | ok |
| bg/nbody/2 | 0.045 | 0.087 | 1.93× | 0.142 | 3.16× | ok |
| bg/nbody/3 | 0.043 | 0.084 | 1.95× | 0.119 | 2.77× | ok |
| bg/nbody/6 | 0.045 | 0.089 | 1.98× | 0.136 | 3.02× | ok |
| bg/pidigits/4 | 0.167 | 0.418 | 2.50× | 0.643 | 3.85× | ok |
| bg/pidigits/5 | 0.110 | 0.253 | 2.30× | 0.442 | 4.02× | ok |
| bg/revcomp/1 | 0.168 | 0.273 | 1.62× | 0.483 | 2.87× | ok |
| bg/revcomp/5 | 0.133 | 0.244 | 1.83× | 0.411 | 3.09× | ok |
| bg/spectralnorm/1 | 0.167 | 0.365 | 2.19× | 0.686 | 4.11× | ok |
| box2d | 2.178 | 5.105 | 2.34× | 8.771 | 4.03× | ok |
| fmt | 0.646 | 1.736 | 2.69× | 2.430 | 3.76× | ok |
| hexxagon | 0.436 | 1.022 | 2.34× | 1.520 | 3.49× | ok |
| lambda | 0.070 | 0.221 | 3.16× | 0.280 | 4.00× | ok |
| minisat | 0.088 | 0.243 | 2.76× | 0.333 | 3.78× | ok |
| nlohmann-json | 0.507 | 1.393 | 2.75× | 2.120 | 4.18× | ok |
| pugixml | 0.338 | 0.795 | 2.35× | 1.519 | 4.49× | ok |
| pugixml-tests | 4.987 | 12.025 | 2.41× | 18.843 | 3.78× | ok |
| rapidjson | 0.156 | 0.390 | 2.50× | 0.589 | 3.78× | ok |
| re2 | 4.942 | 10.716 | 2.17× | 10.201 | 2.06× | ok |
| re2-test-re2 | 7.099 | 17.826 | 2.51× | 25.977 | 3.66× | ok |
| re2-test-search | 7.760 | 16.069 | 2.07× | 26.439 | 3.41× | ok |
| tramp3d-v4 | 0.603 | 3.745 | 6.21× | 2.613 | 4.33× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
