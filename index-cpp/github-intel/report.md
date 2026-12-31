# index-cpp benchmarks

Compiler checkout: `4a37bb15dc7ce8da8ae8d85e2afbed26c6f2bfdf` · CPU: Intel(R) Xeon(R) 6973P-C

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.091× | 1.097× |
| Compile CPU | 6.393× | 5.084× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 584,288 | 301,394 | 235,028 |
| gcc | 540,112 | 280,921 | 486,146 |
| clang | 513,720 | 264,561 | 318,400 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 0.858 | 0.726 | 0.821 | 0.848× | 0.996× | gcc, clang |
| Base64::Encode | 0.901 | 0.989 | 0.794 | 1.072× | 0.897× | clang |
| Binarytrees::Arena | 2.296 | 2.279 | 2.322 | 0.977× | 1.027× | — |
| Binarytrees::Obj | 0.994 | 0.945 | 1.289 | 0.928× | 1.268× | — |
| Brainfuck::Array | 1.536 | 1.614 | 1.656 | 1.026× | 1.104× | gcc |
| Brainfuck::Recursion | 1.153 | 1.168 | 1.377 | 0.994× | 1.176× | — |
| CLBG::Fannkuchredux | 0.872 | 0.947 | 0.831 | 1.123× | 0.961× | clang |
| CLBG::Mandelbrot | 0.940 | 0.960 | 0.941 | 0.988× | 1.017× | gcc, clang |
| CLBG::Nbody | 0.639 | 0.603 | 0.613 | 0.918× | 0.977× | clang |
| CLBG::Spectralnorm | 0.878 | 0.952 | 1.273 | 1.052× | 1.495× | clang |
| CSV::Parse | 0.819 | 0.767 | 0.885 | 0.914× | 1.076× | — |
| Calculator::Ast | 0.876 | 0.899 | 0.851 | 0.993× | 0.975× | gcc, clang |
| Calculator::Interpreter | 1.394 | 1.312 | 1.450 | 0.932× | 1.025× | gcc, clang |
| Compress::ArithDecode | 0.911 | 1.031 | 1.442 | 1.101× | 1.584× | clang |
| Compress::ArithEncode | 1.004 | 0.992 | 1.026 | 0.956× | 1.026× | clang |
| Compress::BWTDecode | 1.253 | 1.278 | 1.274 | 0.990× | 1.038× | — |
| Compress::BWTEncode | 0.754 | 0.782 | 0.887 | 0.998× | 1.184× | gcc, clang |
| Compress::HuffDecode | 0.392 | 0.724 | 0.373 | 1.805× | 0.999× | gcc, clang |
| Compress::HuffEncode | 0.754 | 0.913 | 0.796 | 1.169× | 1.055× | clang |
| Compress::LZWDecode | 0.542 | 0.561 | 0.538 | 1.018× | 1.037× | — |
| Compress::LZWEncode | 0.938 | 0.920 | 0.917 | 0.964× | 1.030× | clang |
| Distance::Jaro | 1.101 | 1.202 | 1.180 | 1.073× | 1.071× | gcc |
| Distance::NGram | 1.131 | 1.156 | 1.083 | 1.022× | 0.958× | clang |
| Etc::CacheSimulation | 0.809 | 0.788 | 0.768 | 0.973× | 0.925× | gcc, clang |
| Etc::GameOfLife | 1.107 | 1.129 | 1.091 | 1.006× | 0.991× | — |
| Etc::LogParser | 0.447 | 1.171 | 0.419 | 2.691× | 0.942× | clang |
| Etc::NeuralNet | 0.782 | 0.704 | 0.679 | 0.897× | 0.870× | — |
| Etc::Sieve | 2.409 | 3.072 | 2.362 | 1.273× | 0.994× | — |
| Etc::TextRaytracer | 0.605 | 0.637 | 0.790 | 1.019× | 1.314× | gcc |
| Etc::Words | 0.887 | 0.889 | 0.878 | 0.955× | 0.989× | — |
| Graph::AStar | 1.039 | 1.284 | 1.094 | 1.202× | 1.050× | — |
| Graph::BFS | 0.973 | 0.968 | 0.965 | 0.995× | 1.001× | clang |
| Graph::DFS | 1.069 | 1.042 | 1.034 | 0.963× | 0.979× | — |
| Hash::CRC32 | 0.204 | 0.722 | 0.959 | 3.424× | 4.713× | gcc |
| Hash::SHA256 | 0.345 | 0.915 | 0.744 | 2.623× | 2.161× | gcc |
| Json::Generate | 0.816 | 0.847 | 0.821 | 1.020× | 1.009× | — |
| Json::ParseDom | 1.030 | 0.953 | 0.936 | 0.927× | 0.918× | gcc |
| Json::ParseMapping | 0.929 | 0.903 | 0.887 | 0.951× | 0.963× | gcc |
| Matmul::Single | 0.732 | 0.727 | 0.734 | 0.967× | 1.011× | clang |
| Matmul::T16 | 1.587 | 1.622 | 1.550 | 0.980× | 0.978× | clang |
| Matmul::T4 | 0.744 | 0.748 | 0.749 | 1.005× | 1.012× | gcc, clang |
| Matmul::T8 | 0.807 | 0.839 | 0.820 | 1.022× | 1.018× | — |
| Maze::AStar | 1.675 | 1.651 | 1.744 | 0.926× | 1.071× | gcc, clang |
| Maze::BFS | 0.798 | 0.794 | 1.087 | 1.003× | 1.204× | gcc, clang |
| Maze::Generator | 1.617 | 2.034 | 2.002 | 1.272× | 1.175× | gcc, clang |
| Sort::Merge | 0.748 | 1.086 | 0.812 | 1.434× | 1.121× | gcc |
| Sort::Quick | 1.094 | 1.122 | 1.119 | 1.035× | 1.028× | gcc |
| Sort::Self | 1.121 | 1.105 | 1.053 | 0.938× | 0.949× | — |
| Template::Parse | 1.499 | 1.406 | 1.561 | 0.956× | 1.035× | gcc, clang |
| Template::Regex | 0.958 | 0.978 | 1.131 | 1.052× | 1.190× | clang |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 0.993×.
Compile clang A/A CPU ratio: 0.987×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.18.7 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52942221194)
