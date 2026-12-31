# Compiler build and codegen benchmarks: AMD EPYC

Measured compiler: [`4a37bb15d`](https://github.com/urustc/urustc/commit/4a37bb15dc7ce8da8ae8d85e2afbed26c6f2bfdf) · [CI run](https://github.com/urustc/urustc/actions/runs/52942221194) · [Raw rebuild results](selfhost.json)

Speed is reference CPU time divided by cppgm CPU time; higher is better.

CPU: AMD EPYC 9V45 96-Core Processor.

Measured compiler: 4a37bb15dc7ce8da8ae8d85e2afbed26c6f2bfdf.

GCC: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0.

Clang: Ubuntu clang version 21.1.8 (6ubuntu1).

Build jobs: 4.

| Measure | vs GCC ↑ | vs Clang ↑ |
| --- | ---: | ---: |
| Building cppgm | 3.90× | 3.63× |
| Self-built compiler speed | 1.01× | 1.02× |

Building cppgm compares toolchains compiling the same sources. Self-built compiler speed compares fixed native-built and self-built cppgm binaries rebuilding identical inputs in paired ABBA/BAAB blocks. Every rebuild must produce identical objects and compiler binaries.

### Building the compiler

| Compiler doing the rebuild | CPU seconds |
| --- | ---: |
| GCC | 596.470 |
| Clang | 554.480 |
| GCC-built cppgm | 152.890 |
| Self-built cppgm | 151.760 |

These are the initial bootstrap builds. GCC and Clang are each measured once.

#### Paired self-built compiler measurements

| Block | GCC-built cppgm (s) | Self-built cppgm (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 148.548 | 146.849 | 1.01× |
| 2 | 150.486 | 147.972 | 1.02× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

GCC-built A/A CPU ratio: 1.002. A/A variation limits conclusions about small differences.

#### Paired codegen measurements vs Clang-built compiler

| Block | Clang-built cppgm (s) | Self-built cppgm (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 150.030 | 147.211 | 1.02× |
| 2 | 151.040 | 147.443 | 1.02× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

Clang-built A/A CPU ratio: 0.989. A/A variation limits conclusions about small differences.

[Public program results](report.md) have their own measured revision.
