# index-cpp benchmarks

Compiler checkout: `9233eccba31be30efe61d23000717567184e03f4` · CPU: AMD EPYC 9V45 96-Core Processor

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.054× | 1.036× |
| Compile CPU | 6.332× | 5.071× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 584,288 | 301,394 | 235,012 |
| gcc | 540,112 | 280,921 | 486,084 |
| clang | 513,720 | 264,561 | 317,840 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 1.093 | 0.859 | 0.901 | 0.783× | 0.821× | gcc |
| Base64::Encode | 1.168 | 1.096 | 0.858 | 0.933× | 0.734× | gcc |
| Binarytrees::Arena | 2.023 | 2.041 | 2.048 | 1.024× | 1.004× | gcc |
| Binarytrees::Obj | 0.857 | 0.825 | 0.929 | 0.950× | 1.080× | — |
| Brainfuck::Array | 1.292 | 1.782 | 1.581 | 1.369× | 1.228× | gcc |
| Brainfuck::Recursion | 1.121 | 0.942 | 1.083 | 0.839× | 0.961× | gcc |
| CLBG::Fannkuchredux | 0.976 | 0.981 | 1.030 | 1.007× | 1.053× | — |
| CLBG::Mandelbrot | 1.118 | 1.075 | 1.119 | 0.960× | 0.999× | — |
| CLBG::Nbody | 0.808 | 0.800 | 0.804 | 0.983× | 0.994× | — |
| CLBG::Spectralnorm | 0.854 | 0.909 | 1.295 | 1.066× | 1.521× | — |
| CSV::Parse | 0.790 | 0.766 | 0.813 | 0.976× | 1.027× | gcc |
| Calculator::Ast | 0.766 | 0.764 | 0.746 | 1.005× | 0.963× | — |
| Calculator::Interpreter | 0.996 | 0.960 | 1.022 | 0.965× | 0.953× | gcc, clang |
| Compress::ArithDecode | 0.885 | 0.839 | 1.553 | 0.943× | 1.748× | gcc |
| Compress::ArithEncode | 1.063 | 0.976 | 1.007 | 0.912× | 0.953× | — |
| Compress::BWTDecode | 0.546 | 0.522 | 0.534 | 0.967× | 0.978× | — |
| Compress::BWTEncode | 0.800 | 0.770 | 0.950 | 0.964× | 1.178× | gcc |
| Compress::HuffDecode | 0.377 | 0.473 | 0.337 | 1.277× | 0.881× | — |
| Compress::HuffEncode | 0.653 | 0.641 | 0.889 | 0.984× | 1.365× | — |
| Compress::LZWDecode | 0.516 | 0.516 | 0.508 | 1.010× | 0.980× | — |
| Compress::LZWEncode | 0.952 | 0.915 | 0.941 | 0.955× | 0.992× | gcc |
| Distance::Jaro | 1.148 | 1.135 | 1.145 | 0.981× | 0.992× | — |
| Distance::NGram | 1.129 | 1.093 | 1.117 | 0.964× | 0.989× | — |
| Etc::CacheSimulation | 0.819 | 0.752 | 0.821 | 0.934× | 1.003× | gcc |
| Etc::GameOfLife | 1.252 | 0.934 | 1.018 | 0.806× | 0.674× | gcc, clang |
| Etc::LogParser | 0.382 | 1.063 | 0.360 | 2.956× | 0.962× | gcc, clang |
| Etc::NeuralNet | 0.889 | 0.775 | 0.796 | 0.865× | 0.905× | clang |
| Etc::Sieve | 1.170 | 1.615 | 1.097 | 1.403× | 0.938× | — |
| Etc::TextRaytracer | 0.769 | 0.746 | 0.931 | 0.988× | 1.215× | — |
| Etc::Words | 0.934 | 0.883 | 0.966 | 0.957× | 1.011× | gcc, clang |
| Graph::AStar | 1.147 | 1.292 | 1.119 | 1.134× | 0.952× | — |
| Graph::BFS | 1.385 | 1.539 | 1.313 | 1.180× | 0.914× | gcc, clang |
| Graph::DFS | 1.425 | 1.286 | 1.363 | 0.920× | 0.939× | gcc, clang |
| Hash::CRC32 | 0.272 | 0.738 | 0.847 | 2.733× | 3.091× | — |
| Hash::SHA256 | 0.601 | 1.159 | 1.190 | 1.936× | 1.956× | — |
| Json::Generate | 0.869 | 0.827 | 0.840 | 0.968× | 0.972× | gcc |
| Json::ParseDom | 0.991 | 0.955 | 0.956 | 0.966× | 0.960× | gcc |
| Json::ParseMapping | 0.944 | 0.909 | 0.911 | 0.971× | 0.960× | — |
| Matmul::Single | 0.805 | 0.798 | 0.800 | 1.001× | 0.989× | gcc |
| Matmul::T16 | 1.628 | 1.618 | 1.674 | 0.997× | 1.029× | gcc |
| Matmul::T4 | 0.808 | 0.800 | 0.800 | 0.998× | 0.988× | gcc |
| Matmul::T8 | 0.847 | 0.840 | 0.872 | 0.993× | 1.029× | gcc |
| Maze::AStar | 1.363 | 1.280 | 1.353 | 0.999× | 0.957× | gcc, clang |
| Maze::BFS | 1.147 | 1.169 | 1.159 | 1.043× | 0.903× | gcc, clang |
| Maze::Generator | 1.456 | 1.402 | 1.375 | 0.941× | 0.912× | gcc, clang |
| Sort::Merge | 0.818 | 1.183 | 0.878 | 1.460× | 1.062× | — |
| Sort::Quick | 1.388 | 1.293 | 1.393 | 0.943× | 0.993× | — |
| Sort::Self | 1.330 | 1.253 | 1.317 | 0.963× | 0.954× | gcc |
| Template::Parse | 1.330 | 1.161 | 1.153 | 0.974× | 0.887× | gcc, clang |
| Template::Regex | 1.189 | 1.164 | 1.303 | 1.041× | 1.063× | gcc, clang |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 1.017×.
Compile clang A/A CPU ratio: 1.031×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.18.6 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52910826791)
