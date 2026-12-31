# Godot headless benchmarks

Compiler: `f24d6f61b54be51c22a403e8332cc04c1bddbc4c` · CPU: AMD EPYC 7763 64-Core Processor

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 1399.81 | 359.27 |
| gcc | 5501.96 | 1393.67 |
| clang | 5455.26 | 1388.61 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.170× | 1.009× | 1.220× | 1.020× |
| arrays | 0.824× | 0.936× | 0.789× | 0.926× |
| strings | 0.985× | 0.971× | 0.982× | 0.975× |
| geometry | 0.947× | 0.859× | 0.934× | 0.832× |
| scene | 1.081× | 1.051× | 1.103× | 1.073× |

A/A variation above 2%: dispatch gcc measured_wall before: 0.978×; scene gcc cpu before: 1.024×; scene gcc measured_wall before: 1.031×. Every observation is retained.

A GCC pilot sets the repeats for at least 0.4 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 14.29 | 17.40 | 14.50 |
| arrays | 5.27 | 4.15 | 4.83 |
| strings | 55.32 | 54.20 | 53.66 |
| geometry | 14.91 | 13.88 | 12.43 |
| scene | 23.20 | 25.74 | 24.99 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 17.40 | 16.34 | +6.5% | `4a37bb15d` | **reference moved** |
| arrays | GCC | 4.15 | 4.15 | -0.0% | `4a37bb15d` | steady |
| strings | GCC | 54.20 | 53.95 | +0.5% | `4a37bb15d` | steady |
| geometry | GCC | 13.88 | 13.83 | +0.4% | `4a37bb15d` | steady |
| scene | GCC | 25.74 | 26.15 | -1.6% | `4a37bb15d` | steady |
| dispatch | Clang | 14.50 | 20.88 | -30.5% | `4a37bb15d` | **reference moved** |
| arrays | Clang | 4.83 | 4.83 | +0.0% | `4a37bb15d` | steady |
| strings | Clang | 53.66 | 53.61 | +0.1% | `4a37bb15d` | steady |
| geometry | Clang | 12.43 | 13.79 | -9.9% | `4a37bb15d` | **reference moved** |
| scene | Clang | 24.99 | 25.37 | -1.5% | `4a37bb15d` | steady |

## Toolchains

- cppgm: urc 0.18.8 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/52977589836)
