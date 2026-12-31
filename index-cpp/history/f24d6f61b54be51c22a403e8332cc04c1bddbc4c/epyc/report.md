# index-cpp benchmarks

Compiler checkout: `f24d6f61b54be51c22a403e8332cc04c1bddbc4c` · CPU: AMD EPYC 9V74 80-Core Processor

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.079× | 1.062× |
| Compile CPU | 6.352× | 5.399× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 584,288 | 301,394 | 235,022 |
| gcc | 540,112 | 280,921 | 486,040 |
| clang | 513,720 | 264,561 | 319,286 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 1.496 | 1.225 | 1.276 | 0.817× | 0.856× | — |
| Base64::Encode | 1.776 | 1.534 | 1.281 | 0.860× | 0.730× | — |
| Binarytrees::Arena | 2.626 | 2.692 | 2.661 | 1.022× | 1.013× | — |
| Binarytrees::Obj | 2.357 | 2.280 | 2.379 | 0.945× | 1.018× | gcc |
| Brainfuck::Array | 2.056 | 2.757 | 1.910 | 1.344× | 0.932× | gcc |
| Brainfuck::Recursion | 1.300 | 1.520 | 1.480 | 1.163× | 1.141× | clang |
| CLBG::Fannkuchredux | 1.148 | 1.262 | 1.160 | 1.098× | 1.008× | — |
| CLBG::Mandelbrot | 1.589 | 1.509 | 1.438 | 0.950× | 0.904× | — |
| CLBG::Nbody | 1.147 | 1.149 | 1.154 | 1.001× | 1.006× | — |
| CLBG::Spectralnorm | 1.149 | 1.187 | 1.990 | 1.028× | 1.735× | — |
| CSV::Parse | 1.123 | 1.085 | 1.158 | 0.969× | 1.035× | — |
| Calculator::Ast | 1.022 | 0.958 | 1.003 | 0.936× | 0.983× | — |
| Calculator::Interpreter | 1.566 | 1.502 | 1.548 | 0.932× | 1.019× | gcc, clang |
| Compress::ArithDecode | 1.095 | 1.048 | 1.799 | 0.961× | 1.643× | — |
| Compress::ArithEncode | 1.130 | 1.103 | 1.227 | 0.977× | 1.084× | — |
| Compress::BWTDecode | 0.699 | 0.694 | 0.722 | 0.994× | 1.032× | — |
| Compress::BWTEncode | 1.147 | 1.104 | 1.274 | 0.961× | 1.119× | — |
| Compress::HuffDecode | 0.605 | 0.772 | 0.533 | 1.275× | 0.882× | — |
| Compress::HuffEncode | 0.930 | 0.999 | 1.181 | 1.075× | 1.270× | — |
| Compress::LZWDecode | 0.733 | 0.748 | 0.704 | 1.023× | 0.962× | — |
| Compress::LZWEncode | 1.277 | 1.256 | 1.278 | 0.983× | 1.002× | — |
| Distance::Jaro | 1.368 | 1.355 | 1.263 | 0.990× | 0.923× | — |
| Distance::NGram | 1.409 | 1.386 | 1.361 | 0.984× | 0.965× | — |
| Etc::CacheSimulation | 1.148 | 1.137 | 1.153 | 0.988× | 1.001× | — |
| Etc::GameOfLife | 1.401 | 1.369 | 1.379 | 0.968× | 0.991× | — |
| Etc::LogParser | 0.665 | 2.280 | 0.661 | 3.441× | 1.000× | — |
| Etc::NeuralNet | 1.246 | 1.208 | 1.052 | 0.924× | 0.799× | clang |
| Etc::Sieve | 1.525 | 2.018 | 1.535 | 1.323× | 1.005× | — |
| Etc::TextRaytracer | 1.071 | 1.132 | 1.309 | 1.058× | 1.229× | clang |
| Etc::Words | 1.313 | 1.260 | 1.313 | 0.956× | 1.003× | — |
| Graph::AStar | 1.238 | 1.482 | 1.193 | 1.197× | 0.977× | — |
| Graph::BFS | 1.734 | 1.506 | 1.319 | 0.859× | 0.787× | — |
| Graph::DFS | 1.558 | 1.429 | 1.446 | 0.913× | 0.939× | — |
| Hash::CRC32 | 0.331 | 0.910 | 1.035 | 2.749× | 3.128× | — |
| Hash::SHA256 | 0.495 | 1.510 | 1.519 | 3.051× | 3.076× | — |
| Json::Generate | 0.991 | 1.005 | 1.006 | 1.013× | 1.016× | — |
| Json::ParseDom | 1.200 | 1.200 | 1.161 | 0.997× | 0.972× | clang |
| Json::ParseMapping | 1.145 | 1.138 | 1.114 | 0.999× | 0.979× | clang |
| Matmul::Single | 1.515 | 1.514 | 1.516 | 0.999× | 1.001× | — |
| Matmul::T16 | 2.945 | 2.939 | 2.944 | 0.997× | 1.003× | — |
| Matmul::T4 | 1.496 | 1.501 | 1.494 | 1.002× | 0.999× | — |
| Matmul::T8 | 1.535 | 1.542 | 1.534 | 1.007× | 0.998× | — |
| Maze::AStar | 1.482 | 1.472 | 1.587 | 0.928× | 1.039× | clang |
| Maze::BFS | 1.321 | 1.373 | 1.359 | 0.989× | 1.091× | gcc, clang |
| Maze::Generator | 1.373 | 1.448 | 1.417 | 1.027× | 1.035× | — |
| Sort::Merge | 0.954 | 1.274 | 1.133 | 1.336× | 1.187× | — |
| Sort::Quick | 1.450 | 1.400 | 1.417 | 0.966× | 0.977× | — |
| Sort::Self | 1.406 | 1.342 | 1.363 | 0.954× | 0.970× | — |
| Template::Parse | 1.375 | 1.558 | 1.300 | 1.005× | 0.965× | gcc, clang |
| Template::Regex | 1.385 | 1.553 | 1.492 | 1.027× | 1.094× | gcc, clang |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 0.992×.
Compile clang A/A CPU ratio: 1.002×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.18.8 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52977589836)
