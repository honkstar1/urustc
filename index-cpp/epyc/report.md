# index-cpp benchmarks

Compiler checkout: `2929052809dd249474aef091b7b8956edd5c3ac0` · CPU: AMD EPYC 9V45 96-Core Processor

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.047× | 1.053× |
| Compile CPU | 6.367× | 4.997× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 584,288 | 301,138 | 234,958 |
| gcc | 540,112 | 280,921 | 486,060 |
| clang | 513,720 | 264,561 | 319,358 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 1.115 | 0.893 | 0.923 | 0.795× | 0.829× | gcc, clang |
| Base64::Encode | 1.207 | 1.147 | 0.885 | 0.960× | 0.735× | clang |
| Binarytrees::Arena | 2.083 | 2.075 | 2.095 | 1.001× | 1.014× | clang |
| Binarytrees::Obj | 0.882 | 0.815 | 0.956 | 0.930× | 1.086× | clang |
| Brainfuck::Array | 1.318 | 1.800 | 1.605 | 1.325× | 1.201× | gcc, clang |
| Brainfuck::Recursion | 1.122 | 0.942 | 1.098 | 0.833× | 0.980× | clang |
| CLBG::Fannkuchredux | 0.997 | 0.994 | 1.058 | 0.989× | 1.066× | clang |
| CLBG::Mandelbrot | 1.118 | 1.091 | 1.149 | 0.981× | 1.018× | — |
| CLBG::Nbody | 0.815 | 0.819 | 0.831 | 1.013× | 1.017× | — |
| CLBG::Spectralnorm | 0.855 | 0.931 | 1.320 | 1.092× | 1.540× | — |
| CSV::Parse | 0.887 | 0.774 | 0.829 | 0.874× | 0.948× | clang |
| Calculator::Ast | 0.777 | 0.794 | 0.772 | 1.023× | 0.992× | gcc |
| Calculator::Interpreter | 1.298 | 1.099 | 1.518 | 0.899× | 0.991× | gcc, clang |
| Compress::ArithDecode | 0.877 | 0.870 | 1.587 | 1.005× | 1.794× | clang |
| Compress::ArithEncode | 0.993 | 0.998 | 1.030 | 1.003× | 1.030× | clang |
| Compress::BWTDecode | 0.552 | 0.541 | 0.552 | 0.986× | 0.981× | — |
| Compress::BWTEncode | 0.790 | 0.788 | 0.948 | 0.994× | 1.204× | — |
| Compress::HuffDecode | 0.381 | 0.498 | 0.345 | 1.319× | 0.892× | gcc, clang |
| Compress::HuffEncode | 0.694 | 0.659 | 0.899 | 0.960× | 1.294× | — |
| Compress::LZWDecode | 0.525 | 0.542 | 0.515 | 1.034× | 0.986× | — |
| Compress::LZWEncode | 0.966 | 0.944 | 0.954 | 0.986× | 0.987× | — |
| Distance::Jaro | 1.185 | 1.169 | 1.171 | 0.991× | 0.982× | — |
| Distance::NGram | 1.152 | 1.121 | 1.131 | 0.979× | 0.979× | — |
| Etc::CacheSimulation | 0.823 | 0.755 | 0.821 | 0.918× | 0.998× | — |
| Etc::GameOfLife | 2.046 | 1.148 | 1.389 | 0.641× | 0.675× | gcc, clang |
| Etc::LogParser | 0.376 | 1.082 | 0.366 | 3.011× | 0.982× | gcc, clang |
| Etc::NeuralNet | 0.889 | 0.796 | 0.778 | 0.895× | 0.897× | clang |
| Etc::Sieve | 1.191 | 1.645 | 1.110 | 1.384× | 0.928× | — |
| Etc::TextRaytracer | 0.782 | 0.756 | 0.938 | 0.970× | 1.204× | — |
| Etc::Words | 0.962 | 0.917 | 0.970 | 0.951× | 1.008× | — |
| Graph::AStar | 1.161 | 1.350 | 1.208 | 1.153× | 1.000× | gcc |
| Graph::BFS | 1.485 | 1.675 | 1.651 | 1.149× | 1.010× | gcc, clang |
| Graph::DFS | 1.506 | 1.356 | 1.478 | 0.913× | 0.956× | gcc |
| Hash::CRC32 | 0.275 | 0.748 | 0.858 | 2.710× | 3.121× | — |
| Hash::SHA256 | 0.608 | 1.176 | 1.214 | 1.946× | 1.998× | — |
| Json::Generate | 0.839 | 0.853 | 0.867 | 1.023× | 1.035× | clang |
| Json::ParseDom | 0.999 | 0.969 | 0.982 | 0.971× | 0.973× | clang |
| Json::ParseMapping | 0.955 | 0.923 | 0.935 | 0.965× | 0.985× | clang |
| Matmul::Single | 0.819 | 0.815 | 0.817 | 1.004× | 0.995× | gcc, clang |
| Matmul::T16 | 1.647 | 1.657 | 1.690 | 1.001× | 1.010× | clang |
| Matmul::T4 | 0.827 | 0.821 | 0.820 | 0.990× | 0.998× | clang |
| Matmul::T8 | 0.861 | 0.865 | 0.893 | 1.001× | 1.020× | clang |
| Maze::AStar | 1.732 | 1.535 | 1.855 | 0.881× | 1.008× | gcc, clang |
| Maze::BFS | 1.460 | 1.346 | 1.520 | 0.931× | 0.982× | gcc, clang |
| Maze::Generator | 1.855 | 1.586 | 1.891 | 0.962× | 0.973× | gcc, clang |
| Sort::Merge | 0.832 | 1.204 | 0.890 | 1.453× | 1.061× | — |
| Sort::Quick | 1.377 | 1.331 | 1.399 | 0.963× | 1.000× | — |
| Sort::Self | 1.339 | 1.298 | 1.344 | 0.968× | 0.983× | gcc |
| Template::Parse | 1.950 | 1.516 | 2.028 | 0.872× | 1.026× | gcc, clang |
| Template::Regex | 1.415 | 1.361 | 1.607 | 1.028× | 1.056× | gcc, clang |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 1.028×.
Compile clang A/A CPU ratio: 0.996×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.19.1 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/honkstar1/urustc/actions/runs/53260633985)
