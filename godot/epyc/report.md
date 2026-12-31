# Godot headless benchmarks

Compiler: `9233eccba31be30efe61d23000717567184e03f4` · CPU: AMD EPYC 7763 64-Core Processor

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 1428.16 | 366.58 |
| gcc | 5574.44 | 1412.93 |
| clang | 5546.27 | 1411.21 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.177× | 1.013× | 1.231× | 1.027× |
| arrays | 0.837× | 0.934× | 0.800× | 0.926× |
| strings | 1.015× | 0.993× | 1.018× | 1.000× |
| geometry | 0.986× | 0.809× | 0.982× | 0.770× |
| scene | 1.108× | 1.097× | 1.135× | 1.134× |

A/A variation above 2%: dispatch gcc measured_wall after: 1.022×. Every observation is retained.

A GCC pilot sets the repeats for at least 0.4 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 14.14 | 17.34 | 14.51 |
| arrays | 5.23 | 4.15 | 4.83 |
| strings | 53.73 | 54.67 | 53.55 |
| geometry | 14.17 | 13.85 | 10.95 |
| scene | 22.63 | 25.80 | 25.59 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 17.34 | 17.53 | -1.0% | `ec5ef690e` | steady |
| arrays | GCC | 4.15 | 4.15 | -0.0% | `ec5ef690e` | steady |
| strings | GCC | 54.67 | 55.23 | -1.0% | `ec5ef690e` | steady |
| geometry | GCC | 13.85 | 17.08 | -18.9% | `ec5ef690e` | **reference moved** |
| scene | GCC | 25.80 | 26.28 | -1.8% | `ec5ef690e` | steady |
| dispatch | Clang | 14.51 | 14.53 | -0.1% | `ec5ef690e` | steady |
| arrays | Clang | 4.83 | 4.83 | -0.1% | `ec5ef690e` | steady |
| strings | Clang | 53.55 | 53.46 | +0.2% | `ec5ef690e` | steady |
| geometry | Clang | 10.95 | 14.66 | -25.3% | `ec5ef690e` | **reference moved** |
| scene | Clang | 25.59 | 23.86 | +7.2% | `ec5ef690e` | **reference moved** |

## Toolchains

- cppgm: urc 0.18.6 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/52910826791)
