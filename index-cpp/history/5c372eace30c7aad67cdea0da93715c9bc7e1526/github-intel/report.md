# index-cpp benchmarks

Compiler checkout: `5c372eace30c7aad67cdea0da93715c9bc7e1526` · CPU: Intel(R) Xeon(R) 6975P-C

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.088× | 1.079× |
| Compile CPU | 6.500× | 5.212× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 584,288 | 301,138 | 234,956 |
| gcc | 540,112 | 280,921 | 486,126 |
| clang | 513,720 | 264,561 | 318,506 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 0.839 | 0.734 | 0.840 | 0.874× | 1.001× | — |
| Base64::Encode | 0.956 | 1.004 | 0.792 | 1.051× | 0.828× | — |
| Binarytrees::Arena | 2.021 | 1.849 | 2.054 | 0.957× | 1.005× | gcc |
| Binarytrees::Obj | 0.942 | 0.856 | 1.179 | 0.941× | 1.257× | clang |
| Brainfuck::Array | 1.568 | 1.653 | 1.708 | 1.053× | 1.089× | — |
| Brainfuck::Recursion | 1.167 | 1.200 | 1.422 | 1.031× | 1.219× | gcc |
| CLBG::Fannkuchredux | 0.866 | 0.966 | 0.834 | 1.123× | 0.963× | — |
| CLBG::Mandelbrot | 0.975 | 0.979 | 0.972 | 1.006× | 0.997× | — |
| CLBG::Nbody | 0.659 | 0.624 | 0.635 | 0.949× | 0.963× | — |
| CLBG::Spectralnorm | 0.903 | 0.938 | 1.318 | 1.039× | 1.458× | — |
| CSV::Parse | 0.836 | 0.778 | 0.926 | 0.934× | 1.109× | — |
| Calculator::Ast | 0.829 | 0.774 | 0.800 | 0.958× | 0.972× | gcc |
| Calculator::Interpreter | 1.171 | 1.083 | 1.164 | 0.961× | 0.962× | gcc |
| Compress::ArithDecode | 0.924 | 1.012 | 1.493 | 1.097× | 1.614× | — |
| Compress::ArithEncode | 1.015 | 0.998 | 1.075 | 0.983× | 1.059× | — |
| Compress::BWTDecode | 1.309 | 1.309 | 1.312 | 1.002× | 1.002× | — |
| Compress::BWTEncode | 0.792 | 0.780 | 0.926 | 0.985× | 1.169× | — |
| Compress::HuffDecode | 0.390 | 0.727 | 0.390 | 1.851× | 1.003× | — |
| Compress::HuffEncode | 0.863 | 0.931 | 0.833 | 1.073× | 0.966× | — |
| Compress::LZWDecode | 0.560 | 0.571 | 0.549 | 1.019× | 0.982× | — |
| Compress::LZWEncode | 0.960 | 0.946 | 0.954 | 0.985× | 0.993× | — |
| Distance::Jaro | 1.144 | 1.190 | 1.207 | 1.040× | 1.054× | — |
| Distance::NGram | 1.171 | 1.188 | 1.130 | 1.014× | 0.966× | — |
| Etc::CacheSimulation | 0.808 | 0.789 | 0.804 | 0.978× | 0.994× | — |
| Etc::GameOfLife | 1.112 | 1.134 | 1.109 | 1.022× | 0.998× | — |
| Etc::LogParser | 0.438 | 1.212 | 0.441 | 2.749× | 0.979× | gcc |
| Etc::NeuralNet | 0.808 | 0.726 | 0.710 | 0.898× | 0.879× | — |
| Etc::Sieve | 2.422 | 3.128 | 2.417 | 1.290× | 0.993× | — |
| Etc::TextRaytracer | 0.633 | 0.635 | 0.828 | 1.004× | 1.308× | — |
| Etc::Words | 0.923 | 0.897 | 0.913 | 0.974× | 0.983× | — |
| Graph::AStar | 0.980 | 0.985 | 1.038 | 1.126× | 1.067× | gcc, clang |
| Graph::BFS | 0.772 | 0.645 | 0.775 | 0.891× | 0.950× | gcc, clang |
| Graph::DFS | 1.034 | 0.913 | 1.002 | 0.945× | 0.973× | gcc, clang |
| Hash::CRC32 | 0.214 | 0.717 | 1.007 | 3.358× | 4.706× | — |
| Hash::SHA256 | 0.359 | 0.915 | 0.782 | 2.554× | 2.177× | — |
| Json::Generate | 0.854 | 0.862 | 0.857 | 1.011× | 1.002× | — |
| Json::ParseDom | 0.990 | 0.977 | 0.980 | 0.988× | 0.988× | — |
| Json::ParseMapping | 0.944 | 0.929 | 0.933 | 0.985× | 0.988× | — |
| Matmul::Single | 0.764 | 0.756 | 0.766 | 0.990× | 0.995× | — |
| Matmul::T16 | 1.631 | 1.614 | 1.615 | 0.996× | 0.991× | — |
| Matmul::T4 | 0.780 | 0.778 | 0.774 | 0.995× | 0.991× | — |
| Matmul::T8 | 0.837 | 0.837 | 0.837 | 1.002× | 0.999× | — |
| Maze::AStar | 1.049 | 0.861 | 0.861 | 0.899× | 0.790× | gcc, clang |
| Maze::BFS | 0.712 | 0.710 | 0.748 | 1.012× | 1.082× | gcc, clang |
| Maze::Generator | 1.320 | 1.280 | 1.362 | 1.201× | 1.049× | gcc, clang |
| Sort::Merge | 0.736 | 1.057 | 0.849 | 1.438× | 1.154× | — |
| Sort::Quick | 1.104 | 1.146 | 1.125 | 1.039× | 1.018× | — |
| Sort::Self | 1.161 | 1.085 | 1.103 | 0.935× | 0.949× | — |
| Template::Parse | 1.139 | 1.042 | 1.098 | 0.917× | 0.953× | gcc |
| Template::Regex | 0.923 | 0.950 | 1.099 | 1.030× | 1.195× | gcc |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 0.987×.
Compile clang A/A CPU ratio: 0.992×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.19.0 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/honkstar1/urustc/actions/runs/53202787784)
