# Public benchmarks: AMD EPYC

Measured compiler: [`5c372eace`](https://github.com/honkstar1/urustc/commit/5c372eace30c7aad67cdea0da93715c9bc7e1526) · [CI run](https://github.com/honkstar1/urustc/actions/runs/53202787784) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: AMD EPYC 9V45 96-Core Processor.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.22× | 76 | 2.72× | 76 |
| Compile CPU, `-O0` | 3.05× | 77 | 2.96× | 77 |
| Compile CPU, `-O3` | 4.13× | 80 | 3.65× | 80 |
| Compile peak RSS, `-O0` | 1.38× | 81 | 2.10× | 81 |
| Compile peak RSS, `-O3` | 1.64× | 81 | 2.21× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 1.00× | 81 | 0.95× | 81 |
| Run CPU, `-O0` | 1.14× | 81 | 1.13× | 81 |
| Run CPU, `-O3` | 1.04× | 80 | 1.06× | 80 |
| Run instructions, `-O3` | 1.05× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.897 to 1.253; raw observations and block ratios are retained in the artifact.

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
| Adobe-C++/functionobjects | 0.066 | 0.227 | 3.44× | 0.158 | 2.39× | ok |
| Adobe-C++/loop_unroll | 0.046 | 0.478 | 10.39× | 0.166 | 3.61× | ok |
| Adobe-C++/simple_types_constant_folding | 0.053 | 0.565 | 10.66× | 0.201 | 3.79× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.046 | 0.411 | 8.93× | 0.168 | 3.65× | ok |
| Adobe-C++/stepanov_abstraction | 0.036 | 0.155 | 4.31× | 0.108 | 3.00× | ok |
| Adobe-C++/stepanov_vector | 0.066 | 0.241 | 3.65× | 0.211 | 3.20× | ok |
| Bullet | 4.468 | 16.044 | 3.59× | 15.248 | 3.41× | ok |
| CLAMR | 2.346 | 7.961 | 3.39× | 6.854 | 2.92× | ok |
| CoyoteBench/almabench | 0.029 | 0.076 | 2.62× | 0.076 | 2.62× | ok |
| CoyoteBench/fftbench | 0.106 | 0.244 | 2.30× | 0.297 | 2.80× | ok |
| CoyoteBench/huffbench | 0.029 | 0.069 | 2.38× | 0.083 | 2.86× | ok |
| CoyoteBench/lpbench | 0.029 | 0.076 | 2.62× | 0.080 | 2.76× | ok |
| DOE/HACCKernels | 0.106 | 0.274 | 2.58× | 0.312 | 2.94× | ok |
| DOE/HPCCG | 0.636 | 1.548 | 2.43× | 1.885 | 2.96× | ok |
| DOE/PENNANT | 1.437 | 3.657 | 2.54× | 4.009 | 2.79× | ok |
| DOE/miniFE | 0.626 | 1.943 | 3.10× | 1.976 | 3.16× | ok |
| Misc-C++-EH/spirit | 0.411 | 2.313 | 5.63× | 1.819 | 4.43× | ok |
| Misc-C++-Large/ray | 0.102 | 0.250 | 2.45× | 0.377 | 3.70× | ok |
| Misc-C++-Large/sphereflake | 0.087 | 0.215 | 2.47× | 0.250 | 2.87× | ok |
| Misc-C++/bigfib | 0.123 | 0.362 | 2.94× | 0.417 | 3.39× | ok |
| Misc-C++/oopack_v1p8 | 0.032 | 0.094 | 2.94× | 0.089 | 2.78× | ok |
| Misc-C++/stepanov_container | 0.145 | 0.522 | 3.60× | 0.446 | 3.08× | ok |
| Misc-C++/stepanov_v1p2 | 0.031 | 0.111 | 3.58× | 0.084 | 2.71× | ok |
| PAQ8p | 0.067 | 0.465 | 6.94× | 0.241 | 3.60× | ok |
| Prolangs-C++/life | 0.005 | 0.030 | — | 0.037 | — | ok |
| Prolangs-C++/ocean | 0.012 | 0.066 | 5.50× | 0.049 | 4.08× | ok |
| Prolangs-C++/primes | 0.007 | 0.029 | — | 0.031 | — | ok |
| Shootout-C++-EH/except | 0.078 | 0.168 | 2.15× | 0.222 | 2.85× | ok |
| Shootout-C++/ackermann | 0.081 | 0.160 | 1.98× | 0.242 | 2.99× | ok |
| Shootout-C++/ary3 | 0.083 | 0.205 | 2.47× | 0.272 | 3.28× | ok |
| Shootout-C++/fibo | 0.071 | 0.157 | 2.21× | 0.203 | 2.86× | ok |
| Shootout-C++/hash | 0.095 | 0.267 | 2.81× | 0.278 | 2.93× | ok |
| Shootout-C++/hash2 | 0.117 | 0.283 | 2.42× | 0.334 | 2.85× | ok |
| Shootout-C++/heapsort | 0.089 | 0.174 | 1.96× | 0.215 | 2.42× | ok |
| Shootout-C++/lists | 0.076 | 0.233 | 3.07× | 0.237 | 3.12× | ok |
| Shootout-C++/lists1 | 0.087 | 0.212 | 2.44× | 0.236 | 2.71× | ok |
| Shootout-C++/matrix | 0.067 | 0.158 | 2.36× | 0.186 | 2.78× | ok |
| Shootout-C++/methcall | 0.065 | 0.156 | 2.40× | 0.183 | 2.82× | ok |
| Shootout-C++/moments | 0.097 | 0.232 | 2.39× | 0.239 | 2.46× | ok |
| Shootout-C++/random | 0.078 | 0.171 | 2.19× | 0.232 | 2.97× | ok |
| Shootout-C++/sieve | 0.095 | 0.200 | 2.11× | 0.235 | 2.47× | ok |
| SmallPT | 0.026 | 0.108 | 4.15× | 0.082 | 3.15× | ok |
| Stanford/Bubblesort | 0.009 | 0.027 | — | 0.032 | — | ok |
| Stanford/FloatMM | 0.009 | 0.030 | — | 0.049 | — | ok |
| Stanford/Puzzle | 0.010 | 0.035 | 3.50× | 0.033 | 3.30× | ok |
| Stanford/Treesort | 0.010 | 0.031 | 3.10× | 0.035 | 3.50× | ok |
| bg/binarytrees/2 | 0.063 | 0.140 | 2.22× | 0.185 | 2.94× | ok |
| bg/fannkuchredux/3 | 0.030 | 0.069 | 2.30× | 0.083 | 2.77× | ok |
| bg/fasta/1 | 0.049 | 0.116 | 2.37× | 0.125 | 2.55× | ok |
| bg/fasta/2 | 0.049 | 0.121 | 2.47× | 0.119 | 2.43× | ok |
| bg/fasta/3 | 0.080 | 0.171 | 2.14× | 0.211 | 2.64× | ok |
| bg/fasta/4 | 0.075 | 0.139 | 1.85× | 0.173 | 2.31× | ok |
| bg/fasta/6 | 0.127 | 0.342 | 2.69× | 0.386 | 3.04× | ok |
| bg/mandelbrot/0 | 0.138 | 0.414 | 3.00× | 0.382 | 2.77× | ok |
| bg/mandelbrot/2 | 0.087 | 0.212 | 2.44× | 0.271 | 3.11× | ok |
| bg/mandelbrot/3 | 0.095 | 0.186 | 1.96× | 0.257 | 2.71× | ok |
| bg/mandelbrot/5 | 0.040 | 0.107 | 2.67× | 0.102 | 2.55× | ok |
| bg/mandelbrot/7 | 0.046 | 0.116 | 2.52× | 0.128 | 2.78× | ok |
| bg/mandelbrot/9 | 0.047 | 0.103 | 2.19× | 0.110 | 2.34× | ok |
| bg/nbody/1 | 0.027 | 0.094 | 3.48× | 0.081 | 3.00× | ok |
| bg/nbody/2 | 0.026 | 0.065 | 2.50× | 0.070 | 2.69× | ok |
| bg/nbody/3 | 0.024 | 0.064 | 2.67× | 0.069 | 2.88× | ok |
| bg/nbody/6 | 0.028 | 0.098 | 3.50× | 0.080 | 2.86× | ok |
| bg/pidigits/4 | 0.116 | 0.264 | 2.28× | 0.316 | 2.72× | ok |
| bg/pidigits/5 | 0.073 | 0.154 | 2.11× | 0.220 | 3.01× | ok |
| bg/revcomp/1 | 0.075 | 0.199 | 2.65× | 0.234 | 3.12× | ok |
| bg/revcomp/5 | 0.068 | 0.183 | 2.69× | 0.252 | 3.71× | ok |
| bg/spectralnorm/1 | 0.114 | 0.258 | 2.26× | 0.357 | 3.13× | ok |
| box2d | 1.526 | 4.252 | 2.79× | 4.703 | 3.08× | ok |
| fmt | 0.491 | 2.250 | 4.58× | 1.514 | 3.08× | ok |
| hexxagon | 0.252 | 0.606 | 2.40× | 0.666 | 2.64× | ok |
| lambda | 0.058 | 0.309 | 5.33× | 0.228 | 3.93× | ok |
| minisat | 0.060 | 0.252 | 4.20× | 0.207 | 3.45× | ok |
| nlohmann-json | 0.417 | 1.745 | 4.18× | 1.366 | 3.28× | ok |
| pugixml | 0.278 | 1.210 | 4.35× | 0.889 | 3.20× | ok |
| pugixml-tests | 3.489 | 13.363 | 3.83× | 11.520 | 3.30× | ok |
| rapidjson | 0.119 | 0.409 | 3.44× | 0.305 | 2.56× | ok |
| re2 | 3.591 | 9.493 | 2.64× | 6.363 | 1.77× | ok |
| re2-test-re2 | 4.890 | 13.996 | 2.86× | 15.193 | 3.11× | ok |
| re2-test-search | 4.781 | 13.650 | 2.86× | 14.619 | 3.06× | ok |
| tramp3d-v4 | 0.772 | 8.178 | 10.59× | 2.425 | 3.14× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.121 | 0.823 | 6.80× | 0.430 | 3.55× | ok |
| Adobe-C++/loop_unroll | 0.405 | 4.813 | 11.88× | 3.774 | 9.32× | ok |
| Adobe-C++/simple_types_constant_folding | 0.219 | 2.569 | 11.73× | 2.134 | 9.74× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.194 | 2.058 | 10.61× | 1.842 | 9.49× | ok |
| Adobe-C++/stepanov_abstraction | 0.096 | 0.901 | 9.39× | 0.482 | 5.02× | ok |
| Adobe-C++/stepanov_vector | 0.127 | 1.222 | 9.62× | 0.574 | 4.52× | ok |
| Bullet | 6.323 | 32.005 | 5.06× | 24.567 | 3.89× | ok |
| CLAMR | 3.772 | 20.406 | 5.41× | 15.915 | 4.22× | ok |
| CoyoteBench/almabench | 0.032 | 0.160 | 5.00× | 0.108 | 3.38× | ok |
| CoyoteBench/fftbench | 0.126 | 0.393 | 3.12× | 0.422 | 3.35× | ok |
| CoyoteBench/huffbench | 0.039 | 0.187 | 4.79× | 0.121 | 3.10× | ok |
| CoyoteBench/lpbench | 0.039 | 0.174 | 4.46× | 0.187 | 4.79× | ok |
| DOE/HACCKernels | 0.116 | 0.344 | 2.97× | 0.351 | 3.03× | ok |
| DOE/HPCCG | 0.692 | 2.167 | 3.13× | 2.196 | 3.17× | ok |
| DOE/PENNANT | 1.818 | 5.759 | 3.17× | 5.594 | 3.08× | ok |
| DOE/miniFE | 0.895 | 3.819 | 4.27× | 3.610 | 4.03× | ok |
| Misc-C++-EH/spirit | 0.606 | 3.369 | 5.56× | 3.090 | 5.10× | ok |
| Misc-C++-Large/ray | 0.122 | 0.467 | 3.83× | 0.426 | 3.49× | ok |
| Misc-C++-Large/sphereflake | 0.100 | 0.678 | 6.78× | 0.378 | 3.78× | ok |
| Misc-C++/bigfib | 0.153 | 0.537 | 3.51× | 0.512 | 3.35× | ok |
| Misc-C++/oopack_v1p8 | 0.039 | 0.174 | 4.46× | 0.169 | 4.33× | ok |
| Misc-C++/stepanov_container | 0.208 | 0.815 | 3.92× | 0.799 | 3.84× | ok |
| Misc-C++/stepanov_v1p2 | 0.040 | 0.193 | 4.83× | 0.161 | 4.03× | ok |
| PAQ8p | 0.304 | 3.726 | 12.26× | 1.715 | 5.64× | ok |
| Prolangs-C++/life | 0.011 | 0.112 | 10.18× | 0.064 | 5.82× | ok |
| Prolangs-C++/ocean | 0.024 | 0.200 | 8.33× | 0.113 | 4.71× | ok |
| Prolangs-C++/primes | 0.008 | 0.038 | — | 0.038 | — | ok |
| Shootout-C++-EH/except | 0.075 | 0.193 | 2.57× | 0.214 | 2.85× | ok |
| Shootout-C++/ackermann | 0.078 | 0.195 | 2.50× | 0.221 | 2.83× | ok |
| Shootout-C++/ary3 | 0.097 | 0.235 | 2.42× | 0.272 | 2.80× | ok |
| Shootout-C++/fibo | 0.074 | 0.195 | 2.64× | 0.193 | 2.61× | ok |
| Shootout-C++/hash | 0.109 | 0.350 | 3.21× | 0.361 | 3.31× | ok |
| Shootout-C++/hash2 | 0.141 | 0.444 | 3.15× | 0.538 | 3.82× | ok |
| Shootout-C++/heapsort | 0.082 | 0.215 | 2.62× | 0.225 | 2.74× | ok |
| Shootout-C++/lists | 0.091 | 0.247 | 2.71× | 0.235 | 2.58× | ok |
| Shootout-C++/lists1 | 0.092 | 0.251 | 2.73× | 0.274 | 2.98× | ok |
| Shootout-C++/matrix | 0.074 | 0.205 | 2.77× | 0.286 | 3.86× | ok |
| Shootout-C++/methcall | 0.071 | 0.173 | 2.44× | 0.203 | 2.86× | ok |
| Shootout-C++/moments | 0.106 | 0.282 | 2.66× | 0.279 | 2.63× | ok |
| Shootout-C++/random | 0.084 | 0.180 | 2.14× | 0.228 | 2.71× | ok |
| Shootout-C++/sieve | 0.092 | 0.227 | 2.47× | 0.249 | 2.71× | ok |
| SmallPT | 0.035 | 0.264 | 7.54× | 0.148 | 4.23× | ok |
| Stanford/Bubblesort | 0.011 | 0.052 | 4.73× | 0.048 | 4.36× | ok |
| Stanford/FloatMM | 0.014 | 0.058 | 4.14× | 0.062 | 4.43× | ok |
| Stanford/Puzzle | 0.020 | 0.106 | 5.30× | 0.107 | 5.35× | ok |
| Stanford/Treesort | 0.014 | 0.076 | 5.43× | 0.053 | 3.79× | ok |
| bg/binarytrees/2 | 0.069 | 0.372 | 5.39× | 0.196 | 2.84× | ok |
| bg/fannkuchredux/3 | 0.035 | 0.111 | 3.17× | 0.111 | 3.17× | ok |
| bg/fasta/1 | 0.059 | 0.144 | 2.44× | 0.158 | 2.68× | ok |
| bg/fasta/2 | 0.056 | 0.151 | 2.70× | 0.156 | 2.79× | ok |
| bg/fasta/3 | 0.082 | 0.202 | 2.46× | 0.253 | 3.09× | ok |
| bg/fasta/4 | 0.075 | 0.177 | 2.36× | 0.210 | 2.80× | ok |
| bg/fasta/6 | 0.148 | 0.437 | 2.95× | 0.444 | 3.00× | ok |
| bg/mandelbrot/0 | 0.159 | 0.600 | 3.77× | 0.570 | 3.58× | ok |
| bg/mandelbrot/2 | 0.091 | 0.249 | 2.74× | 0.282 | 3.10× | ok |
| bg/mandelbrot/3 | 0.097 | 0.219 | 2.26× | 0.258 | 2.66× | ok |
| bg/mandelbrot/5 | 0.049 | 0.141 | 2.88× | 0.130 | 2.65× | ok |
| bg/mandelbrot/7 | 0.053 | 0.172 | 3.25× | 0.151 | 2.85× | ok |
| bg/mandelbrot/9 | 0.046 | 0.154 | 3.35× | 0.145 | 3.15× | ok |
| bg/nbody/1 | 0.034 | 0.141 | 4.15× | 0.146 | 4.29× | ok |
| bg/nbody/2 | 0.034 | 0.113 | 3.32× | 0.109 | 3.21× | ok |
| bg/nbody/3 | 0.030 | 0.106 | 3.53× | 0.097 | 3.23× | ok |
| bg/nbody/6 | 0.035 | 0.148 | 4.23× | 0.164 | 4.69× | ok |
| bg/pidigits/4 | 0.125 | 0.304 | 2.43× | 0.361 | 2.89× | ok |
| bg/pidigits/5 | 0.076 | 0.194 | 2.55× | 0.235 | 3.09× | ok |
| bg/revcomp/1 | 0.086 | 0.244 | 2.84× | 0.271 | 3.15× | ok |
| bg/revcomp/5 | 0.071 | 0.223 | 3.14× | 0.267 | 3.76× | ok |
| bg/spectralnorm/1 | 0.124 | 0.332 | 2.68× | 0.376 | 3.03× | ok |
| box2d | 1.844 | 6.809 | 3.69× | 6.138 | 3.33× | ok |
| fmt | 0.912 | 4.852 | 5.32× | 3.197 | 3.51× | ok |
| hexxagon | 0.270 | 1.067 | 3.95× | 1.070 | 3.96× | ok |
| lambda | 0.131 | 1.067 | 8.15× | 0.533 | 4.07× | ok |
| minisat | 0.139 | 0.966 | 6.95× | 0.565 | 4.06× | ok |
| nlohmann-json | 0.698 | 3.153 | 4.52× | 2.739 | 3.92× | ok |
| pugixml | 0.683 | 5.060 | 7.41× | 3.578 | 5.24× | ok |
| pugixml-tests | 4.800 | 31.512 | 6.57× | 23.965 | 4.99× | ok |
| rapidjson | 0.213 | 1.042 | 4.89× | 0.605 | 2.84× | ok |
| re2 | 3.319 | 15.915 | 4.80× | 9.511 | 2.87× | ok |
| re2-test-re2 | 6.014 | 25.911 | 4.31× | 21.825 | 3.63× | ok |
| re2-test-search | 5.973 | 23.977 | 4.01× | 17.027 | 2.85× | ok |
| tramp3d-v4 | 2.161 | 17.024 | 7.88× | 13.238 | 6.13× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.060 | 0.125 | 2.08× | 0.138 | 2.30× | ok |
| Adobe-C++/loop_unroll | 0.034 | 0.092 | 2.71× | 0.097 | 2.85× | ok |
| Adobe-C++/simple_types_constant_folding | 0.036 | 0.092 | 2.56× | 0.095 | 2.64× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.042 | 0.085 | 2.02× | 0.097 | 2.31× | ok |
| Adobe-C++/stepanov_abstraction | 0.031 | 0.063 | 2.03× | 0.083 | 2.68× | ok |
| Adobe-C++/stepanov_vector | 0.062 | 0.115 | 1.85× | 0.174 | 2.81× | ok |
| Bullet | 4.092 | 10.208 | 2.49× | 13.443 | 3.29× | ok |
| CLAMR | 2.122 | 4.544 | 2.14× | 5.426 | 2.56× | ok |
| CoyoteBench/almabench | 0.028 | 0.064 | 2.29× | 0.070 | 2.50× | ok |
| CoyoteBench/fftbench | 0.100 | 0.212 | 2.12× | 0.265 | 2.65× | ok |
| CoyoteBench/huffbench | 0.028 | 0.058 | 2.07× | 0.079 | 2.82× | ok |
| CoyoteBench/lpbench | 0.030 | 0.063 | 2.10× | 0.079 | 2.63× | ok |
| DOE/HACCKernels | 0.104 | 0.243 | 2.34× | 0.284 | 2.73× | ok |
| DOE/HPCCG | 0.613 | 1.339 | 2.18× | 1.742 | 2.84× | ok |
| DOE/PENNANT | 1.389 | 2.748 | 1.98× | 3.580 | 2.58× | ok |
| DOE/miniFE | 0.587 | 1.338 | 2.28× | 1.798 | 3.06× | ok |
| Misc-C++-EH/spirit | 0.355 | 0.803 | 2.26× | 1.215 | 3.42× | ok |
| Misc-C++-Large/ray | 0.103 | 0.216 | 2.10× | 0.325 | 3.16× | ok |
| Misc-C++-Large/sphereflake | 0.086 | 0.185 | 2.15× | 0.234 | 2.72× | ok |
| Misc-C++/bigfib | 0.114 | 0.267 | 2.34× | 0.359 | 3.15× | ok |
| Misc-C++/oopack_v1p8 | 0.032 | 0.066 | 2.06× | 0.077 | 2.41× | ok |
| Misc-C++/stepanov_container | 0.137 | 0.303 | 2.21× | 0.360 | 2.63× | ok |
| Misc-C++/stepanov_v1p2 | 0.030 | 0.062 | 2.07× | 0.072 | 2.40× | ok |
| PAQ8p | 0.048 | 0.125 | 2.60× | 0.136 | 2.83× | ok |
| Prolangs-C++/life | 0.004 | 0.011 | — | 0.030 | — | ok |
| Prolangs-C++/ocean | 0.010 | 0.025 | 2.50× | 0.034 | 3.40× | ok |
| Prolangs-C++/primes | 0.006 | 0.020 | — | 0.028 | — | ok |
| Shootout-C++-EH/except | 0.080 | 0.168 | 2.10× | 0.207 | 2.59× | ok |
| Shootout-C++/ackermann | 0.076 | 0.165 | 2.17× | 0.217 | 2.86× | ok |
| Shootout-C++/ary3 | 0.078 | 0.185 | 2.37× | 0.253 | 3.24× | ok |
| Shootout-C++/fibo | 0.071 | 0.162 | 2.28× | 0.187 | 2.63× | ok |
| Shootout-C++/hash | 0.093 | 0.203 | 2.18× | 0.246 | 2.65× | ok |
| Shootout-C++/hash2 | 0.108 | 0.207 | 1.92× | 0.290 | 2.69× | ok |
| Shootout-C++/heapsort | 0.086 | 0.174 | 2.02× | 0.203 | 2.36× | ok |
| Shootout-C++/lists | 0.074 | 0.195 | 2.64× | 0.213 | 2.88× | ok |
| Shootout-C++/lists1 | 0.082 | 0.176 | 2.15× | 0.212 | 2.59× | ok |
| Shootout-C++/matrix | 0.066 | 0.163 | 2.47× | 0.176 | 2.67× | ok |
| Shootout-C++/methcall | 0.064 | 0.145 | 2.27× | 0.179 | 2.80× | ok |
| Shootout-C++/moments | 0.089 | 0.189 | 2.12× | 0.211 | 2.37× | ok |
| Shootout-C++/random | 0.078 | 0.163 | 2.09× | 0.208 | 2.67× | ok |
| Shootout-C++/sieve | 0.083 | 0.163 | 1.96× | 0.214 | 2.58× | ok |
| SmallPT | 0.025 | 0.080 | 3.20× | 0.069 | 2.76× | ok |
| Stanford/Bubblesort | 0.009 | 0.024 | — | 0.030 | — | ok |
| Stanford/FloatMM | 0.009 | 0.024 | — | 0.047 | — | ok |
| Stanford/Puzzle | 0.010 | 0.024 | 2.40× | 0.031 | 3.10× | ok |
| Stanford/Treesort | 0.009 | 0.025 | — | 0.032 | — | ok |
| bg/binarytrees/2 | 0.062 | 0.137 | 2.21× | 0.187 | 3.02× | ok |
| bg/fannkuchredux/3 | 0.029 | 0.058 | 2.00× | 0.072 | 2.48× | ok |
| bg/fasta/1 | 0.046 | 0.093 | 2.02× | 0.112 | 2.43× | ok |
| bg/fasta/2 | 0.046 | 0.096 | 2.09× | 0.111 | 2.41× | ok |
| bg/fasta/3 | 0.078 | 0.152 | 1.95× | 0.214 | 2.74× | ok |
| bg/fasta/4 | 0.074 | 0.138 | 1.86× | 0.171 | 2.31× | ok |
| bg/fasta/6 | 0.121 | 0.248 | 2.05× | 0.356 | 2.94× | ok |
| bg/mandelbrot/0 | 0.129 | 0.272 | 2.11× | 0.338 | 2.62× | ok |
| bg/mandelbrot/2 | 0.088 | 0.180 | 2.05× | 0.221 | 2.51× | ok |
| bg/mandelbrot/3 | 0.094 | 0.183 | 1.95× | 0.214 | 2.28× | ok |
| bg/mandelbrot/5 | 0.039 | 0.096 | 2.46× | 0.091 | 2.33× | ok |
| bg/mandelbrot/7 | 0.042 | 0.088 | 2.10× | 0.105 | 2.50× | ok |
| bg/mandelbrot/9 | 0.045 | 0.077 | 1.71× | 0.090 | 2.00× | ok |
| bg/nbody/1 | 0.025 | 0.056 | 2.24× | 0.069 | 2.76× | ok |
| bg/nbody/2 | 0.026 | 0.053 | 2.04× | 0.067 | 2.58× | ok |
| bg/nbody/3 | 0.025 | 0.052 | 2.08× | 0.065 | 2.60× | ok |
| bg/nbody/6 | 0.026 | 0.058 | 2.23× | 0.070 | 2.69× | ok |
| bg/pidigits/4 | 0.117 | 0.239 | 2.04× | 0.300 | 2.56× | ok |
| bg/pidigits/5 | 0.074 | 0.166 | 2.24× | 0.214 | 2.89× | ok |
| bg/revcomp/1 | 0.075 | 0.161 | 2.15× | 0.197 | 2.63× | ok |
| bg/revcomp/5 | 0.069 | 0.147 | 2.13× | 0.215 | 3.12× | ok |
| bg/spectralnorm/1 | 0.104 | 0.224 | 2.15× | 0.320 | 3.08× | ok |
| box2d | 1.354 | 2.938 | 2.17× | 4.090 | 3.02× | ok |
| fmt | 0.450 | 0.993 | 2.21× | 1.193 | 2.65× | ok |
| hexxagon | 0.251 | 0.538 | 2.14× | 0.620 | 2.47× | ok |
| lambda | 0.045 | 0.145 | 3.22× | 0.176 | 3.91× | ok |
| minisat | 0.050 | 0.124 | 2.48× | 0.151 | 3.02× | ok |
| nlohmann-json | 0.320 | 0.813 | 2.54× | 1.105 | 3.45× | ok |
| pugixml | 0.211 | 0.426 | 2.02× | 0.658 | 3.12× | ok |
| pugixml-tests | 2.965 | 6.779 | 2.29× | 8.675 | 2.93× | ok |
| rapidjson | 0.093 | 0.226 | 2.43× | 0.243 | 2.61× | ok |
| re2 | 2.997 | 6.165 | 2.06× | 5.609 | 1.87× | ok |
| re2-test-re2 | 4.326 | 8.563 | 1.98× | 13.195 | 3.05× | ok |
| re2-test-search | 4.251 | 9.507 | 2.24× | 12.674 | 2.98× | ok |
| tramp3d-v4 | 0.487 | 2.564 | 5.26× | 1.499 | 3.08× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
